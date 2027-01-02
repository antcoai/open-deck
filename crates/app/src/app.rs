//! Trạng thái và xử lý của app (thay `main.js` của bản Electron).

mod connect;
mod gammactl;
pub use connect::{Ac, Connect};
pub use gammactl::{status_text as gammactl_status, Gm, GammaUi};

use crate::layout::{self, R};
use crate::library::{self, DeckItem, VideoItem};
use crate::prefs::{Dirs, Prefs, RecentItem};
use crate::web::{self, Slot};
use crate::monitors;
use crate::jobs;
use crate::remotectl::{self, ETab, Engage, RTab, Remote};
use deck::Deck;
use iced::widget::{image, text_editor};
use iced::{keyboard, window, Size, Subscription, Task};
use present::{Cmd, Screen, Show};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, RwLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page { Start, Slides, Videos, Vault, Cloud, Deck, Edit, Data }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomeFilter { #[default] All, Own, Recent }

/// Menu thả xuống trên thanh trên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu { File, Export, Add, Ai, EFile, EEdit, EView, Format, Theme, App }

/// Popup trên thanh của màn người trình bày.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PPop { Timer, Engage, Remote, Display, I18n }

/// Bảng nhỏ góc phải khi xuất file (export.js).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftTab { Slides, Comps, Forms, Langs, Share }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightTab { Props, Ai }

/// Trạng thái màn sửa slide.
pub struct EditState {
    pub left: LeftTab,
    pub right: RightTab,
    pub undo: bool,
    pub redo: bool,
    pub ready: bool,
    pub loaded: Option<(String, usize)>,
    pub sel_label: String,
    pub saved: Option<(String, Instant)>,
    pub notes: text_editor::Content,
    pub notes_file: Option<String>,
    pub notes_at: Option<Instant>,
    pub notes_state: String,
    /// dòng trạng thái đã gửi sang trang sửa (chỉ gửi lại khi đổi)
    pub bar_sent: String,
    pub comps: Vec<edit::Component>,
}

pub struct ExportPanel {
    pub kind: export::Kind,
    pub text: String,
    /// tiến độ 0..1; None = không có thanh
    pub part: Option<f32>,
    pub state: XState,
    pub shown_at: Instant,
}
#[derive(Clone, PartialEq)]
pub enum XState { Running, Failed, Done(PathBuf) }

pub fn kind_name(k: export::Kind) -> &'static str { match k { export::Kind::Pdf => "PDF", export::Kind::Pptx => "PowerPoint", export::Kind::Html => "file HTML", export::Kind::Images => "ảnh PNG", export::Kind::PdfPrint => "PDF in ấn", export::Kind::Mp4 => "video MP4", export::Kind::Gif => "ảnh động GIF" } }

/// Hướng dẫn cho người mới.
/// Thao tác cửa sổ từ header tự vẽ.
#[derive(Debug, Clone, Copy)]
pub enum WinAct { Drag, Max, Min, Close, Resize(window::Direction) }

#[derive(Debug, Clone, Copy)]
pub enum Guide {
    OpenHub,
    Start(crate::ui::guide::GuideContext),
    Go(i32),
    ToggleDeep,
    TryAction(crate::ui::guide::GuideAction),
    DismissBanner(crate::ui::guide::GuideContext),
    DisableHints,
    ToggleHints(bool),
    ResetAll,
    Close,
}

/// Sự kiện trợ lý AI (bọc cho gọn Debug).
#[derive(Clone)]
pub struct Ai(pub ai::AiEvent);
impl std::fmt::Debug for Ai { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("AiEvent") } }

/// Máy chủ đang chạy (bọc để `Msg` in được bằng Debug).
#[derive(Clone)]
pub struct Srv(pub Arc<remote::RemoteServer>);
impl std::fmt::Debug for Srv { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("RemoteServer") } }

pub struct Showing {
    pub show: Show,
    pub audience: window::Id,
    pub audience_size: Size,
    pub audience_ready: bool,
    pub typed_at: Option<Instant>,
    /// chỉ một màn hình: cửa sổ chiếu đang thu nhỏ để xem màn người trình bày
    pub audience_hidden: bool,
    /// cache số màn hình (< 2) để tránh gọi EnumDisplayMonitors liên tục trong snapshot()
    pub single: bool,
}

/// Những gì đã gửi cho một webview (để không gửi lặp).
#[derive(Default, Clone)]
struct ViewSt {
    ready: bool,
    rect: Option<R>,
    visible: Option<bool>,
    file: Option<String>,
    prefetch: Option<String>,
    step: Option<u32>,
    cover: Option<(String, String)>,
    jump: Option<String>,
    replay: u32,
    /// trạng thái lớp phủ đã gửi (màn chiếu)
    overlay: Option<String>,
    /// chế độ bút đã gửi (màn người trình bày)
    draw_mode: Option<(String, String)>,
    interact: bool,
    clear_ink: u32,
}

/// Trạng thái AI Co-pilot Q&A trên màn diễn giả (chỉ chạy thủ công, không tự gọi nền).
#[derive(Default)]
pub struct CopilotState {
    pub busy: bool,
    pub error: String,
    pub model: String,
    pub clusters: Vec<ai::copilot::QaCluster>,
    pub cancel: Option<ai::CancellationToken>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragSplit {
    Rail,
    EditLeft,
    EditRight,
    Notes,
}

pub struct App {
    pub main: window::Id,
    pub size: Size,
    pub dirs: Dirs,
    pub prefs: Prefs,
    pub page: Page,
    pub menu: Option<Menu>,
    pub side: bool,
    pub library: Vec<DeckItem>,
    pub videos: Vec<VideoItem>,
    pub confirm_remove: Option<PathBuf>,
    pub spec_open: bool,
    pub home_search: String,
    /// popup "Tạo mới" đang mở
    pub home_new: bool,
    /// ảnh bìa từng bộ slide: (thời điểm sửa lúc chụp, ảnh)
    pub covers: HashMap<PathBuf, (u64, image::Handle)>,
    cover_busy: bool,
    cover_tried: std::collections::HashSet<(PathBuf, u64)>,
    pub home_filter: HomeFilter,
    pub deck: Option<Arc<Deck>>,
    pub deck_path: Option<PathBuf>,
    pub import_meta: Option<deck::import_html::ImportMeta>,
    pub import_fonts_busy: bool,
    pub import_headless_busy: bool,
    pub current: web::Current,
    pub idx: usize,
    pub thumbs: Vec<Option<image::Handle>>,
    pub showing: Option<Showing>,
    /// trang web: xem thử khung điện thoại (390×844) thay cho máy tính
    pub web_phone: bool,
    pub ppop: Option<PPop>,
    pub timer_custom: String,
    pub error: Option<String>,
    pub toast: Option<(String, Instant)>,
    pub ai_text: text_editor::Content,
    pub ai_files: Vec<PathBuf>,
    /// kiểu tạo ở ô Tạo slide: clone ảnh / clone web / lấy phong cách / slide từ web (None = bình thường)
    pub clone_mode: Option<crate::clonemode::CloneMode>,
    /// popup chọn khổ ở trang chủ đang mở
    pub format_open: bool,
    /// khổ của bộ sẽ tạo ở trang chủ (deck::format)
    pub format: &'static deck::format::Format,
    /// người dùng đã tự chọn loại (hiện thành thẻ đính kèm); chưa chọn thì theo khổ mặc định
    pub format_on: bool,
    pub notes_size: f32,
    pub export: Option<ExportPanel>,
    pub remote: Remote,
    pub ed: EditState,
    pub ai: crate::aictl::AiUi,
    pub shift: bool,
    pub ctrl: bool,
    pub select_anchor: Option<usize>,
    pub ai_page_picker: bool,
    pub last_comp_click: Option<(String, Instant)>,
    pub drag_split: Option<DragSplit>,
    pub hover_split: Option<DragSplit>,
    pub edit_left_ratio: f32,
    pub edit_right_ratio: f32,
    pub notes_ratio: f32,
    pub gm: GammaUi,
    /// trạng thái hướng dẫn ngữ cảnh / trung tâm hướng dẫn
    pub guide: crate::ui::guide::GuideMode,
    /// lần đầu mở app (xem xong thì kiểm tra kết nối AI)
    pub guide_first: bool,
    /// video đang chờ bấm "Xoá" lần hai
    pub confirm_video: Option<PathBuf>,
    /// dòng bộ slide đang rê chuột (hiện nút ×)
    pub hover_deck: Option<PathBuf>,
    pub hover_strip: Option<usize>,
    pub engage: Engage,
    pub forms: crate::formsctl::FormsUi,
    pub share: crate::sharectl::ShareUi,
    pub cloud: crate::cloudctl::CloudUi,
    pub mau: crate::mauctl::MauUi,
    pub kho: crate::khoctl::KhoUi,
    pub video: crate::videoctl::VideoState,
    pub rail_w: f32,
    /// độ rộng thanh bên trước khi thu gọn
    rail_open_w: f32,
    pub rail_right: bool,
    pub settings_open: bool,
    pub cleanup_busy: bool,
    pub cleanup_note: String,
    pub selected_brand_kit: Option<String>,
    pub vault: crate::ui::vault::VaultState,
    pub collab: crate::collabctl::CollabState,
    pub i18n: crate::i18nctl::I18nState,
    pub spell: crate::ui::diff_review::SpellState,
    pub skills: crate::ui::skills::SkillState,
    pub multi_slides: std::collections::BTreeSet<usize>,
    /// đã tự bấm vào slide nào từ lúc mở bộ: khi đó trợ lý tự lấy trang đang mở (mới mở thì chưa chọn gì)
    pub page_picked: bool,
    pub copilot: CopilotState,
    pub maket: crate::maketctl::MaketUi,
    export_cancel: Option<capture::Cancel>,
    thumb_gen: u64,
    thumb_cancel: Option<capture::Cancel>,
    thumb_error_shown: bool,
    jobs_tx: mpsc::Sender<jobs::Event>,
    jobs_rx: mpsc::Receiver<jobs::Event>,
    main_ready: bool,
    /// hệ số phóng của từng cửa sổ (Iced vẽ theo px logic, webview đặt theo px vật lý)
    scales: HashMap<window::Id, f32>,
    views: HashMap<Slot, ViewSt>,
    tx: mpsc::Sender<(Slot, String)>,
    rx: mpsc::Receiver<(Slot, String)>,
    selftest: Option<u32>,
}

#[derive(Debug, Clone)]
pub enum Msg {
    MainOpened(Size),
    /// (cửa sổ, hệ số phóng, cỡ logic thật)
    Scale(window::Id, f32, Size),
    Resized(window::Id, Size),
    CloseRequested(window::Id),
    Win(WinAct),
    Closed(window::Id),
    AudienceOpened(window::Id),
    CloseAudience(window::Id),
    Tick,
    Key(keyboard::Key, keyboard::Modifiers),
    Mods { shift: bool, ctrl: bool },
    MouseDown(window::Id),
    MouseUp,
    CursorMove(iced::Point),
    SplitStart(DragSplit),
    SplitHover(Option<DragSplit>),
    ToggleMultiSlide(usize),
    SelectAllMultiSlides,
    ClearMultiSlides,
    ToggleAiPagePicker,
    PlaceComp(String, String),
    Dropped(PathBuf),
    Ignore,
    // trang chủ, thư viện
    Page(Page),
    Menu(Option<Menu>),
    ToggleSide,
    PickFolder,
    PickFile,
    Picked(Option<PathBuf>),
    Open(PathBuf),
    SaveImportedDeck,
    ImportFontsDone(PathBuf, Result<(usize, Vec<String>), String>),
    RunImportHeadless,
    ImportHeadlessDone(PathBuf, Result<usize, String>),
    AiNormalizeSlide,
    AskRemove(Option<PathBuf>),
    Remove(PathBuf),
    SpecToggle,
    HomeSearch(String),
    HomeSearchGo,
    HomeNew,
    /// chọn một mục trong popup "Tạo mới": đóng popup rồi chạy
    HomeGo(Box<Msg>),
    /// chọn kiểu clone trong popup: về trang chủ, đưa con trỏ vào ô nhập
    HomeClone(crate::clonemode::CloneMode),
    HomeFilter(HomeFilter),
    AiEdit(text_editor::Action),
    AiAttach,
    AiAttached(Vec<PathBuf>),
    AiUnattach(usize),
    CloneMode(Option<crate::clonemode::CloneMode>),
    /// chọn khổ ở trang chủ (mã trong deck::format)
    Format(&'static str),
    /// mở/đóng bảng chọn khổ trong khung chat
    FormatMenu(bool),
    FormatClear,
    /// tạo bộ trống theo khổ (trang khởi đầu, không qua AI)
    NewBlank(&'static str),
    /// đổi khổ bộ đang mở (nhờ trợ lý AI dàn lại từng trang)
    ChangeFormat(&'static str),
    AiGo,
    VideoOpen(PathBuf),
    VideoSave(PathBuf, String),
    VideoSaveTo(PathBuf, Option<PathBuf>),
    VideoRemove(PathBuf),
    Video(crate::videoctl::VideoMsg),
    I18n(crate::i18nctl::I18nMsg),
    Spell(crate::ui::diff_review::SpellMsg),
    Skill(crate::ui::skills::SkillMsg),
    Vault(crate::ui::vault::VaultMsg),
    Collab(crate::collabctl::CollabMsg),
    SettingsOpen(bool),
    SetTheme(crate::ui::style::ThemeId),
    SetRailSide(bool),
    SetRailWidth(f32),
    /// thu gọn / mở rộng thanh bên (mở lại đúng độ rộng trước khi thu)
    RailToggle,
    OpenLog,
    CleanupProcesses,
    CleanupDone { manual: bool, report: capture::CleanupReport },
    PickTemplateBrand(Option<String>),
    CreateFromTemplate(&'static str),
    /// trang web: xem thử trên điện thoại (true) / máy tính (false)
    WebPhone(bool),
    /// trang web: mở bản ghép đầy đủ trong trình duyệt
    WebOpen,
    Toast(String),
    // bộ slide
    Select(usize),
    Start(usize),
    // trình chiếu
    Show(Cmd),
    PPop(Option<PPop>),
    TimerCustom(String),
    TimerCustomSet,
    NotesSize(f32),
    SetDisplay(Option<String>),
    DrawColor(String),
    // xuất file
    Export(export::Kind),
    ExportTo(export::Kind, Option<PathBuf>),
    ExportStop,
    ExportClose,
    ExportShow(PathBuf),
    // trợ lý AI
    AiEv(Ai),
    AiAccounts(serde_json::Value),
    AiInput(text_editor::Action),
    AiSlashSpell,
    AiSend,
    AiConfirmSend,
    AiCancelSend,
    AiQuick(String),
    AiFiles,
    AiFilesPicked(Vec<PathBuf>),
    AiUnfile(usize),
    AiUndo(String),
    AiChatOpen(String),
    AiChatNew,
    AiChatDel,
    AiAccount(String),
    AiBriefToggle,
    AiMore,
    /// chọn một mục trong bảng ⋯: đóng bảng rồi làm
    AiMoreGo(Box<Msg>),
    AiSteps(String),
    AiBriefRm(String),
    AiUnqueue(String, bool),
    AiDone(Result<serde_json::Value, String>),
    Ac(Ac),
    OpenUrl(String),
    Gm(Gm),
    Guide(Guide),
    RevealDeck,
    HoverDeck(PathBuf),
    LeaveDeck(PathBuf),
    HoverStrip(Option<usize>),
    ReloadDeck,
    // màn sửa slide
    EditOpen,
    EditLeft(LeftTab),
    EditRight(RightTab),
    EditCmd(&'static str, serde_json::Value),
    SlideAct(&'static str, usize),
    NotesEdit(text_editor::Action),
    DeleteComp(String),
    AddImage,
    ImagePicked(String, Option<PathBuf>),
    SaveZip,
    ZipPicked(Option<PathBuf>),
    // điện thoại / QR / tương tác
    RemoteStarted(Result<Srv, String>),
    RemoteEv(remote::RemoteEvent),
    RemoteStart,
    RemoteStop,
    RemoteStopped,
    RemoteTab(RTab),
    QrMode(String),
    TunnelDownload,
    RelayUrl(String),
    RelayToken(String),
    RelayCreate,
    /// phòng + QR SVG do máy chủ vẽ + khoá phòng
    RelayJoined(Result<(remote::relay::RoomInfo, String, remote::relay::RelayRoom), String>),
    RelayHost(tokio::task::AbortHandle),
    RelayToggle,
    RelayToggled(Result<remote::relay::RoomInfo, String>),
    RelayLeave,
    TunnelToggle,
    TunnelDone(remote::TunnelStatus),
    CustomUrl(String),
    CustomUrlSet,
    EngageTab(ETab),
    /// lệnh hỏi đáp / biểu mẫu của diễn giả (tên, đối số) như điện thoại gửi
    AudCmd(String, serde_json::Value),
    QaExport,
    /// AI Co-pilot Q&A trên màn diễn giả
    CopilotRun,
    CopilotDone(Result<ai::copilot::CopilotResult, String>),
    CopilotCancel,
    CopilotClear,
    /// sửa biểu mẫu (màn Sửa, thẻ Biểu mẫu)
    Forms(crate::formsctl::FEd),
    /// hộp Chia sẻ (link xem trên máy chủ phòng)
    Share(crate::sharectl::Sh),
    /// workspace đám mây
    Cloud(crate::cloudctl::Cl),
    Mau(crate::mauctl::Mau),
    /// kho tài nguyên theo lĩnh vực
    Kho(crate::khoctl::Kho),
    /// maket sự kiện: chọn mẫu, kho riêng
    Maket(crate::maketctl::Mk),
    /// câu hỏi nhanh trong popup Tương tác
    Quick(crate::formsctl::QuickEd),
    /// mở biểu mẫu soạn sẵn theo id
    FormOpen(String),
    /// xuất kết quả (None = đang chạy, Some = file đã lưu), true = CSV
    FormExport(Option<PathBuf>, bool),
    /// ẩn / hiện một từ của đám mây (câu, khoá từ)
    FormHideWord(usize, String),
    /// màn "Dữ liệu" (kết quả đố vui, thu thập, khảo sát)
    Data(crate::formsctl::DEd),
    /// cho khán giả xem toàn bộ slide
    ShareAll,
    /// cho khán giả tải bộ slide
    AllowDownload,
    /// file tải về đã tạo xong (đường dẫn hoặc lỗi)
    DownloadReady(Result<PathBuf, String>),
}

/// Hỏi hệ số phóng và cỡ thật của cửa sổ rồi gửi `then`.
fn measure(id: window::Id, then: Msg) -> Task<Msg> {
    window::scale_factor(id).then(move |s| { let then = then.clone(); window::size(id).map(move |sz| Msg::Scale(id, s, sz)).chain(Task::done(then)) })
}

/// Tên phím theo chuẩn KeyboardEvent.key (dùng chung bảng phím với sân khấu trong webview).
fn key_name(k: &keyboard::Key) -> Option<String> {
    use keyboard::key::Named as N;
    Some(match k {
        keyboard::Key::Character(c) => c.to_string(),
        keyboard::Key::Named(n) => match n {
            N::ArrowRight => "ArrowRight", N::ArrowLeft => "ArrowLeft", N::ArrowUp => "ArrowUp", N::ArrowDown => "ArrowDown",
            N::PageDown => "PageDown", N::PageUp => "PageUp", N::Home => "Home", N::End => "End", N::Tab => "Tab",
            N::Space => " ", N::Enter => "Enter", N::Backspace => "Backspace", N::Escape => "Escape", N::F5 => "F5",
            _ => return None,
        }.to_string(),
        _ => return None,
    })
}

impl App {
    pub fn boot() -> (Self, Task<Msg>) {
        #[cfg(target_os = "linux")]
        {
            // WebKitGTK dựng bằng DMA-BUF thì đụng bộ bắt lỗi X11 của winit (GLXBadWindow) → tắt riêng chế độ đó
            if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1"); }
            gtk::init().expect("Không khởi động được GTK");
        }
        let dirs = Dirs::detect();
        let _log_file = crate::diag::init(&dirs.data);
        crate::diag::log("BOOT", &format!(
            "os={} arch={} data={} ICED_BACKEND={:?} WGPU_BACKEND={:?} ICED_PRESENT_MODE={:?} monitors={:?}",
            std::env::consts::OS,
            std::env::consts::ARCH,
            dirs.data.display(),
            std::env::var("ICED_BACKEND").ok(),
            std::env::var("WGPU_BACKEND").ok(),
            std::env::var("ICED_PRESENT_MODE").ok(),
            monitors::list(),
        ));
        web::set_cache_dir(dirs.cache.join("webview2"));
        let bin_dir = dirs.data.join("bin");
        let (ai_data, ai_decks) = (dirs.data.clone(), dirs.decks.clone());
        let (gm_data, gm_decks) = (dirs.data.clone(), dirs.decks.clone());
        let video = crate::videoctl::VideoState::new(&dirs.data, &dirs.videos());
        let prefs = Prefs::load(&dirs.data.join("prefs.json"));
        crate::ui::style::set_theme(crate::ui::style::ThemeId::from_id(&prefs.ui_theme()));
        let rail_w = prefs.rail_width();
        let rail_right = prefs.rail_right();
        let gm_sel = prefs.home_gen_gamma();
        let (tx, rx) = mpsc::channel();
        let (jobs_tx, jobs_rx) = mpsc::channel();
        let size = Size::new(1280.0, 820.0);
        let (main, open) = window::open(window::Settings {
            size, min_size: Some(Size::new(900.0, 600.0)), exit_on_close_request: false,
            // như Electron titleBarStyle:'hidden': không có thanh tiêu đề hệ thống, nút cửa sổ nằm trong header
            decorations: false,
            icon: window::icon::from_rgba(include_bytes!("../assets/icon-64.rgba").to_vec(), 64, 64).ok(),
            ..Default::default()
        });
        // OPENDECK_SELFTEST_TU=<bước>: bắt đầu giữa chừng (vd 5850 = chỉ thử maket)
        let selftest = std::env::var("OPENDECK_SELFTEST").ok().map(|_| std::env::var("OPENDECK_SELFTEST_TU").ok().and_then(|s| s.parse().ok()).unwrap_or(0));
        let arg = std::env::args_os().nth(1).map(PathBuf::from);
        let notes_size = prefs.notes_size();
        let side = !prefs.bool("noSide");
        let edit_left_ratio = prefs.edit_left_ratio();
        let edit_right_ratio = prefs.edit_right_ratio();
        let notes_ratio = prefs.notes_ratio();
        let mut app = App {
            main, size, dirs, prefs, rail_open_w: if rail_w >= layout::RAIL_LABEL_THRESHOLD { rail_w } else { 200.0 }, page: Page::Start, menu: None, side, library: vec![], videos: vec![], confirm_remove: None, spec_open: false, home_search: String::new(), home_new: false, covers: HashMap::new(), cover_busy: false, cover_tried: Default::default(), home_filter: HomeFilter::All,
            deck: None, deck_path: None, import_meta: None, import_fonts_busy: false, import_headless_busy: false, current: Arc::new(RwLock::new(None)), idx: 0, thumbs: vec![], showing: None, web_phone: false, ppop: None,
            timer_custom: String::new(), error: None, toast: None, ai_text: text_editor::Content::new(), ai_files: vec![], clone_mode: None, format_open: false, format: deck::format::default(), format_on: false, notes_size,
            export: None, remote: Remote::new(&bin_dir), ai: crate::aictl::AiUi::new(&ai_data, &ai_decks), shift: false, ctrl: false, select_anchor: None, page_picked: false, ai_page_picker: false, last_comp_click: None, drag_split: None, hover_split: None, edit_left_ratio, edit_right_ratio, notes_ratio, gm: GammaUi::new(&gm_data, &gm_decks, gm_sel), guide: crate::ui::guide::GuideMode::Closed, guide_first: false, confirm_video: None, hover_deck: None, hover_strip: None, ed: EditState { left: LeftTab::Slides, right: RightTab::Props, undo: false, redo: false, ready: false, loaded: None, sel_label: String::new(), saved: None, notes: text_editor::Content::new(), notes_file: None, notes_at: None, notes_state: String::new(), bar_sent: String::new(), comps: vec![] }, engage: Engage::default(), forms: Default::default(), share: Default::default(), cloud: Default::default(), mau: Default::default(), kho: Default::default(), maket: Default::default(), video, rail_w, rail_right, settings_open: false, cleanup_busy: false, cleanup_note: String::new(), selected_brand_kit: None, vault: crate::ui::vault::VaultState::default(), collab: crate::collabctl::CollabState::default(), i18n: crate::i18nctl::I18nState::default(), spell: crate::ui::diff_review::SpellState::default(), skills: crate::ui::skills::SkillState::default(), multi_slides: std::collections::BTreeSet::new(), copilot: CopilotState::default(), export_cancel: None, thumb_gen: 0, thumb_cancel: None, thumb_error_shown: false, jobs_tx, jobs_rx, main_ready: false, scales: HashMap::new(), views: HashMap::new(), tx, rx, selftest,
        };
        app.remote.relay_url = app.prefs.relay_url();
        app.remote.relay_token = app.prefs.relay_token();
        app.refresh_library();
        let mut t = vec![open.then(move |id| measure(id, Msg::MainOpened(size)))];
        // sự kiện của trợ lý AI
        let rx = app.ai.svc.events();
        t.push(Task::run(futures::stream::unfold(rx, |mut rx| async move {
            loop {
                match rx.recv().await {
                    Ok(e) => return Some((Msg::AiEv(Ai(e)), rx)),
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => return None,
                }
            }
        }), |m| m));
        let svc = app.ai.svc.clone();
        t.push(Task::perform(async move { svc.accounts_view(true).await }, Msg::AiAccounts));
        app.ai.refresh();
        app.skills.list = app.ai.svc.skills_list();
        app.vault.items = deck::vault::Vault::new(&app.dirs.data).list();
        app.vault.installed_kits = ai::brandkit::list_installed_kits(&app.dirs.data);
        if app.selftest.is_none() && !app.prefs.guide_seen("home") { app.guide = crate::ui::guide::GuideMode::Welcome; app.guide_first = true; }
        if app.selftest.is_none() {
            t.push(Task::perform(
                async { tokio::task::spawn_blocking(|| capture::cleanup_orphaned_browsers(false)).await.unwrap_or_default() },
                |report| Msg::CleanupDone { manual: false, report },
            ));
        }
        t.push(app.cloud_boot());
        if let Some(p) = arg { t.push(Task::done(Msg::Open(p))) }
        (app, Task::batch(t))
    }

    pub fn refresh_library(&mut self) {
        self.library = library::library(&self.prefs.recent(), &self.dirs.decks);
        self.videos = library::videos(&self.dirs.videos());
        self.maket_refresh();
        self.start_covers();
    }

    /// Lấy ảnh bìa cho các bộ slide mới hoặc vừa sửa (mỗi phiên bản chỉ thử một lần, mỗi lúc một lượt).
    fn start_covers(&mut self) {
        if self.cover_busy || std::env::var_os("OPENDECK_NO_THUMBS").is_some() { return }
        let todo: Vec<(PathBuf, u64)> = self.library.iter()
            .filter(|d| !d.missing && d.path.is_dir() && self.covers.get(&d.path).is_none_or(|c| c.0 != d.at))
            .map(|d| (d.path.clone(), d.at))
            .filter(|k| !self.cover_tried.contains(k))
            .collect();
        if todo.is_empty() { return }
        self.cover_tried.extend(todo.iter().cloned());
        self.cover_busy = true;
        jobs::covers(todo, self.dirs.cache.clone(), self.jobs_tx.clone());
    }

    pub(crate) fn jobs_sender(&self) -> mpsc::Sender<jobs::Event> { self.jobs_tx.clone() }

    pub(crate) fn save_prefs(&self) {
        if let Err(e) = self.prefs.save(&self.dirs.data.join("prefs.json")) { eprintln!("Không lưu được thiết lập: {e}") }
    }

    pub fn toast(&mut self, s: impl Into<String>) { self.toast = Some((s.into(), Instant::now())) }

    pub fn ratio(&self) -> f32 { self.deck.as_ref().map(|d| d.size.0 as f32 / d.size.1.max(1) as f32).unwrap_or(16.0 / 9.0) }

    pub fn deck_size(&self) -> (u32, u32) {
        match &self.deck {
            Some(d) if self.web_phone && d.is_web() => deck::format::WEB_PHONE,
            Some(d) => d.size,
            None => (1920, 1080),
        }
    }

    /// Cỡ khung đổi (trang web: xem thử điện thoại / máy tính): tạo lại các khung xem, đổi cỡ khung sửa.
    fn rebuild_views(&mut self) -> Task<Msg> {
        let mut t = Vec::new();
        for s in [Slot::Preview, Slot::Cur, Slot::Next] {
            if self.views.remove(&s).is_some() { t.push(web::with(self.main, s, Msg::Ignore, |v| { let _ = v.set_visible(false); })); web::drop_slot(s); }
        }
        // khung sửa: đổi cỡ tại chỗ, giữ phần tử đang chọn và thay đổi chưa kịp ghi
        if self.views.contains_key(&Slot::Edit) {
            let (w, h) = self.deck_size();
            t.push(self.edit_js(web::call("edit_cmd", &["resize".into(), serde_json::json!({"w": w, "h": h}).to_string().into()])));
        }
        t.push(self.sync());
        Task::batch(t)
    }

    fn file(&self, i: usize) -> Option<String> { self.deck.as_ref().and_then(|d| d.slides.get(i)).map(|s| s.file.clone()) }

    /// Có lớp phủ Iced nào che vùng webview (menu, popup, lưới) không.
    /// Bề rộng thanh bên đang chiếm chỗ: 0 khi đang mở một bộ slide (thanh bên ẩn hẳn).
    pub fn rail_px(&self) -> f32 {
        if self.deck.is_some() && matches!(self.page, Page::Deck | Page::Edit) { 0.0 } else { self.rail_w }
    }
    /// Khung giữa của màn sửa đang là biểu mẫu hay bảng dịch thay cho slide.
    pub(crate) fn center_form(&self) -> bool {
        self.ed.left == LeftTab::Forms || (self.ed.left == LeftTab::Langs && self.i18n.table_open())
    }

    fn covered(&self) -> bool { self.menu.is_some() || self.confirm_remove.is_some() || self.settings_open || self.collab.open || self.video.shown() || self.spell.open || self.skills.open || (self.vault.open && self.page != Page::Vault) || self.ai.conn.open || self.ai.pending_send.is_some() || self.guide.is_open() || self.share.open || self.cloud.panel || self.cloud.login.is_some() || self.mau.open || self.kho.open }

    /// Webview mong muốn: (chỗ, cửa sổ, vùng, hiện?, file, tải sẵn, bước, lớp phủ, ô gõ số)
    #[allow(clippy::type_complexity)]
    fn wanted(&self) -> Vec<(Slot, window::Id, R, bool, Option<String>, Option<String>, u32, (String, String), String)> {
        let mut v = Vec::new();
        let (w, h) = (self.size.width, self.size.height);
        let none = || (String::new(), String::new());
        match &self.showing {
            None => {
                let vis = self.deck.is_some() && self.page == Page::Deck && !self.covered();
                // khung xem trước chỉ hiện ở màn bộ slide (không có thanh bên): giữ nguyên chỗ cả khi đang ẩn,
                // vì vừa dời vừa hiện lại thì webview vẽ lệch
                v.push((Slot::Preview, self.main, layout::deck_preview_custom(w, h, self.side, self.edit_left_ratio, self.notes_ratio), vis, self.file(self.idx), self.file(self.idx + 1), 0, none(), String::new()));
                let evis = self.deck.is_some() && self.page == Page::Edit && !self.covered() && !self.center_form();
                v.push((Slot::Edit, self.main, layout::edit_view_custom(w, h, self.side, self.ed.right == RightTab::Props, self.edit_locked(), self.edit_left_ratio, self.edit_right_ratio, self.notes_ratio), evis, None, None, 0, none(), String::new()));
                for s in [Slot::Cur, Slot::Next] { v.push((s, self.main, R { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }, false, None, None, 0, none(), String::new())) }
            }
            Some(s) => {
                let sh = &s.show;
                let (cur, next) = layout::presenter(w, h);
                let calm = self.ppop.is_none() && !sh.grid && !self.video.shown();
                let cover = match sh.screen {
                    Some(Screen::Black) => ("black".to_string(), "Màn chiếu đang đen. Bấm B để tiếp tục.".to_string()),
                    Some(Screen::White) => ("white".into(), "Màn chiếu đang trắng. Bấm W để tiếp tục.".into()),
                    Some(Screen::End) => ("end".into(), "Hết slide. Bấm tiếp để thoát.".into()),
                    None => none(),
                };
                let jump = sh.typed.map(|n| format!("Tới slide {n} ↵")).unwrap_or_default();
                v.push((Slot::Preview, self.main, R { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }, false, None, None, 0, none(), String::new()));
                v.push((Slot::Edit, self.main, R { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }, false, None, None, 0, none(), String::new()));
                v.push((Slot::Cur, self.main, cur, calm, self.file(sh.index), self.file(sh.index + 1), sh.step, cover.clone(), jump));
                v.push((Slot::Next, self.main, next, calm && sh.next_index().is_some(), sh.next_index().and_then(|n| self.file(n)), None, 0, none(), String::new()));
                if s.audience_ready {
                    let acover = match sh.screen { Some(Screen::Black) | Some(Screen::End) => ("black".to_string(), String::new()), Some(Screen::White) => ("white".into(), String::new()), None => none() };
                    v.push((Slot::Audience, s.audience, layout::audience(s.audience_size.width, s.audience_size.height), true, self.file(sh.index), self.file(sh.index + 1), sh.step, acover, String::new()));
                }
            }
        }
        v
    }

    /// Đồng bộ mọi webview với trạng thái: tạo nếu cần, đặt chỗ, ẩn/hiện, gửi lệnh cho sân khấu.
    pub fn sync(&mut self) -> Task<Msg> {
        self.forms_auto();
        let mut t = Vec::new();
        let size = self.deck_size();
        let replay = self.showing.as_ref().map(|s| s.show.replay).unwrap_or(0);
        let clear_ink = self.showing.as_ref().map(|s| s.show.clear_ink).unwrap_or(0);
        let interact = self.showing.as_ref().is_some_and(|s| s.show.interact);
        let overlay = self.overlay_json();
        let draw_mode = self.showing.as_ref().map(|s| (match s.show.draw { Some(present::Draw::Laser) => "laser", Some(present::Draw::Pen) => "pen", None => "" }.to_string(), s.show.draw_color.clone())).unwrap_or_default();
        for (slot, win, r, vis, file, pre, step, cover, jump) in self.wanted() {
            let k = self.scales.get(&win).copied().unwrap_or(1.0);
            let r = R { x: r.x * k, y: r.y * k, w: r.w * k, h: r.h * k };
            if self.deck.is_none() && !self.views.contains_key(&slot) { continue }
            if !self.views.contains_key(&slot) {
                if !vis || (win == self.main && !self.main_ready) { continue }
                self.views.insert(slot, ViewSt { rect: Some(r), visible: Some(true), ..Default::default() });
                t.push(web::create(win, slot, self.current.clone(), self.tx.clone(), size, r, true, Msg::Ignore));
                continue;
            }
            let st = self.views.get_mut(&slot).unwrap();
            let mut js: Vec<String> = Vec::new();
            let bounds = (st.rect != Some(r)).then_some(r);
            st.rect = Some(r);
            let visible = (st.visible != Some(vis)).then_some(vis);
            st.visible = Some(vis);
            if st.ready && slot != Slot::Edit {
                if file != st.file {
                    if let Some(f) = &file { js.push(web::call("show", &[f.clone().into(), "".into(), 0.into()])) }
                    st.file = file.clone(); st.step = Some(0);
                }
                if pre != st.prefetch { js.push(web::call("prefetch", &[pre.clone().unwrap_or_default().into()])); st.prefetch = pre; }
                if st.step != Some(step) { js.push(web::call("set_step", &[step.into()])); st.step = Some(step); }
                if st.cover.as_ref() != Some(&cover) { js.push(web::call("cover", &[cover.0.clone().into(), cover.1.clone().into()])); st.cover = Some(cover); }
                if st.jump.as_ref() != Some(&jump) { js.push(web::call("jump", &[jump.clone().into()])); st.jump = Some(jump); }
                if (slot == Slot::Audience || slot == Slot::Cur) && st.replay != replay { st.replay = replay; js.push(web::call("replay", &[])) }
                if slot == Slot::Audience && st.overlay.as_ref() != Some(&overlay) { js.push(web::call("overlay", &[overlay.clone().into()])); st.overlay = Some(overlay.clone()); }
                if slot == Slot::Cur && st.draw_mode.as_ref() != Some(&draw_mode) { js.push(web::call("draw_mode", &[draw_mode.0.clone().into(), draw_mode.1.clone().into()])); st.draw_mode = Some(draw_mode.clone()); }
                if (slot == Slot::Cur || slot == Slot::Audience) && st.interact != interact { js.push(web::call("set_interact", &[interact.into()])); st.interact = interact; }
                if (slot == Slot::Audience || slot == Slot::Cur) && st.clear_ink != clear_ink {
                    st.clear_ink = clear_ink;
                    if slot == Slot::Cur { js.push(web::call("clear_ink", &[])) } else { js.push(web::call("draw", &[r#"{"type":"clear"}"#.into()])) }
                    if slot == Slot::Cur { if let Some(srv) = &self.remote.server { srv.broadcast_draw(serde_json::json!({"type": "clear"})) } }
                }
            }
            if !st.ready && bounds.is_none() && visible.is_none() { continue }
            if st.ready && slot == Slot::Edit && bounds.is_some() {
                let rw = layout::edit_right_w(self.size.width, self.edit_right_ratio);
                js.push(crate::ui::style::webview_theme_script(crate::ui::style::pal(), Some(rw)));
                js.push(format!("window.__odNotes&&window.__odNotes({});", serde_json::json!({ "h": layout::notes_h(self.size.height, self.notes_ratio) })));
            }
            if bounds.is_none() && visible.is_none() && js.is_empty() { continue }
            let js_head: Vec<&str> = js.iter().map(|s| s.split('(').next().unwrap_or(s.as_str())).collect();
            crate::diag::log("WEB", &format!(
                "sync slot={slot:?} win={win:?} bounds={:?} vis={visible:?} js={js_head:?}",
                bounds.map(|b| (b.x.round() as i32, b.y.round() as i32, b.w.round() as i32, b.h.round() as i32))
            ));
            t.push(web::with(win, slot, Msg::Ignore, move |v| {
                if let Some(r) = bounds {
                    if let Err(e) = v.set_bounds(web::rect(r)) {
                        crate::diag::log("ERR", &format!("set_bounds slot={slot:?}: {e}"));
                    }
                }
                if let Some(b) = visible {
                    if let Err(e) = v.set_visible(b) {
                        crate::diag::log("ERR", &format!("set_visible slot={slot:?} b={b}: {e}"));
                    }
                    if !b && matches!(slot, Slot::Preview | Slot::Edit) {
                        let _ = v.focus_parent();
                    }
                }
                for s in js {
                    if let Err(e) = v.evaluate_script(&s) {
                        crate::diag::log("ERR", &format!("eval slot={slot:?}: {e}"));
                    }
                }
            }));
        }
        Task::batch(t)
    }

    fn reset_views(&mut self) {
        // bộ slide khác: sân khấu phải nạp lại từ đầu (kích thước có thể khác)
        for (_, st) in self.views.iter_mut() { st.file = None; st.prefetch = None; st.step = None; }
    }

    pub(crate) fn open(&mut self, p: PathBuf) -> Task<Msg> {
        self.error = None;
        self.menu = None;
        match deck::open_package(&p, &self.dirs.cache.join("goi")) {
            Ok(d) if d.slides.is_empty() => { self.error = Some("Bộ slide không có slide nào.".into()); Task::none() }
            Ok(d) => {
                let p = std::fs::canonicalize(&p).unwrap_or(p);
                let title = if d.title.is_empty() { p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() } else { d.title.clone() };
                self.prefs.push_recent(RecentItem { path: p.clone(), title, count: d.slides.len() });
                self.save_prefs();
                let size_changed = self.deck.as_ref().map(|o| o.size != d.size).unwrap_or(false) || self.web_phone;
                self.web_phone = false;
                let d = Arc::new(d);
                *self.current.write().unwrap() = Some(d.clone());
                self.thumbs = vec![None; d.slides.len()];
                self.start_thumbs(&d);
                // biểu mẫu của bộ cũ: ghi nốt, kết thúc lần chạy và lưu kết quả vào bộ cũ
                self.forms_flush();
                if let Ok(mut a) = self.remote.audience.lock() { a.form_clear() }
                self.save_runs(false);
                self.engage = remotectl::read_engage(&d.root);
                self.forms = Default::default();
                if let Ok(mut g) = web::EDITOR.lock() { *g = None }
                if let Err(e) = self.ai.deck.inner.open_dir(&d.root) { eprintln!("AI: {e}") }
                self.ai.refresh();
                self.ed.loaded = None;
                self.ed.notes_file = None;
                if let Some(srv) = &self.remote.server { srv.set_deck(Some(remotectl::remote_deck(&d))) }
                if let Err(e) = deck::od::ensure_deck(&d) { eprintln!("od.js: {e}") }
                let imeta = deck::import_html::read_import_meta(&d.root);
                self.import_meta = imeta.clone();
                self.import_fonts_busy = false;
                self.import_headless_busy = false;
                if self.deck.as_ref().is_none_or(|o| o.root != d.root) { self.i18n.reset_for_deck() }
                self.i18n.refresh(&d.root, &d.slides);
                self.deck = Some(d.clone());
                self.deck_path = Some(p);
                self.idx = 0;
                self.multi_slides.clear();
                self.page_picked = false;
                self.select_anchor = Some(0);
                self.ai_page_picker = false;
                self.page = Page::Deck;
                self.ed.left = LeftTab::Slides;
                self.refresh_library();
                self.reset_views();
                let mut t = Vec::new();
                if size_changed {
                    // sân khấu dựng theo cỡ slide: tạo lại
                    for s in [Slot::Preview, Slot::Cur, Slot::Next] {
                        if self.views.remove(&s).is_some() { t.push(web::with(self.main, s, Msg::Ignore, |v| { let _ = v.set_visible(false); })); web::drop_slot(s); }
                    }
                }
                if let Some(m) = imeta {
                    if m.fonts_status == "pending" && !m.google_fonts.is_empty() {
                        let root_f = d.root.clone();
                        let root_ret = d.root.clone();
                        let fonts = m.google_fonts.clone();
                        let slide_files: Vec<String> = d.slides.iter().map(|s| s.file.clone()).collect();
                        self.import_fonts_busy = true;
                        t.push(Task::perform(async move {
                            let res = tokio::time::timeout(std::time::Duration::from_secs(10), async {
                                let mut ok_fonts = Vec::new();
                                for fname in &fonts {
                                    if ai::replica_fonts::embed(&root_f, fname).await.is_ok() {
                                        ok_fonts.push(fname.clone());
                                    }
                                }
                                if !ok_fonts.is_empty() {
                                    let re = regex::Regex::new(r#"(?i)https?://fonts\.googleapis\.com/css2?\?[^"'<>\s)]+"#).unwrap();
                                    for sf in &slide_files {
                                        let fp = root_f.join(sf);
                                        if let Ok(raw) = std::fs::read_to_string(&fp) {
                                            if re.is_match(&raw) {
                                                let next = re.replace_all(&raw, "../assets/fonts/google.css").into_owned();
                                                let _ = std::fs::write(&fp, next.as_bytes());
                                            }
                                        }
                                    }
                                }
                                (ok_fonts.len(), ok_fonts)
                            }).await;
                            match res {
                                Ok(pair) => Ok(pair),
                                Err(_) => Err("Hết thời gian chờ tải font offline (10s).".into()),
                            }
                        }, move |r| Msg::ImportFontsDone(root_ret, r)));
                    }
                    if m.needs_headless && !m.headless_used {
                        t.push(Task::done(Msg::RunImportHeadless));
                    }
                }
                t.push(self.sync());
                Task::batch(t)
            }
            Err(e) => { self.error = Some(format!("Không mở được {}: {e}", p.display())); self.page = Page::Start; Task::none() }
        }
    }

    /// Ảnh thu nhỏ: lấy từ đệm, còn thiếu thì chụp nền bằng Chrome ẩn.
    fn start_thumbs(&mut self, d: &Arc<deck::Deck>) {
        if let Some(c) = self.thumb_cancel.take() { c.cancel() }
        self.thumb_gen += 1;
        let cache = self.dirs.cache.clone();
        let mut missing = vec![];
        for i in 0..d.slides.len() {
            match jobs::thumb_path(&cache, d, i).filter(|p| p.is_file()) {
                Some(p) => self.thumbs[i] = Some(image::Handle::from_path(p)),
                None => missing.push(i),
            }
        }
        if std::env::var_os("OPENDECK_NO_THUMBS").is_some() { return }
        self.thumb_cancel = Some(jobs::thumbnails(self.thumb_gen, d.clone(), cache, missing, self.jobs_tx.clone()));
    }

    fn job_event(&mut self, e: jobs::Event) {
        match e {
            jobs::Event::Thumb(g, i, b) if g == self.thumb_gen => { if let Some(t) = self.thumbs.get_mut(i) { *t = Some(image::Handle::from_bytes(b)) } }
            jobs::Event::ThumbError(g, e) if g == self.thumb_gen => {
                eprintln!("Ảnh thu nhỏ: {e}");
                if !self.thumb_error_shown { self.thumb_error_shown = true; self.toast(format!("Không làm được ảnh thu nhỏ: {e}")) }
            }
            jobs::Event::Cover(p, at, f) => { self.covers.insert(p, (at, image::Handle::from_path(f))); }
            jobs::Event::CoversDone => { self.cover_busy = false; self.start_covers() }
            jobs::Event::ExportProgress(k, done, total) => {
                if let Some(x) = self.export.as_mut().filter(|x| x.state == XState::Running) {
                    x.text = format!("Đang xuất {}…  {done}/{total} slide", kind_name(k));
                    x.part = Some(if total > 0 { done as f32 / total as f32 } else { 0.0 });
                }
            }
            jobs::Event::ExportDone(k, r) => {
                self.export_cancel = None;
                if r.is_ok() { self.maket_exported() }
                let (text, state) = match r {
                    Ok(p) => (format!("Đã xuất xong: {}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), XState::Done(p)),
                    Err(e) if e == "Đã dừng" => ("Đã dừng xuất.".into(), XState::Failed),
                    Err(e) => (format!("Không xuất được: {e}"), XState::Failed),
                };
                self.export = Some(ExportPanel { kind: k, text, part: None, state, shown_at: Instant::now() });
            }
            jobs::Event::MaketThumb => { self.maket_refresh(); self.maket.want_sync = true }
            _ => {}
        }
    }

    /// Trình sửa cho bộ slide đang mở (tạo khi cần).
    fn ensure_editor(&mut self) -> bool {
        let Some(d) = self.deck.clone() else { return false };
        let Ok(mut g) = web::EDITOR.lock() else { return false };
        if g.as_ref().is_none_or(|e| e.deck().root != d.root) {
            *g = Some(edit::Editor::new((*d).clone(), self.dirs.data.join("components.json")));
        }
        true
    }

    pub(crate) fn edit_js(&self, js: String) -> Task<Msg> { web::with(self.main, Slot::Edit, Msg::Ignore, move |v| { let _ = v.evaluate_script(&js); }) }

    /// Nạp slide đang chọn vào khung sửa.
    pub(crate) fn edit_load(&mut self, select: &str) -> Task<Msg> {
        if !self.ed.ready { return Task::none() }
        let Some(f) = self.file(self.idx) else { return Task::none() };
        self.ed.loaded = Some((f.clone(), self.idx));
        self.fill_notes();
        let meta = self.deck.as_ref().and_then(|d| d.slides.get(self.idx).map(|sl| {
            let config = !d.root.join("deck.json").exists() && d.root.join("assets/config.js").exists();
            serde_json::json!({"title": sl.title, "transition": sl.transition, "transitionDuration": sl.transition_duration, "config": config}).to_string()
        })).unwrap_or_default();
        Task::batch([self.edit_js(web::call("edit_load", &[f.into(), (self.idx as u32).into(), select.into(), meta.into()])), self.notes_js()])
    }

    /// Slide đang mở có người khác giữ khoá.
    pub(crate) fn edit_locked(&self) -> bool { self.collab.connected && self.collab.is_locked_by_other(self.idx).is_some() }

    /// Dòng trạng thái dưới slide ở thẻ Thuộc tính do trang sửa vẽ: gửi khi đổi; đổi trạng thái khoá thì dời lại khung.
    fn edit_bar(&mut self) -> Task<Msg> {
        if self.page != Page::Edit || !self.ed.ready { return Task::none() }
        let lock = self.edit_locked();
        let o = serde_json::json!({
            "label": self.ed.sel_label, "saved": self.ed.saved.as_ref().map(|x| x.0.as_str()).unwrap_or(""),
            "bar": if lock { 0.0 } else { layout::EDIT_STATUS },
        }).to_string();
        if o == self.ed.bar_sent { return Task::none() }
        let js = format!("window.__odNotes&&window.__odNotes({o});");
        self.ed.bar_sent = o;
        Task::batch([self.edit_js(js), self.sync()])
    }

    /// Đẩy lời đọc và chiều cao khay sang trang sửa (thẻ Thuộc tính vẽ khay này trong trang).
    fn notes_js(&self) -> Task<Msg> {
        let o = serde_json::json!({
            "h": layout::notes_h(self.size.height, self.notes_ratio), "file": self.ed.notes_file,
            "text": self.ed.notes.text().trim_end_matches('\n'), "state": self.ed.notes_state,
        });
        self.edit_js(format!("window.__odNotes&&window.__odNotes({o});"))
    }

    /// Đồng bộ bộ slide từ trình sửa (tiêu đề, ghi chú, thứ tự slide đổi).
    pub(crate) fn deck_from_editor(&mut self) {
        let d = web::EDITOR.lock().ok().and_then(|g| g.as_ref().map(|e| e.deck().clone()));
        let Some(d) = d else { return };
        let d = Arc::new(d);
        *self.current.write().unwrap() = Some(d.clone());
        let n = d.slides.len();
        self.thumbs.resize(n, None);
        self.thumbs.iter_mut().for_each(|t| *t = None);
        self.idx = self.idx.min(n.saturating_sub(1));
        self.start_thumbs(&d);
        self.deck = Some(d);
        // màn xem trước phải nạp lại slide
        if let Some(st) = self.views.get_mut(&Slot::Preview) { st.file = None; st.prefetch = None; }
    }

    fn fill_notes(&mut self) {
        let Some(s) = self.deck.as_ref().and_then(|d| d.slides.get(self.idx)).cloned() else { return };
        if self.ed.notes_file.as_deref() == Some(s.file.as_str()) { return }
        self.save_notes();
        // nạp lại đúng nội dung đang có: giữ con trỏ và chữ "Đã lưu"
        let same = self.ed.notes_file.is_none() && self.ed.notes.text().trim() == s.notes.trim();
        self.ed.notes_file = Some(s.file.clone());
        if same { return }
        self.ed.notes = text_editor::Content::with_text(&s.notes);
        self.ed.notes_state.clear();
    }

    pub(crate) fn save_notes(&mut self) {
        self.ed.notes_at = None;
        let Some(file) = self.ed.notes_file.clone() else { return };
        let Some(d) = self.deck.clone() else { return };
        let Some(i) = d.slides.iter().position(|s| s.file == file) else { return };
        let v = self.ed.notes.text().trim().to_string();
        if v == d.slides[i].notes.trim() { return }
        let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.call("edit:slides", &[serde_json::json!("meta"), serde_json::json!({"i": i, "notes": v})])));
        match r {
            Some(r) if r["ok"].as_bool() == Some(true) => { self.ed.notes_state = "Đã lưu".into(); self.deck_from_editor(); self.ed.notes_file = Some(file); }
            Some(r) => { let e = r["error"].as_str().unwrap_or("Không lưu được ghi chú").to_string(); self.toast(e) }
            None => {}
        }
    }

    fn edit_msg(&mut self, v: &serde_json::Value) -> Task<Msg> {
        match v["kind"].as_str().unwrap_or("") {
            "edit-ready" => {
                self.ed.bar_sent.clear();
                self.ed.ready = true;
                // trang sửa mặc định hiện bảng Thuộc tính: báo ngay thẻ đang mở (vd vào thẳng thẻ Trợ lý AI)
                let r = self.ed.right;
                let rw = layout::edit_right_w(self.size.width, self.edit_right_ratio);
                let theme_js = crate::ui::style::webview_theme_script(crate::ui::style::pal(), Some(rw));
                Task::batch([self.edit_js(theme_js), self.edit_load(""), self.update(Msg::EditRight(r))])
            }
            "rpc" => {
                let id = v["id"].as_u64().unwrap_or(0) as u32;
                let name = v["name"].as_str().unwrap_or("").to_string();
                let args: Vec<serde_json::Value> = v["args"].as_array().cloned().unwrap_or_default();
                let args = self.rpc_args(&name, args);
                let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.call(&name, &args)))
                    .unwrap_or_else(|| serde_json::json!({"ok": false, "error": "Chưa mở trình sửa"}));
                if r["ok"].as_bool() == Some(true) && matches!(name.as_str(), "edit:slides" | "edit:setDeck" | "edit:undo" | "edit:redo") { self.deck_from_editor() }
                if name == "edit:slides" { if let Some(i) = r["select"].as_u64() { self.idx = i as usize } }
                self.edit_js(web::call("rpc_reply", &[id.into(), r.to_string().into()]))
            }
            "edit-loaded" => crate::collabctl::sync_pins_to_editor(self),
            "collab-pin-add" => {
                let x = v["x"].as_f64().unwrap_or(960.0) as f32;
                let y = v["y"].as_f64().unwrap_or(240.0) as f32;
                let body = v["body"].as_str().unwrap_or("").to_string();
                crate::collabctl::handle(self, crate::collabctl::CollabMsg::PinCommentAt { x, y, body })
            }
            "collab-pin-resolve" => {
                let comment_id = v["commentId"].as_str().unwrap_or("").to_string();
                let resolved = v["resolved"].as_bool().unwrap_or(true);
                crate::collabctl::handle(self, crate::collabctl::CollabMsg::ResolvePin { comment_id, resolved })
            }
            "edit-notes" => {
                // gõ xong mới đổi slide: bỏ chữ của slide khác
                if v["file"].as_str() == self.ed.notes_file.as_deref() {
                    self.ed.notes = text_editor::Content::with_text(v["text"].as_str().unwrap_or(""));
                    self.ed.notes_at = Some(Instant::now());
                    self.ed.notes_state.clear();
                }
                Task::none()
            }
            "edit-notes-h" => {
                let r = v["h"].as_f64().unwrap_or(0.0) as f32 / self.size.height.max(1.0);
                self.notes_ratio = r.clamp(layout::MIN_NOTES_RATIO, layout::MAX_NOTES_RATIO);
                self.prefs.set_notes_ratio(self.notes_ratio);
                self.save_prefs();
                Task::batch([self.notes_js(), self.sync()])
            }
            "edit-sel" => { self.ed.sel_label = v["label"].as_str().unwrap_or("").to_string(); Task::none() }
            "status" => { self.ed.sel_label = v["text"].as_str().unwrap_or("").to_string(); Task::none() }
            "component-saved" => {
                self.ed.comps = web::EDITOR.lock().ok().and_then(|g| g.as_ref().map(|e| e.components())).unwrap_or_default();
                self.toast("Đã lưu thành component (tab Thành phần)");
                Task::none()
            }
            "vault-sel" => {
                let id = v["id"].as_u64().or_else(|| v["id"].as_str().and_then(|s| s.parse().ok())).unwrap_or(0) as usize;
                let tag = v["tag"].as_str().unwrap_or("");
                crate::ui::vault::on_editor_selection(self, id, tag)
            }
            "tab" if v["tab"] == "ai" => self.update(Msg::EditRight(RightTab::Ai)),
            "edit-saved" => { self.ed.saved = Some((format!("✓ Đã lưu vào {}", v["file"].as_str().unwrap_or("")), Instant::now())); Task::none() }
            "edit-history" => { self.ed.undo = v["undo"].as_bool().unwrap_or(false); self.ed.redo = v["redo"].as_bool().unwrap_or(false); Task::none() }
            "toast" => { self.toast(v["text"].as_str().unwrap_or("").to_string()); Task::none() }
            "edit-changed" => { self.deck_from_editor(); Task::none() }
            "pick-image" => {
                let mode = v["for"].as_str().unwrap_or("add").to_string();
                Task::perform(async { rfd::AsyncFileDialog::new().set_title("Chọn ảnh").add_filter("Ảnh", &["png", "jpg", "jpeg", "webp", "gif", "svg"]).pick_file().await.map(|h| h.path().to_path_buf()) }, move |p| Msg::ImagePicked(mode.clone(), p))
            }
            "key" => {
                let k = v["key"].as_str().unwrap_or("").to_string();
                let mods = v["mods"].as_bool().unwrap_or(false);
                if let Some(t) = self.app_shortcut(&k, mods, self.shift) { return t }
                // không chọn gì: mũi tên / PageUp / PageDown đổi slide
                if !mods {
                    let last = self.deck.as_ref().map(|d| d.slides.len().saturating_sub(1)).unwrap_or(0);
                    match k.as_str() {
                        "ArrowDown" | "ArrowRight" | "PageDown" => return self.update(Msg::Select((self.idx + 1).min(last))),
                        "ArrowUp" | "ArrowLeft" | "PageUp" => return self.update(Msg::Select(self.idx.saturating_sub(1))),
                        _ => {}
                    }
                }
                self.key(&k, mods)
            }
            _ => Task::none(),
        }
    }

    /// edit:upload: trang gửi nội dung file dạng base64 → đổi sang mảng byte cho crate edit.
    fn rpc_args(&self, name: &str, mut args: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
        use base64::Engine;
        if name == "edit:upload" {
            if let Some(b64) = args.get(2).and_then(|v| v.as_str()).map(str::to_string) {
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) {
                    args[2] = serde_json::Value::Array(bytes.into_iter().map(serde_json::Value::from).collect());
                }
            }
        }
        args
    }

    fn ai_call(&self, name: &'static str, args: Vec<serde_json::Value>) -> Task<Msg> {
        let svc = self.ai.svc.clone();
        Task::perform(async move { svc.api(name, args).await.map_err(|e| e.to_string()) }, Msg::AiDone)
    }

    /// Gửi yêu cầu cho trợ lý (ask() của ai.js). `fresh` = tạo bộ slide mới (trang chủ).
    /// Tích hợp Hybrid Smart Routing & xác nhận khi vượt ngưỡng `aiConfirmThreshold`.
    pub(crate) fn ai_send(&mut self, text: String, fresh: bool) -> Task<Msg> {
        if text.trim().is_empty() && self.ai.files.is_empty() { return Task::none() }
        if self.ai.uploading > 0 { self.toast("Đang tải file lên, chờ một chút"); return Task::none() }
        // AiConnect.need(): chưa có tài khoản nào dùng được (và không còn cái nào đang kiểm tra) thì mở hộp kết nối
        let any = self.ai.accounts.iter().any(|a| self.ai.conn.usable(a));
        let pending = self.ai.accounts.iter().any(|a| a["status"]["pending"].as_bool().unwrap_or(false));
        if !any && !pending && !self.ai.accounts.is_empty() { return self.update(Msg::Ac(Ac::Open)) }
        let (route, est) = crate::ui::ai::preview_route(self, &text, fresh);
        let (acc_id, model_override, route_badge, route_reason) = match route {
            Some(r) => {
                let badge = r.badge(est.total);
                (r.account_id, r.model_override, badge, r.reason)
            }
            None => (self.ai.account.clone(), None, format!("~{} token", ai::router::format_count(est.total)), "Tài khoản mặc định".into()),
        };
        if est.exceeds_threshold {
            self.ai.pending_send = Some(crate::aictl::PendingSend {
                text,
                fresh,
                account_id: acc_id,
                model_override,
                route_badge,
                route_reason,
                estimate: est,
            });
            return self.sync();
        }
        self.ai_send_now(text, fresh, acc_id, model_override)
    }

    /// Nạp dữ liệu cho tab trái vừa mở.
    fn enter_left(&mut self) -> Task<Msg> {
        match self.ed.left {
            LeftTab::Langs => { crate::i18nctl::enter(self); Task::none() }
            LeftTab::Share => self.update(Msg::Share(crate::sharectl::Sh::Load)),
            _ => Task::none(),
        }
    }

    /// Nhờ trợ lý dựng bộ slide mới từ mô tả (không kèm tệp đang chọn ở trang chủ).
    pub(crate) fn ai_new_deck(&mut self, text: String) -> Task<Msg> {
        self.ai.files.clear();
        self.ai_send(text, true)
    }

    /// Các trang trợ lý sẽ làm: trang đã tích; không thì trang đang mở nếu người dùng đã tự bấm vào slide.
    pub fn ai_pages(&self) -> Vec<usize> {
        pages_for_ai(&self.multi_slides, self.page_picked, self.idx)
    }

    /// Tích hoặc bỏ tích một trang; trang đang được tự chọn vẫn tính là đã tích.
    fn toggle_page(&mut self, i: usize) {
        self.multi_slides = self.ai_pages().into_iter().collect();
        self.page_picked = false;
        if !self.multi_slides.remove(&i) { self.multi_slides.insert(i); }
    }

    fn ai_send_now(&mut self, text: String, fresh: bool, account_id: String, model_override: Option<String>) -> Task<Msg> {
        let mut args = serde_json::json!({"text": text.trim(), "accountId": account_id, "files": self.ai.files});
        if let Some(m) = model_override.filter(|s| !s.is_empty()) {
            args["model"] = serde_json::json!(m);
        }
        if fresh { args["format"] = serde_json::json!(self.format.id) }
        if !fresh && self.page == Page::Edit {
            // chưa chọn trang nào thì chỉ báo đang xem trang nào, không gửi kèm nội dung
            let pages = self.ai_pages();
            args["slide"] = serde_json::json!(pages.first().copied().unwrap_or(self.idx));
            args["pages"] = serde_json::json!(pages);
        }
        if !self.ai.picked_skills.is_empty() {
            args["skills"] = serde_json::json!(self.ai.picked_skills);
        }
        args["visionMode"] = serde_json::json!(self.prefs.ai_vision_mode());
        self.ai.files.clear();
        self.ai.picked_skills.clear();
        self.ai.input = text_editor::Content::new();
        self.ai_call(if fresh { "newDeck" } else { "send" }, vec![args])
    }

    fn ai_event(&mut self, e: ai::AiEvent) -> Task<Msg> {
        match e {
            ai::AiEvent::Ui(u) => {
                let mut follow = Vec::new();
                match &u {
                    ai::UiEvent::Running { on: true } => {
                        crate::ui::vault::reset_ai_turn(self);
                        self.collab.pending_ai_files.clear();
                    }
                    ai::UiEvent::Running { on: false } => {
                        crate::ui::vault::refresh_ai_suggestions(self);
                    }
                    _ => {}
                }
                if let Some(t) = self.ai.on_ui(&u) { self.toast(t) }
                match &u {
                    ai::UiEvent::Running { on: false } => follow.push(crate::collabctl::on_ai_turn_finished(self)),
                    ai::UiEvent::Brief { .. } => follow.push(crate::collabctl::on_local_brief_changed(self)),
                    _ => {}
                }
                Task::batch(follow)
            }
            ai::AiEvent::Changed(files) => {
                // Nếu đang chạy lượt AI (gồm cả tạo bộ mới bằng create_deck), ghi nhận file để gợi ý HTML/SVG đẹp (0 token) & đồng bộ cộng tác
                if self.ai.running {
                    if let Some(w) = self.video.waiting.as_mut() { w.made = true }
                    crate::ui::vault::scan_ai_changed(self, &files);
                    crate::collabctl::record_ai_files(self, &files);
                }
                // trợ lý đã sửa file: đọc lại bộ slide, ảnh nhỏ, khung sửa
                let Some(d) = self.deck.clone() else { return Task::none() };
                if let Ok(mut g) = web::EDITOR.lock() { if let Some(e) = g.as_mut() { let _ = e.reload(); } }
                if web::EDITOR.lock().map(|g| g.is_some()).unwrap_or(false) { self.deck_from_editor() }
                else if let Ok(nd) = deck::load(&d.root) {
                    if let Err(e) = deck::od::ensure_deck(&nd) { eprintln!("od.js: {e}") }
                    let nd = Arc::new(nd);
                    *self.current.write().unwrap() = Some(nd.clone());
                    self.thumbs = vec![None; nd.slides.len()];
                    self.start_thumbs(&nd);
                    self.idx = self.idx.min(nd.slides.len().saturating_sub(1));
                    self.multi_slides.retain(|&k| k < nd.slides.len());
                    self.deck = Some(nd);
                    if let Some(st) = self.views.get_mut(&Slot::Preview) { st.file = None; st.prefetch = None; }
                }
                // đang gõ lời đọc dở (chưa kịp tự lưu) thì giữ chữ của người dùng, không nạp lại từ file
                if self.ed.notes_at.is_none() { self.ed.notes_file = None; }
                let t = if self.page == Page::Edit { self.edit_load("") } else { Task::none() };
                Task::batch([t, self.sync()])
            }
        }
    }

    fn remote_start(&mut self) -> Task<Msg> {
        use futures::StreamExt;
        if self.remote.running() || self.remote.starting { return Task::none() }
        self.remote.starting = true;
        self.remote.error.clear();
        let mut cfg = remote::RemoteConfig { audience: self.remote.audience.clone(), ..Default::default() };
        if self.selftest.is_some() {
            // tự kiểm tra: chỉ mở trên máy này, không ra mạng LAN
            let lo = std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);
            cfg.bind = std::net::SocketAddr::new(lo, 0);
            cfg.lan_ip = Some(lo);
        }
        let s = futures::stream::once(async move { remote::RemoteServer::start(cfg).await }).flat_map(|r| match r {
            Ok((srv, rx)) => {
                let first = futures::stream::once(futures::future::ready(Msg::RemoteStarted(Ok(Srv(Arc::new(srv))))));
                let ev = futures::stream::unfold(rx, |mut rx| async move { rx.recv().await.map(|e| (Msg::RemoteEv(e), rx)) });
                first.chain(ev).boxed()
            }
            Err(e) => futures::stream::once(futures::future::ready(Msg::RemoteStarted(Err(format!("Không bật được máy chủ: {e}"))))).boxed(),
        });
        Task::run(s, |m| m)
    }

    /// Lớp phủ trên màn chiếu: QR khán giả, câu hỏi đang chiếu, kết quả câu biểu mẫu đang chiếu.
    fn overlay_json(&self) -> String {
        let r = &self.remote;
        let (x, y) = self.prefs.qr_pos();
        let qr = if r.running() {
            serde_json::json!({"mode": r.qr_mode, "svg": r.info.audience_qr_svg, "url": r.info.audience_url, "code": r.info.audience_code, "x": x, "y": y, "count": r.info.audience_count})
        } else { serde_json::json!({"mode": "hidden"}) };
        let spot = r.spotlight().map(|q| serde_json::json!({"author": q.author, "text": q.text}));
        let form = r.run().and_then(|f| f.stage_view());
        serde_json::json!({"qr": qr, "spotlight": spot, "form": form, "lang": "vi"}).to_string()
    }

    /// Trạng thái gửi cho điện thoại (snapshot() của main.js).
    pub fn snapshot(&self) -> remote::Snapshot {
        let mut s = remote::Snapshot { total: self.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0), audience_qr: self.remote.qr_mode.clone(),
            qa_open: self.remote.qa_open, reactions_on: self.remote.reactions_on, index: self.idx,
            share_all: self.remote.share_all, download: self.remote.allow_download,
            i18n_open: self.i18n.audience_open,
            i18n_langs: self.i18n.langs.iter().filter(|l| self.i18n.audience_allowed.contains(&l.lang))
                .map(|l| remote::LangOption { code: l.lang.clone(), label: l.label.clone() }).collect(),
            i18n_all_langs: self.i18n.langs.iter()
                .map(|l| remote::LangOption { code: l.lang.clone(), label: l.label.clone() }).collect(),
            copilot: (self.copilot.busy || !self.copilot.error.is_empty() || !self.copilot.clusters.is_empty()).then(|| {
                serde_json::json!({
                    "busy": self.copilot.busy,
                    "error": self.copilot.error,
                    "model": self.copilot.model,
                    "clusters": self.copilot.clusters,
                })
            }),
            ..Default::default() };
        if let Some(sh) = &self.showing {
            let v = &sh.show;
            s.index = v.index;
            s.showing = true;
            s.single = sh.single;
            s.screen = v.screen.map(|x| match x { Screen::Black => "black", Screen::White => "white", Screen::End => "end" }.to_string());
            let el = v.timer.elapsed_at(Instant::now()).as_millis() as i64;
            s.timer = if v.timer.running() { remote::Timer { running: true, started_at: remotectl::now_ms() - el, acc: 0, target_ms: v.target_s as i64 * 1000 } }
                else { remote::Timer { running: false, started_at: 0, acc: el, target_ms: v.target_s as i64 * 1000 } };
            s.step = v.step;
            s.step_total = v.step_total;
            s.draw = remote::Draw { mode: v.draw.map(|d| match d { present::Draw::Laser => "laser", present::Draw::Pen => "pen" }.to_string()), color: v.draw_color.clone() };
            s.max_reached = v.max_reached;
            s.digits = v.typed.map(|n| n.to_string()).unwrap_or_default();
        }
        if let Ok(a) = self.remote.audience.lock() { a.fill(&mut s) }
        s
    }

    /// Lệnh từ điện thoại diễn giả.
    fn remote_cmd(&mut self, name: &str, arg: &serde_json::Value) -> Task<Msg> {
        let c = match name {
            "next" => Some(Cmd::Next), "prev" => Some(Cmd::Prev), "first" => Some(Cmd::First), "last" => Some(Cmd::Last),
            "goto" => arg.as_u64().map(|n| Cmd::Goto(n as usize)),
            "black" => Some(Cmd::Black), "white" => Some(Cmd::White), "replay" => Some(Cmd::Replay), "clearInk" => Some(Cmd::ClearInk),
            "timerToggle" => Some(Cmd::TimerToggle), "timerReset" => Some(Cmd::TimerReset), "end" => Some(Cmd::End),
            _ => None,
        };
        if let Some(c) = c {
            if self.showing.is_some() { return self.show_cmd(c) }
            // chưa trình chiếu: điều hướng ở màn bộ slide
            let last = self.deck.as_ref().map(|d| d.slides.len().saturating_sub(1)).unwrap_or(0);
            let i = match c { Cmd::Next => self.idx + 1, Cmd::Prev => self.idx.saturating_sub(1), Cmd::First => 0, Cmd::Last => last, Cmd::Goto(n) => n, _ => return Task::none() };
            return self.update(Msg::Select(i.min(last)));
        }
        match name {
            "audienceQrMode" => { if let Some(m) = arg.as_str().filter(|m| ["hidden", "pill", "card"].contains(m)) { self.remote.qr_mode = m.into() } }
            "audienceQrCycle" => self.remote.cycle_qr(),
            "qaToggle" => self.remote.qa_open = !self.remote.qa_open,
            "reactionsToggle" => self.remote.reactions_on = !self.remote.reactions_on,
            "copilotRun" => return self.copilot_run(),
            "copilotCancel" => return self.copilot_cancel(),
            "copilotClear" => { self.copilot_clear(); }
            "i18nToggle" => return crate::i18nctl::handle(self, crate::i18nctl::I18nMsg::ToggleAudienceOpen),
            "i18nToggleLang" => {
                if let Some(code) = arg.as_str() {
                    return crate::i18nctl::handle(self, crate::i18nctl::I18nMsg::ToggleAudienceLang(code.to_string()));
                }
                return Task::none();
            }
            n if n.starts_with("form") => return self.form_cmd(n, arg),
            n => { self.remote.apply(n, arg); }
        }
        self.sync()
    }

    fn copilot_run(&mut self) -> Task<Msg> {
        if self.copilot.busy { return Task::none() }
        let qa_raw = self.remote.qa();
        if qa_raw.is_empty() {
            self.copilot.error = "Chưa có câu hỏi nào từ khán giả để gợi ý.".into();
            return Task::none();
        }
        let qa_in: Vec<ai::copilot::QaInput> = qa_raw.into_iter().filter(|q| !q.answered).map(|q| {
            ai::copilot::QaInput { id: q.id, author: q.author, text: q.text, slide: q.slide }
        }).collect();
        let (qa_use, unanswered_only) = if qa_in.is_empty() {
            (self.remote.qa().into_iter().map(|q| ai::copilot::QaInput { id: q.id, author: q.author, text: q.text, slide: q.slide }).collect(), false)
        } else {
            (qa_in, true)
        };
        let notes: Vec<ai::copilot::SlideNote> = self.deck.as_ref().map(|d| {
            d.slides.iter().enumerate().map(|(i, s)| ai::copilot::SlideNote {
                slide: i + 1,
                title: s.title.clone(),
                notes: s.notes.clone(),
            }).collect()
        }).unwrap_or_default();
        let cancel = ai::CancellationToken::new();
        self.copilot.busy = true;
        self.copilot.error.clear();
        self.copilot.cancel = Some(cancel.clone());
        let svc = self.ai.svc.clone();
        let preferred = self.ai.account.clone();
        Task::perform(async move {
            svc.suggest_qa((!preferred.is_empty()).then_some(preferred.as_str()), qa_use, notes, unanswered_only, cancel).await
        }, Msg::CopilotDone)
    }

    fn copilot_cancel(&mut self) -> Task<Msg> {
        if let Some(tok) = self.copilot.cancel.take() { tok.cancel() }
        self.copilot.busy = false;
        self.sync()
    }

    fn copilot_clear(&mut self) {
        if let Some(tok) = self.copilot.cancel.take() { tok.cancel() }
        self.copilot.busy = false;
        self.copilot.error.clear();
        self.copilot.model.clear();
        self.copilot.clusters.clear();
    }

    fn media_sync(&self, from: Slot, v: &serde_json::Value) -> Task<Msg> {
        let Some(s) = &self.showing else { return Task::none() };
        let (to_win, to_slot) = match from {
            Slot::Cur => (s.audience, Slot::Audience),
            Slot::Audience => (self.main, Slot::Cur),
            _ => return Task::none(),
        };
        let idx = v["idx"].as_u64().unwrap_or(0) as u32;
        let ev = v["ev"].as_str().unwrap_or("").to_string();
        let t = v["t"].as_f64().unwrap_or(0.0);
        if !matches!(ev.as_str(), "play" | "pause" | "seek") { return Task::none() }
        let js = web::call("media_sync", &[idx.into(), ev.into(), t.into()]);
        web::with(to_win, to_slot, Msg::Ignore, move |w| { let _ = w.evaluate_script(&js); })
    }

    /// Gửi trạng thái cho điện thoại khi có thay đổi.
    fn remote_tick(&mut self) {
        while let Ok(st) = self.remote.tunnel_rx.try_recv() { self.tunnel_changed(st) }
        while let Ok(st) = self.remote.relay_rx.try_recv() {
            if let (Some(room), remote::relay::HostStatus::Online) = (self.remote.room.as_mut(), &st) { room.host_online = true }
            self.remote.relay_status = Some(st);
        }
        let Some(srv) = self.remote.server.clone() else { return };
        let snap = self.snapshot();
        if self.remote.last_sent.as_ref().is_some_and(|l| remotectl::same(l, &snap)) { return }
        srv.broadcast(&snap);
        self.remote.last_sent = Some(snap);
    }

    /// Vào lại phòng đã lưu (kiểm tra phòng còn trên máy chủ, lấy QR mới).
    fn relay_rejoin(&mut self, link: remote::relay::RelayRoom) -> Task<Msg> {
        self.remote.relay_busy = true;
        Task::perform(async move {
            let r = remote::relay::get_room(&link.server, &link.id, &link.key).await?;
            let svg = remote::relay::fetch_qr(&r.qr_url).await.unwrap_or_default();
            Ok((r, svg, link))
        }, Msg::RelayJoined)
    }

    fn tunnel_changed(&mut self, st: remote::TunnelStatus) {
        if let Some(srv) = &self.remote.server {
            let base = (st.running && !st.url.is_empty()).then(|| st.url.clone());
            if base != self.remote.info.public_base { self.remote.info = srv.set_public_base(base.as_deref()) }
        }
        if self.remote.custom_url.is_empty() { self.remote.custom_url = st.custom_url.clone() }
        self.remote.tunnel_status = st;
    }

    fn start(&mut self, from: usize) -> Task<Msg> {
        if self.showing.is_some() || self.deck.is_none() { return Task::none() }
        self.menu = None;
        let total = self.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
        let ms = monitors::list();
        let target = monitors::pick(&ms, self.prefs.audience_display().as_deref(), self.prefs.swapped());
        let position = match target {
            Some(m) => {
                let k = monitors::primary_scale();
                window::Position::Specific(iced::Point::new((m.x as f32 + 40.0) / k, (m.y as f32 + 40.0) / k))
            }
            // tự kiểm tra trên màn ảo không có trình quản lý cửa sổ: đặt cạnh cửa sổ chính để chụp được cả hai
            None if self.selftest.is_some() => window::Position::Specific(iced::Point::new(self.size.width + 20.0, 0.0)),
            None => window::Position::Centered,
        };
        let size = Size::new(1280.0, 720.0);
        let (id, open) = window::open(window::Settings { size, position, decorations: false, exit_on_close_request: false, ..Default::default() });
        self.forms_show_started();
        self.showing = Some(Showing { show: Show::new(total, from, Instant::now()), audience: id, audience_size: size, audience_ready: false, typed_at: None, audience_hidden: false, single: ms.len() < 2 });
        self.ppop = None;
        Task::batch([open.then(|id| measure(id, Msg::AudienceOpened(id))), self.sync()])
    }

    fn end_show(&mut self) -> Task<Msg> {
        let Some(s) = self.showing.take() else { return Task::none() };
        self.idx = s.show.index;
        self.ppop = None;
        web::drop_slot(Slot::Audience);
        self.views.remove(&Slot::Audience);
        // đóng ở vòng sau, khi GTK đã gỡ xong webview con; rồi vào ngay trình sửa tại slide đang chiếu (endShow)
        Task::batch([Task::done(Msg::CloseAudience(s.audience)), self.sync(), Task::done(Msg::EditOpen)])
    }

    fn show_cmd(&mut self, c: Cmd) -> Task<Msg> {
        let single = monitors::list().len() < 2;
        let Some(s) = self.showing.as_mut() else { return Task::none() };
        s.single = single;
        let was_swapped = s.show.swapped;
        s.show.run(c, Instant::now());
        s.typed_at = s.show.typed.map(|_| Instant::now());
        if s.show.ended { return self.end_show() }
        let mut t = vec![];
        if s.show.swapped != was_swapped {
            let id = s.audience;
            if single {
                // một màn hình: Tab ẩn/hiện cửa sổ chiếu để xem màn người trình bày
                s.audience_hidden = !s.audience_hidden;
                if s.audience_hidden { t.push(window::minimize(id, true)); t.push(window::gain_focus(self.main)); }
                else { t.push(window::minimize(id, false)); t.push(window::set_mode(id, window::Mode::Fullscreen)); t.push(window::gain_focus(id)); }
            } else {
                self.prefs.set_swapped(!self.prefs.swapped());
                self.save_prefs();
                if let Some(m) = monitors::pick(&monitors::list(), self.prefs.audience_display().as_deref(), self.prefs.swapped()) {
                    let k = if cfg!(target_os = "windows") { self.scales.get(&id).copied().unwrap_or_else(monitors::primary_scale) } else { 1.0 };
                    t.push(window::set_mode(id, window::Mode::Windowed));
                    t.push(window::move_to(id, iced::Point::new((m.x as f32 + 40.0) / k, (m.y as f32 + 40.0) / k)));
                    t.push(window::set_mode(id, window::Mode::Fullscreen));
                }
            }
        }
        t.push(self.sync());
        t.push(self.scroll_show());
        Task::batch(t)
    }

    /// Giữ slide đang chiếu trong tầm nhìn: dải ảnh dưới đáy (ở giữa) và lưới "Tất cả slide".
    fn scroll_show(&self) -> Task<Msg> {
        use iced::widget::operation::{scroll_to, AbsoluteOffset};
        let Some(s) = &self.showing else { return Task::none() };
        let i = s.show.index as f32;
        let h = layout::STRIP_THUMB_H - 4.0;
        let w = h * self.ratio();
        let x = (18.0 + i * (w + 4.0 + 12.0) + w / 2.0 - self.size.width / 2.0).max(0.0);
        let mut t = vec![scroll_to(crate::ui::presenter::STRIP_ID, AbsoluteOffset { x: Some(x), y: None })];
        if s.show.grid {
            let (gw, rowh) = crate::ui::presenter::grid_cell(self);
            let _ = gw;
            let row = (s.show.index / 5) as f32;
            let y = (row * rowh - 80.0).max(0.0);
            t.push(scroll_to(crate::ui::presenter::GRID_ID, AbsoluteOffset { x: None, y: Some(y) }));
        }
        Task::batch(t)
    }

    /// Phím từ cửa sổ Iced hoặc từ sân khấu trong webview.
    /// Ctrl+O mở gói, Ctrl+R tải lại, Ctrl+E sửa, Ctrl+(Shift+)Enter / F5 trình chiếu, Ctrl+Shift+S đổi màn.
    fn app_shortcut(&mut self, name: &str, ctrl: bool, shift: bool) -> Option<Task<Msg>> {
        if self.guide.is_open() || self.settings_open || self.menu == Some(Menu::Theme) || self.collab.open || self.video.shown() || self.spell.open || self.skills.open || (self.vault.open && self.page != Page::Vault) || self.ai.conn.open || self.ai.pending_send.is_some() || self.share.open || self.cloud.panel || self.cloud.login.is_some() || self.mau.open || self.kho.open { return None }
        let showing = self.showing.is_some();
        let lower = name.to_lowercase();
        match (ctrl, shift, lower.as_str()) {
            (true, false, "k") if !showing && !self.home_new && !self.format_open && crate::ui::shell::is_home(self) => Some(iced::widget::operation::focus(crate::ui::shell::SEARCH_INPUT)),
            (true, false, "o") if !showing => Some(self.update(Msg::PickFolder)),
            (true, false, "r") if !showing && self.deck.is_some() => {
                let p = self.deck_path.clone().or_else(|| self.prefs.recent().first().map(|r| PathBuf::from(&r.path)))?;
                Some(self.open(p))
            }
            (true, false, "e") if !showing && self.deck.is_some() && self.page != Page::Edit => Some(self.update(Msg::EditOpen)),
            (true, true, "enter") if self.deck.is_some() && !showing => Some(self.start(0)),
            (true, false, "enter") if self.deck.is_some() && !showing && self.page != Page::Edit => Some(self.start(self.idx)),
            (false, _, "f5") if self.deck.is_some() && !showing => Some(self.start(0)),
            (true, true, "s") if showing => Some(self.show_cmd(present::Cmd::Swap)),
            (true, false, "z") if self.page == Page::Edit && !showing => Some(self.update(Msg::EditCmd("undo", serde_json::Value::Null))),
            (true, true, "z") if self.page == Page::Edit && !showing => Some(self.update(Msg::EditCmd("redo", serde_json::Value::Null))),
            _ => None,
        }
    }

    fn key(&mut self, name: &str, mods: bool) -> Task<Msg> {
        if self.guide.is_open() {
            return match self.guide {
                crate::ui::guide::GuideMode::Tour { .. } => match name {
                    "ArrowRight" => self.update(Msg::Guide(Guide::Go(1))),
                    "ArrowLeft" => self.update(Msg::Guide(Guide::Go(-1))),
                    "d" | "D" => self.update(Msg::Guide(Guide::ToggleDeep)),
                    "Escape" => self.update(Msg::Guide(Guide::Close)),
                    _ => Task::none(),
                },
                _ => match name {
                    "Escape" => self.update(Msg::Guide(Guide::Close)),
                    _ => Task::none(),
                },
            };
        }
        if name == "Escape" && self.ai.conn.open { return self.update(Msg::Ac(Ac::Close)) }
        if name == "Escape" && self.settings_open { self.settings_open = false; return self.sync() }
        if name == "Escape" && self.collab.open { return crate::collabctl::handle(self, crate::collabctl::CollabMsg::Close) }
        if name == "Escape" && self.vault.open && self.page != Page::Vault { return crate::ui::vault::update(self, crate::ui::vault::VaultMsg::Close) }
        if name == "Escape" && self.spell.open { return crate::ui::diff_review::update(self, crate::ui::diff_review::SpellMsg::Close) }
        if name == "Escape" && self.skills.open { return crate::ui::skills::update(self, crate::ui::skills::SkillMsg::Close) }
        if name == "Escape" && self.video.shown() { return crate::videoctl::handle(self, crate::videoctl::VideoMsg::Close) }
        if name == "Escape" && self.ai.pending_send.is_some() { return self.update(Msg::AiCancelSend) }
        if name == "Escape" && self.share.open { return self.update(Msg::Share(crate::sharectl::Sh::Close)) }
        if name == "Escape" && self.mau.open { return self.update(Msg::Mau(crate::mauctl::Mau::Close)) }
        if name == "Escape" && self.kho.open { return self.update(Msg::Kho(crate::khoctl::Kho::Close)) }
        if name == "Escape" && self.cloud.login.is_some() { return self.update(Msg::Cloud(crate::cloudctl::Cl::LoginClose)) }
        if name == "Escape" && self.cloud.panel { return self.update(Msg::Cloud(crate::cloudctl::Cl::PanelClose)) }
        if name == "Escape" && self.home_new { self.home_new = false; return Task::none() }
        if name == "Escape" && self.format_open { self.format_open = false; return Task::none() }
        if name == "Escape" && self.ai.more { self.ai.more = false; return Task::none() }
        if name == "Escape" && self.menu.is_some() { self.menu = None; return self.sync() }
        if self.showing.is_some() {
            if name == "Escape" && self.ppop.is_some() { self.ppop = None; return self.sync() }
            if !mods && (name == "q" || name == "Q") { self.remote.cycle_qr(); return self.sync() }
            return match present::key_cmd(name, mods) { Some(c) => self.show_cmd(c), None => Task::none() };
        }
        if mods || self.page != Page::Deck { return Task::none() }
        let Some(d) = &self.deck else { return Task::none() };
        let last = d.slides.len().saturating_sub(1);
        match name {
            "ArrowDown" | "ArrowRight" | "PageDown" => self.update(Msg::Select((self.idx + 1).min(last))),
            "ArrowUp" | "ArrowLeft" | "PageUp" => self.update(Msg::Select(self.idx.saturating_sub(1))),
            "Home" => self.update(Msg::Select(0)),
            "End" => self.update(Msg::Select(last)),
            "Enter" => self.start(self.idx),
            "F5" => self.start(0),
            _ => Task::none(),
        }
    }

    fn stage_msg(&mut self, slot: Slot, s: &str) -> Task<Msg> {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(s) else { return Task::none() };
        if slot == Slot::Edit { return self.edit_msg(&v) }
        match v["kind"].as_str() {
            Some("jserr") => {
                crate::diag::log("JSERR", &format!("slot={slot:?} msg={} src={} line={}", v["msg"].as_str().unwrap_or(""), v["src"].as_str().unwrap_or(""), v["line"].as_u64().unwrap_or(0)));
                Task::none()
            }
            Some("stage-ready") => {
                crate::diag::log("WEB", &format!("stage-ready slot={slot:?}"));
                let st = self.views.entry(slot).or_default();
                *st = ViewSt { ready: true, rect: st.rect, visible: st.visible, ..Default::default() };
                if slot == Slot::Preview {
                    return Task::batch([
                        web::sync_theme(self.main, crate::ui::style::pal(), None, Msg::Ignore),
                        self.sync(),
                    ]);
                }
                self.sync()
            }
            Some("shown") => {
                crate::diag::log("WEB", &format!("shown slot={slot:?} file={} ms={}", v["file"].as_str().unwrap_or(""), v["ms"].as_f64().unwrap_or(0.0)));
                Task::none()
            }
            Some("key") => self.key(v["key"].as_str().unwrap_or(""), v["mods"].as_bool().unwrap_or(false)),
            Some("steps") if slot == Slot::Audience => self.show_cmd(Cmd::StepTotal(v["n"].as_u64().unwrap_or(0) as u32)),
            Some("nav") if slot == Slot::Audience || slot == Slot::Cur => self.show_cmd(if v["delta"].as_f64().unwrap_or(1.0) < 0.0 { Cmd::Prev } else { Cmd::Next }),
            Some("click") => match slot {
                Slot::Audience => self.show_cmd(if v["button"].as_u64() == Some(2) { Cmd::Prev } else { Cmd::Next }),
                Slot::Cur if self.showing.as_ref().is_some_and(|s| s.show.draw.is_none()) && v["button"].as_u64() == Some(0) => self.show_cmd(Cmd::Next),
                _ => Task::none(),
            },
            Some("dblclick") if slot == Slot::Preview => self.start(self.idx),
            Some("draw") if slot == Slot::Cur => {
                // nét vẽ của diễn giả → màn chiếu + điện thoại (không gửi lại cho chính màn người trình bày)
                let ev = v["ev"].clone();
                if let Some(srv) = &self.remote.server { srv.broadcast_draw(ev.clone()) }
                match &self.showing {
                    Some(s) => { let js = web::call("draw", &[ev.to_string().into()]); web::with(s.audience, Slot::Audience, Msg::Ignore, move |w| { let _ = w.evaluate_script(&js); }) }
                    None => Task::none(),
                }
            }
            Some("goto") if slot == Slot::Audience || slot == Slot::Cur => match v["slide"].as_u64() {
                Some(n) if n >= 1 => self.show_cmd(Cmd::Goto(n as usize - 1)),
                _ => Task::none(),
            },
            Some("slide-state") => self.slide_state(slot, &v),
            Some("slide-event") => self.slide_event(slot, &v),
            Some("slide-input") => self.slide_input(slot, &v),
            Some("media-sync") => self.media_sync(slot, &v),
            Some("qrpos") => { self.prefs.set_qr_pos(v["x"].as_f64().unwrap_or(0.92), v["y"].as_f64().unwrap_or(0.88)); self.save_prefs(); self.sync() }
            Some("qrmode") => { if let Some(m) = v["mode"].as_str().filter(|m| ["hidden", "pill", "card"].contains(m)) { self.remote.qr_mode = m.into() } self.sync() }
            _ => Task::none(),
        }
    }

    pub fn update(&mut self, m: Msg) -> Task<Msg> {
        match m {
            Msg::MainOpened(sz) => {
                crate::diag::log("WIN", &format!("MainOpened id={:?} init=({:.0},{:.0}) size=({:.0},{:.0}) scale={:?}", self.main, sz.width, sz.height, self.size.width, self.size.height, self.scales.get(&self.main)));
                self.main_ready = true;
                self.sync()
            }
            Msg::Scale(id, k, size) => {
                crate::diag::log("WIN", &format!("Scale id={id:?} k={k} size=({:.0},{:.0})", size.width, size.height));
                self.scales.insert(id, k);
                if id == self.main { self.size = size } else if let Some(s) = self.showing.as_mut().filter(|s| s.audience == id) { s.audience_size = size }
                self.sync()
            }
            Msg::Resized(id, size) if id == self.main => {
                crate::diag::log("WIN", &format!("Resized main size=({:.0},{:.0})", size.width, size.height));
                if size.width < 1.0 || size.height < 1.0 { return Task::none() }
                self.size = size;
                self.sync()
            }
            Msg::Resized(id, size) => {
                crate::diag::log("WIN", &format!("Resized other id={id:?} size=({:.0},{:.0})", size.width, size.height));
                if size.width < 1.0 || size.height < 1.0 { return Task::none() }
                if let Some(s) = self.showing.as_mut().filter(|s| s.audience == id) { s.audience_size = size; }
                self.sync()
            }
            Msg::AudienceOpened(id) => {
                let Some(s) = self.showing.as_mut().filter(|s| s.audience == id) else { return Task::none() };
                s.audience_ready = true;
                crate::diag::log("WIN", &format!("AudienceOpened id={id:?} size=({:.0},{:.0})", s.audience_size.width, s.audience_size.height));
                // màn ảo khi tự kiểm tra không có trình quản lý cửa sổ: toàn màn hình sẽ kéo cửa sổ về góc
                let full = if self.selftest.is_some() { Task::none() } else { window::set_mode(id, window::Mode::Fullscreen) };
                Task::batch([full, window::gain_focus(id), self.sync()])
            }
            Msg::Win(w) => match w {
                WinAct::Drag => window::drag(self.main),
                WinAct::Max => window::toggle_maximize(self.main),
                WinAct::Min => window::minimize(self.main, true),
                WinAct::Resize(d) => window::drag_resize(self.main, d),
                // đang trình chiếu: nút đóng kết thúc buổi chiếu; còn lại: thoát app
                WinAct::Close => if self.showing.is_some() { self.end_show() } else { self.update(Msg::CloseRequested(self.main)) },
            },
            Msg::CloseRequested(id) if id == self.main => {
                if let Some(c) = self.export_cancel.take() { c.cancel(); }
                if let Some(c) = self.thumb_cancel.take() { c.cancel(); }
                self.video.svc.cancel_all();
                let rep = capture::kill_active_browsers();
                if rep.killed_pids > 0 || rep.removed_dirs > 0 {
                    crate::diag::log("CAP", &format!("exit cleanup killed={} dirs={}", rep.killed_pids, rep.removed_dirs));
                }
                self.forms_flush(); self.save_runs(true); web::drop_all(); iced::exit()
            }
            Msg::CloseRequested(id) => if self.showing.as_ref().is_some_and(|s| s.audience == id) { self.end_show() } else { window::close(id) },
            Msg::CloseAudience(id) => window::close(id),
            Msg::Closed(id) => { crate::diag::log("WIN", &format!("Closed id={id:?}")); Task::none() }
            Msg::Ignore => Task::none(),
            Msg::Tick => self.tick(),
            Msg::Key(k, mods) => match key_name(&k) {
                Some(n) => {
                    // phím tắt của menu ứng dụng (buildMenu trong main.js)
                    let ctrl = mods.control() || mods.logo();
                    if let Some(t) = self.app_shortcut(&n, ctrl, mods.shift()) { return t }
                    self.key(&n, mods.control() || mods.alt() || mods.logo())
                }
                None => Task::none(),
            },
            Msg::Dropped(p) | Msg::Open(p) => self.open(p),
            Msg::Page(p) => {
                if p == Page::Deck && self.deck.is_none() { return Task::none() }
                crate::diag::log("PAGE", &format!("{:?} -> {p:?}", self.page));
                if self.page == Page::Edit { self.save_notes() }
                // ô tìm dùng chung cho Trang chủ và Slides; sang trang khác thì xoá
                let decks = |x: Page| matches!(x, Page::Start | Page::Slides);
                if !(decks(self.page) && decks(p)) { self.home_search.clear() }
                self.page = p; self.menu = None; self.confirm_remove = None;
                if p != Page::Deck { self.refresh_library() }
                if p == Page::Data { let _ = self.data_update(crate::formsctl::DEd::Refresh); }
                if p == Page::Cloud { return Task::batch([self.cloud_enter(), self.sync()]) }
                // rời màn sửa khi đang ở thẻ chỉ có trong màn sửa: màn xem về thẻ Slide
                if p == Page::Deck && !matches!(self.ed.left, LeftTab::Slides | LeftTab::Share) { return self.update(Msg::EditLeft(LeftTab::Slides)) }
                self.sync()
            }
            Msg::Menu(m) => { self.menu = if self.menu == m { None } else { m }; self.sync() }
            Msg::ToggleSide => { self.side = !self.side; self.prefs.set_bool("noSide", !self.side); self.save_prefs(); self.sync() }
            Msg::PickFolder => { self.menu = None; Task::batch([self.sync(), Task::perform(async { rfd::AsyncFileDialog::new().set_title("Mở thư mục bộ slide").pick_folder().await.map(|h| h.path().to_path_buf()) }, Msg::Picked)]) }
            Msg::PickFile => { self.menu = None; Task::batch([self.sync(), Task::perform(async {
                rfd::AsyncFileDialog::new().set_title("Mở bộ slide").add_filter("Bộ slide (.html, .zip, .hpdeck, .pptx, .ppt, .odp)", &["html", "htm", "zip", "hpdeck", "pptx", "ppt", "odp"]).pick_file().await.map(|h| h.path().to_path_buf())
            }, Msg::Picked)]) }
            Msg::Picked(Some(p)) => self.open(p),
            Msg::Picked(None) => Task::none(),
            Msg::SaveImportedDeck => {
                let Some(d) = self.deck.clone() else { return Task::none() };
                let slug_raw: String = d.title.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
                let slug = slug_raw.trim_matches('-').to_string();
                let base = if slug.is_empty() { "imported-deck".to_string() } else { slug.chars().take(48).collect() };
                let mut dest = self.dirs.decks.join(&base);
                let mut n = 2usize;
                while dest.exists() {
                    dest = self.dirs.decks.join(format!("{base}-{n}"));
                    n += 1;
                }
                match deck::import_html::copy_dir_clean(&d.root, &dest) {
                    Ok(()) => {
                        let _ = std::fs::remove_file(dest.join(deck::import_html::IMPORT_META_FILE));
                        self.toast(format!("Đã lưu thành bộ OpenDeck: {}", dest.file_name().unwrap_or_default().to_string_lossy()));
                        self.open(dest)
                    }
                    Err(e) => {
                        self.toast(format!("Không lưu được bộ slide: {e}"));
                        Task::none()
                    }
                }
            }
            Msg::ImportFontsDone(root, res) => {
                self.import_fonts_busy = false;
                if let Some(mut meta) = deck::import_html::read_import_meta(&root) {
                    match &res {
                        Ok((n, _)) if *n > 0 => {
                            meta.fonts_status = "offline".into();
                            let _ = deck::import_html::write_import_meta(&root, &meta);
                            if self.deck.as_ref().is_some_and(|d| d.root == root) {
                                self.import_meta = Some(meta);
                                self.toast(format!("Đã tải offline {n} Google Font vào assets/fonts/"));
                                self.reset_views();
                                return self.sync();
                            }
                        }
                        _ => {
                            meta.fonts_status = "online_fallback".into();
                            let _ = deck::import_html::write_import_meta(&root, &meta);
                            if self.deck.as_ref().is_some_and(|d| d.root == root) {
                                self.import_meta = Some(meta);
                            }
                        }
                    }
                }
                Task::none()
            }
            Msg::RunImportHeadless => {
                let (Some(d), Some(meta)) = (self.deck.clone(), self.import_meta.clone()) else { return Task::none() };
                if self.import_headless_busy { return Task::none() }
                let src = PathBuf::from(&meta.source_path);
                if !src.is_file() {
                    self.toast("Không tìm thấy file nguồn gốc để dựng lại bằng trình duyệt.");
                    return Task::none();
                }
                let root = d.root.clone();
                let root_ret = d.root.clone();
                self.import_headless_busy = true;
                self.toast("Đang dựng lại slide bằng trình duyệt ẩn…");
                Task::perform(
                    async move { ai::import_headless::import_headless(&src, &root).await },
                    move |r| Msg::ImportHeadlessDone(root_ret, r),
                )
            }
            Msg::ImportHeadlessDone(root, res) => {
                self.import_headless_busy = false;
                match res {
                    Ok(count) => {
                        self.toast(format!("Đã dựng lại {count} slide bằng trình duyệt ẩn."));
                        if self.deck.as_ref().is_some_and(|d| d.root == root) {
                            return self.open(root);
                        }
                    }
                    Err(e) => self.toast(format!("Không dựng lại được: {e}")),
                }
                Task::none()
            }
            Msg::AiNormalizeSlide => {
                if self.deck.is_none() { return Task::none() }
                self.page = Page::Edit;
                self.ed.right = RightTab::Ai;
                let prompt = "Chuẩn hoá sâu cấu trúc HTML của slide hiện tại sang chuẩn .stage gọn sạch của OpenDeck (tối ưu lớp CSS và cấu trúc khối chữ để sửa kéo-thả & đa ngôn ngữ tốt hơn), GIỮ NGUYÊN 100% nội dung, màu sắc, font chữ và phong cách trình chiếu gốc.".to_string();
                self.ai_send(prompt, false)
            }
            Msg::AskRemove(p) => { self.confirm_remove = p; Task::none() }
            Msg::Remove(p) => {
                self.confirm_remove = None;
                let own = self.library.iter().find(|d| d.path == p).map(|d| d.own).unwrap_or(false);
                if own {
                    match library::trash(&self.dirs.decks, &p) { Ok(true) => self.toast("Đã chuyển vào thùng rác"), _ => self.toast("Không chuyển được vào thùng rác") }
                } else { self.toast("Đã bỏ khỏi danh sách") }
                self.prefs.forget_recent(&p);
                self.save_prefs();
                self.refresh_library();
                Task::none()
            }
            Msg::SpecToggle => { self.spec_open = !self.spec_open; Task::none() }
            Msg::HomeNew => { self.home_new = !self.home_new; Task::none() }
            Msg::HomeGo(m) => { self.home_new = false; self.update(*m) }
            Msg::HomeClone(m) => {
                self.home_new = false;
                self.clone_mode = Some(m);
                self.format_open = false;
                self.ai.home_err = None;
                let go = if self.page == Page::Start { Task::none() } else { self.update(Msg::Page(Page::Start)) };
                go.chain(iced::widget::operation::focus(crate::ui::start::AI_INPUT))
            }
            Msg::HomeSearch(s) => { self.home_search = s; Task::none() }
            Msg::HomeSearchGo => {
                // Enter: mở kết quả đầu tiên
                if self.page == Page::Videos || self.home_search.trim().is_empty() { return Task::none() }
                let first = crate::ui::start::found(self).into_iter().find(|d| !d.missing).map(|d| d.path.clone());
                match first { Some(p) => self.open(p), None => Task::none() }
            }
            Msg::HomeFilter(f) => { self.home_filter = f; Task::none() }
            Msg::AiEdit(a) => { self.ai_text.perform(a); Task::none() }
            Msg::AiAttach => Task::perform(async {
                rfd::AsyncFileDialog::new().set_title("Đính kèm").add_filter("Tài liệu, ảnh", &["pdf", "docx", "pptx", "xlsx", "txt", "md", "csv", "png", "jpg", "jpeg", "webp", "gif"])
                    .pick_files().await.map(|v| v.into_iter().map(|h| h.path().to_path_buf()).collect()).unwrap_or_default()
            }, Msg::AiAttached),
            Msg::AiAttached(v) => { for p in v { if !self.ai_files.contains(&p) { self.ai_files.push(p) } } Task::none() }
            Msg::AiUnattach(i) => { if i < self.ai_files.len() { self.ai_files.remove(i); } Task::none() }
            Msg::Format(id) => {
                if let Some(f) = deck::format::find(id) { self.format = f; self.format_on = true }
                self.format_open = false;
                self.ai.home_err = None;
                // mẫu đang chọn không có ở khổ mới thì bỏ chọn
                if self.maket.sel.as_ref().is_some_and(|s| !self.maket_list().iter().any(|u| u.id() == s)) { self.maket.sel = None }
                Task::none()
            }
            Msg::FormatClear => { let t = self.update(Msg::Format(deck::format::default().id)); self.format_on = false; t }
            Msg::FormatMenu(on) => { self.format_open = on; Task::none() }
            Msg::ChangeFormat(id) => {
                self.menu = None;
                let Some(f) = deck::format::find(id) else { return Task::none() };
                if self.deck.as_ref().and_then(|d| d.format()).map(|x| x.id) == Some(f.id) { self.toast(format!("Bộ này đã là khổ {}", f.name)); return Task::none() }
                self.ed.right = RightTab::Ai;
                let t = format!("Đổi cả bộ này sang khổ {} ({}×{}px): đổi khổ rồi dàn lại bố cục từng trang cho hợp khổ mới, giữ nguyên nội dung và màu. Nội dung quá dài cho khổ mới thì rút gọn hoặc tách thêm trang.", f.name, f.w, f.h);
                self.ai_send(t, false)
            }
            Msg::NewBlank(id) => {
                let Some(f) = deck::format::find(id) else { return Task::none() };
                match ai::prompt::new_deck_dir_in(&self.dirs.decks, f.name, f) {
                    Ok(dir) => self.update(Msg::Open(dir)),
                    Err(e) => { self.toast(format!("Không tạo được: {e}")); Task::none() }
                }
            }
            Msg::CloneMode(m) => { self.clone_mode = if self.clone_mode == m { None } else { m }; self.ai.home_err = None; Task::none() }
            Msg::AiGo if self.gm.selected => self.update(Msg::Gm(Gm::Generate)),
            Msg::AiGo => {
                self.video.waiting = None;
                self.ai.home_err = None;
                if self.maket_on() { return self.maket_go() }
                let mut t = self.ai_text.text();
                if t.trim().is_empty() && self.ai_files.is_empty() { return Task::none() }
                if let Some(m) = self.clone_mode {
                    match m.prompt(&t, &self.ai_files) {
                        Ok(p) => t = p,
                        Err(e) => { self.ai.home_err = Some(e); return Task::none() }
                    }
                }
                self.clone_mode = None;
                self.ai.files = self.ai_files.iter().filter_map(|p| {
                    let name = p.file_name()?.to_string_lossy().into_owned();
                    let b = std::fs::read(p).ok()?;
                    self.ai.svc.attach(&name, &b).ok().map(|i| serde_json::to_value(i).unwrap_or_default())
                }).collect();
                self.ai_files.clear();
                self.ai_text = text_editor::Content::new();
                self.ai_send(t, true)
            }
            Msg::VideoSave(dir, title) => {
                let name = format!("{}.mp4", title.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c }).collect::<String>());
                Task::perform(async move {
                    let f = rfd::AsyncFileDialog::new().set_title("Lưu video").set_file_name(name).add_filter("Video", &["mp4"]);
                    let f = match dirs_next_download() { Some(d) => f.set_directory(d), None => f };
                    f.save_file().await.map(|h| h.path().to_path_buf())
                }, move |p| Msg::VideoSaveTo(dir.clone(), p))
            }
            Msg::VideoSaveTo(_, None) => Task::none(),
            Msg::VideoSaveTo(dir, Some(to)) => {
                match std::fs::copy(dir.join("video.mp4"), &to) { Ok(_) => self.toast(format!("Đã lưu {}", to.display())), Err(e) => self.toast(format!("Không lưu được: {e}")) }
                Task::none()
            }
            Msg::VideoRemove(dir) => {
                if self.confirm_video.as_ref() != Some(&dir) { self.confirm_video = Some(dir); return Task::none() }
                self.confirm_video = None;
                // chuyển vào thùng rác của thư viện (không xoá hẳn)
                match library::trash(&self.dirs.videos(), &dir) {
                    Ok(_) => { self.videos = library::videos(&self.dirs.videos()); self.toast("Đã xoá video") }
                    Err(e) => self.toast(format!("Không xoá được: {e}")),
                }
                Task::none()
            }
            Msg::VideoOpen(p) => { if let Err(e) = open::that_detached(&p) { self.toast(format!("Không mở được: {e}")) } Task::none() }
            Msg::DrawColor(c) => { if let Some(s) = self.showing.as_mut() { s.show.draw_color = c } self.sync() }
            Msg::Toast(t) => { self.toast(t); Task::none() }
            Msg::WebPhone(on) => { if on == self.web_phone { return Task::none() } self.web_phone = on; self.rebuild_views() }
            Msg::WebOpen => {
                let Some(d) = self.deck.clone() else { return Task::none() };
                let out = self.dirs.cache.join("xem-trang").join(format!("{}.html", std::process::id()));
                Task::perform(async move {
                    tokio::task::spawn_blocking(move || -> Result<std::path::PathBuf, String> {
                        if let Some(p) = out.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())? }
                        export::web_html(&d, &out, &|| false, false).map_err(|e| e.to_string())?;
                        Ok(out)
                    }).await.map_err(|e| e.to_string())?
                }, |r| match r {
                    Ok(p) => { let _ = open::that_detached(&p); Msg::Ignore }
                    Err(e) => Msg::Toast(format!("Không mở được trang: {e}")),
                })
            }
            Msg::Video(vm) => crate::videoctl::handle(self, vm),
            Msg::I18n(im) => crate::i18nctl::handle(self, im),
            Msg::Spell(sm) => crate::ui::diff_review::update(self, sm),
            Msg::Skill(km) => crate::ui::skills::update(self, km),
            Msg::Vault(vm) => crate::ui::vault::update(self, vm),
            Msg::Collab(cm) => crate::collabctl::handle(self, cm),
            Msg::SettingsOpen(on) => { self.settings_open = on; self.menu = None; self.sync() }
            Msg::SetTheme(t) => {
                crate::ui::style::set_theme(t);
                self.prefs.set_ui_theme(t.id());
                self.save_prefs();
                let p = crate::ui::style::pal();
                let rw = layout::edit_right_w(self.size.width, self.edit_right_ratio);
                let mut tasks = vec![web::sync_theme(self.main, p, Some(rw), Msg::Ignore)];
                if self.menu == Some(Menu::Theme) && self.deck.is_some() && matches!(self.page, Page::Deck | Page::Edit) {
                    self.menu = None;
                    tasks.push(self.sync());
                }
                Task::batch(tasks)
            }
            Msg::SetRailSide(r) => { self.rail_right = r; self.prefs.set_rail_right(r); self.save_prefs(); self.sync() }
            Msg::RailToggle => {
                let w = if self.rail_w >= layout::RAIL_LABEL_THRESHOLD { self.rail_open_w = self.rail_w; layout::RAIL_MIN } else { self.rail_open_w };
                self.update(Msg::SetRailWidth(w))
            }
            Msg::SetRailWidth(w) => {
                let w = w.clamp(layout::RAIL_MIN, layout::RAIL_MAX);
                self.rail_w = w;
                self.prefs.set_rail_width(w);
                self.save_prefs();
                self.sync()
            }
            Msg::OpenLog => {
                if let Some(p) = crate::diag::log_path() { let _ = open::that(p); }
                Task::none()
            }
            Msg::CleanupProcesses => {
                if self.cleanup_busy { return Task::none(); }
                self.cleanup_busy = true;
                self.cleanup_note = "Đang kiểm tra và dọn tiến trình nền…".into();
                Task::perform(
                    async { tokio::task::spawn_blocking(|| capture::cleanup_orphaned_browsers(true)).await.unwrap_or_default() },
                    |report| Msg::CleanupDone { manual: true, report },
                )
            }
            Msg::CleanupDone { manual, report } => {
                if manual || report.killed_pids > 0 || report.removed_dirs > 0 {
                    crate::diag::log("CAP", &format!("cleanup manual={manual} killed={} dirs={}", report.killed_pids, report.removed_dirs));
                }
                if manual {
                    self.cleanup_busy = false;
                    let note = if report.killed_pids > 0 || report.removed_dirs > 0 {
                        format!("Đã tắt {} tiến trình nền và xoá {} thư mục tạm.", report.killed_pids, report.removed_dirs)
                    } else {
                        "Không có tiến trình lỗi nào đang chạy ngầm.".into()
                    };
                    self.cleanup_note = note.clone();
                    self.toast(note);
                }
                Task::none()
            }
            Msg::PickTemplateBrand(id) => { self.selected_brand_kit = id; Task::none() }
            Msg::CreateFromTemplate(tpl_id) => {
                let palette = self.selected_brand_kit.as_deref().and_then(|kid| {
                    self.vault.installed_kits.iter().find(|k| k.manifest.id == kid).map(|k| {
                        let fallback = deck::templates::TEMPLATES
                            .iter()
                            .find(|t| t.id == tpl_id)
                            .map(|t| t.accent_hex)
                            .unwrap_or("#d35230");
                        deck::templates::palette_from_brand(&k.manifest.colors, &k.manifest.fonts, fallback)
                    })
                });
                match deck::templates::create_deck_from_template(&self.dirs.decks, tpl_id, None, palette) {
                    Ok(dir) => {
                        self.toast("Đã tạo bộ slide từ mẫu chuẩn (0 token)!");
                        self.update(Msg::Open(dir))
                    }
                    Err(e) => {
                        self.toast(format!("Không tạo được từ mẫu: {e}"));
                        Task::none()
                    }
                }
            }
            Msg::Select(i) => {
                let last = self.deck.as_ref().map(|d| d.slides.len().saturating_sub(1)).unwrap_or(0);
                let target = i.min(last);
                if self.shift {
                    let anc = self.select_anchor.unwrap_or(self.idx).min(last);
                    let (lo, hi) = if anc <= target { (anc, target) } else { (target, anc) };
                    for k in lo..=hi {
                        self.multi_slides.insert(k);
                    }
                    self.select_anchor = Some(anc);
                } else if self.ctrl {
                    self.toggle_page(target);
                    self.select_anchor = Some(target);
                } else {
                    self.multi_slides.clear();
                    self.page_picked = true;
                    self.select_anchor = Some(target);
                }
                self.idx = target;
                if self.page == Page::Edit { return Task::batch([self.edit_load(""), self.sync()]) }
                self.sync()
            }
            Msg::ToggleMultiSlide(i) => {
                let last = self.deck.as_ref().map(|d| d.slides.len().saturating_sub(1)).unwrap_or(0);
                let target = i.min(last);
                self.toggle_page(target);
                self.select_anchor = Some(target);
                Task::none()
            }
            Msg::SelectAllMultiSlides => {
                let n = self.deck.as_ref().map(|d| d.slides.len()).unwrap_or(0);
                self.multi_slides = (0..n).collect();
                Task::none()
            }
            Msg::ClearMultiSlides => {
                self.multi_slides.clear();
                self.page_picked = false;
                Task::none()
            }
            Msg::ToggleAiPagePicker => {
                self.ai_page_picker = !self.ai_page_picker;
                self.ai.more = false;
                Task::none()
            }
            Msg::SplitStart(kind) => { self.drag_split = Some(kind); self.sync() }
            Msg::SplitHover(kind) => { self.hover_split = kind; Task::none() }
            Msg::CursorMove(pt) => {
                if let Some(kind) = self.drag_split {
                    let (w, h) = (self.size.width.max(1.0), self.size.height.max(1.0));
                    match kind {
                        DragSplit::Rail => {
                            let raw = if self.rail_right { w - pt.x } else { pt.x };
                            self.rail_w = raw.clamp(layout::RAIL_MIN, layout::RAIL_MAX);
                        }
                        DragSplit::EditLeft => {
                            self.edit_left_ratio = ((pt.x - layout::EDIT_RAIL) / w).clamp(layout::MIN_EDIT_LEFT_RATIO, layout::MAX_EDIT_LEFT_RATIO);
                        }
                        DragSplit::EditRight => {
                            self.edit_right_ratio = ((w - pt.x) / w).clamp(layout::MIN_EDIT_RIGHT_RATIO, layout::MAX_EDIT_RIGHT_RATIO);
                        }
                        DragSplit::Notes => {
                            let bottom_pad = if self.page == Page::Edit { layout::EDIT_STATUS } else { 0.0 };
                            self.notes_ratio = ((h - bottom_pad - pt.y) / h).clamp(layout::MIN_NOTES_RATIO, layout::MAX_NOTES_RATIO);
                        }
                    }
                }
                Task::none()
            }
            Msg::MouseDown(id) => {
                if id == self.main && !self.views.is_empty() {
                    return web::focus_host(self.main, Msg::Ignore);
                }
                Task::none()
            }
            Msg::MouseUp => {
                if self.drag_split.take().is_some() {
                    self.prefs.set_rail_width(self.rail_w);
                    self.prefs.set_edit_left_ratio(self.edit_left_ratio);
                    self.prefs.set_edit_right_ratio(self.edit_right_ratio);
                    self.prefs.set_notes_ratio(self.notes_ratio);
                    self.save_prefs();
                    return self.sync();
                }
                Task::none()
            }
            Msg::Start(i) => self.start(i),
            Msg::Show(c) => self.show_cmd(c),
            Msg::PPop(p) => {
                self.ppop = if self.ppop == p { None } else { p };
                let start = if self.ppop == Some(PPop::Remote) { self.remote_start() } else { Task::none() };
                Task::batch([start, self.sync()])
            }
            Msg::TimerCustom(s) => { self.timer_custom = s.chars().filter(|c| c.is_ascii_digit()).take(3).collect(); Task::none() }
            Msg::TimerCustomSet => {
                let m: u64 = self.timer_custom.parse().unwrap_or(0);
                self.ppop = None;
                Task::batch([self.show_cmd(Cmd::TimerTarget(m * 60)), self.sync()])
            }
            Msg::NotesSize(d) => { self.notes_size = (self.notes_size + d).clamp(14.0, 48.0); self.prefs.set_notes_size(self.notes_size); self.save_prefs(); Task::none() }
            Msg::Export(k) => {
                self.menu = None;
                if self.export.as_ref().is_some_and(|x| x.state == XState::Running) { return self.sync() }
                let Some(d) = self.deck.clone() else { return self.sync() };
                self.export = Some(ExportPanel { kind: k, text: "Chọn nơi lưu…".into(), part: Some(0.0), state: XState::Running, shown_at: Instant::now() });
                let name = export::file_name(&d, k);
                let dir = directories::UserDirs::new().and_then(|u| u.download_dir().map(|p| p.to_path_buf()));
                let ext = k.ext_for(d.slides.len());
                Task::batch([self.sync(), Task::perform(async move {
                    let mut f = rfd::AsyncFileDialog::new().set_title("Xuất ra file").set_file_name(name).add_filter(ext.to_uppercase(), &[ext]);
                    if let Some(d) = dir { f = f.set_directory(d) }
                    f.save_file().await.map(|h| h.path().to_path_buf())
                }, move |p| Msg::ExportTo(k, p))])
            }
            Msg::ExportTo(_, None) => { self.export = None; Task::none() }
            Msg::ExportTo(k, Some(p)) => {
                let Some(d) = self.deck.clone() else { self.export = None; return Task::none() };
                let total = d.slides.len();
                self.export = Some(ExportPanel { kind: k, text: format!("Đang xuất {}…  0/{total} slide", kind_name(k)), part: Some(0.0), state: XState::Running, shown_at: Instant::now() });
                self.export_cancel = Some(jobs::export(k, d, p, self.jobs_tx.clone()));
                Task::none()
            }
            Msg::ExportStop => { if let Some(c) = &self.export_cancel { c.cancel() } else { self.export = None } Task::none() }
            Msg::ExportClose => { self.export = None; Task::none() }
            Msg::ExportShow(p) => {
                let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or(p);
                if let Err(e) = open::that_detached(&dir) { self.toast(format!("Không mở được thư mục: {e}")) }
                Task::none()
            }
            Msg::Mods { shift, ctrl } => { self.shift = shift; self.ctrl = ctrl; Task::none() }
            Msg::AiEv(Ai(e)) => self.ai_event(e),
            Msg::AiAccounts(v) => {
                let list = v["list"].as_array().cloned().unwrap_or_default();
                let want = self.prefs.ai_account();
                self.ai.set_accounts(list, want);
                // lần đầu đọc nhanh, rồi đọc đủ (kiểm tra đăng nhập)
                if v["quick"].as_bool() != Some(false) && !v.get("full").is_some() {
                    let svc = self.ai.svc.clone();
                    return Task::perform(async move { let mut v = svc.accounts_view(false).await; v["full"] = serde_json::json!(true); v }, Msg::AiAccounts);
                }
                // mở app (AiConnect.boot): chưa nối AI nào thì hiện hộp kết nối; nối rồi thì hỏi thử (6 giờ một lần)
                if self.selftest.is_some() || self.ai.conn.booted || self.guide.is_open() { return Task::none() }
                self.ai.conn.booted = true;
                self.ai.conn.can_install = v["canInstall"].as_bool().unwrap_or(false);
                self.ai.conn.loaded = true;
                let on: Vec<String> = self.ai.accounts.iter().filter(|a| a["status"]["loggedIn"].as_bool().unwrap_or(false)).filter_map(|a| a["id"].as_str().map(str::to_string)).collect();
                if on.is_empty() { return self.update(Msg::Ac(Ac::Open)) }
                let cur = if on.contains(&self.ai.account) { self.ai.account.clone() } else { on[0].clone() };
                if self.prefs.ai_ok_recent(&cur) { return Task::none() }
                self.update(Msg::Ac(Ac::Check(cur)))
            }
            Msg::AiInput(a) => {
                // Enter gửi, Shift+Enter xuống dòng; riêng /chinh-ta mở ngay hộp kiểm tra chính tả offline
                if let text_editor::Action::Edit(text_editor::Edit::Enter) = &a {
                    if !self.shift {
                        let t = self.ai.input.text();
                        if matches!(t.trim().to_lowercase().as_str(), "/chinh-ta" | "/chinh" | "/spell" | "/kiem-tra-chinh-ta") {
                            return self.update(Msg::AiSlashSpell);
                        }
                        return self.ai_send(t, false);
                    }
                }
                let clicked = matches!(a, text_editor::Action::Click(_));
                self.ai.input.perform(a);
                if clicked && !self.views.is_empty() {
                    return web::focus_host(self.main, Msg::Ignore);
                }
                Task::none()
            }
            Msg::AiSlashSpell => {
                let cur = self.ai.input.text();
                if crate::ui::ai::slash_query(&cur).is_some() {
                    let next = crate::ui::ai::strip_slash_token(&cur);
                    self.ai.input = text_editor::Content::with_text(&next);
                }
                crate::ui::diff_review::update(self, crate::ui::diff_review::SpellMsg::Open)
            }
            Msg::AiSend => {
                let t = self.ai.input.text();
                if self.ai.running && t.trim().is_empty() && self.ai.files.is_empty() { self.ai.svc.stop(); return Task::none() }
                self.ai_send(t, false)
            }
            Msg::AiConfirmSend => {
                let Some(p) = self.ai.pending_send.take() else { return Task::none() };
                Task::batch([self.sync(), self.ai_send_now(p.text, p.fresh, p.account_id, p.model_override)])
            }
            Msg::AiCancelSend => {
                self.ai.pending_send = None;
                self.sync()
            }
            Msg::AiQuick(q) => self.ai_send(q, false),
            Msg::AiFiles => Task::perform(async {
                rfd::AsyncFileDialog::new().set_title("Đính kèm").add_filter("Tài liệu, ảnh", &["pdf", "docx", "pptx", "xlsx", "txt", "md", "csv", "png", "jpg", "jpeg", "webp", "gif"])
                    .pick_files().await.map(|v| v.into_iter().map(|h| h.path().to_path_buf()).collect()).unwrap_or_default()
            }, Msg::AiFilesPicked),
            Msg::AiFilesPicked(v) => {
                for p in v {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| self.ai.svc.attach(&name, &b).map_err(|e| e.to_string())) {
                        Ok(info) => self.ai.files.push(serde_json::to_value(info).unwrap_or_default()),
                        Err(e) => self.toast(e),
                    }
                }
                Task::none()
            }
            Msg::AiUnfile(i) => { if i < self.ai.files.len() { self.ai.files.remove(i); } Task::none() }
            Msg::AiUndo(id) => { self.toast("Đã hoàn tác lượt của trợ lý"); self.ai_call("undo", vec![id.into()]) }
            Msg::AiChatOpen(id) => self.ai_call("chatOpen", vec![id.into()]),
            Msg::AiChatNew => self.ai_call("chatNew", vec![]),
            Msg::AiChatDel => {
                if !self.ai.del_sure { self.ai.del_sure = true; self.toast("Bấm lần nữa để xoá cuộc trò chuyện này"); return Task::none() }
                self.ai.del_sure = false;
                let id = self.ai.chat.clone();
                self.ai_call("chatRemove", vec![id.into()])
            }
            Msg::AiAccount(id) => { self.menu = None; if self.gm.selected { self.gm.selected = false; self.prefs.set_home_gen_gamma(false); } self.ai.account = id.clone(); self.prefs.set_ai_account(&id); self.save_prefs(); Task::none() }
            Msg::AiMore => { self.ai.more = !self.ai.more; if self.ai.more { self.ai_page_picker = false } Task::none() }
            Msg::AiMoreGo(m) => { self.ai.more = false; self.update(*m) }
            Msg::AiSteps(id) => { if !self.ai.steps_open.remove(&id) { self.ai.steps_open.insert(id); } Task::none() }
            Msg::AiBriefToggle => { self.ai.brief_open = !self.ai.brief_open; Task::none() }
            Msg::AiBriefRm(v) => self.ai_call("briefRemove", vec![v.into()]),
            Msg::AiUnqueue(id, edit) => {
                if let Some(item) = self.ai.svc.unqueue(&id) {
                    if edit {
                        let cur = self.ai.input.text().trim().to_string();
                        let joined = [item.text.clone(), cur].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
                        self.ai.input = text_editor::Content::with_text(&joined);
                        for f in item.files { if !self.ai.files.iter().any(|g| g["id"] == f["id"]) { self.ai.files.push(f) } }
                    }
                }
                Task::none()
            }
            Msg::Ac(m) => self.connect_update(m),
            Msg::Gm(m) => self.gamma_update(m),
            Msg::HoverDeck(p) => { self.hover_deck = Some(p); Task::none() }
            // "vào thẻ mới" có thể tới trước "rời thẻ cũ": chỉ bỏ khi đúng thẻ đang rê
            Msg::LeaveDeck(p) => { if self.hover_deck.as_ref() == Some(&p) { self.hover_deck = None } Task::none() }
            Msg::HoverStrip(i) => { self.hover_strip = i; Task::none() }
            Msg::RevealDeck => {
                self.menu = None;
                if let Some(d) = &self.deck { if let Err(e) = open::that_detached(&d.root) { self.toast(format!("Không mở được thư mục: {e}")) } }
                self.sync()
            }
            Msg::ReloadDeck => {
                self.menu = None;
                match self.deck_path.clone() { Some(p) => self.open(p), None => self.sync() }
            }
            Msg::Guide(Guide::OpenHub) => {
                self.menu = None;
                self.guide = crate::ui::guide::GuideMode::Hub;
                self.sync()
            }
            Msg::Guide(Guide::Start(ctx)) => {
                self.menu = None;
                if ctx == crate::ui::guide::GuideContext::Home && self.page != Page::Start {
                    self.page = Page::Start;
                }
                self.guide = crate::ui::guide::GuideMode::Tour { ctx, step: 0, deep: false };
                self.sync()
            }
            Msg::Guide(Guide::Go(d)) => {
                if let crate::ui::guide::GuideMode::Tour { ctx, step, .. } = self.guide {
                    let n = step as i32 + d;
                    if n >= 0 && (n as usize) < ctx.step_count() {
                        self.guide = crate::ui::guide::GuideMode::Tour { ctx, step: n as usize, deep: false };
                    }
                }
                Task::none()
            }
            Msg::Guide(Guide::ToggleDeep) => {
                if let crate::ui::guide::GuideMode::Tour { ctx, step, deep } = self.guide {
                    self.guide = crate::ui::guide::GuideMode::Tour { ctx, step, deep: !deep };
                }
                Task::none()
            }
            Msg::Guide(Guide::DismissBanner(ctx)) => {
                self.prefs.mark_guide_seen(ctx.key());
                self.save_prefs();
                Task::none()
            }
            Msg::Guide(Guide::DisableHints) => {
                self.prefs.set_guide_hints_enabled(false);
                self.save_prefs();
                self.toast("Đã tắt gợi ý lần đầu. Bạn có thể bật lại trong nút ?.");
                Task::none()
            }
            Msg::Guide(Guide::ToggleHints(on)) => {
                self.prefs.set_guide_hints_enabled(on);
                self.save_prefs();
                Task::none()
            }
            Msg::Guide(Guide::ResetAll) => {
                self.prefs.reset_guides();
                self.save_prefs();
                self.toast("Đã đặt lại toàn bộ hướng dẫn ngữ cảnh.");
                Task::none()
            }
            Msg::Guide(Guide::TryAction(act)) => {
                if let crate::ui::guide::GuideMode::Tour { ctx, .. } = self.guide {
                    self.prefs.mark_guide_seen(ctx.key());
                    self.save_prefs();
                }
                self.guide = crate::ui::guide::GuideMode::Closed;
                self.guide_first = false;
                use crate::ui::guide::GuideAction as A;
                match act {
                    A::OpenAiAccounts => self.update(Msg::Ac(Ac::Open)),
                    A::OpenThemePicker => self.update(Msg::Menu(Some(Menu::Theme))),
                    A::OpenSkills => self.update(Msg::Skill(crate::ui::skills::SkillMsg::Open)),
                    A::OpenI18n => self.update(Msg::I18n(crate::i18nctl::I18nMsg::Open)),
                    A::OpenVideo => self.update(Msg::Video(crate::videoctl::VideoMsg::OpenCreate)),
                    A::OpenCollab => self.update(Msg::Collab(crate::collabctl::CollabMsg::Open)),
                    A::OpenVaultPage => self.update(Msg::Page(Page::Vault)),
                    A::OpenSettings => self.update(Msg::SettingsOpen(true)),
                }
            }
            Msg::Guide(Guide::Close) => {
                let prev = std::mem::replace(&mut self.guide, crate::ui::guide::GuideMode::Closed);
                match prev {
                    crate::ui::guide::GuideMode::Tour { ctx, .. } => self.prefs.mark_guide_seen(ctx.key()),
                    crate::ui::guide::GuideMode::Welcome => self.prefs.mark_guide_seen("home"),
                    _ => {}
                }
                self.save_prefs();
                let first = std::mem::take(&mut self.guide_first);
                let t = self.sync();
                if first {
                    // lần đầu: xem xong thì kiểm tra kết nối AI (AiConnect.boot)
                    self.ai.conn.booted = false;
                    let svc = self.ai.svc.clone();
                    return Task::batch([t, Task::perform(async move { let mut v = svc.accounts_view(false).await; v["full"] = serde_json::json!(true); v }, Msg::AiAccounts)]);
                }
                t
            }
            Msg::OpenUrl(u) => { if let Err(e) = open::that_detached(&u) { self.toast(format!("Không mở được trình duyệt: {e}")) } Task::none() }
            Msg::AiDone(Ok(_)) => { self.ai.refresh_brief(); Task::none() }
            Msg::AiDone(Err(e)) => { self.toast(e); Task::none() }
            Msg::EditOpen => {
                if self.deck.is_none() || !self.ensure_editor() { return Task::none() }
                self.menu = None;
                self.page = Page::Edit;
                self.ed.comps = web::EDITOR.lock().ok().and_then(|g| g.as_ref().map(|e| e.components())).unwrap_or_default();
                let t = self.edit_load("");
                Task::batch([t, self.enter_left(), self.sync()])
            }
            // màn xem có cùng dải thẻ: Slide, Chia sẻ dùng tại chỗ; thẻ để sửa thì mở màn sửa ở đúng thẻ đó
            Msg::EditLeft(t @ (LeftTab::Comps | LeftTab::Forms | LeftTab::Langs)) if self.page == Page::Deck => {
                let was = std::mem::replace(&mut self.ed.left, t);
                let go = self.update(Msg::EditOpen);
                if self.page != Page::Edit { self.ed.left = was }
                go
            }
            Msg::EditLeft(t) => {
                self.forms_flush();
                let was = std::mem::replace(&mut self.ed.left, t);
                let mut ts = Vec::new();
                if was == LeftTab::Langs { ts.push(crate::i18nctl::flush(self)) }
                ts.push(self.enter_left());
                ts.push(self.sync());
                Task::batch(ts)
            }
            Msg::EditRight(t) => {
                self.ed.right = t;
                let show = t == RightTab::Props;
                let mut tasks = vec![
                    self.edit_js(web::call("edit_cmd", &["inspector".into(), serde_json::json!({"show": show}).to_string().into()])),
                    self.sync(),
                ];
                if show { tasks.push(self.notes_js()) }
                if !show {
                    tasks.push(web::focus_host(self.main, Msg::Ignore));
                }
                Task::batch(tasks)
            }
            Msg::EditCmd(name, arg) => { self.menu = None; Task::batch([self.sync(), self.edit_js(web::call("edit_cmd", &[name.into(), arg.to_string().into()]))]) }
            Msg::SlideAct(act, i) => {
                self.save_notes();
                let (action, arg) = match act {
                    "dup" => ("duplicate", serde_json::json!({"i": i})),
                    "del" => {
                        if self.deck.as_ref().is_some_and(|d| d.slides.len() <= 1) { self.toast("Bộ slide phải còn ít nhất 1 slide"); return Task::none() }
                        ("delete", serde_json::json!({"i": i}))
                    }
                    "up" => ("move", serde_json::json!({"from": i, "to": i.saturating_sub(1)})),
                    "down" => ("move", serde_json::json!({"from": i, "to": i + 1})),
                    _ => ("add", serde_json::json!({"after": i})),
                };
                let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.call("edit:slides", &[action.into(), arg])));
                match r {
                    Some(r) if r["ok"].as_bool() == Some(true) => {
                        if act == "del" { self.toast("Đã xoá slide (bản gốc nằm trong .hp-backup)") }
                        self.deck_from_editor();
                        if let Some(i) = r["select"].as_u64() { self.idx = i as usize }
                        self.ed.notes_file = None;
                        self.edit_load("")
                    }
                    Some(r) => { self.toast(r["error"].as_str().unwrap_or("Không làm được").to_string()); Task::none() }
                    None => Task::none(),
                }
            }
            Msg::NotesEdit(a) => {
                let edit = a.is_edit();
                self.ed.notes.perform(a);
                if edit { self.ed.notes_at = Some(Instant::now()); self.ed.notes_state.clear(); }
                Task::none()
            }
            Msg::PlaceComp(id, name) => {
                let is_dbl = self.last_comp_click.as_ref().is_some_and(|(lid, at)| lid == &id && at.elapsed() < Duration::from_millis(380));
                if is_dbl {
                    self.last_comp_click = None;
                    let cancel = self.edit_js(web::call("edit_cmd", &["cancelPlace".into(), "{}".into()]));
                    let ins = self.edit_js(web::call("edit_cmd", &["insertComponent".into(), serde_json::json!({"id": id}).to_string().into()]));
                    return Task::batch([cancel, ins]);
                }
                self.last_comp_click = Some((id.clone(), Instant::now()));
                let js = web::call(
                    "edit_cmd",
                    &[
                        "beginPlace".into(),
                        serde_json::json!({"kind": "comp", "id": id, "label": name}).to_string().into(),
                    ],
                );
                self.edit_js(js)
            }
            Msg::DeleteComp(id) => {
                let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.call("edit:deleteComponent", &[id.into()])));
                if r.is_some_and(|r| r["ok"].as_bool() == Some(true)) { self.ed.comps = web::EDITOR.lock().ok().and_then(|g| g.as_ref().map(|e| e.components())).unwrap_or_default(); }
                Task::none()
            }
            Msg::AddImage => Task::perform(async { rfd::AsyncFileDialog::new().set_title("Chọn ảnh").add_filter("Ảnh", &["png", "jpg", "jpeg", "webp", "gif", "svg"]).pick_file().await.map(|h| h.path().to_path_buf()) }, |p| Msg::ImagePicked("add".into(), p)),
            Msg::ImagePicked(_, None) => Task::none(),
            Msg::ImagePicked(mode, Some(p)) => {
                let Some((file, _)) = self.ed.loaded.clone() else { return Task::none() };
                let Ok(bytes) = std::fs::read(&p) else { self.toast("Không đọc được ảnh"); return Task::none() };
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "anh.png".into());
                let r = web::EDITOR.lock().ok().and_then(|mut g| g.as_mut().map(|e| e.call("edit:upload", &[file.into(), name.into(), serde_json::Value::Array(bytes.into_iter().map(serde_json::Value::from).collect())])));
                match r {
                    Some(r) if r["ok"].as_bool() == Some(true) => {
                        let path = r["path"].as_str().unwrap_or("").to_string();
                        if mode == "add" { self.edit_js(web::call("edit_cmd", &["addImage".into(), serde_json::json!({"path": path}).to_string().into()])) }
                        else { self.edit_js(web::call("edit_image_picked", &[path.into()])) }
                    }
                    Some(r) => { self.toast(r["error"].as_str().unwrap_or("Không tải ảnh lên được").to_string()); Task::none() }
                    None => Task::none(),
                }
            }
            Msg::SaveZip => {
                self.menu = None;
                let Some(d) = &self.deck else { return Task::none() };
                let def = export::default_zip_path(&d.root, self.deck_path.as_deref());
                let name = def.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "bo-slide.zip".into());
                let dir = def.parent().map(|p| p.to_path_buf());
                Task::batch([self.sync(), Task::perform(async move {
                    let mut f = rfd::AsyncFileDialog::new().set_title("Lưu gói .zip").set_file_name(name).add_filter("Gói slide", &["zip"]);
                    if let Some(d) = dir { f = f.set_directory(d) }
                    f.save_file().await.map(|h| h.path().to_path_buf())
                }, Msg::ZipPicked)])
            }
            Msg::ZipPicked(None) => Task::none(),
            Msg::ZipPicked(Some(p)) => {
                let r = web::EDITOR.lock().ok().and_then(|g| g.as_ref().map(|e| e.export_zip(&p).map_err(|e| e.to_string())));
                match r { Some(Ok(p)) => self.toast(format!("Đã lưu {}", p.display())), Some(Err(e)) => self.toast(format!("Không lưu được: {e}")), None => {} }
                Task::none()
            }
            Msg::RemoteStarted(Ok(Srv(srv))) => {
                self.remote.starting = false;
                if let Some(d) = &self.deck { srv.set_deck(Some(remotectl::remote_deck(d))) }
                srv.set_translator(Some(std::sync::Arc::new(|root: &std::path::Path, rel: &str, code: &str, raw: &str| {
                    if let Some(tr) = edit::i18n::load_lang(root, code) {
                        if let Some(st) = tr.slides.get(rel) {
                            let (patched, applied, _) = edit::i18n::apply_translation_to_html(raw, rel, None, st);
                            if applied > 0 { return edit::i18n::inject_overflow_guard(&patched, code); }
                        }
                    }
                    raw.to_string()
                })));
                self.remote.info = srv.info();
                self.remote.server = Some(srv);
                self.remote.last_sent = None;
                // đã có phòng từ lần trước: vào lại
                match self.prefs.relay_room() { Some(link) => self.relay_rejoin(link), None => Task::none() }
            }
            Msg::RemoteStarted(Err(e)) => { self.remote.starting = false; self.remote.error = e; Task::none() }
            Msg::RemoteEv(e) => match e {
                remote::RemoteEvent::Cmd { name, arg } => self.remote_cmd(&name, &arg),
                remote::RemoteEvent::Reaction { emoji, .. } => {
                    if self.showing.is_some() && self.remote.reactions_on {
                        let js = web::call("react", &[emoji.into()]);
                        let mut t = vec![];
                        if let Some(s) = &self.showing { let js2 = js.clone(); t.push(web::with(s.audience, Slot::Audience, Msg::Ignore, move |v| { let _ = v.evaluate_script(&js2); })); }
                        t.push(web::with(self.main, Slot::Cur, Msg::Ignore, move |v| { let _ = v.evaluate_script(&js); }));
                        Task::batch(t)
                    } else { Task::none() }
                }
                remote::RemoteEvent::Question(_) => self.sync(),
                remote::RemoteEvent::Answer { .. } => {
                    if self.forms.run_dirty_at.is_none() { self.forms.run_dirty_at = Some(Instant::now()) }
                    self.sync()
                }
                remote::RemoteEvent::ClientsChanged { clients, audience_count } => {
                    self.remote.info.clients = clients;
                    self.remote.info.audience_count = audience_count;
                    Task::none()
                }
            },
            Msg::RemoteStop => {
                self.remote.leave_room();
                let Some(srv) = self.remote.server.take() else { return Task::none() };
                self.remote.tunnel.stop();
                self.remote.info = remote::RemoteInfo::default();
                Task::perform(async move { if let Ok(s) = Arc::try_unwrap(srv) { s.stop().await; } }, |_| Msg::RemoteStopped)
            }
            Msg::RemoteStopped => Task::none(),
            Msg::RemoteStart => self.remote_start(),
            Msg::RemoteTab(t) => { self.remote.tab = t; Task::none() }
            Msg::QrMode(m) => { self.remote.qr_mode = m; self.sync() }
            Msg::TunnelDownload => {
                let tm = self.remote.tunnel.clone();
                Task::perform(async move { tm.download().await }, Msg::TunnelDone)
            }
            Msg::TunnelToggle => {
                let tm = self.remote.tunnel.clone();
                let st = tm.status();
                if st.running && st.mode.as_deref() == Some("cloudflared") { let st = tm.stop(); self.tunnel_changed(st); return Task::none() }
                let Some(port) = self.remote.server.as_ref().map(|s| s.port()) else { return Task::none() };
                Task::perform(async move { tm.start(port).await }, Msg::TunnelDone)
            }
            Msg::TunnelDone(st) => { self.tunnel_changed(st); Task::none() }
            Msg::RelayUrl(v) => { self.remote.relay_url = v; Task::none() }
            Msg::RelayToken(v) => { self.remote.relay_token = v; Task::none() }
            Msg::RelayCreate => {
                let (url, token) = (self.remote.relay_url.trim().to_string(), self.remote.relay_token.trim().to_string());
                if url.is_empty() || token.is_empty() { self.remote.relay_err = "Nhập địa chỉ máy chủ và token quản trị.".into(); return Task::none() }
                self.prefs.set_relay(&url, &token);
                self.save_prefs();
                self.remote.relay_busy = true;
                self.remote.relay_err.clear();
                let name = self.deck.as_ref().map(|d| d.title.clone()).unwrap_or_default();
                Task::perform(async move {
                    let r = remote::relay::create_room(&url, &token, &name).await?;
                    let key = r.key.clone().ok_or("Máy chủ không trả khoá phòng.")?;
                    let svg = remote::relay::fetch_qr(&r.qr_url).await.unwrap_or_default();
                    Ok((r.clone(), svg, remote::relay::RelayRoom { server: url, id: r.id, key }))
                }, Msg::RelayJoined)
            }
            Msg::RelayJoined(Err(e)) => { self.remote.relay_busy = false; self.remote.relay_err = e; Task::none() }
            Msg::RelayJoined(Ok((room, svg, link))) => {
                self.remote.relay_busy = false;
                self.remote.relay_err.clear();
                let Some(srv) = self.remote.server.clone() else { return Task::none() };
                if let Some(h) = self.remote.relay_host.take() { h.abort() }
                self.remote.info = srv.set_room(Some(remote::RoomLink { base: room.room_base.clone(), join_url: room.join_url.clone(), join_svg: svg }));
                self.prefs.set_relay_room(Some(&link));
                self.save_prefs();
                self.remote.room = Some(room);
                self.remote.room_link = Some(link.clone());
                self.remote.last_sent = None;
                let (port, code, tx) = (srv.port(), srv.audience_code().to_string(), self.remote.relay_tx.clone());
                Task::batch([self.sync(), Task::perform(async move {
                    remote::relay::spawn_host(link, port, code, move |s| { let _ = tx.lock().map(|t| t.send(s)); }).abort_handle()
                }, Msg::RelayHost)])
            }
            Msg::RelayHost(h) => {
                if self.remote.room.is_some() { self.remote.relay_host = Some(h) } else { h.abort() }
                Task::none()
            }
            Msg::RelayToggle => {
                let (Some(room), Some(link)) = (self.remote.room.clone(), self.remote.room_link.clone()) else { return Task::none() };
                self.remote.relay_busy = true;
                Task::perform(async move { remote::relay::set_enabled(&link.server, &link.id, &link.key, !room.enabled).await }, Msg::RelayToggled)
            }
            Msg::RelayToggled(r) => {
                self.remote.relay_busy = false;
                match r { Ok(room) => { self.remote.room = Some(room); self.remote.relay_err.clear() } Err(e) => self.remote.relay_err = e }
                Task::none()
            }
            Msg::RelayLeave => {
                self.remote.leave_room();
                self.prefs.set_relay_room(None);
                self.save_prefs();
                self.remote.last_sent = None;
                self.sync()
            }
            Msg::CustomUrl(s) => { self.remote.custom_url = s; Task::none() }
            Msg::CustomUrlSet => { let st = self.remote.tunnel.set_custom_url(&self.remote.custom_url.clone()); self.tunnel_changed(st); Task::none() }
            Msg::EngageTab(t) => { self.remote.etab = t; Task::none() }
            Msg::AudCmd(n, a) => self.remote_cmd(&n, &a),
            Msg::CopilotRun => self.copilot_run(),
            Msg::CopilotDone(res) => {
                self.copilot.busy = false;
                self.copilot.cancel = None;
                match res {
                    Ok(r) => {
                        self.copilot.error.clear();
                        self.copilot.model = r.model_short;
                        self.copilot.clusters = r.clusters;
                    }
                    Err(e) => {
                        self.copilot.error = e;
                    }
                }
                self.sync()
            }
            Msg::CopilotCancel => self.copilot_cancel(),
            Msg::CopilotClear => { self.copilot_clear(); self.sync() }
            Msg::QaExport => {
                let md = remote::export_qa_markdown(&self.remote.qa(), self.deck.as_ref().map(|d| d.title.as_str()).unwrap_or(""), "vi");
                Task::perform(async move {
                    if let Some(h) = rfd::AsyncFileDialog::new().set_title("Lưu danh sách hỏi đáp").set_file_name("hoi-dap.md").add_filter("Markdown", &["md"]).save_file().await {
                        std::fs::write(h.path(), md).map(|_| ()).map_err(|e| e.to_string())
                    } else { Ok(()) }
                }, |r| match r { Ok(()) => Msg::Ignore, Err(e) => Msg::Toast(format!("Không lưu được: {e}")) })
            }
            Msg::Forms(e) => self.forms_update(e),
            Msg::Share(m) => self.share_update(m),
            Msg::Cloud(m) => self.cloud_update(m),
            Msg::Mau(m) => self.mau_update(m),
            Msg::Kho(m) => self.kho_update(m),
            Msg::Maket(m) => self.maket_update(m),
            Msg::Quick(e) => self.quick_update(e),
            Msg::FormOpen(id) => self.form_open_id(&id),
            Msg::FormExport(p, csv) => self.form_export(p, csv),
            Msg::FormHideWord(q, k) => self.form_hide_word(q, &k),
            Msg::Data(e) => self.data_update(e),
            Msg::ShareAll => { self.remote.share_all = !self.remote.share_all; self.sync() }
            Msg::AllowDownload => {
                self.remote.allow_download = !self.remote.allow_download;
                if !self.remote.allow_download || self.remote.download_busy { return self.sync() }
                let Some(d) = self.deck.clone() else { return self.sync() };
                // tạo bản HTML không ghi chú trong cache rồi giao cho máy chủ
                self.remote.download_busy = true;
                let out = self.dirs.cache.join("share").join(format!("{}.html", export::file_name(&d, export::Kind::Html).trim_end_matches(".html")));
                let t = Task::perform(async move {
                    tokio::task::spawn_blocking(move || {
                        if let Some(p) = out.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())? }
                        export::html_public(&d, &out, &|| false).map_err(|e| e.to_string())?;
                        Ok(out)
                    }).await.map_err(|e| e.to_string())?
                }, Msg::DownloadReady);
                Task::batch([self.sync(), t])
            }
            Msg::DownloadReady(r) => {
                self.remote.download_busy = false;
                match r {
                    Ok(p) => {
                        let name = self.deck.as_ref().map(|d| format!("{}.html", d.title)).unwrap_or_else(|| "slides.html".into());
                        if let Some(srv) = &self.remote.server { srv.set_download(Some((p, name))) }
                    }
                    Err(e) => { self.remote.allow_download = false; self.toast(format!("Không tạo được file tải về: {e}")) }
                }
                self.sync()
            }
            Msg::SetDisplay(d) => {
                self.prefs.set_audience_display(d); self.prefs.set_swapped(false); self.save_prefs(); self.ppop = None;
                let mut t = vec![self.sync()];
                if let Some(s) = &mut self.showing {
                    let ms = monitors::list();
                    s.single = ms.len() < 2;
                    if let Some(m) = monitors::pick(&ms, self.prefs.audience_display().as_deref(), false) {
                        let id = s.audience;
                        let k = if cfg!(target_os = "windows") { self.scales.get(&id).copied().unwrap_or_else(monitors::primary_scale) } else { 1.0 };
                        t.push(window::set_mode(id, window::Mode::Windowed));
                        t.push(window::move_to(id, iced::Point::new((m.x as f32 + 40.0) / k, (m.y as f32 + 40.0) / k)));
                        t.push(window::set_mode(id, window::Mode::Fullscreen));
                    }
                }
                Task::batch(t)
            }
        }
    }

    fn tick(&mut self) -> Task<Msg> {
        #[cfg(target_os = "linux")]
        while gtk::events_pending() { gtk::main_iteration_do(false); }
        let mut t = vec![];
        while let Ok((slot, s)) = self.rx.try_recv() { t.push(self.stage_msg(slot, &s)); }
        while let Ok(e) = self.jobs_rx.try_recv() { self.job_event(e); }
        self.remote_tick();
        t.push(self.forms_tick());
        while let Ok(p) = self.ai.opened_rx.try_recv() {
            // trợ lý vừa tạo bộ slide mới: mở nó ở màn sửa, thẻ Trợ lý AI
            t.push(self.open(p));
            if let Some(w) = self.video.waiting.as_mut() { w.path = self.deck_path.clone() }
            self.ed.right = RightTab::Ai;
            t.push(self.update(Msg::EditOpen));
        }
        t.push(self.ac_poll());
        t.push(self.cloud_tick());
        t.push(self.maket_tick());
        self.gamma_poll();
        t.push(crate::videoctl::tick(self));
        crate::ui::diff_review::tick_status(self);
        t.push(crate::i18nctl::tick(self));
        t.push(crate::collabctl::tick(self));
        if self.ed.notes_at.is_some_and(|at| at.elapsed() > Duration::from_millis(800)) {
            self.save_notes();
            let st = serde_json::json!({ "state": self.ed.notes_state });
            t.push(self.edit_js(format!("window.__odNotes&&window.__odNotes({st});")));
        }
        if self.ed.saved.as_ref().is_some_and(|(_, at)| at.elapsed() > Duration::from_secs(4)) { self.ed.saved = None }
        t.push(self.edit_bar());
        // "Đã xuất xong" tự đóng sau 12 giây
        if self.export.as_ref().is_some_and(|x| matches!(x.state, XState::Done(_)) && x.shown_at.elapsed() > Duration::from_secs(12)) { self.export = None }
        if self.toast.as_ref().is_some_and(|(_, at)| at.elapsed() > Duration::from_millis(3200)) { self.toast = None }
        // số đang gõ tự bỏ sau 2,5 giây
        if let Some(s) = self.showing.as_mut() {
            if s.typed_at.is_some_and(|at| at.elapsed() > Duration::from_millis(2500)) { s.show.typed = None; s.typed_at = None; t.push(self.sync()); }
        }
        if let Some(n) = self.selftest.as_mut() { *n += 1; let n = *n; t.push(self.selftest_step(n)); }
        Task::batch(t)
    }

    /// Kịch bản tự kiểm tra cho trang web: màn bộ (máy tính) → xem thử điện thoại → màn sửa → chia sẻ → thoát.
    fn selftest_web(&mut self, n: u32) -> Task<Msg> {
        let mark = |s: &str| { use std::io::Write; println!("MARK {s}"); let _ = std::io::stdout().flush(); };
        match n {
            300 => self.update(Msg::Select(1)),
            520 => { mark(&format!("thumbs {}/{}", self.thumbs.iter().filter(|t| t.is_some()).count(), self.thumbs.len())); mark("webdeck"); Task::none() }
            540 => self.update(Msg::WebPhone(true)),
            680 => { mark(&format!("size {:?}", self.deck_size())); mark("webphone"); Task::none() }
            700 => self.update(Msg::WebPhone(false)),
            720 => self.update(Msg::EditOpen),
            840 => self.update(Msg::EditCmd("addText", serde_json::Value::Null)),
            880 => { mark(&format!("before undo={}", self.ed.undo)); self.update(Msg::WebPhone(true)) }
            1000 => { mark(&format!("edit {} ready={} undo={}", self.page == Page::Edit, self.ed.ready, self.ed.undo)); mark("webedit"); Task::none() }
            1020 => self.update(Msg::WebPhone(false)),
            1100 => { mark(&format!("edit2 ready={} undo={}", self.ed.ready, self.ed.undo)); mark("webedit2"); Task::none() }
            1120 => Task::batch([self.update(Msg::EditCmd("undo", serde_json::Value::Null)), self.update(Msg::Page(Page::Deck)), self.update(Msg::Share(crate::sharectl::Sh::Open))]),
            1180 => { self.share.download = true; self.update(Msg::Share(crate::sharectl::Sh::Create)) }
            1280 => { mark(&format!("shareurl {}", self.share.info.as_ref().map(|i| i.url.clone()).unwrap_or_default())); Task::none() }
            1380 => self.update(Msg::Share(crate::sharectl::Sh::Refresh)),
            1460 => { mark(&format!("sharekind {} sections={:?}", self.share.info.as_ref().map(|i| i.kind.clone()).unwrap_or_default(), self.share.info.as_ref().map(|i| i.stats.section_ms.clone()))); mark("webshare"); Task::none() }
            1500 => { mark("done"); web::drop_all(); iced::exit() }
            _ => Task::none(),
        }
    }

    /// OPENDECK_SELFTEST=<gói>: chạy kịch bản và in mốc "MARK <tên>" để script bên ngoài chụp màn hình.
    fn selftest_step(&mut self, n: u32) -> Task<Msg> {
        let mark = |s: &str| { use std::io::Write; println!("MARK {s}"); let _ = std::io::stdout().flush(); };
        // gói là trang web: chạy kịch bản riêng sau khi mở
        if n > 240 && self.deck.as_ref().is_some_and(|d| d.is_web()) { return self.selftest_web(n) }
        // mốc in ra trước, bước kế tiếp chạy sau ~40 nhịp để kịp chụp màn hình
        match n {
            // trang chủ chụp kèm hàng kiểu tạo, đang chọn "Clone trang web"
            // kèm popup chọn khổ đang mở
            90 => { self.clone_mode = Some(crate::clonemode::CloneMode::Web); self.ai_text = text_editor::Content::with_text("https://www.rust-lang.org lấy 2 màn đầu"); self.format_open = true; Task::none() }
            120 => { mark("home"); Task::none() }
            158 => { self.clone_mode = None; self.ai_text = text_editor::Content::new(); self.format_open = false; Task::none() }
            160 => self.update(Msg::Page(Page::Videos)),
            200 => { mark("videos"); Task::none() }
            240 => { let p = std::env::var("OPENDECK_SELFTEST").unwrap_or_default(); self.update(Msg::Open(p.into())) }
            300 => self.update(Msg::Select(3)),
            520 => { mark(&format!("thumbs {}/{}", self.thumbs.iter().filter(|t| t.is_some()).count(), self.thumbs.len())); mark("deck"); Task::none() }
            560 => self.update(Msg::Menu(Some(Menu::Export))),
            600 => { mark("menu"); Task::none() }
            640 => {
                let out = std::path::PathBuf::from(std::env::var("OPENDECK_HOME").unwrap_or_default()).join("xuat.html");
                Task::batch([self.update(Msg::Menu(None)), self.update(Msg::ExportTo(export::Kind::Html, Some(out)))])
            }
            700 => { mark(&format!("export {}", self.export.as_ref().map(|x| x.text.clone()).unwrap_or_default())); mark("exportpanel"); Task::none() }
            740 => Task::batch([self.update(Msg::ExportClose), self.update(Msg::Start(3))]),
            860 => self.key("ArrowRight", false),
            920 => { mark("show"); mark(&format!("idx {}", self.showing.as_ref().map(|s| s.show.index).unwrap_or(99))); Task::none() }
            940 => self.update(Msg::PPop(Some(PPop::Remote))),
            1000 => { mark("remotepop"); mark(&format!("url {}", self.remote.info.audience_url)); Task::none() }
            1040 => {
                let id = self.remote.audience.lock().map(|mut a| a.submit_question("Lan", "Câu hỏi thử từ khán giả?").id).unwrap_or_default();
                self.remote.apply("qaSpotlight", &serde_json::json!(id));
                self.remote.apply("formOpen", &serde_json::json!({"form": crate::formsctl::sample_form()}));
                self.selftest_answers();
                Task::batch([self.update(Msg::PPop(Some(PPop::Engage))), self.update(Msg::QrMode("card".into())), self.update(Msg::ShareAll), self.update(Msg::AllowDownload)])
            }
            1100 => { mark("engage"); Task::none() }
            1104 => self.update(Msg::EngageTab(crate::remotectl::ETab::Forms)),
            1114 => { mark("engageforms"); Task::none() }
            1120 => self.update(Msg::PPop(None)),
            1150 => { mark("overlay"); Task::none() }
            1160 => self.update(Msg::AudCmd("formStage".into(), serde_json::json!({"q": 0}))),
            1200 => { mark("ovbars"); Task::none() }
            1220 => self.update(Msg::AudCmd("formStage".into(), serde_json::json!({"q": 3}))),
            1260 => { mark("ovtext"); Task::none() }
            1280 => self.update(Msg::AudCmd("formStage".into(), serde_json::json!({"q": 4}))),
            1320 => { mark("ovscale"); Task::none() }
            1330 => { mark(&format!("dl {}", self.remote.info.audience_url.replacen("/watch?", "/watch/download?", 1))); Task::none() }
            1340 => { mark(&format!("phone {}", self.remote.info.audience_url)); Task::none() }
            // đố vui: phòng chờ → câu 1 → đáp án → bảng xếp hạng → quay số
            1560 => {
                self.selftest_quiz_open();
                Task::batch([self.update(Msg::PPop(Some(PPop::Engage))), self.update(Msg::EngageTab(crate::remotectl::ETab::Forms)), self.sync()])
            }
            1600 => { mark("quizlobby"); Task::none() }
            1620 => { let t = self.update(Msg::AudCmd("quizNext".into(), serde_json::json!(null))); self.selftest_quiz_answers(); Task::batch([t, self.sync()]) }
            1660 => { mark("quizq"); mark(&format!("phonequiz {}", self.remote.info.audience_url)); Task::none() }
            1720 => self.update(Msg::AudCmd("quizNext".into(), serde_json::json!(null))),
            1760 => { mark("quizreveal"); Task::none() }
            1780 => self.update(Msg::AudCmd("quizNext".into(), serde_json::json!(null))),
            1820 => { mark("quizboard"); Task::none() }
            1840 => self.update(Msg::AudCmd("formDraw".into(), serde_json::json!(null))),
            1880 => { mark("quizdraw"); Task::none() }
            // biểu mẫu thu thập
            1900 => { self.selftest_collect(); self.sync() }
            1940 => { mark("collect"); mark(&format!("phonecollect {}", self.remote.info.audience_url)); Task::none() }
            1990 => self.update(Msg::AudCmd("formClear".into(), serde_json::json!(null))),
            2020 => self.update(Msg::PPop(Some(PPop::Timer))),
            2060 => { mark("timerpop"); Task::none() }
            2100 => Task::batch([self.update(Msg::PPop(None)), self.key("g", false)]),
            2140 => { mark("grid"); Task::none() }
            2180 => Task::batch([self.key("Escape", false), self.key("b", false)]),
            2230 => { mark("black"); Task::none() }
            2270 => Task::batch([self.key("b", false), self.key("End", false)]),
            2320 => self.key("ArrowRight", false),
            2380 => { mark("end"); Task::none() }
            2420 => self.key("Escape", false),
            2480 => { mark(&format!("ended {}", self.showing.is_none())); Task::none() }
            // màn sửa slide + thẻ Trợ lý AI + bảng chọn AI ở trang chủ
            2500 => self.update(Msg::EditOpen),
            2620 => { mark(&format!("edit {} ready={}", self.page == Page::Edit, self.ed.ready)); Task::none() }
            // bấm chọn tiêu đề trên slide (sự kiện chuột giả, trong iframe của trang sửa)
            2640 => self.edit_js(r#"(()=>{const f=document.querySelector('iframe');const d=f&&f.contentDocument;const e=d&&d.querySelector('h1[data-hp],h2[data-hp],p[data-hp]');if(!e)return;const r=e.getBoundingClientRect();const o={bubbles:true,cancelable:true,clientX:r.left+r.width/2,clientY:r.top+r.height/2,button:0,view:f.contentWindow};e.dispatchEvent(new f.contentWindow.MouseEvent('mousedown',o));e.dispatchEvent(new f.contentWindow.MouseEvent('mouseup',o));e.dispatchEvent(new f.contentWindow.MouseEvent('click',o));})()"#.to_string()),
            2680 => { mark(&format!("editsel label={:?}", self.ed.sel_label)); Task::none() }
            2700 => self.update(Msg::EditRight(RightTab::Ai)),
            2730 => { mark(&format!("editai accounts={}", self.ai.accounts.len())); Task::none() }
            2742 => self.update(Msg::AiMore),
            2750 => { mark("aimore"); Task::none() }
            2756 => { let _ = self.update(Msg::ClearMultiSlides); self.update(Msg::ToggleAiPagePicker) }
            2764 => { mark(&format!("aipick chon={:?}", self.ai_pages())); Task::none() }
            2774 => {
                let _ = self.update(Msg::ToggleMultiSlide(0));
                self.ai.msgs = vec![
                    serde_json::json!({ "id": "u1", "role": "user", "text": "Làm đẹp lại slide này" }),
                    serde_json::json!({ "id": "a1", "role": "assistant", "state": "done", "canUndo": true, "parts": [{ "t": "think", "text": "" }, { "t": "tool", "label": "Đọc slide 3", "ok": true }, { "t": "tool", "label": "Sửa slide 3", "ok": false }, { "t": "tool", "label": "Sửa slide 3", "ok": true }, { "t": "text", "text": "Đã chỉnh lại bố cục và cỡ chữ của slide." }] }),
                ];
                Task::none()
            }
            2786 => { mark(&format!("aichat chon={:?}", self.ai_pages())); Task::none() }
            2800 => {
                // chỉ trong bộ nhớ (không ghi vào gói slide đang thử)
                if let Ok(f) = serde_json::from_value::<deck::forms::Form>(crate::formsctl::sample_form()) { self.engage.forms.push(deck::forms::Form { slide: 2, auto_open: true, ..f }) }
                self.forms.sel = self.engage.forms.len() - 1;
                Task::batch([self.update(Msg::EditRight(RightTab::Props)), self.update(Msg::EditLeft(LeftTab::Forms))])
            }
            2840 => { mark("editforms"); Task::none() }
            2870 => { mark("editforms2"); Task::none() }
            2876 => { self.ai.msgs.clear(); self.multi_slides.clear(); self.ai_page_picker = false; self.update(Msg::EditLeft(LeftTab::Langs)) }
            2890 => { mark("editlangs"); Task::none() }
            2894 => Task::batch([self.update(Msg::EditLeft(LeftTab::Slides)), self.update(Msg::Page(Page::Start))]),
            2900 => self.update(Msg::Menu(Some(Menu::Ai))),
            2960 => { mark("aimenu"); Task::none() }
            3000 => { self.menu = None; self.update(Msg::Ac(Ac::Open)) }
            3120 => { mark(&format!("connect loaded={}", self.ai.conn.loaded)); Task::none() }
            3160 => Task::batch([self.update(Msg::Ac(Ac::Close)), self.update(Msg::Guide(Guide::Start(crate::ui::guide::GuideContext::Home)))]),
            3180 => { self.guide = crate::ui::guide::GuideMode::Tour { ctx: crate::ui::guide::GuideContext::Home, step: 2, deep: false }; Task::none() }
            3260 => { mark("guide"); Task::none() }
            3300 => { self.guide = crate::ui::guide::GuideMode::Tour { ctx: crate::ui::guide::GuideContext::Home, step: 4, deep: false }; Task::none() }
            3360 => { mark("guide2"); Task::none() }
            // chia sẻ qua link (script chạy kèm opendeck-relay riêng nếu có)
            3380 => Task::batch([self.update(Msg::Guide(Guide::Close)), self.update(Msg::Page(Page::Deck)), self.update(Msg::Share(crate::sharectl::Sh::Open))]),
            3440 => { mark("sharenew"); Task::none() }
            3460 => {
                self.share.download = true;
                self.update(Msg::Share(crate::sharectl::Sh::Create))
            }
            3560 => { mark(&format!("shareurl {}", self.share.info.as_ref().map(|i| i.url.clone()).unwrap_or_default())); Task::none() }
            3660 => self.update(Msg::Share(crate::sharectl::Sh::Refresh)),
            3740 => { mark(&format!("sharestats opens={}", self.share.info.as_ref().map(|i| i.stats.opens).unwrap_or(0))); mark("share"); Task::none() }
            3744 => Task::batch([self.update(Msg::Share(crate::sharectl::Sh::Close)), self.update(Msg::EditOpen), self.update(Msg::EditLeft(LeftTab::Share))]),
            3768 => { mark("editshare"); Task::none() }
            3780 => Task::batch([self.update(Msg::EditLeft(LeftTab::Slides)), self.update(Msg::Page(Page::Deck))]),
            // workspace đám mây (cùng máy chủ): đăng ký → đưa lên → bình luận → lưu v2 → xung đột → tải bản mới
            3784 => { self.cloud.email = "selftest@opendeck.vn".into(); self.update(Msg::Cloud(crate::cloudctl::Cl::LoginOpen(crate::cloudctl::After::Share))) }
            3796 => { mark("sharelogin"); Task::none() }
            3800 => self.update(Msg::Page(Page::Cloud)),
            3840 => self.update(Msg::Cloud(crate::cloudctl::Cl::LoginClose)),
            3860 => { mark("cloudlogin"); Task::none() }
            3870 => {
                use crate::cloudctl::Cl;
                self.cloud.server = self.prefs.relay_url();
                self.cloud.name = "Người tự kiểm tra".into();
                self.cloud.email = "selftest@opendeck.vn".into();
                self.cloud.pass = "selftest-mk1".into();
                self.update(Msg::Cloud(Cl::Signup(true)))
            }
            3920 => { mark("cloudpopup"); Task::none() }
            3940 => self.update(Msg::Cloud(crate::cloudctl::Cl::Login)),
            3980 => { mark("cloudhome"); Task::none() }
            4000 => Task::batch([self.update(Msg::Page(Page::Deck)), self.update(Msg::Cloud(crate::cloudctl::Cl::PanelOpen))]),
            4060 => { mark("cloudup"); Task::none() }
            4080 => self.update(Msg::Cloud(crate::cloudctl::Cl::Upload(None))),
            4200 => { self.cloud.text = "Slide bìa cần thêm logo công ty".into(); self.update(Msg::Cloud(crate::cloudctl::Cl::Comment)) }
            4260 => { self.cloud.note = "Sửa tiêu đề".into(); self.update(Msg::Cloud(crate::cloudctl::Cl::Save)) }
            4320 => {
                // chia sẻ quyền sửa cho "đồng nghiệp" (script tạo tài khoản đó rồi lưu một bản)
                let (Some(c), Some(r)) = (self.cloud_client(), self.cloud_ref()) else { return Task::none() };
                Task::perform(async move { c.set_members(&r.id, &[("dongnghiep@opendeck.vn".into(), "edit".into())]).await }, |_| Msg::Ignore)
            }
            4380 => {
                let r = self.cloud_ref();
                mark(&format!("cloud v={} comments={}", r.as_ref().map(|r| r.version).unwrap_or(0), self.cloud.comments.len()));
                mark(&format!("cloudid {} {}", self.prefs.relay_url(), r.map(|r| r.id).unwrap_or_default()));
                Task::none()
            }
            4440 => { self.cloud.pres_at = None; Task::none() }
            4480 => { self.cloud.note = "Bản 3 của tôi".into(); self.update(Msg::Cloud(crate::cloudctl::Cl::Save)) }
            4580 => { mark(&format!("cloudconflict others={}", self.cloud.others.len())); Task::none() }
            4600 => self.update(Msg::Cloud(crate::cloudctl::Cl::TakeTheirs)),
            4720 => { mark(&format!("cloudafter v={}", self.cloud_ref().map(|r| r.version).unwrap_or(0))); Task::none() }
            4740 => Task::batch([self.update(Msg::Cloud(crate::cloudctl::Cl::PanelClose)), self.update(Msg::Page(Page::Cloud))]),
            4840 => { mark("cloudlist"); Task::none() }
            4900 => self.update(Msg::Page(Page::Data)),
            4920 => {
                let p = self.forms.data.runs.iter().find(|r| r.1.form.kind == deck::forms::FormKind::Quiz).map(|r| r.0.clone());
                self.update(Msg::Data(crate::formsctl::DEd::Select(p)))
            }
            4960 => { mark(&format!("datarows {}", self.forms.data.runs.len())); mark("data"); Task::none() }
            4980 => {
                let p = self.forms.data.runs.iter().find(|r| r.1.form.kind == deck::forms::FormKind::Collect).map(|r| r.0.clone());
                self.update(Msg::Data(crate::formsctl::DEd::Select(p)))
            }
            5020 => { mark("datacollect"); Task::none() }
            // slide mẫu: tạo "Bộ slide mẫu" (trong OPENDECK_HOME), mở màn Sửa, chèn một mẫu
            5060 => self.update(Msg::Mau(crate::mauctl::Mau::NewDeck)),
            5160 => { mark(&format!("maudeck n={}", self.deck.as_ref().map_or(0, |d| d.slides.len()))); Task::none() }
            5180 => self.update(Msg::EditOpen),
            5300 => self.update(Msg::Mau(crate::mauctl::Mau::Open)),
            5340 => { mark(&format!("mau items={}", self.mau.items.len())); Task::none() }
            5360 => self.update(Msg::Mau(crate::mauctl::Mau::Insert("bon-chi-so".into()))),
            5480 => { mark(&format!("mauadd n={} cur={:?}", self.deck.as_ref().map_or(0, |d| d.slides.len()), self.file(self.idx).unwrap_or_default())); Task::none() }
            // kho tài nguyên (máy chủ phòng của bản thử đã nạp crates/relay/kho-mau): mở, lọc Vật lý, chèn con lắc
            5500 => self.update(Msg::Kho(crate::khoctl::Kho::Open)),
            5600 => { mark(&format!("kho items={} fields={} err={:?}", self.kho.items.len(), self.kho.fields.iter().map(|f| format!("{}:{}", f.name, f.count)).collect::<Vec<_>>().join(","), self.kho.err)); Task::none() }
            5620 => self.update(Msg::Kho(crate::khoctl::Kho::Field(Some("Vật lý".into())))),
            5700 => { mark(&format!("khofield items={} thumbs={}", self.kho.items.len(), self.kho.thumbs.len())); Task::none() }
            5720 => self.update(Msg::Kho(crate::khoctl::Kho::Insert("ly-con-lac-don".into()))),
            5840 => { mark(&format!("khoadd n={} cur={:?} open={}", self.deck.as_ref().map_or(0, |d| d.slides.len()), self.file(self.idx).unwrap_or_default(), self.kho.open)); Task::none() }
            // maket: gõ một câu → mẫu xếp lại → tạo (không gọi AI thật) → sửa bố cục → lưu vào kho → tạo lại từ mẫu của mình
            5860 => {
                self.kho.open = false;
                self.ai_text = text_editor::Content::with_text("Chào mừng đoàn Sở Giáo dục về thăm trường THPT Nguyễn Trãi, 15/1/2027");
                Task::batch([self.update(Msg::Page(Page::Start)), self.update(Msg::Format("phong-hoi-truong"))])
            }
            5940 => { mark(&format!("maket dau={} rieng={}", self.maket_list()[0].id(), self.maket.mine.len())); Task::none() }
            5960 => {
                let n = ai::maket::Noi { loai: "chao-mung".into(), don: "Trường THPT Nguyễn Trãi".into(), mo: "Nhiệt liệt chào mừng".into(), ten: "Đoàn công tác\nSở Giáo dục và Đào tạo".into(), phu: "Ngày 15 tháng 01 năm 2027".into(), mau: "xanh".into(), ..Default::default() };
                let t = self.ai_text.text();
                self.maket_update(crate::maketctl::Mk::Filled(self.format, t, Ok(n)))
            }
            6100 => { mark(&format!("maketnew page={:?} title={:?}", self.page, self.deck.as_ref().map(|d| d.title.clone()).unwrap_or_default())); Task::none() }
            6120 => self.update(Msg::Menu(Some(Menu::EFile))),
            6150 => { mark("maketmenu"); Task::none() }
            6160 => self.update(Msg::Maket(crate::maketctl::Mk::Save)),
            6420 => {
                self.ai_text = text_editor::Content::with_text("Chào mừng đoàn Bộ Y tế");
                self.update(Msg::Page(Page::Start))
            }
            6480 => { let l = self.maket_list(); mark(&format!("maketmine dau_rieng={} anh={} rieng={}", l[0].rieng(), self.maket.kho.anh(l[0].id()).is_file(), self.maket.mine.len())); Task::none() }
            6500 => { let t = self.update(Msg::Format("bang-ron")); let id = self.maket_list()[2].id().to_string(); Task::batch([t, self.update(Msg::Maket(crate::maketctl::Mk::Pick(id)))]) }
            6540 => { mark("maketngang"); Task::none() }
            // nút tài khoản: chưa đăng nhập rồi đã đăng nhập (đổi màu ngay trong hộp, hộp vẫn mở)
            6560 => { self.format = deck::format::default(); self.format_on = false; Task::batch([self.update(Msg::Cloud(crate::cloudctl::Cl::Logout)), self.update(Msg::Menu(Some(Menu::App)))]) }
            6600 => { mark(&format!("accout who={:?} menu={:?}", self.cloud_who(), self.menu)); Task::none() }
            6620 => {
                let s = self.prefs.relay_url();
                self.prefs.set_cloud(&s, "lan.nguyen@opendeck.vn", "thu");
                self.cloud.user = Some(remote::cloud::WsUser { email: "lan.nguyen@opendeck.vn".into(), name: "Nguyễn Lan".into(), ..Default::default() });
                Task::batch([self.update(Msg::SetTheme(crate::ui::style::ThemeId::Ocean)), self.update(Msg::SetRailWidth(188.0))])
            }
            6660 => { mark(&format!("accin who={} menu={:?}", self.cloud_who().is_some(), self.menu)); Task::none() }
            6680 => self.update(Msg::Cloud(crate::cloudctl::Cl::Logout)),
            6700 => { mark(&format!("accend who={:?} menu={:?}", self.cloud_who(), self.menu)); Task::none() }
            6720 => { mark("searchbar"); Task::none() }
            6730 => { let w = self.rail_w; let _ = self.update(Msg::RailToggle); let g = self.rail_w; let _ = self.update(Msg::RailToggle); println!("MARK railtoggle {w} {g} {}", self.rail_w); self.update(Msg::RailToggle) }
            6740 => Task::batch([self.update(Msg::HomeSearch("Gói".into())), self.update(Msg::SetTheme(crate::ui::style::ThemeId::Midnight)), iced::widget::operation::focus(crate::ui::shell::SEARCH_INPUT)]),
            6780 => { mark("searchtyped"); Task::none() }
            // dải thẻ bên trái đi xuyên suốt màn xem và màn sửa
            6800 => { let p = std::env::var("OPENDECK_SELFTEST").unwrap_or_default(); Task::batch([self.update(Msg::SetTheme(crate::ui::style::ThemeId::Paper)), self.update(Msg::Open(p.into()))]) }
            6900 => { mark("deckrail"); Task::none() }
            6920 => self.update(Msg::EditLeft(LeftTab::Share)),
            6950 => { mark(&format!("deckshare page={:?} left={:?}", self.page, self.ed.left)); Task::none() }
            6970 => self.update(Msg::EditLeft(LeftTab::Forms)),
            7050 => { mark(&format!("deckforms page={:?} left={:?}", self.page, self.ed.left)); Task::none() }
            7070 => self.update(Msg::Page(Page::Deck)),
            7090 => { mark(&format!("deckback page={:?} left={:?}", self.page, self.ed.left)); Task::none() }
            7100 => self.update(Msg::EditOpen),
            7180 => { mark("editrail"); Task::none() }
            7200 => self.update(Msg::EditLeft(LeftTab::Comps)),
            7230 => { mark(&format!("editcomps n={}", self.ed.comps.len())); Task::none() }
            // gõ lời đọc ngay trong trang sửa: phải về app, tự lưu rồi báo "Đã lưu"
            7250 => self.edit_js("(()=>{const t=document.getElementById('notesText');t.value='Lời đọc gõ trong trang';t.dispatchEvent(new Event('input'))})()".into()),
            7370 => { mark(&format!("editnotes luu={:?} state={:?}", self.deck.as_ref().map(|d| d.slides[self.idx].notes.clone()), self.ed.notes_state)); Task::none() }
            7390 => self.update(Msg::EditRight(RightTab::Ai)),
            7430 => { mark("editaifull"); Task::none() }
            // từ khung sửa sang Biểu mẫu: webview ẩn đi, phần gốc phải vẽ lại ngay
            7510 => Task::batch([self.update(Msg::EditRight(RightTab::Props)), self.update(Msg::EditLeft(LeftTab::Forms))]),
            7530 => { mark("propsforms"); Task::none() }
            7650 => { mark("propsforms2"); Task::none() }
            // trang chủ: hàng chọn loại, loại đã chọn thành thẻ đính kèm, popup "Khác", cửa sổ nhỏ nhất
            7670 => { self.ai_text = text_editor::Content::new(); Task::batch([self.update(Msg::EditLeft(LeftTab::Slides)), self.update(Msg::Page(Page::Start)), self.update(Msg::FormatClear)]) }
            7720 => { mark("homekinds"); Task::none() }
            7770 => self.update(Msg::Format("slide-16-9")),
            7790 => { mark("homepick"); Task::none() }
            7840 => self.update(Msg::FormatMenu(true)),
            7860 => { mark("homemore"); Task::none() }
            7910 => { let t = self.update(Msg::Format("a4-doc")); Task::batch([t, self.update(Msg::Menu(Some(Menu::Ai)))]) }
            7930 => { mark("homeother"); Task::none() }
            7980 => Task::batch([self.update(Msg::Menu(None)), window::resize(self.main, Size::new(900.0, 600.0))]),
            8030 => { mark("homesmall"); Task::none() }
            8080 => self.update(Msg::CloseRequested(self.main)),
            _ => Task::none(),
        }
    }

    pub fn subscription(&self) -> Subscription<Msg> {
        let tick_ms = if cfg!(target_os = "windows") && self.selftest.is_none() {
            if self.showing.is_some() || self.page == Page::Edit { 33 } else { 50 }
        } else {
            16
        };
        Subscription::batch([
            iced::time::every(Duration::from_millis(tick_ms)).map(|_| Msg::Tick),
            window::resize_events().map(|(id, s)| Msg::Resized(id, s)),
            window::close_events().map(Msg::Closed),
            window::close_requests().map(Msg::CloseRequested),
            window::events().map(|(_, e)| match e { window::Event::FileDropped(p) => Msg::Dropped(p), _ => Msg::Ignore }),
            keyboard::listen().map(|e| match e {
                keyboard::Event::KeyPressed { key, modifiers, .. } => Msg::Key(key, modifiers),
                keyboard::Event::ModifiersChanged(m) => Msg::Mods { shift: m.shift(), ctrl: m.control() || m.command() },
                _ => Msg::Ignore,
            }),
            iced::event::listen_with(|ev, _status, id| match ev {
                iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => Some(Msg::MouseDown(id)),
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => Some(Msg::MouseUp),
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => Some(Msg::CursorMove(position)),
                iced::Event::Touch(iced::touch::Event::FingerPressed { .. }) => Some(Msg::MouseDown(id)),
                iced::Event::Touch(iced::touch::Event::FingerMoved { position, .. }) => Some(Msg::CursorMove(position)),
                iced::Event::Touch(iced::touch::Event::FingerLifted { .. } | iced::touch::Event::FingerLost { .. }) => Some(Msg::MouseUp),
                _ => None,
            }),
        ])
    }
}

/// Thư mục Tải về của người dùng (nơi gợi ý lưu video).
fn dirs_next_download() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let d = home.join("Downloads");
    Some(if d.is_dir() { d } else { home })
}

/// Xem [`App::ai_pages`].
fn pages_for_ai(ticked: &std::collections::BTreeSet<usize>, picked: bool, idx: usize) -> Vec<usize> {
    if !ticked.is_empty() { ticked.iter().copied().collect() } else if picked { vec![idx] } else { vec![] }
}

#[cfg(test)]
mod page_tests {
    use super::pages_for_ai;

    #[test]
    fn moi_mo_chua_chon_trang() {
        let none = Default::default();
        assert!(pages_for_ai(&none, false, 0).is_empty());
        assert_eq!(pages_for_ai(&none, true, 3), vec![3]);
        assert_eq!(pages_for_ai(&[1, 2].into(), true, 3), vec![1, 2]);
    }
}
