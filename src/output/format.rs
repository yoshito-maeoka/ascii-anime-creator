use crate::error::{AsciiAnimeError, Result};
use crate::output::AsciiAnimation;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputFormat {
    Json,
    Yaml,
}

impl OutputFormat {
    pub fn from_path(path: &Path) -> Result<Self> {
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match extension.as_str() {
            "json" => Ok(OutputFormat::Json),
            "yaml" | "yml" => Ok(OutputFormat::Yaml),
            _ => Err(AsciiAnimeError::InvalidParameter {
                param: "output".to_string(),
                reason: format!(
                    "Output format must be .json, .yaml, or .yml, got .{}",
                    extension
                ),
            }),
        }
    }
}

pub fn serialize_animation(
    animation: &AsciiAnimation,
    format: OutputFormat,
    pretty: bool,
) -> Result<String> {
    match format {
        OutputFormat::Json => {
            if pretty {
                serde_json::to_string_pretty(animation).map_err(AsciiAnimeError::from)
            } else {
                serde_json::to_string(animation).map_err(AsciiAnimeError::from)
            }
        }
        OutputFormat::Yaml => {
            serde_yml::to_string(animation).map_err(|e| AsciiAnimeError::ProcessingError {
                message: format!("YAML serialization error: {}", e),
            })
        }
    }
}
