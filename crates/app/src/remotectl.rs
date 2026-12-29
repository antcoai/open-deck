//! Nối crate `remote` vào app: bật/tắt máy chủ QR, đường hầm Internet, hỏi đáp/bình chọn,
//! dựng `Snapshot` gửi cho điện thoại (như `snapshot()` của main.js).

use remote::{FormRun, RemoteDeck, RemoteInfo, RemoteSlide, SharedAudience, Snapshot, TunnelManager, TunnelStatus};
use deck::forms::{Form, FormQuestion, QType};
use serde_json::Value;
use std::path::Path;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RTab { Audience, Presenter }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ETab { Qa, Forms }

/// Câu hỏi gợi ý (deck.json `engage.qaPrep`) và biểu mẫu soạn sẵn của bộ slide.
#[derive(Debug, Clone, Default)]
pub struct Engage { pub qa_prep: Vec<(usize, String, String)>, pub forms: Vec<Form> }

pub fn read_engage(root: &Path) -> Engage {
    let v: Value = std::fs::read_to_string(root.join("deck.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
    let e = &v["engage"];
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    Engage {
        qa_prep: e["qaPrep"].as_array().map(|a| a.iter().map(|i| (i["slide"].as_u64().unwrap_or(0) as usize, s(&i["question"]), s(&i["answer"]))).collect()).unwrap_or_default(),
        forms: deck::forms::read_forms(root),
    }
}

pub struct Remote {
    pub server: Option<Arc<remote::RemoteServer>>,
    pub info: RemoteInfo,
    pub audience: SharedAudience,
    pub tunnel: Arc<TunnelManager>,
    pub tunnel_status: TunnelStatus,
    pub tunnel_rx: mpsc::Receiver<TunnelStatus>,
    pub starting: bool,
    pub tab: RTab,
    pub etab: ETab,
    /// "hidden" | "pill" | "card"
    pub qr_mode: String,
    pub qa_open: bool,
    pub reactions_on: bool,
    pub custom_url: String,
    /// Câu hỏi nhanh soạn ngay trong popup "Tương tác".
    pub quick: FormQuestion,
    pub quick_on: bool,
    /// Khán giả được xem toàn bộ slide.
    pub share_all: bool,
    /// Khán giả được tải bộ slide (HTML không kèm ghi chú).
    pub allow_download: bool,
    /// Đang tạo file tải về.
    pub download_busy: bool,
    pub last_sent: Option<Snapshot>,
    pub error: String,
    // ───── máy chủ phòng ─────
    pub relay_url: String,
    pub relay_token: String,
    pub room: Option<remote::relay::RoomInfo>,
    pub room_link: Option<remote::relay::RelayRoom>,
    pub relay_host: Option<tokio::task::AbortHandle>,
    pub relay_status: Option<remote::relay::HostStatus>,
    pub relay_tx: Arc<Mutex<mpsc::Sender<remote::relay::HostStatus>>>,
    pub relay_rx: mpsc::Receiver<remote::relay::HostStatus>,
    pub relay_busy: bool,
    pub relay_err: String,
}

impl Remote {
    pub fn new(bin_dir: &Path) -> Self {
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let tunnel = Arc::new(TunnelManager::new(bin_dir.to_path_buf(), move |s| { let _ = tx.lock().map(|t| t.send(s)); }));
        let tunnel_status = tunnel.status();
        let (relay_tx, relay_rx) = mpsc::channel();
        Remote {
            server: None, info: RemoteInfo::default(), audience: remote::AudienceState::shared(), tunnel, tunnel_status, tunnel_rx: rx,
            starting: false, tab: RTab::Audience, etab: ETab::Qa, qr_mode: "hidden".into(), qa_open: true, reactions_on: true,
            custom_url: String::new(), quick: quick_blank(QType::Single), quick_on: false, share_all: false, allow_download: false, download_busy: false, last_sent: None, error: String::new(),
            relay_url: String::new(), relay_token: String::new(), room: None, room_link: None, relay_host: None, relay_status: None,
            relay_tx: Arc::new(Mutex::new(relay_tx)), relay_rx, relay_busy: false, relay_err: String::new(),
        }
    }
    pub fn running(&self) -> bool { self.server.is_some() }
    /// Ngắt khỏi phòng (giữ phòng trong prefs nếu `forget` = false).
    pub fn leave_room(&mut self) {
        if let Some(h) = self.relay_host.take() { h.abort() }
        self.room = None;
        self.room_link = None;
        self.relay_status = None;
        if let Some(srv) = &self.server { self.info = srv.set_room(None) }
    }
    pub fn qa(&self) -> Vec<remote::Question> { self.audience.lock().map(|a| a.qa_list.clone()).unwrap_or_default() }
    pub fn run(&self) -> Option<FormRun> { self.audience.lock().ok().and_then(|a| a.run.clone()) }
    pub fn apply(&self, name: &str, arg: &Value) -> bool { self.audience.lock().map(|mut a| a.apply_cmd(name, arg)).unwrap_or(false) }
    pub fn cycle_qr(&mut self) {
        self.qr_mode = match self.qr_mode.as_str() { "hidden" => "pill", "pill" => "card", _ => "hidden" }.into();
    }
    /// Câu hỏi đang chiếu lên màn.
    pub fn spotlight(&self) -> Option<remote::Question> { self.qa().into_iter().find(|q| q.spotlight) }
}

/// Mã định danh ổn định cho bộ slide (FNV-1a 64-bit từ đường dẫn gốc), tránh `/deck//...` gây lỗi 403.
pub fn stable_deck_id(root: &Path) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in root.to_string_lossy().as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("d{:016x}", h)
}

pub fn remote_deck(d: &deck::Deck) -> RemoteDeck {
    RemoteDeck {
        id: stable_deck_id(&d.root), title: d.title.clone(), size: d.size, root: d.root.clone(),
        slides: d.slides.iter().map(|s| RemoteSlide { file: s.file.clone(), title: s.title.clone(), notes: s.notes.clone() }).collect(),
    }
}

/// Câu hỏi nhanh trống theo loại.
pub fn quick_blank(kind: QType) -> FormQuestion { FormQuestion { text: String::new(), ..FormQuestion::new(kind) } }

/// Thư mục lưu kết quả biểu mẫu của một bộ slide (theo tên thư mục + băm đường dẫn, không nằm trong gói).
pub fn results_dir(data: &Path, root: &Path) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    root.hash(&mut h);
    let name: String = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        .chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(40).collect();
    data.join("results").join(format!("{name}-{:08x}", h.finish() as u32))
}

/// ms kể từ epoch
pub fn now_ms() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0) }

/// Hai snapshot giống nhau nếu chỉ khác mốc bắt đầu đồng hồ dưới 1 giây (tránh gửi lại mỗi nhịp).
pub fn same(a: &Snapshot, b: &Snapshot) -> bool {
    let mut a2 = a.clone();
    let mut b2 = b.clone();
    let close = (a.timer.started_at - b.timer.started_at).abs() < 1000;
    a2.timer.started_at = 0;
    b2.timer.started_at = 0;
    close && a2 == b2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_engage_and_compares_snapshots() {
        let d = std::env::temp_dir().join(format!("od-eng-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("deck.json"), r#"{"slides":[],"engage":{"qaPrep":[{"slide":2,"question":"Q","answer":"A"}],"polls":[{"question":"P","options":["x","y"]}]}}"#).unwrap();
        let e = read_engage(&d);
        assert_eq!(e.qa_prep, vec![(2, "Q".into(), "A".into())]);
        assert_eq!(e.forms[0].questions[0].options, vec!["x".to_string(), "y".to_string()]);
        let r1 = results_dir(Path::new("/data"), Path::new("/a/Bộ slide 1"));
        assert!(r1.starts_with("/data/results") && r1.to_string_lossy().contains("Bộ-slide-1-"));
        assert_ne!(r1, results_dir(Path::new("/data"), Path::new("/b/Bộ slide 1")));
        let a = Snapshot::default();
        let mut b = a.clone();
        b.timer.started_at = 400;
        assert!(same(&a, &b));
        b.timer.started_at = 1500;
        assert!(!same(&a, &b));
        b.timer.started_at = 0;
        b.index = 3;
        assert!(!same(&a, &b));
        let id1 = stable_deck_id(Path::new("/a/demo-deck"));
        assert!(id1.starts_with('d') && id1.len() == 17);
        assert_eq!(id1, stable_deck_id(Path::new("/a/demo-deck")));
        assert_ne!(id1, stable_deck_id(Path::new("/b/demo-deck")));
    }
}
