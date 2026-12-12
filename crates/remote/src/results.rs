//! Lưu và xuất kết quả biểu mẫu (CSV cho Excel, Markdown tóm tắt).

use crate::model::{FormRun, Response};
use chrono::{Local, TimeZone};
use deck::forms::{FormKind, QType};
use serde_json::Value;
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

fn csv_lines(rows: &[Vec<String>]) -> String {
    let mut out = String::from("\u{feff}");
    for r in rows {
        out.push_str(&r.iter().map(|c| csv_field(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

fn mine<'a>(run: &'a FormRun, qi: usize, voter: &str) -> Vec<&'a Response> { run.responses[qi].iter().filter(|r| r.voter == voter).collect() }

/// CSV mở bằng Excel (có BOM). Khảo sát: mỗi dòng một người ẩn danh, mỗi cột một câu (bỏ câu đã ẩn).
/// Đố vui: hạng, biệt danh, điểm, số câu đúng, rồi từng câu. Thu thập: mỗi dòng một người, mỗi cột một trường.
pub fn export_csv(run: &FormRun) -> String {
    let qs = &run.form.questions;
    let mut rows: Vec<Vec<String>> = Vec::new();
    match run.form.kind {
        FormKind::Quiz => {
            let mut head = vec!["Hạng".to_string(), "Biệt danh".into(), "Điểm".into(), "Số câu đúng".into()];
            head.extend(qs.iter().enumerate().map(|(i, q)| format!("Câu {}: {}", i + 1, q.text)));
            rows.push(head);
            for (n, r) in run.leaderboard().iter().enumerate() {
                let mut row = vec![(n + 1).to_string(), r.name.clone(), r.score.to_string(), r.correct.to_string()];
                for qi in 0..qs.len() {
                    let rs = mine(run, qi, &r.voter);
                    let t = cell(run, qi, &rs);
                    row.push(match rs.first().and_then(|x| x.points) { Some(p) if p > 0 => format!("{t} (đúng, +{p})"), Some(_) => format!("{t} (sai)"), None => String::new() });
                }
                rows.push(row);
            }
        }
        kind => {
            let mut head = vec!["STT".to_string(), "Thời gian".into()];
            if kind == FormKind::Collect {
                head.extend(qs.iter().map(|q| q.text.clone()));
            } else {
                head.extend(qs.iter().enumerate().map(|(i, q)| format!("Câu {}: {}", i + 1, q.text)));
            }
            rows.push(head);
            for (n, (v, at)) in run.voters().iter().enumerate() {
                let mut row = vec![(n + 1).to_string(), when(*at)];
                for qi in 0..qs.len() { row.push(cell(run, qi, &mine(run, qi, v))); }
                rows.push(row);
            }
        }
    }
    csv_lines(&rows)
}

/// Một người trong biểu mẫu thu thập: (thời điểm, họ tên, email, SĐT, các trường khác "Tên: giá trị").
pub fn contact_rows(run: &FormRun) -> Vec<(i64, String, String, String, String)> {
    if run.form.kind != FormKind::Collect { return vec![] }
    run.voters().into_iter().map(|(v, at)| {
        let (mut name, mut email, mut phone, mut other) = (String::new(), String::new(), String::new(), Vec::new());
        for (qi, q) in run.form.questions.iter().enumerate() {
            let t = cell(run, qi, &mine(run, qi, &v));
            if t.is_empty() { continue }
            let slot = match q.kind { QType::Name => &mut name, QType::Email => &mut email, QType::Phone => &mut phone, _ => { other.push(format!("{}: {t}", q.text)); continue } };
            if slot.is_empty() { *slot = t } else { slot.push_str(&format!("; {t}")) }
        }
        (at, name, email, phone, other.join(" | "))
    }).collect()
}

/// Gộp danh bạ từ mọi lần chạy biểu mẫu thu thập (CSV cho Excel).
pub fn export_contacts(runs: &[&FormRun]) -> String {
    let mut rows = vec![["Thời gian", "Họ tên", "Email", "Số điện thoại", "Thông tin khác", "Biểu mẫu", "Bộ slide"].iter().map(|s| s.to_string()).collect::<Vec<_>>()];
    let mut all: Vec<(i64, Vec<String>)> = Vec::new();
    for r in runs {
        for (at, n, e, p, o) in contact_rows(r) { all.push((at, vec![when(at), n, e, p, o, r.form.display_title(), r.deck_title.clone()])) }
    }
    all.sort_by_key(|x| x.0);
    rows.extend(all.into_iter().map(|x| x.1));
    csv_lines(&rows)
}

/// Tóm tắt Markdown: số người, % từng lựa chọn, điểm trung bình, từ nổi bật, các câu trả lời tự do (không tính câu đã ẩn).
pub fn export_markdown(run: &FormRun, deck_title: &str) -> String {
    let deck_title = if deck_title.is_empty() { run.deck_title.as_str() } else { deck_title };
    let mut l = vec![
        format!("# Kết quả biểu mẫu — {}", run.form.display_title()),
        String::new(),
        format!("- **Bộ slide:** {}", if deck_title.is_empty() { "—" } else { deck_title }),
        format!("- **Thời gian:** {}{}", when(run.started_at), if run.ended_at > 0 { format!(" → {}", when(run.ended_at)) } else { String::new() }),
        format!("- **Loại:** {}", run.form.kind.label()),
        format!("- **Số người {}:** {}", if run.form.kind == FormKind::Survey { "trả lời" } else { "tham gia" }, run.responders),
        String::new(),
    ];
    if run.form.kind == FormKind::Quiz {
        l.push("## Bảng xếp hạng".into());
        l.push(String::new());
        l.push("| Hạng | Biệt danh | Điểm | Câu đúng |".into());
        l.push("|---:|---|---:|---:|".into());
        for (i, r) in run.leaderboard().iter().enumerate() { l.push(format!("| {} | {} | {} | {}/{} |", i + 1, r.name.replace('|', "\\|"), r.score, r.correct, run.form.questions.len())) }
        l.push(String::new());
    }
    if run.form.kind == FormKind::Collect {
        l.push("## Danh sách".into());
        l.push(String::new());
        l.push("| # | Thời gian | Họ tên | Email | Số điện thoại | Khác |".into());
        l.push("|---:|---|---|---|---|---|".into());
        for (i, (at, n, e, p, o)) in contact_rows(run).into_iter().enumerate() {
            let c = |s: &str| s.replace('|', "\\|").replace('\n', " ");
            l.push(format!("| {} | {} | {} | {} | {} | {} |", i + 1, when(at), c(&n), c(&e), c(&p), c(&o)));
        }
        return l.join("\n");
    }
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
                for (j, (o, c)) in q.options.iter().zip(&counts).enumerate() {
                    let pc = if base == 0 { 0 } else { ((*c as f64 / base as f64) * 100.0).round() as u64 };
                    let ok = if run.form.kind == FormKind::Quiz && q.is_correct(j) { " ✓" } else { "" };
                    l.push(format!("| {}{ok} | {c} | {pc}% |", o.replace('|', "\\|")));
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
            QType::Text | QType::Name | QType::Email | QType::Phone => {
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
    write_run(&p, run)?;
    Ok(p)
}

/// Các lần chạy đã lưu (mới nhất trước), kèm đường dẫn file.
pub fn list_runs(dir: &Path) -> Vec<(PathBuf, FormRun)> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
        for e in std::fs::read_dir(f.path()).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") { continue }
            if let Some(mut r) = read_run(&p) { r.rebuild(); out.push((p, r)) }
        }
    }
    out.sort_by(|a, b| b.1.started_at.cmp(&a.1.started_at));
    out
}

pub fn read_run(p: &Path) -> Option<FormRun> {
    let mut r: FormRun = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
    r.rebuild();
    Some(r)
}

fn write_run(p: &Path, run: &FormRun) -> std::io::Result<()> {
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(run).unwrap_or_default())?;
    std::fs::rename(&tmp, p)
}

/// Mọi lần chạy của mọi bộ slide (`<data>/results/<bộ slide>/<biểu mẫu>/<lần>.json`), mới nhất trước.
pub fn list_all(results_root: &Path) -> Vec<(PathBuf, FormRun)> {
    let mut out: Vec<(PathBuf, FormRun)> = std::fs::read_dir(results_root).into_iter().flatten().flatten()
        .filter(|e| e.path().is_dir()).flat_map(|e| list_runs(&e.path())).collect();
    out.sort_by(|a, b| b.1.started_at.cmp(&a.1.started_at));
    out
}

/// Xoá mọi dữ liệu của một người trong file đã lưu. Trả true nếu có xoá.
pub fn remove_voter(p: &Path, voter: &str) -> std::io::Result<bool> {
    let Some(mut r) = read_run(p) else { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Không đọc được file kết quả.")) };
    if !r.remove_voter(voter) { return Ok(false) }
    write_run(p, &r)?;
    Ok(true)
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

    #[test]
    fn xuat_do_vui_thu_thap_va_xoa_nguoi() {
        use deck::forms::FormQuestion;
        let mut a = AudienceState::default();
        let mut q = FormQuestion::new_quiz();
        q.id = "a".into(); q.text = "Thủ đô?".into(); q.options = vec!["Huế".into(), "Hà Nội".into()]; q.correct = vec![1];
        a.form_open(&Form { id: "qz".into(), title: "Đố".into(), kind: FormKind::Quiz, questions: vec![q], ..Default::default() }).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        a.form_join(&rid, "Mèo", "u1").unwrap();
        a.form_join(&rid, "Cún", "u2").unwrap();
        a.apply_cmd("quizNext", &json!(null));
        a.form_answer(&rid, "a", &json!(1), "u1").unwrap();
        a.form_answer(&rid, "a", &json!(0), "u2").unwrap();
        let qr = a.run.take().unwrap();
        let c = export_csv(&qr);
        assert!(c.contains("Hạng,Biệt danh,Điểm,Số câu đúng,Câu 1: Thủ đô?"));
        assert!(c.contains("\r\n1,Mèo,") && c.contains("(đúng, +") && c.contains("\r\n2,Cún,0,0,Huế (sai)"));
        assert!(export_markdown(&qr, "B").contains("| 1 | Mèo |"));

        let f = Form::new_kind(FormKind::Collect, "Đăng ký");
        let ids: Vec<String> = f.questions.iter().map(|q| q.id.clone()).collect();
        a.form_open(&f).unwrap();
        let rid = a.run.as_ref().unwrap().run_id.clone();
        a.form_submit(&rid, &json!({ ids[0].clone(): "Lan, Nguyễn", ids[1].clone(): "lan@x.vn", ids[2].clone(): "0912345678" }), true, "v1").unwrap();
        a.form_submit(&rid, &json!({ ids[0].clone(): "Huy", ids[1].clone(): "huy@x.vn", ids[2].clone(): "0987654321" }), true, "v2").unwrap();
        let mut cr = a.run.take().unwrap();
        cr.deck_title = "Hội thảo".into();
        let c = export_csv(&cr);
        assert!(c.contains("STT,Thời gian,Họ và tên,Email,Số điện thoại"));
        assert!(c.contains(",\"Lan, Nguyễn\",lan@x.vn,0912345678"));
        let all = export_contacts(&[&qr, &cr]);
        assert!(all.starts_with("\u{feff}Thời gian,Họ tên,Email,Số điện thoại,Thông tin khác,Biểu mẫu,Bộ slide\r\n"));
        assert!(all.contains(",Huy,huy@x.vn,0987654321,,Đăng ký,Hội thảo"));
        assert_eq!(all.matches("\r\n").count(), 3, "đố vui không có danh bạ");
        assert!(export_markdown(&cr, "").contains("| 2 |") && export_markdown(&cr, "").contains("Hội thảo"));

        let root = std::env::temp_dir().join(format!("od-all-{}", crate::model::rand_hex(4)));
        save_run(&root.join("deck-a"), &qr).unwrap();
        let p = save_run(&root.join("deck-b"), &cr).unwrap();
        let l = list_all(&root);
        assert_eq!(l.len(), 2);
        assert_eq!(l.iter().find(|x| x.1.form.kind == FormKind::Collect).unwrap().1.responders, 2);
        assert!(remove_voter(&p, "v1").unwrap());
        assert!(!remove_voter(&p, "v1").unwrap());
        let r = read_run(&p).unwrap();
        assert_eq!(r.responders, 1);
        assert!(!std::fs::read_to_string(&p).unwrap().contains("lan@x.vn"));
        let _ = std::fs::remove_dir_all(root);
    }
}
