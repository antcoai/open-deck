//! Crate `video`: chuyển bộ slide HTML thành video MP4 1080p có lời đọc Blaze TTS & phụ đề WebVTT.

pub mod blaze;
pub mod plan;
pub mod render;
pub mod service;

pub use blaze::{BlazeClient, VoiceInfo, DEFAULT_VOICE};
pub use plan::{build_plan, build_plan_with_subs, format_extra_vtt, format_vtt, sub_lines, PlanInput, SlidePlan, FPS};
pub use render::{find_ffmpeg, render_video, RenderOpts, RenderSlide};
pub use service::{CreateVideoReq, ExtraSubtitle, SlideScript, VideoEvent, VideoMeta, VideoService};

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn ffmpeg_smoke_encode_if_installed() {
        let Some(ff) = find_ffmpeg() else {
            return;
        };
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("smoke.mp4");
        render::smoke_encode_black_mp4(&ff, &out).await.unwrap();
        assert!(std::fs::metadata(&out).unwrap().len() > 1000);
    }
}
