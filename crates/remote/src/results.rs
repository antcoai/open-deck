//! Lưu và xuất kết quả biểu mẫu (CSV cho Excel, Markdown tóm tắt).

use crate::model::{FormRun, Response};
use chrono::{Local, TimeZone};
use deck::forms::QType;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn when(ms: i64) -> String {
    Local.timestamp_millis_opt(ms).single().map(|t| t.format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default()
}

fn stamp(ms: i64) -> String {
    Local.timestamp_millis_opt(ms).single().map(|t| t.format("%Y%m%d-%H%M%S").to_string()).unwrap_or_else(|| "0".into())
}

/// Câu trả lời của một người cho một câu, dạng chữ (đám mây: các từ nối bằng ", ").
fn cell(run: &FormRun, qi: usize, rs: &[&Response]) -> String {
    let q = &run.form.questions[qi];
    let parts: Vec<String> = rs.iter().filter(|r| !r.hidden).map(|r| match q.kind {
        QType::Single | QType::Multi => r.value.as_array().map(|a| a.iter().filter_map(|i| i.as_u64().and_then(|i| q.options.get(i as usize).cloned())).collect::<Vec<_>>().join("; ")).unwrap_or_default(),
        QType::Scale => r.value.as_u64().map(|v| v.to_string()).unwrap_or_default(),
        _ => r.value.as_str().unwrap_or("").to_string(),
    }).collect();
    parts.join(", ")
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

/// CSV: mỗi dòng một người (ẩn danh, đánh số theo thứ tự trả lời), mỗi cột một câu. Có BOM để Excel đọc đúng tiếng Việt.
/// Câu trả lời đã ẩn không được xuất.
pub fn export_csv(run: &FormRun) -> String {
    // người trả lời theo thứ tự lần đầu gửi
    let mut first: BTreeMap<String, i64> = BTreeMap::new();
    for r in run.responses.iter().flatten() { first.entry(r.voter.clone()).and_modify(|t| *t = (*t).min(r.at)).or_insert(r.at); }
    let mut voters: Vec<(String, i64)> = first.into_iter().collect();
    voters.sort_by_key(|v| v.1);
    let mut out = String::from("\u{feff}");
    let mut head = vec!["STT".to_string(), "Thời gian".to_string()];
    head.extend(run.form.questions.iter().enumerate().map(|(i, q)| format!("Câu {}: {}", i + 1, q.text)));
    out.push_str(&head.iter().map(|h| csv_field(h)).collect::<Vec<_>>().join(","));
    out.push_str("\r\n");
    for (n, (v, at)) in voters.iter().enumerate() {
        let mut row = vec![(n + 1).to_string(), when(*at)];
        for qi in 0..run.form.questions.len() {
            let rs: Vec<&Response> = run.responses[qi].iter().filter(|r| &r.voter == v).collect();
            row.push(cell(run, qi, &rs));
        }
        out.push_str(&row.iter().map(|c| csv_field(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

/// Tóm tắt Markdown: số người, % từng lựa chọn, điểm trung bình, từ nổi bật, các câu trả lời tự do (không tính câu đã ẩn).
pub fn export_markdown(run: &FormRun, deck_title: &str) -> String {
    let mut l = vec![
        format!("# Kết quả biểu mẫu — {}", run.form.display_title()),
        String::new(),
        format!("- **Bộ slide:** {}", if deck_title.is_empty() { "—" } else { deck_title }),
        format!("- **Thời gian:** {}{}", when(run.started_at), if run.ended_at > 0 { format!(" → {}", when(run.ended_at)) } else { String::new() }),
        format!("- **Số người trả lời:** {}", run.responders),
        String::new(),
    ];
    for (qi, q) in run.form.questions.iter().enumerate() {
        let s = run.summary(qi, 1000);
        let total = s["total"].as_u64().unwrap_or(0);
        l.push(format!("## Câu {}. {} _({}, {} người)_", qi + 1, q.text, q.kind.label().to_lowercase(), total));
        l.push(String::new());
        let counts: Vec<u64> = s["counts"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0)).collect()).unwrap_or_default();
        match q.kind {
            QType::Single | QType::Multi => {
                let base = if q.kind == QType::Single { counts.iter().sum::<u64>() } else { total };
                l.push("| Lựa chọn | Số người | Tỉ lệ |".into());
                l.push("|---|---:|---:|".into());
                for (o, c) in q.options.iter().zip(&counts) {
                    let pc = if base == 0 { 0 } else { ((*c as f64 / base as f64) * 100.0).round() as u64 };
                    l.push(format!("| {} | {c} | {pc}% |", o.replace('|', "\\|")));
                }
            }
            QType::Scale => {
                let lo = s["min"].as_u64().unwrap_or(1);
                l.push(format!("**Điểm trung bình:** {}", s["avg"].as_f64().map(|a| format!("{a:.1}").replace('.', ",")).unwrap_or_else(|| "—".into())));
                l.push(String::new());
                l.push("| Mức | Số người |".into());
                l.push("|---:|---:|".into());
                for (i, c) in counts.iter().enumerate() { l.push(format!("| {} | {c} |", lo + i as u64)); }
            }
            QType::Wordcloud => {
                let words: Vec<String> = s["words"].as_array().map(|a| a.iter().map(|w| format!("{} ({})", w["text"].as_str().unwrap_or(""), w["count"])).collect()).unwrap_or_default();
                l.push(if words.is_empty() { "_Chưa có từ nào._".into() } else { words.join(", ") });
            }
            QType::Text => {
                let items: Vec<&Value> = s["items"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
                if items.is_empty() { l.push("_Chưa có câu trả lời._".into()) }
                // cũ trước, mới sau
                for it in items.iter().rev() { l.push(format!("- {}", it["text"].as_str().unwrap_or("").replace('\n', " "))); }
            }
        }
        l.push(String::new());
    }
    l.join("\n")
}

/// File lưu một lần chạy: `<thư mục>/<formId>/<YYYYMMDD-HHMMSS>-<runId>.json`.
pub fn run_path(dir: &Path, run: &FormRun) -> PathBuf {
    let safe = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).take(32).collect::<String>();
    dir.join(safe(&run.form.id)).join(format!("{}-{}.json", stamp(run.started_at), safe(&run.run_id)))
}

/// Ghi (đè) một lần chạy.
pub fn save_run(dir: &Path, run: &FormRun) -> std::io::Result<PathBuf> {
    let p = run_path(dir, run);
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(run).unwrap_or_default())?;
    std::fs::rename(&tmp, &p)?;
    Ok(p)
}

/// Các lần chạy đã lưu (mới nhất trước), kèm đường dẫn file.
pub fn list_runs(dir: &Path) -> Vec<(PathBuf, FormRun)> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
        for e in std::fs::read_dir(f.path()).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") { continue }
            if let Some(r) = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<FormRun>(&s).ok()) { out.push((p, r)) }
        }
    }
    out.sort_by(|a, b| b.1.started_at.cmp(&a.1.started_at));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::AudienceState;
    use deck::forms::{Form, FormQuestion};
    use serde_json::json;

    fn run() -> FormRun {
        let q = |kind: QType, id: &str, text: &str, opts: &[&str]| FormQuestion { id: id.into(), kind, text: text.into(), options: opts.iter().map(|s| s.to_string()).collect(), ..FormQuestion::new(kind) };
        let f = Form { id: "f1".into(), title: "Khảo sát".into(), questions: vec![
            q(QType::Single, "a", "Bạn từ đâu?", &["Hà Nội", "TP, HCM"]),
            q(QType::Wordcloud, "b", "Một từ", &[]),
            q(QType::Text, "c", "Góp ý \"thật\"", &[]),
            q(QType::Scale, "d", "Điểm", &[]),
        ], ..Default::default() };
        let mut a = AudienceState::default();
        a.form_open(&f).unwrap();
        let r = a.run.as_ref().unwrap().run_id.clone();
        a.form_answer(&r, "a", &json!(1), "u1").unwrap();
        a.form_answer(&r, "b", &json!("vui"), "u1").unwrap();
        a.form_answer(&r, "c", &json!("hay,\nnhưng dài"), "u1").unwrap();
        a.form_answer(&r, "d", &json!(4), "u1").unwrap();
        a.form_answer(&r, "a", &json!(0), "u2").unwrap();
        a.form_answer(&r, "c", &json!("bậy"), "u2").unwrap();
        let mut run = a.run.take().unwrap();
        let hid = run.responses[2][1].id.clone();
        run.toggle_hidden(2, &hid);
        run
    }

    #[test]
    fn csv_co_bom_va_thoat_ky_tu() {
        let c = export_csv(&run());
        assert!(c.starts_with('\u{feff}'));
        let lines: Vec<&str> = c.trim_start_matches('\u{feff}').split("\r\n").collect();
        assert!(lines[0].starts_with("STT,Thời gian,Câu 1: Bạn từ đâu?,Câu 2: Một từ,\"Câu 3: Góp ý \"\"thật\"\"\",Câu 4: Điểm"));
        assert!(lines[1].starts_with("1,"));
        assert!(c.contains(",\"TP, HCM\",vui,\"hay,\nnhưng dài\",4\r\n"));
        assert!(!c.contains("bậy"));
        assert!(c.contains(",Hà Nội,,,"));
    }

    #[test]
    fn markdown_tom_tat() {
        let m = export_markdown(&run(), "Bộ A");
        assert!(m.contains("# Kết quả biểu mẫu — Khảo sát"));
        assert!(m.contains("**Số người trả lời:** 2"));
        assert!(m.contains("| TP, HCM | 1 | 50% |"));
        assert!(m.contains("vui (1)"));
        assert!(m.contains("**Điểm trung bình:** 4,0"));
        assert!(m.contains("- hay, nhưng dài") && !m.contains("bậy"));
    }

    #[test]
    fn luu_va_doc_lai() {
        let d = std::env::temp_dir().join(format!("od-res-{}", crate::model::rand_hex(4)));
        let r = run();
        let p = save_run(&d, &r).unwrap();
        assert!(p.starts_with(d.join("f1")));
        save_run(&d, &r).unwrap();
        let l = list_runs(&d);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].1.run_id, r.run_id);
        assert_eq!(l[0].1.responses[2].iter().filter(|x| x.hidden).count(), 1);
        let _ = std::fs::remove_dir_all(d);
    }
}
