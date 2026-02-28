use crate::error::{AsciiAnimeError, Result};
use std::path::Path;
use std::process::Command;

pub struct FfmpegCommand {
    pub ffmpeg_path: String,
}

impl FfmpegCommand {
    pub fn new(ffmpeg_path: Option<&Path>) -> Self {
        let path = ffmpeg_path
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "ffmpeg".to_string());

        Self { ffmpeg_path: path }
    }

    pub fn extract_frames(
        &self,
        input: &Path,
        output_dir: &Path,
        fps: f64,
        start_time: Option<&str>,
        duration: Option<&str>,
    ) -> Result<Vec<std::path::PathBuf>> {
        let mut cmd = Command::new(&self.ffmpeg_path);

        // Input options
        if let Some(start) = start_time {
            cmd.args(["-ss", start]);
        }

        cmd.args(["-i"]);
        cmd.arg(input);

        // Duration
        if let Some(dur) = duration {
            cmd.args(["-t", dur]);
        }

        // Output options
        cmd.args([
            "-vf",
            &format!("fps={}", fps),
            "-q:v",
            "2", // High quality JPEG
        ]);

        let output_pattern = output_dir.join("frame_%06d.jpg");
        cmd.arg(&output_pattern);

        // Overwrite without asking
        cmd.arg("-y");

        // Hide banner
        cmd.args(["-hide_banner", "-loglevel", "error"]);

        let output = cmd.output().map_err(|_| AsciiAnimeError::FfmpegNotFound)?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AsciiAnimeError::FfmpegError {
                message: stderr.to_string(),
            });
        }

        // Collect extracted frame paths
        collect_frame_paths(output_dir)
    }
}

fn collect_frame_paths(dir: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e == "jpg")
                .unwrap_or(false)
        })
        .collect();

    paths.sort();

    if paths.is_empty() {
        return Err(AsciiAnimeError::FfmpegError {
            message: "No frames extracted".to_string(),
        });
    }

    Ok(paths)
}
