//! Dịch bộ slide hàng loạt qua AI vào file sidecar `i18n/<lang>.json` (không chạm HTML gốc).
//! Tái sử dụng `edit::spell::SlideText` & `spell::complete_text` (`disable_thinking = true`, `TaskTier::Fast`)
//! để tiết kiệm ~99% token so với gửi nguyên HTML.

use crate::accounts::Account;
use crate::spell::{complete_text_with_timeout, REQUEST_TIMEOUT_SECS};
use edit::i18n::{label_for_lang, sanitize_lang_code, DeckTranslation, SlideTranslation};
use edit::spell::SlideText;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use tokio_util::sync::CancellationToken;

const I18N_SYSTEM: &str = r##"Bạn là chuyên gia dịch thuật bài thuyết trình doanh nghiệp.
Nhiệm vụ:
1. Dịch toàn bộ văn bản trong từ điển `"shared"` (các chuỗi lặp lại trên nhiều slide — dịch ĐÚNG 1 lần để nhất quán toàn bộ) và từng khối trong `"slides"` (`t1`, `t2`, `b*`, `s*` = nhãn chữ trong sơ đồ SVG, `n*` = ghi chú người nói) sang ngôn ngữ đích được yêu cầu.
2. Giữ nguyên số liệu, đơn vị, tên thương hiệu/sản phẩm, ký hiệu tiền tệ, ký tự xuống dòng `\n` tương đồng với bản gốc, và sắc thái ngắn gọn phù hợp slide trình chiếu.
3. TUYỆT ĐỐI KHÔNG thêm, bớt hay đổi tên bất kỳ key `"shared"`, key slide hoặc key `block_id` nào.
4. CHỈ trả về JSON hợp lệ theo đúng cấu trúc (không giải thích ngoài JSON):
{"shared":{"k1":"..."},"slides":{"slides/01.html":{"t2":"...","b1":"...","s1":"...","n1":"..."}}}"##;

/// Kết quả lập kế hoạch dịch đã gom chuỗi lặp giữa nhiều slide vào từ điển `shared`.
#[derive(Debug, Clone)]
pub struct SharedPlan {
    pub payload: String,
    /// Ánh xạ `k1` -> danh sách `(slide_file, block_id)` dùng chung chuỗi gốc này.
    pub refs: BTreeMap<String, Vec<(String, String)>>,
}

/// Trích JSON an toàn từ phản hồi LLM (bỏ code fence ```json nếu có).
fn extract_json_object(raw: &str) -> Result<Value, String> {
    let trimmed = raw.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Ok(v);
    }
    let stripped = if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest.find('\n').map(|i| &rest[i + 1..]).unwrap_or(rest);
        after_lang.rfind("```").map(|i| &after_lang[..i]).unwrap_or(after_lang).trim()
    } else {
        trimmed
    };
    if let Ok(v) = serde_json::from_str::<Value>(stripped) {
        return Ok(v);
    }
    let start = stripped.find('{').ok_or("Phản hồi AI không chứa JSON hợp lệ.")?;
    let end = stripped.rfind('}').ok_or("Phản hồi AI thiếu dấu đóng JSON '}'.")?;
    serde_json::from_str::<Value>(&stripped[start..=end]).map_err(|e| format!("JSON dịch không hợp lệ: {e}"))
}

const I18N_BATCH_SLIDES: usize = 8;
const I18N_BATCH_MAX_CHARS: usize = 8_000;
const I18N_SHARED_MAX_CHARS: usize = 6_000;

/// Một lô chuỗi lặp dùng chung (`"shared": {"k1": "..."}`).
#[derive(Debug, Clone)]
pub struct SharedBatch {
    pub payload: String,
    pub keys: Vec<String>,
}

/// Một lô slide độc lập (`"slides": {"slides/01.html": {...}}`).
#[derive(Debug, Clone)]
pub struct SlideBatch {
    pub payload: String,
    pub slide_files: Vec<String>,
}

/// Kế hoạch chia lô dịch tự động cho bộ slide lớn (giữ từ điển `shared` toàn cục không bị dịch lặp).
#[derive(Debug, Clone)]
pub struct TranslationBatches {
    pub global_refs: BTreeMap<String, Vec<(String, String)>>,
    pub shared_batches: Vec<SharedBatch>,
    pub slide_batches: Vec<SlideBatch>,
}

/// Chia bộ slide thành các lô nhỏ an toàn (`<= 8` slide và `<= 8.000` ký tự mỗi lô) để tránh timeout
/// khi dịch bộ slide lớn (30–50+ slide) hoặc dùng model chậm / free tier.
pub fn split_translation_batches(slides: &[SlideText], lang_code: &str, label: &str) -> TranslationBatches {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for s in slides {
        for b in &s.blocks {
            let norm = b.text.trim();
            if norm.chars().count() >= 2 {
                *counts.entry(norm.to_string()).or_insert(0) += 1;
            }
        }
    }
    let mut shared_key_by_text: BTreeMap<String, String> = BTreeMap::new();
    let mut shared_entries: Vec<(String, String)> = Vec::new();
    let mut global_refs: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut k_idx = 0usize;

    let mut unique_slides: Vec<(String, serde_json::Map<String, Value>)> = Vec::new();
    for s in slides {
        let mut blk = serde_json::Map::new();
        for b in &s.blocks {
            let norm = b.text.trim();
            if norm.is_empty() {
                continue;
            }
            if counts.get(norm).copied().unwrap_or(0) >= 2 {
                let key = shared_key_by_text.entry(norm.to_string()).or_insert_with(|| {
                    k_idx += 1;
                    let k = format!("k{k_idx}");
                    shared_entries.push((k.clone(), b.text.clone()));
                    k
                });
                global_refs.entry(key.clone()).or_default().push((s.file.clone(), b.id.clone()));
            } else {
                blk.insert(b.id.clone(), json!(b.text));
            }
        }
        if !blk.is_empty() {
            unique_slides.push((s.file.clone(), blk));
        }
    }

    // Chia lô từ điển `"shared"` toàn cục
    let mut shared_batches = Vec::new();
    let mut cur_sh = serde_json::Map::new();
    let mut cur_keys = Vec::new();
    let mut cur_sh_chars = 0usize;
    for (k, txt) in shared_entries {
        let est = k.len() + txt.chars().count() + 8;
        if !cur_sh.is_empty() && cur_sh_chars + est > I18N_SHARED_MAX_CHARS {
            let payload = json!({
                "targetLang": lang_code,
                "targetLabel": label,
                "shared": Value::Object(std::mem::take(&mut cur_sh)),
                "slides": {}
            })
            .to_string();
            shared_batches.push(SharedBatch { payload, keys: std::mem::take(&mut cur_keys) });
            cur_sh_chars = 0;
        }
        cur_sh_chars += est;
        cur_keys.push(k.clone());
        cur_sh.insert(k, json!(txt));
    }
    if !cur_sh.is_empty() {
        let payload = json!({
            "targetLang": lang_code,
            "targetLabel": label,
            "shared": Value::Object(cur_sh),
            "slides": {}
        })
        .to_string();
        shared_batches.push(SharedBatch { payload, keys: cur_keys });
    }

    // Chia lô các slide còn lại
    let mut slide_batches = Vec::new();
    let mut cur_sl = serde_json::Map::new();
    let mut cur_files = Vec::new();
    let mut cur_sl_chars = 0usize;
    for (file, blk) in unique_slides {
        let est: usize = blk.iter().map(|(k, v)| k.len() + v.as_str().map(|s| s.chars().count()).unwrap_or(0) + 8).sum::<usize>() + file.len() + 8;
        if !cur_sl.is_empty() && (cur_sl.len() >= I18N_BATCH_SLIDES || cur_sl_chars + est > I18N_BATCH_MAX_CHARS) {
            let payload = json!({
                "targetLang": lang_code,
                "targetLabel": label,
                "slides": Value::Object(std::mem::take(&mut cur_sl))
            })
            .to_string();
            slide_batches.push(SlideBatch { payload, slide_files: std::mem::take(&mut cur_files) });
            cur_sl_chars = 0;
        }
        cur_sl_chars += est;
        cur_files.push(file.clone());
        cur_sl.insert(file, Value::Object(blk));
    }
    if !cur_sl.is_empty() {
        let payload = json!({
            "targetLang": lang_code,
            "targetLabel": label,
            "slides": Value::Object(cur_sl)
        })
        .to_string();
        slide_batches.push(SlideBatch { payload, slide_files: cur_files });
    }

    TranslationBatches { global_refs, shared_batches, slide_batches }
}

/// Dựng kế hoạch dịch có Shared String Deduplication:
/// chuỗi giống hệt nhau (sau trim, >= 2 ký tự) xuất hiện ở >= 2 khối được gom vào `"shared": {"k1": "..."}`
/// để AI chỉ dịch đúng 1 lần rồi phía Rust nhân bản lại cho toàn bộ `(slide.file, block_id)`.
pub fn build_translation_plan(slides: &[SlideText], lang_code: &str, label: &str) -> SharedPlan {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for s in slides {
        for b in &s.blocks {
            let norm = b.text.trim();
            if norm.chars().count() >= 2 {
                *counts.entry(norm.to_string()).or_insert(0) += 1;
            }
        }
    }
    let mut shared_key_by_text: BTreeMap<String, String> = BTreeMap::new();
    let mut shared_obj = serde_json::Map::new();
    let mut refs: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut k_idx = 0usize;

    let mut slide_map = serde_json::Map::new();
    for s in slides {
        let mut blk = serde_json::Map::new();
        for b in &s.blocks {
            let norm = b.text.trim();
            if norm.is_empty() {
                continue;
            }
            let is_shared = counts.get(norm).copied().unwrap_or(0) >= 2;
            if is_shared {
                let key = shared_key_by_text.entry(norm.to_string()).or_insert_with(|| {
                    k_idx += 1;
                    let k = format!("k{k_idx}");
                    shared_obj.insert(k.clone(), json!(b.text));
                    k
                });
                refs.entry(key.clone()).or_default().push((s.file.clone(), b.id.clone()));
            } else {
                blk.insert(b.id.clone(), json!(b.text));
            }
        }
        if !blk.is_empty() {
            slide_map.insert(s.file.clone(), Value::Object(blk));
        }
    }

    let mut root = serde_json::Map::new();
    root.insert("targetLang".into(), json!(lang_code));
    root.insert("targetLabel".into(), json!(label));
    if !shared_obj.is_empty() {
        root.insert("shared".into(), Value::Object(shared_obj));
    }
    root.insert("slides".into(), Value::Object(slide_map));

    SharedPlan {
        payload: Value::Object(root).to_string(),
        refs,
    }
}

/// Dựng payload JSON gọn nhẹ từ danh sách `SlideText` (đã gom `shared` chuỗi lặp).
pub fn build_translation_payload(slides: &[SlideText], lang_code: &str, label: &str) -> String {
    build_translation_plan(slides, lang_code, label).payload
}

/// Đối chiếu JSON AI trả về với `SlideText` gốc + bảng ngược `shared_refs`:
/// nhân bản bản dịch `"shared"` sang tất cả `(slide, block_id)` liên quan, lọc bỏ key lạ và giữ nguyên `hash`.
pub fn parse_translation_response_with_shared(
    raw: &str,
    slides: &[SlideText],
    shared_refs: &BTreeMap<String, Vec<(String, String)>>,
    lang_code: &str,
    label: &str,
    now_ms: i64,
) -> Result<(DeckTranslation, usize), String> {
    let v = extract_json_object(raw)?;
    let slides_obj = v.get("slides").and_then(Value::as_object);
    let shared_obj = v.get("shared").and_then(Value::as_object);
    if slides_obj.is_none() && shared_obj.is_none() {
        return Err("JSON AI trả về thiếu cả trường \"shared\" và \"slides\".".into());
    }

    let mut by_slide_blocks: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let valid_by_slide: BTreeMap<&str, HashSet<&str>> = slides
        .iter()
        .map(|s| (s.file.as_str(), s.blocks.iter().map(|b| b.id.as_str()).collect()))
        .collect();

    if let (Some(sh), true) = (shared_obj, !shared_refs.is_empty()) {
        for (key, targets) in shared_refs {
            if let Some(txt) = sh.get(key).and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()) {
                for (file, bid) in targets {
                    if valid_by_slide.get(file.as_str()).is_some_and(|vs| vs.contains(bid.as_str())) {
                        by_slide_blocks.entry(file.clone()).or_default().insert(bid.clone(), txt.to_string());
                    }
                }
            }
        }
    }

    let mut out_slides = BTreeMap::new();
    let mut translated_blocks = 0usize;
    for s in slides {
        let valid_ids = &valid_by_slide[s.file.as_str()];
        let mut blocks = by_slide_blocks.remove(&s.file).unwrap_or_default();
        if let Some(ai_blks) = slides_obj.and_then(|o| o.get(&s.file)).and_then(Value::as_object) {
            for (bid, val) in ai_blks {
                if !valid_ids.contains(bid.as_str()) {
                    continue;
                }
                if let Some(txt) = val.as_str().map(str::trim).filter(|t| !t.is_empty()) {
                    blocks.insert(bid.clone(), txt.to_string());
                }
            }
        }
        if !blocks.is_empty() {
            translated_blocks += blocks.len();
            out_slides.insert(
                s.file.clone(),
                SlideTranslation {
                    hash: s.hash.clone(),
                    blocks,
                },
            );
        }
    }
    if out_slides.is_empty() {
        return Err("AI không trả về khối chữ nào khớp với bộ slide.".into());
    }
    Ok((
        DeckTranslation {
            lang: lang_code.to_string(),
            label: label.to_string(),
            updated_ms: now_ms,
            slides: out_slides,
        },
        translated_blocks,
    ))
}

/// Đối chiếu JSON AI trả về với `SlideText` gốc (không dùng `shared`).
pub fn parse_translation_response(
    raw: &str,
    slides: &[SlideText],
    lang_code: &str,
    label: &str,
    now_ms: i64,
) -> Result<(DeckTranslation, usize), String> {
    parse_translation_response_with_shared(raw, slides, &BTreeMap::new(), lang_code, label, now_ms)
}

#[allow(clippy::too_many_arguments)]
pub async fn run_translate_deck(
    account: &Account,
    bin: Option<std::path::PathBuf>,
    env: crate::accounts::Env,
    data_dir: &Path,
    gemini_base: Option<&str>,
    mcp_url: &str,
    mcp_token: &str,
    slides: &[SlideText],
    lang: &str,
    label_override: Option<&str>,
    cancel: CancellationToken,
) -> Result<(DeckTranslation, usize), String> {
    let code = sanitize_lang_code(lang).ok_or("Mã ngôn ngữ không hợp lệ.")?;
    let label = label_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| label_for_lang(&code));
    if slides.is_empty() {
        return Err("Bộ slide không có nội dung chữ để dịch.".into());
    }
    let plan = build_translation_plan(slides, &code, &label);
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    // Đường nhanh: bộ slide nhỏ gửi gọn trong 1 lượt duy nhất.
    if slides.len() <= I18N_BATCH_SLIDES && plan.payload.chars().count() <= I18N_BATCH_MAX_CHARS {
        let user = format!(
            "Hãy dịch bộ slide sang ngôn ngữ: {label} (mã: {code}).\nDữ liệu nguồn:\n{}",
            plan.payload
        );
        let raw = complete_text_with_timeout(
            account,
            bin,
            env,
            data_dir,
            gemini_base,
            mcp_url,
            mcp_token,
            I18N_SYSTEM,
            &user,
            true,
            REQUEST_TIMEOUT_SECS,
            cancel,
        )
        .await?;
        return parse_translation_response_with_shared(&raw, slides, &plan.refs, &code, &label, now_ms);
    }

    // Bộ slide lớn: tự chia lô (từ điển `"shared"` toàn cục + từng nhóm slide `<= 8` / `<= 8.000` ký tự) để tránh timeout.
    let batches = split_translation_batches(slides, &code, &label);
    let valid_by_slide: BTreeMap<&str, HashSet<&str>> = slides
        .iter()
        .map(|s| (s.file.as_str(), s.blocks.iter().map(|b| b.id.as_str()).collect()))
        .collect();
    let mut merged: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();

    for sb in &batches.shared_batches {
        if cancel.is_cancelled() {
            return Err("Đã dừng dịch đa ngôn ngữ.".into());
        }
        let user = format!(
            "Hãy dịch toàn bộ các chuỗi dùng chung trong \"shared\" sang ngôn ngữ: {label} (mã: {code}).\nCHỈ trả JSON {{\"shared\":{{...}}}}:\n{}",
            sb.payload
        );
        let raw = complete_text_with_timeout(
            account,
            bin.clone(),
            env.clone(),
            data_dir,
            gemini_base,
            mcp_url,
            mcp_token,
            I18N_SYSTEM,
            &user,
            true,
            REQUEST_TIMEOUT_SECS,
            cancel.clone(),
        )
        .await?;
        let v = extract_json_object(&raw)?;
        if let Some(sh) = v.get("shared").and_then(Value::as_object) {
            for key in &sb.keys {
                if let Some(txt) = sh.get(key).and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()) {
                    if let Some(targets) = batches.global_refs.get(key) {
                        for (file, bid) in targets {
                            if valid_by_slide.get(file.as_str()).is_some_and(|vs| vs.contains(bid.as_str())) {
                                merged.entry(file.clone()).or_default().insert(bid.clone(), txt.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    for cb in &batches.slide_batches {
        if cancel.is_cancelled() {
            return Err("Đã dừng dịch đa ngôn ngữ.".into());
        }
        let user = format!(
            "Hãy dịch các slide trong \"slides\" sang ngôn ngữ: {label} (mã: {code}).\nCHỈ trả JSON {{\"slides\":{{...}}}}:\n{}",
            cb.payload
        );
        let raw = complete_text_with_timeout(
            account,
            bin.clone(),
            env.clone(),
            data_dir,
            gemini_base,
            mcp_url,
            mcp_token,
            I18N_SYSTEM,
            &user,
            true,
            REQUEST_TIMEOUT_SECS,
            cancel.clone(),
        )
        .await?;
        let v = extract_json_object(&raw)?;
        if let Some(so) = v.get("slides").and_then(Value::as_object) {
            for file in &cb.slide_files {
                let Some(valid_ids) = valid_by_slide.get(file.as_str()) else { continue };
                if let Some(ai_blks) = so.get(file).and_then(Value::as_object) {
                    for (bid, val) in ai_blks {
                        if !valid_ids.contains(bid.as_str()) {
                            continue;
                        }
                        if let Some(txt) = val.as_str().map(str::trim).filter(|t| !t.is_empty()) {
                            merged.entry(file.clone()).or_default().insert(bid.clone(), txt.to_string());
                        }
                    }
                }
            }
        }
    }

    let mut out_slides = BTreeMap::new();
    let mut translated_blocks = 0usize;
    for s in slides {
        if let Some(blocks) = merged.remove(&s.file).filter(|b| !b.is_empty()) {
            translated_blocks += blocks.len();
            out_slides.insert(
                s.file.clone(),
                SlideTranslation { hash: s.hash.clone(), blocks },
            );
        }
    }
    if out_slides.is_empty() {
        return Err("AI không trả về khối chữ nào khớp với bộ slide.".into());
    }
    Ok((
        DeckTranslation { lang: code, label, updated_ms: now_ms, slides: out_slides },
        translated_blocks,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use edit::spell::{TextBlock, TextScope};

    #[test]
    fn parses_fenced_json_and_filters_unknown_keys() {
        let slides = vec![SlideText {
            slide: 1,
            file: "slides/01.html".into(),
            raw_bytes: 200,
            hash: "abc123".into(),
            blocks: vec![
                TextBlock { id: "t2".into(), scope: TextScope::Title, text: "Báo cáo".into() },
                TextBlock { id: "b1".into(), scope: TextScope::Body, text: "Xin chào".into() },
            ],
        }];
        let raw = "```json\n{\"slides\":{\"slides/01.html\":{\"t2\":\"Report\",\"b1\":\"Hello\",\"evil\":\"DROP\"},\"slides/99.html\":{\"b1\":\"Ignored\"}}}\n```";
        let (tr, count) = parse_translation_response(raw, &slides, "en", "English", 42).unwrap();
        assert_eq!(count, 2);
        assert_eq!(tr.lang, "en");
        assert_eq!(tr.slides.len(), 1);
        let s1 = &tr.slides["slides/01.html"];
        assert_eq!(s1.hash, "abc123");
        assert_eq!(s1.blocks.get("t2").map(String::as_str), Some("Report"));
        assert_eq!(s1.blocks.get("b1").map(String::as_str), Some("Hello"));
        assert!(!s1.blocks.contains_key("evil"));
    }

    #[test]
    fn shared_dedup_groups_repeats_and_expands_back_including_svg() {
        let slides = vec![
            SlideText {
                slide: 1,
                file: "slides/01.html".into(),
                raw_bytes: 100,
                hash: "h1".into(),
                blocks: vec![
                    TextBlock { id: "b1".into(), scope: TextScope::Body, text: "UBND TP HÀ NỘI".into() },
                    TextBlock { id: "b2".into(), scope: TextScope::Body, text: "Nội dung 1".into() },
                    TextBlock { id: "s1".into(), scope: TextScope::Body, text: "Nền tảng LGSP".into() },
                ],
            },
            SlideText {
                slide: 2,
                file: "slides/02.html".into(),
                raw_bytes: 100,
                hash: "h2".into(),
                blocks: vec![
                    TextBlock { id: "b1".into(), scope: TextScope::Body, text: "UBND TP HÀ NỘI".into() },
                    TextBlock { id: "b2".into(), scope: TextScope::Body, text: "Nội dung 2".into() },
                ],
            },
        ];
        let plan = build_translation_plan(&slides, "en", "English");
        assert_eq!(plan.refs.len(), 1);
        let parsed: Value = serde_json::from_str(&plan.payload).unwrap();
        assert_eq!(parsed["shared"]["k1"].as_str(), Some("UBND TP HÀ NỘI"));
        assert!(parsed["slides"]["slides/01.html"].get("b1").is_none());
        assert!(parsed["slides"]["slides/02.html"].get("b1").is_none());
        assert_eq!(parsed["slides"]["slides/01.html"]["s1"].as_str(), Some("Nền tảng LGSP"));

        let ai_resp = r#"{"shared":{"k1":"Hanoi People's Committee"},"slides":{"slides/01.html":{"b2":"Content 1","s1":"LGSP Platform"},"slides/02.html":{"b2":"Content 2"}}}"#;
        let (tr, total) = parse_translation_response_with_shared(ai_resp, &slides, &plan.refs, "en", "English", 99).unwrap();
        assert_eq!(total, 5);
        assert_eq!(tr.slides["slides/01.html"].blocks["b1"], "Hanoi People's Committee");
        assert_eq!(tr.slides["slides/02.html"].blocks["b1"], "Hanoi People's Committee");
        assert_eq!(tr.slides["slides/01.html"].blocks["s1"], "LGSP Platform");
    }

    #[test]
    fn splits_large_deck_into_safe_batches_preserving_global_shared() {
        let mut slides = Vec::new();
        for i in 1..=20 {
            slides.push(SlideText {
                slide: i,
                file: format!("slides/{i:02}.html"),
                raw_bytes: 500,
                hash: format!("h{i}"),
                blocks: vec![
                    TextBlock { id: "h1".into(), scope: TextScope::Title, text: "UBND Thành phố Hà Nội".into() },
                    TextBlock { id: "b1".into(), scope: TextScope::Body, text: format!("Nội dung chi tiết slide số {i} về hạ tầng họp trực tuyến an toàn và đồng bộ") },
                    TextBlock { id: "b2".into(), scope: TextScope::Body, text: format!("s{i:02}_{}", "x".repeat(450)) },
                ],
            });
        }
        let batches = split_translation_batches(&slides, "en", "English");
        assert_eq!(batches.shared_batches.len(), 1);
        assert_eq!(batches.global_refs.len(), 1);
        assert!(batches.slide_batches.len() >= 3);
        let mut seen = HashSet::new();
        for sb in &batches.slide_batches {
            assert!(sb.slide_files.len() <= I18N_BATCH_SLIDES);
            for f in &sb.slide_files {
                assert!(seen.insert(f.clone()));
            }
            let parsed: Value = serde_json::from_str(&sb.payload).unwrap();
            assert!(parsed.get("shared").is_none());
        }
        assert_eq!(seen.len(), 20);
    }
}
