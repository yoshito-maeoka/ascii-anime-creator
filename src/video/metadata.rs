use crate::error::{AsciiAnimeError, Result};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct VideoMetadata {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration: f64,
    pub codec: String,
}

pub fn extract_metadata(input: &Path, ffprobe_path: Option<&Path>) -> Result<VideoMetadata> {
    let ffprobe = ffprobe_path
        .map(|p| {
            // If ffmpeg path is given, try to use ffprobe in the same directory
            let parent = p.parent().unwrap_or(Path::new(""));
            parent.join("ffprobe")
        })
        .unwrap_or_else(|| "ffprobe".into());

    let output = Command::new(&ffprobe)
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            "-select_streams",
            "v:0",
        ])
        .arg(input)
        .output()
        .map_err(|_| AsciiAnimeError::FfmpegNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AsciiAnimeError::MetadataParseError {
            message: stderr.to_string(),
        });
    }

    let json_str = String::from_utf8_lossy(&output.stdout);
    parse_ffprobe_output(&json_str)
}

fn parse_ffprobe_output(json_str: &str) -> Result<VideoMetadata> {
    let json: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| AsciiAnimeError::MetadataParseError {
            message: format!("Failed to parse ffprobe JSON: {}", e),
        })?;

    let streams = json["streams"]
        .as_array()
        .ok_or_else(|| AsciiAnimeError::MetadataParseError {
            message: "No streams found in video".to_string(),
        })?;

    let video_stream = streams.first().ok_or_else(|| AsciiAnimeError::MetadataParseError {
        message: "No video stream found".to_string(),
    })?;

    let width = video_stream["width"]
        .as_u64()
        .ok_or_else(|| AsciiAnimeError::MetadataParseError {
            message: "Could not read video width".to_string(),
        })? as u32;

    let height = video_stream["height"]
        .as_u64()
        .ok_or_else(|| AsciiAnimeError::MetadataParseError {
            message: "Could not read video height".to_string(),
        })? as u32;

    let fps = parse_frame_rate(video_stream)?;

    let duration = parse_duration(&json, video_stream)?;

    let codec = video_stream["codec_name"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();

    Ok(VideoMetadata {
        width,
        height,
        fps,
        duration,
        codec,
    })
}

fn parse_frame_rate(stream: &serde_json::Value) -> Result<f64> {
    // Try r_frame_rate first (e.g., "30/1" or "30000/1001")
    if let Some(rate_str) = stream["r_frame_rate"].as_str() {
        if let Some(fps) = parse_fraction(rate_str) {
            return Ok(fps);
        }
    }

    // Try avg_frame_rate
    if let Some(rate_str) = stream["avg_frame_rate"].as_str() {
        if let Some(fps) = parse_fraction(rate_str) {
            return Ok(fps);
        }
    }

    // Default to 30 fps
    Ok(30.0)
}

fn parse_fraction(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() == 2 {
        let num: f64 = parts[0].parse().ok()?;
        let den: f64 = parts[1].parse().ok()?;
        if den > 0.0 {
            return Some(num / den);
        }
    }
    s.parse().ok()
}

fn parse_duration(json: &serde_json::Value, stream: &serde_json::Value) -> Result<f64> {
    // Try stream duration
    if let Some(dur_str) = stream["duration"].as_str() {
        if let Ok(dur) = dur_str.parse::<f64>() {
            return Ok(dur);
        }
    }

    // Try format duration
    if let Some(dur_str) = json["format"]["duration"].as_str() {
        if let Ok(dur) = dur_str.parse::<f64>() {
            return Ok(dur);
        }
    }

    Err(AsciiAnimeError::MetadataParseError {
        message: "Could not determine video duration".to_string(),
    })
}
