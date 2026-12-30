//! Tầng 2: Headless Chrome/Edge DOM Snapshot cho file HTML/SPA dựng slide động bằng JS (React/Babel/Vue/Tailwind CDN).
//!
//! Tuân thủ AGENTS.md: LUÔN gọi `capture::Capturer::launch` (không gọi trực tiếp `chromiumoxide::Browser::launch`).

use capture::{Capturer, LaunchOpts};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const MAX_HEADLESS_SLIDES: usize = 80;

const SNAPSHOT_JS: &str = r##"(function(){
  var css = '';
  try {
    for (var i = 0; i < document.styleSheets.length; i++) {
      var ss = document.styleSheets[i];
      try {
        if (ss.cssRules) {
          for (var j = 0; j < ss.cssRules.length; j++) css += ss.cssRules[j].cssText + '\n';
        }
      } catch (_e) {}
    }
  } catch (_e2) {}
  var clone = document.body.cloneNode(true);
  clone.querySelectorAll('script, .hud-bar, .hud-controls, #bar, .presentation-controls, .slide-controls').forEach(function(n){ n.remove(); });
  var html = clone.innerHTML;
  var txt = (clone.textContent || '').replace(/\s+/g, ' ').trim();
  return {
    title: document.title || '',
    css: css,
    bodyHtml: html,
    sig: html.length + ':' + txt.slice(0, 160) + ':' + txt.slice(-80)
  };
})()"##;

const NEXT_JS: &str = r##"(function(){
  try {
    if (window.Reveal && typeof window.Reveal.next === 'function') {
      var idx = window.Reveal.getIndices ? JSON.stringify(window.Reveal.getIndices()) : '';
      window.Reveal.next();
      var idx2 = window.Reveal.getIndices ? JSON.stringify(window.Reveal.getIndices()) : '';
      return idx !== idx2 ? 'reveal' : 'reveal-end';
    }
  } catch (_e) {}
  var btn = document.querySelector('[aria-label*="next" i], button.next, .navigate-right:not([disabled]), #nextBtn, #btnNext');
  if (btn && !btn.disabled) { btn.click(); return 'click'; }
  var ev = new KeyboardEvent('keydown', { key: 'ArrowRight', code: 'ArrowRight', keyCode: 39, which: 39, bubbles: true });
  document.dispatchEvent(ev);
  window.dispatchEvent(ev);
  return 'key';
})()"##;

fn guess_mime(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        _ => "application/octet-stream",
    }
}

async fn start_local_server(base_dir: PathBuf) -> Result<(u16, tokio::task::JoinHandle<()>), String> {
    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(|e| format!("Không mở được cổng cục bộ: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let canon_base = std::fs::canonicalize(&base_dir).unwrap_or(base_dir);
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else { break };
            let root = canon_base.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let Ok(n) = sock.read(&mut buf).await else { return };
                if n == 0 { return; }
                let req = String::from_utf8_lossy(&buf[..n]);
                let raw_path = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
                let path_only = raw_path.split(['?', '#']).next().unwrap_or("/").trim_start_matches('/');
                let rel = percent_decode(path_only);
                let target = root.join(if rel.is_empty() { "index.html" } else { &rel });
                let resp = match std::fs::canonicalize(&target) {
                    Ok(canon) if canon.starts_with(&root) && canon.is_file() => match std::fs::read(&canon) {
                        Ok(body) => {
                            let hdr = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                guess_mime(&canon),
                                body.len()
                            );
                            let mut v = hdr.into_bytes();
                            v.extend_from_slice(&body);
                            v
                        }
                        Err(_) => b"HTTP/1.1 500 Err\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                    },
                    _ => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                };
                let _ = sock.write_all(&resp).await;
            });
        }
    });
    Ok((port, task))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hx = |c: u8| (c as char).to_digit(16);
            if let (Some(h), Some(l)) = (hx(b[i + 1]), hx(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn encode_path_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Dựng lại bộ slide từ file HTML/SPA động bằng Headless Chrome/Edge DOM Snapshot vào `dest_deck_root`.
/// Trả về số slide đã chụp được.
pub async fn import_headless(source: &Path, dest_deck_root: &Path) -> Result<usize, String> {
    if !source.is_file() {
        return Err(format!("Không tìm thấy file nguồn để dựng lại: {}", source.display()));
    }
    let base_dir = source.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
    let file_name = source.file_name().ok_or("Tên file nguồn không hợp lệ.")?.to_string_lossy().into_owned();
    let (port, server_task) = start_local_server(base_dir).await?;
    let url = format!("http://127.0.0.1:{port}/{}", encode_path_component(&file_name));

    let res = async {
        let cap = Capturer::launch(LaunchOpts::default()).await.map_err(|e| format!("Không khởi chạy được trình duyệt ẩn: {e}"))?;
        let r = async {
            let tab = cap.open_local_page(&url, 1920, 1080, 900).await.map_err(|e| e.to_string())?;
            let mut captured: Vec<(String, String)> = Vec::new();
            let mut css_blob = String::new();
            let mut seen_sigs = HashSet::new();
            let mut stagnant = 0usize;

            for idx in 0..MAX_HEADLESS_SLIDES {
                let snap = tab.eval(SNAPSHOT_JS).await.map_err(|e| e.to_string())?;
                let sig = snap.get("sig").and_then(Value::as_str).unwrap_or("").to_string();
                let body_html = snap.get("bodyHtml").and_then(Value::as_str).unwrap_or("").to_string();
                let title = snap
                    .get("title")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|t| format!("{t} ({})", idx + 1))
                    .unwrap_or_else(|| format!("Slide {}", idx + 1));

                if idx == 0 {
                    css_blob = snap.get("css").and_then(Value::as_str).unwrap_or("").to_string();
                }
                if !body_html.trim().is_empty() && seen_sigs.insert(sig) {
                    captured.push((title, body_html));
                    stagnant = 0;
                } else {
                    stagnant += 1;
                    if stagnant >= 2 {
                        break;
                    }
                }
                let mv = tab.eval(NEXT_JS).await.ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
                if mv == "reveal-end" {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(380)).await;
            }
            tab.close().await;
            if captured.is_empty() {
                return Err("Trình duyệt ẩn không chụp được nội dung slide nào.".into());
            }

            let assets_dir = dest_deck_root.join("assets/imported");
            let slides_dir = dest_deck_root.join("slides");
            std::fs::create_dir_all(&assets_dir).map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&slides_dir).map_err(|e| e.to_string())?;
            std::fs::write(assets_dir.join("headless.css"), css_blob.as_bytes()).map_err(|e| e.to_string())?;
            std::fs::write(
                assets_dir.join("compat.css"),
                "html,body{margin:0;padding:0;width:1920px;height:1080px;overflow:hidden;background:transparent}.stage{width:1920px;height:1080px;position:relative}",
            )
            .map_err(|e| e.to_string())?;

            let mut slides_json = Vec::new();
            for (i, (stitle, body_html)) in captured.iter().enumerate() {
                let rel = format!("slides/{:02}.html", i + 1);
                let doc = format!(
                    "<!doctype html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>{}</title>\
                    <link rel=\"stylesheet\" href=\"../assets/imported/headless.css\">\
                    <link rel=\"stylesheet\" href=\"../assets/imported/compat.css\"></head>\
                    <body><main class=\"stage\">{}</main></body></html>",
                    stitle.replace('&', "&amp;").replace('<', "&lt;"),
                    body_html
                );
                std::fs::write(dest_deck_root.join(&rel), doc.as_bytes()).map_err(|e| e.to_string())?;
                slides_json.push(json!({ "file": rel, "title": stitle, "notes": "" }));
            }

            let deck_title = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Imported SPA".into());
            let deck_doc = json!({ "title": deck_title, "size": [1920, 1080], "slides": slides_json });
            std::fs::write(dest_deck_root.join("deck.json"), serde_json::to_vec_pretty(&deck_doc).unwrap()).map_err(|e| e.to_string())?;

            let meta_path = dest_deck_root.join("import-meta.json");
            let mut meta_val: Value = std::fs::read_to_string(&meta_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| json!({ "version": 1, "sourcePath": source.display().to_string(), "sourceName": file_name }));
            if let Some(obj) = meta_val.as_object_mut() {
                obj.insert("detector".into(), json!("headless_dom_snapshot"));
                obj.insert("slideCount".into(), json!(captured.len()));
                obj.insert("needsHeadless".into(), json!(false));
                obj.insert("headlessUsed".into(), json!(true));
            }
            let _ = std::fs::write(&meta_path, serde_json::to_vec_pretty(&meta_val).unwrap());
            Ok(captured.len())
        }
        .await;
        cap.close().await;
        r
    }
    .await;

    server_task.abort();
    res
}
