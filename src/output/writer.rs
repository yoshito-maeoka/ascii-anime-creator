use crate::error::{AsciiAnimeError, Result};
use crate::output::{serialize_animation, AsciiAnimation, OutputFormat};
use std::fs;
use std::path::Path;

pub fn write_animation(
    animation: &AsciiAnimation,
    path: &Path,
    format: OutputFormat,
    pretty: bool,
) -> Result<()> {
    // Create parent directory if it doesn't exist
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).map_err(|_| AsciiAnimeError::OutputDirectoryError {
                path: parent.to_path_buf(),
            })?;
        }
    }

    let content = serialize_animation(animation, format, pretty)?;
    fs::write(path, content)?;

    Ok(())
}
