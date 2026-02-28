use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AsciiAnimeError {
    // Input Errors
    #[error("Input file not found: {path}")]
    InputNotFound { path: PathBuf },

    #[error("Unsupported video format: {extension}")]
    UnsupportedFormat { extension: String },

    #[error("Invalid parameter '{param}': {reason}")]
    InvalidParameter { param: String, reason: String },

    // FFmpeg Errors
    #[error("FFmpeg not found. Please install FFmpeg and ensure it's in your PATH")]
    FfmpegNotFound,

    #[error("FFmpeg execution failed: {message}")]
    FfmpegError { message: String },

    #[error("Failed to parse video metadata: {message}")]
    MetadataParseError { message: String },

    // Processing Errors
    #[error("Failed to load frame {index}: {message}")]
    FrameLoadError { index: usize, message: String },

    #[error("Image processing error: {message}")]
    ProcessingError { message: String },

    // Output Errors
    #[error("Output file already exists: {path}. Use -y/--overwrite to replace")]
    OutputExists { path: PathBuf },

    #[error("Failed to create output directory: {path}")]
    OutputDirectoryError { path: PathBuf },

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, AsciiAnimeError>;
