use crate::error::{AsciiAnimeError, Result};
use std::path::Path;
use std::process::Command;

pub fn validate_input_file(path: &Path) -> Result<()> {
    if !path.exists() {
        return Err(AsciiAnimeError::InputNotFound {
            path: path.to_path_buf(),
        });
    }

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let supported_formats = [
        "mp4", "mkv", "avi", "mov", "webm", "flv", "wmv", "m4v", "gif",
    ];

    if !supported_formats.contains(&extension.as_str()) {
        return Err(AsciiAnimeError::UnsupportedFormat { extension });
    }

    Ok(())
}

pub fn validate_output_file(path: &Path, overwrite: bool) -> Result<()> {
    if path.exists() && !overwrite {
        return Err(AsciiAnimeError::OutputExists {
            path: path.to_path_buf(),
        });
    }

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let supported_formats = ["json", "yaml", "yml"];

    if !supported_formats.contains(&extension.as_str()) {
        return Err(AsciiAnimeError::InvalidParameter {
            param: "output".to_string(),
            reason: format!(
                "Output format must be .json, .yaml, or .yml, got .{}",
                extension
            ),
        });
    }

    Ok(())
}

pub fn validate_fps(fps: f64) -> Result<()> {
    if fps <= 0.0 || fps > 120.0 {
        return Err(AsciiAnimeError::InvalidParameter {
            param: "fps".to_string(),
            reason: format!("FPS must be between 0 and 120, got {}", fps),
        });
    }
    Ok(())
}

pub fn validate_width(width: u32) -> Result<()> {
    if width == 0 || width > 1000 {
        return Err(AsciiAnimeError::InvalidParameter {
            param: "width".to_string(),
            reason: format!("Width must be between 1 and 1000, got {}", width),
        });
    }
    Ok(())
}

pub fn validate_edge_thresholds(low: f32, high: f32) -> Result<()> {
    if low < 0.0 || low > 1000.0 {
        return Err(AsciiAnimeError::InvalidParameter {
            param: "edge-low".to_string(),
            reason: format!("Low threshold must be between 0 and 1000, got {}", low),
        });
    }
    if high < 0.0 || high > 1000.0 {
        return Err(AsciiAnimeError::InvalidParameter {
            param: "edge-high".to_string(),
            reason: format!("High threshold must be between 0 and 1000, got {}", high),
        });
    }
    if low >= high {
        return Err(AsciiAnimeError::InvalidParameter {
            param: "edge-low/edge-high".to_string(),
            reason: format!(
                "Low threshold ({}) must be less than high threshold ({})",
                low, high
            ),
        });
    }
    Ok(())
}

pub fn check_ffmpeg(ffmpeg_path: Option<&Path>) -> Result<String> {
    let ffmpeg = ffmpeg_path
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "ffmpeg".to_string());

    let output = Command::new(&ffmpeg)
        .arg("-version")
        .output()
        .map_err(|_| AsciiAnimeError::FfmpegNotFound)?;

    if !output.status.success() {
        return Err(AsciiAnimeError::FfmpegNotFound);
    }

    let version_output = String::from_utf8_lossy(&output.stdout);
    let version = version_output
        .lines()
        .next()
        .unwrap_or("unknown version")
        .to_string();

    Ok(version)
}
