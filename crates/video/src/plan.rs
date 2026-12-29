//! Tính thời lượng từng slide, chia dòng phụ đề và xuất file WebVTT.
//! Cổng thuần tính toán (port `src/video/plan.js`), không đụng file.

use crate::blaze::sentences;
use serde::{Deserialize, Serialize};

pub const FPS: u32 = 30;
pub const LEAD: f64 = 0.6;
pub const TAIL: f64 = 0.7;
pub const MIN_SLIDE_SECS: f64 = 3.5;
pub const MAX_SUB_CHARS: usize = 84;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub from: f64,
    pub to: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlidePlan {
    pub start: f64,
    pub dur: f64,
    pub frames: u32,
    pub voice_at: f64,
    pub cues: Vec<Cue>,
}

/// Đầu vào cho [`build_plan`].
#[derive(Debug, Clone)]
pub struct PlanInput {
    pub text: String,
    /// Độ dài lời đọc (giây); `0.0` = slide không có lời.
    pub audio_secs: f64,
}

fn split_sub(s: &str) -> Vec<String> {
    let s = s.trim();
    if s.chars().count() <= MAX_SUB_CHARS {
        return if s.is_empty() { vec![] } else { vec![s.to_string()] };
    }
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mid = chars.len() as f64 / 2.0;
    let mut best: Option<usize> = None;
    let mut score = f64::INFINITY;
    for k in 1..chars.len().saturating_sub(1) {
        if chars[k].1 == ' ' {
            let prev = chars[k - 1].1;
            let bonus = if matches!(prev, ',' | ';' | ':' | '–' | '—') { 18.0 } else { 0.0 };
            let d = (k as f64 - mid).abs() - bonus;
            if d < score {
                score = d;
                best = Some(chars[k].0);
            }
        }
    }
    match best {
        None => vec![s.to_string()],
        Some(byte_idx) => {
            let mut out = split_sub(&s[..byte_idx]);
            out.extend(split_sub(&s[byte_idx + 1..]));
            out
        }
    }
}

/// Chia lời đọc dài thành các dòng phụ đề `<= MAX_SUB_CHARS` ký tự, ưu tiên ngắt ở dấu phẩy / khoảng trắng gần giữa.
pub fn sub_lines(text: &str) -> Vec<String> {
    sentences(text).into_iter().flat_map(|s| split_sub(&s)).collect()
}

/// Lập kế hoạch khung hình và phụ đề cho toàn bộ slide.
pub fn build_plan(slides: &[PlanInput]) -> Vec<SlidePlan> {
    let mut frame_acc: u64 = 0;
    slides
        .iter()
        .map(|s| {
            let audio = if s.audio_secs.is_finite() && s.audio_secs > 0.0 {
                s.audio_secs
            } else {
                0.0
            };
            let raw_dur = if audio > 0.0 {
                (LEAD + audio + TAIL).max(MIN_SLIDE_SECS)
            } else {
                MIN_SLIDE_SECS
            };
            let frames = (raw_dur * FPS as f64).round() as u32;
            let lines = if audio > 0.0 { sub_lines(&s.text) } else { vec![] };
            let total_chars: usize = lines.iter().map(|l| l.chars().count()).sum::<usize>().max(1);
            let mut t = LEAD;
            let mut cues = Vec::with_capacity(lines.len());
            for l in lines {
                let from = t;
                t += audio * (l.chars().count() as f64 / total_chars as f64);
                cues.push(Cue { from, to: t, text: l });
            }
            let sp = SlidePlan {
                start: frame_acc as f64 / FPS as f64,
                dur: frames as f64 / FPS as f64,
                frames,
                voice_at: LEAD,
                cues,
            };
            frame_acc += frames as u64;
            sp
        })
        .collect()
}

fn stamp(secs: f64) -> String {
    let ms = (secs * 1000.0).round() as u64;
    let h = ms / 3_600_000;
    let m = (ms / 60_000) % 60;
    let s = (ms / 1_000) % 60;
    let rem = ms % 1_000;
    format!("{h:02}:{m:02}:{s:02}.{rem:03}")
}

/// Xuất phụ đề chuẩn WebVTT.
pub fn format_vtt(plan: &[SlidePlan]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for p in plan {
        for c in &p.cues {
            let esc = c.text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            out.push_str(&format!("{} --> {}\n{esc}\n\n", stamp(p.start + c.from), stamp(p.start + c.to)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_silent_and_voiced_plan_and_vtt() {
        let p = build_plan(&[
            PlanInput { text: String::new(), audio_secs: 0.0 },
            PlanInput { text: "Chào bạn. Đây là phần giới thiệu <quan trọng> & ngắn gọn!".into(), audio_secs: 4.0 },
        ]);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].frames, 105); // 3.5 * 30
        assert!(p[0].cues.is_empty());
        assert!((p[1].start - 3.5).abs() < 1e-6);
        assert_eq!(p[1].frames, ((LEAD + 4.0 + TAIL) * FPS as f64).round() as u32);
        assert_eq!(p[1].cues.len(), 2);

        let vtt = format_vtt(&p);
        assert!(vtt.starts_with("WEBVTT\n\n"));
        assert!(vtt.contains("&lt;quan trọng&gt; &amp; ngắn gọn!"));
        assert!(vtt.contains("00:00:04.100 -->"));
    }

    #[test]
    fn splits_long_subtitle_lines_at_punctuation() {
        let long = "Đây là một câu thuyết trình tiếng Việt rất dài, được thiết kế để kiểm tra thuật toán chia dòng phụ đề tự động sao cho dễ đọc nhất trên màn hình.";
        let lines = sub_lines(long);
        assert!(lines.len() >= 2);
        for l in &lines {
            assert!(l.chars().count() <= MAX_SUB_CHARS, "line too long: {l}");
        }
    }
}
