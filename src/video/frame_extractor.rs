use crate::error::Result;
use crate::video::{FfmpegCommand, VideoMetadata};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub struct FrameExtractor {
    ffmpeg: FfmpegCommand,
    temp_dir: TempDir,
}

impl FrameExtractor {
    pub fn new(ffmpeg_path: Option<&Path>) -> Result<Self> {
        let temp_dir = TempDir::new()?;
        let ffmpeg = FfmpegCommand::new(ffmpeg_path);

        Ok(Self { ffmpeg, temp_dir })
    }

    pub fn extract(
        &self,
        input: &Path,
        fps: f64,
        start_time: Option<&str>,
        duration: Option<&str>,
    ) -> Result<Vec<PathBuf>> {
        self.ffmpeg
            .extract_frames(input, self.temp_dir.path(), fps, start_time, duration)
    }

    pub fn temp_dir(&self) -> &Path {
        self.temp_dir.path()
    }
}

pub fn calculate_output_dimensions(
    target_width: u32,
    target_height: Option<u32>,
    source: &VideoMetadata,
    char_aspect: f32,
) -> (u32, u32) {
    let source_ratio = source.width as f32 / source.height as f32;

    match target_height {
        Some(h) => (target_width, h),
        None => {
            // Auto-calculate height to maintain aspect ratio
            // Account for character being taller than wide
            let height = (target_width as f32 / source_ratio * char_aspect).round() as u32;
            (target_width, height.max(1))
        }
    }
}
