//! Giọng đọc Blaze TTS (port `src/video/blaze.js`): gửi câu → chờ xong → tải file `.wav`.
//! Tự động cache theo SHA-1 vào `<dataDir>/tts/` để làm lại video không tốn thêm lượt đọc.

use capture::Cancel;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const DEFAULT_VOICE: &str = "HN-Nu-1-TM";
pub const MAX_CHUNK: usize = 900;
const DEFAULT_API: &str = "https://api.blaze.vn/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceInfo {
    pub id: String,
    pub name: String,
    pub gender: String,
    pub province: String,
    pub lang: String,
}

fn has_alnum(s: &str) -> bool {
    s.chars().any(|c| c.is_alphanumeric())
}

/// Tách câu theo `. ! ? …` (kèm dấu đóng ngoặc/nháy) và xuống dòng. Không cắt số kiểu `1.500` hay `3.5`.
pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let chars: Vec<(usize, char)> = trimmed.char_indices().collect();
        let mut start = 0usize;
        let mut i = 0usize;
        while i < chars.len() {
            let ch = chars[i].1;
            if matches!(ch, '.' | '!' | '?' | '…') {
                let mut end_idx = i;
                if i + 1 < chars.len() && matches!(chars[i + 1].1, '"' | '”' | '’' | ')') {
                    end_idx = i + 1;
                }
                if end_idx + 1 < chars.len() && chars[end_idx + 1].1.is_whitespace() {
                    let end_byte = chars[end_idx + 1].0;
                    let seg = trimmed[start..end_byte].trim();
                    if has_alnum(seg) {
                        out.push(seg.to_string());
                    }
                    let mut j = end_idx + 1;
                    while j < chars.len() && chars[j].1.is_whitespace() {
                        j += 1;
                    }
                    if j < chars.len() {
                        start = chars[j].0;
                    } else {
                        start = trimmed.len();
                    }
                    i = j;
                    continue;
                }
            }
            i += 1;
        }
        if start < trimmed.len() {
            let tail = trimmed[start..].trim();
            if has_alnum(tail) {
                out.push(tail.to_string());
            }
        }
    }
    out
}

/// Cắt lời đọc dài thành các đoạn `<= max` ký tự, ưu tiên ranh giới câu.
pub fn chunks(text: &str, max: usize) -> Vec<String> {
    let limit = max.max(20);
    let mut out = Vec::new();
    let mut cur = String::new();
    let flush_push = |out: &mut Vec<String>, cur: &mut String, seg: &str| {
        if !cur.is_empty() && cur.chars().count() + seg.chars().count() + 1 > limit {
            out.push(std::mem::take(cur));
        }
        if cur.is_empty() {
            cur.push_str(seg);
        } else {
            cur.push(' ');
            cur.push_str(seg);
        }
    };
    for s in sentences(text) {
        if s.chars().count() <= limit {
            flush_push(&mut out, &mut cur, &s);
        } else {
            let mut part = String::new();
            for w in s.split_whitespace() {
                if !part.is_empty() && part.chars().count() + w.chars().count() + 1 > limit {
                    flush_push(&mut out, &mut cur, &part);
                    part.clear();
                }
                if part.is_empty() {
                    part.push_str(w);
                } else {
                    part.push(' ');
                    part.push_str(w);
                }
            }
            if !part.is_empty() {
                flush_push(&mut out, &mut cur, &part);
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn cache_key(body: &Value) -> String {
    let mut h = Sha1::new();
    h.update(body.to_string().as_bytes());
    hex::encode(h.finalize())
}

fn home_blaze_key() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| PathBuf::from(h).join(".config").join("blaze-tts.key"))
}

pub struct BlazeClient {
    base_url: String,
    key_file: PathBuf,
    cache_dir: PathBuf,
    http: reqwest::Client,
    voices_cache: Mutex<Option<(Instant, Vec<VoiceInfo>)>>,
}

impl BlazeClient {
    pub fn new(data_dir: &Path) -> Self {
        let base_url = std::env::var("OPENDECK_BLAZE_URL")
            .or_else(|_| std::env::var("HP_BLAZE_URL"))
            .unwrap_or_else(|_| DEFAULT_API.into())
            .trim_end_matches('/')
            .to_string();
        Self::with_base_url(data_dir, base_url)
    }

    pub fn with_base_url(data_dir: &Path, base_url: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .unwrap_or_default();
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            key_file: data_dir.join("blaze-tts.key"),
            cache_dir: data_dir.join("tts"),
            http,
            voices_cache: Mutex::new(None),
        }
    }

    pub fn key(&self) -> Option<String> {
        if let Ok(k) = std::env::var("BLAZE_TTS_KEY") {
            let t = k.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
        for p in [Some(self.key_file.clone()), home_blaze_key()].into_iter().flatten() {
            if let Ok(raw) = std::fs::read_to_string(&p) {
                let t = raw.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
        None
    }

    pub fn set_key(&self, key: &str) -> Result<(), String> {
        let k = key.trim();
        let valid = (8..=300).contains(&k.len()) && k.bytes().all(|b| (0x21..=0x7e).contains(&b));
        if !valid {
            return Err("Khoá Blaze TTS không hợp lệ.".into());
        }
        if let Some(p) = self.key_file.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::write(&self.key_file, k).map_err(|e| e.to_string())?;
        if let Ok(mut g) = self.voices_cache.lock() {
            *g = None;
        }
        Ok(())
    }

    async fn sleep_cancel(dur: Duration, cancel: &Cancel) -> Result<(), String> {
        let deadline = Instant::now() + dur;
        while Instant::now() < deadline {
            if cancel.is_cancelled() {
                return Err("Đã dừng".into());
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
        Ok(())
    }

    async fn req_json(&self, path: &str, body: Option<&Value>, cancel: &Cancel) -> Result<(Value, bool), (String, bool)> {
        if cancel.is_cancelled() {
            return Err(("Đã dừng".into(), false));
        }
        let Some(k) = self.key() else {
            return Err(("Chưa có khoá Blaze TTS.".into(), false));
        };
        let url = format!("{}{path}", self.base_url);
        let builder = match body {
            Some(b) => self.http.post(&url).bearer_auth(&k).json(b),
            None => self.http.get(&url).bearer_auth(&k),
        };
        let resp = builder.send().await.map_err(|_| ("Không kết nối được Blaze TTS.".to_string(), true))?;
        let st = resp.status();
        if st.is_success() {
            let v = resp.json::<Value>().await.map_err(|e| (format!("Phản hồi Blaze lỗi: {e}"), false))?;
            return Ok((v, false));
        }
        let msg = match st.as_u16() {
            401 | 403 => "Khoá Blaze TTS không đúng hoặc hết hạn.".into(),
            402 => "Tài khoản Blaze TTS đã hết lượt.".into(),
            c => format!("Blaze TTS báo lỗi {c}."),
        };
        let retry = st.as_u16() == 429 || st.as_u16() >= 500;
        Err((msg, retry))
    }

    async fn req_bytes(&self, path: &str, cancel: &Cancel) -> Result<Vec<u8>, (String, bool)> {
        if cancel.is_cancelled() {
            return Err(("Đã dừng".into(), false));
        }
        let Some(k) = self.key() else {
            return Err(("Chưa có khoá Blaze TTS.".into(), false));
        };
        let url = format!("{}{path}", self.base_url);
        let resp = self.http.get(&url).bearer_auth(&k).send().await.map_err(|_| ("Không kết nối được Blaze TTS.".to_string(), true))?;
        let st = resp.status();
        if st.is_success() {
            return resp.bytes().await.map(|b| b.to_vec()).map_err(|e| (e.to_string(), false));
        }
        let retry = st.as_u16() == 429 || st.as_u16() >= 500;
        Err((format!("Blaze TTS tải audio lỗi ({st})."), retry))
    }

    pub async fn voices(&self) -> Result<Vec<VoiceInfo>, String> {
        if let Ok(g) = self.voices_cache.lock() {
            if let Some((at, list)) = g.as_ref() {
                if at.elapsed() < Duration::from_secs(3600) {
                    return Ok(list.clone());
                }
            }
        }
        let cancel = Cancel::new();
        let (v, _) = self.req_json("/tts/list-speaker-ids", None, &cancel).await.map_err(|(e, _)| e)?;
        let list: Vec<VoiceInfo> = v["list_speakers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|s| {
                s["category"].as_str() == Some("blaze")
                    && matches!(s["language"].as_str(), Some("vi" | "en"))
            })
            .map(|s| VoiceInfo {
                id: s["id"].as_str().unwrap_or("").to_string(),
                name: s["name"].as_str().unwrap_or("").trim().to_string(),
                gender: if s["gender"].as_str() == Some("Female") { "Nữ".into() } else { "Nam".into() },
                province: s["province"].as_str().unwrap_or("").to_string(),
                lang: s["language"].as_str().unwrap_or("vi").to_string(),
            })
            .collect();
        if let Ok(mut g) = self.voices_cache.lock() {
            *g = Some((Instant::now(), list.clone()));
        }
        Ok(list)
    }

    /// Đọc một đoạn (`<= MAX_CHUNK` ký tự) và trả về đường dẫn file `.wav` (đã cache SHA-1).
    pub async fn say(&self, text: &str, voice: &str, speed: f64, cancel: &Cancel) -> Result<PathBuf, String> {
        let spd = speed.clamp(0.6, 1.5);
        let sp_id = if voice.trim().is_empty() { DEFAULT_VOICE } else { voice.trim() };
        let body = json!({
            "query": text,
            "speaker_id": sp_id,
            "audio_format": "wav",
            "normalization": "basic",
            "audio_speed": spd,
            "language": "vi"
        });
        let out = self.cache_dir.join(format!("{}.wav", cache_key(&body)));
        if out.is_file() {
            return Ok(out);
        }
        std::fs::create_dir_all(&self.cache_dir).map_err(|e| e.to_string())?;

        for attempt in 0..=3 {
            let res: Result<PathBuf, (String, bool)> = async {
                let (created, _) = self.req_json("/tts", Some(&body), cancel).await?;
                let id = created["id"].as_str().unwrap_or("").to_string();
                if id.is_empty() {
                    return Err(("Blaze TTS không nhận yêu cầu.".into(), false));
                }
                let q = format!("/tts/{id}");
                let until = Instant::now() + Duration::from_secs(180);
                loop {
                    let (info, _) = self.req_json(&format!("{q}/info"), None, cancel).await?;
                    let st = info["status"].as_str().unwrap_or("").to_ascii_lowercase();
                    if matches!(st.as_str(), "done" | "completed" | "success" | "finished" | "succeeded") {
                        break;
                    }
                    if matches!(st.as_str(), "failed" | "error") {
                        return Err((format!("Blaze TTS lỗi đọc đoạn: {}", text.chars().take(60).collect::<String>()), true));
                    }
                    if Instant::now() > until {
                        return Err(("Blaze TTS trả lời quá lâu.".into(), false));
                    }
                    Self::sleep_cancel(Duration::from_millis(700), cancel).await.map_err(|e| (e, false))?;
                }
                let bytes = self.req_bytes(&format!("{q}/download"), cancel).await?;
                let tmp = out.with_extension(format!("wav.{:06x}", rand::random::<u32>()));
                std::fs::write(&tmp, &bytes).map_err(|e| (e.to_string(), false))?;
                std::fs::rename(&tmp, &out).map_err(|e| (e.to_string(), false))?;
                Ok(out.clone())
            }
            .await;

            match res {
                Ok(p) => return Ok(p),
                Err((e, retry)) => {
                    if !retry || attempt >= 3 || cancel.is_cancelled() {
                        return Err(e);
                    }
                    Self::sleep_cancel(Duration::from_secs(3 * (attempt + 1) as u64), cancel).await?;
                }
            }
        }
        Err("Không tạo được giọng đọc Blaze TTS.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::Path as APath, routing::{get, post}, Json, Router};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn splits_vietnamese_sentences_and_chunks() {
        let s = sentences("Doanh thu đạt 1.500 tỷ đồng! Tăng 3.5 lần so với năm ngoái.\nCảm ơn quý vị.");
        assert_eq!(s.len(), 3);
        assert!(s[0].contains("1.500"));
        assert!(s[1].contains("3.5"));

        let c = chunks("Câu thứ nhất rất ngắn. Câu thứ hai cũng ngắn gọn. Câu thứ ba tiếp nối tự nhiên.", 45);
        assert!(c.len() >= 2);
        for part in c {
            assert!(part.chars().count() <= 45);
        }
    }

    #[tokio::test]
    async fn blaze_mock_http_and_sha1_cache() {
        let hits = Arc::new(AtomicUsize::new(0));
        let h2 = hits.clone();
        let app = Router::new()
            .route("/tts/list-speaker-ids", get(|| async {
                Json(json!({ "list_speakers": [
                    { "id": "HN-Nu-1-TM", "name": "Hương Giang", "gender": "Female", "category": "blaze", "language": "vi", "province": "Hà Nội" },
                    { "id": "skip-me", "name": "Khác", "gender": "Male", "category": "other", "language": "vi" }
                ]}))
            }))
            .route("/tts", post(move || {
                let h = h2.clone();
                async move {
                    h.fetch_add(1, Ordering::SeqCst);
                    Json(json!({ "id": "job-1" }))
                }
            }))
            .route("/tts/{id}/info", get(|APath(_id): APath<String>| async {
                Json(json!({ "status": "done" }))
            }))
            .route("/tts/{id}/download", get(|APath(_id): APath<String>| async {
                b"RIFFmockwav".to_vec()
            }));
        let ln = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = ln.local_addr().unwrap();
        tokio::spawn(async move { let _ = axum::serve(ln, app).await; });

        let tmp = tempfile::tempdir().unwrap();
        let cli = BlazeClient::with_base_url(tmp.path(), format!("http://{addr}"));
        cli.set_key("test-blaze-key-12345").unwrap();
        let voices = cli.voices().await.unwrap();
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].id, "HN-Nu-1-TM");

        let cancel = Cancel::new();
        let p1 = cli.say("Xin chào OpenDeck.", DEFAULT_VOICE, 1.0, &cancel).await.unwrap();
        let p2 = cli.say("Xin chào OpenDeck.", DEFAULT_VOICE, 1.0, &cancel).await.unwrap();
        assert_eq!(p1, p2);
        assert_eq!(std::fs::read(&p1).unwrap(), b"RIFFmockwav");
        assert_eq!(hits.load(Ordering::SeqCst), 1, "Lần 2 phải hit cache SHA-1");
    }
}
