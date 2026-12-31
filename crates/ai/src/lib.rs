//! Trợ lý AI làm slide của OpenDeck (bản Rust), chuyển từ src/ai/*.js của bản Electron.
//!
//! - `service::AiService`: lệnh cho giao diện (`api(tên, tham số)` + các hàm cùng tên) và luồng sự kiện.
//! - `deckops::{DeckOps, Screenshotter}`: app cắm crate `edit` / `capture` vào; `FileDeck`, `NoScreens` là bản mặc định.
//! - `accounts`, `run`, `gemini`, `mcp`: tài khoản Claude/ChatGPT/Gemini, chạy CLI headless, máy chủ MCP cục bộ.
//! - `tools`, `guard`, `context`, `history`, `attach`, `prompt`: công cụ sửa slide, chặn nội dung nguy hiểm,
//!   ngữ cảnh gửi AI, sổ trò chuyện, file đính kèm, lời dặn hệ thống + khuôn bộ slide.

pub mod accounts;
pub mod api;
pub mod ask;
pub mod attach;
pub mod brandkit;
pub mod brandkit_ai;
pub mod context;
pub mod copilot;
pub mod deckops;
pub mod gemini;
pub mod guard;
pub mod history;
pub mod i18n;
pub mod kho;
pub mod library;
pub mod khuon;
pub mod maket;
pub mod mau;
pub mod mcp;
pub mod prompt;
pub mod router;
pub mod run;
pub mod sandbox;
pub mod service;
pub mod spell;
pub mod tools;
pub mod util;
pub mod vault_suggest;

pub use deckops::{changed_slides, DeckOps, DeckView, FileDeck, NoScreens, Screenshotter};
pub use replica::fonts as replica_fonts;
pub use replica::import_headless;
pub use service::{AiConfig, AiEvent, AiService, SendArgs, UiEvent};
pub use tokio_util::sync::CancellationToken;
