use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "ascii-anime",
    author,
    version,
    about = "Convert video to ASCII animation data",
    long_about = "A powerful tool for converting video files to ASCII art animations \
                  in JSON/YAML format for web playback."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Convert video to ASCII animation
    Convert(ConvertArgs),

    /// Display video information without converting
    Info(InfoArgs),

    /// Preview ASCII output in terminal
    Preview(PreviewArgs),

    /// List available character sets
    Charsets,
}

#[derive(Parser, Debug, Clone)]
pub struct ConvertArgs {
    // === Input/Output (FFmpeg-style) ===
    /// Input video file
    #[arg(short = 'i', long = "input", value_name = "FILE")]
    pub input: PathBuf,

    /// Output file (JSON or YAML based on extension)
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    pub output: PathBuf,

    // === Dimensions ===
    /// Output width in characters
    #[arg(short = 'w', long = "width", default_value = "80", value_name = "COLS")]
    pub width: u32,

    /// Output height in characters (auto-calculated if not specified)
    #[arg(short = 'H', long = "height", value_name = "ROWS")]
    pub height: Option<u32>,

    /// Resolution preset (overrides width/height)
    #[arg(long = "resolution", value_name = "PRESET")]
    pub resolution: Option<ResolutionArg>,

    /// Aspect ratio correction factor (default: 0.5 for typical terminal fonts)
    #[arg(long = "aspect", default_value = "0.5", value_name = "RATIO")]
    pub aspect_ratio: f32,

    // === Frame Rate ===
    /// Output frame rate (fps)
    #[arg(short = 'r', long = "fps", default_value = "10", value_name = "FPS")]
    pub fps: f64,

    /// Start time (seconds or HH:MM:SS)
    #[arg(short = 's', long = "start", value_name = "TIME")]
    pub start_time: Option<String>,

    /// Duration to convert (seconds or HH:MM:SS)
    #[arg(short = 't', long = "duration", value_name = "TIME")]
    pub duration: Option<String>,

    // === Character Set ===
    /// Character set to use
    #[arg(short = 'c', long = "charset", default_value = "standard", value_name = "SET")]
    pub charset: CharsetArg,

    /// Custom character ramp (dark to light)
    #[arg(long = "custom-charset", value_name = "CHARS")]
    pub custom_charset: Option<String>,

    /// Invert character mapping (for light backgrounds)
    #[arg(long = "invert")]
    pub invert: bool,

    // === Color ===
    /// Color output mode
    #[arg(long = "color", default_value = "none", value_name = "MODE")]
    pub color_mode: ColorModeArg,

    // === Image Adjustments ===
    /// Brightness adjustment (-100 to 100, default: 0)
    #[arg(long = "brightness", default_value = "0", value_name = "VALUE")]
    pub brightness: i32,

    /// Contrast adjustment (-100 to 100, default: 0)
    #[arg(long = "contrast", default_value = "0", value_name = "VALUE")]
    pub contrast: i32,

    /// Saturation adjustment (-100 to 100, default: 0)
    #[arg(long = "saturation", default_value = "0", value_name = "VALUE")]
    pub saturation: i32,

    // === Edge Detection ===
    /// Enable edge detection
    #[arg(short = 'e', long = "edges")]
    pub edge_detection: bool,

    /// Edge detection algorithm
    #[arg(long = "edge-algo", default_value = "canny", value_name = "ALGO")]
    pub edge_algorithm: EdgeAlgorithmArg,

    /// Edge detection low threshold (0-1000)
    #[arg(long = "edge-low", default_value = "50", value_name = "THRESHOLD")]
    pub edge_low_threshold: f32,

    /// Edge detection high threshold (0-1000)
    #[arg(long = "edge-high", default_value = "100", value_name = "THRESHOLD")]
    pub edge_high_threshold: f32,

    /// Edge blend factor with luminance (0.0-1.0)
    #[arg(long = "edge-blend", default_value = "0.3", value_name = "FACTOR")]
    pub edge_blend: f32,

    // === Output Options ===
    /// Pretty print output (not minified)
    #[arg(long = "pretty")]
    pub pretty: bool,

    /// Force overwrite output file
    #[arg(short = 'y', long = "overwrite")]
    pub overwrite: bool,

    // === Performance ===
    /// Number of worker threads (default: CPU count)
    #[arg(short = 'j', long = "threads", value_name = "NUM")]
    pub threads: Option<usize>,

    /// Path to FFmpeg binary (if not in PATH)
    #[arg(long = "ffmpeg-path", value_name = "PATH")]
    pub ffmpeg_path: Option<PathBuf>,
}

#[derive(Parser, Debug)]
pub struct InfoArgs {
    /// Input video file
    #[arg(short = 'i', long = "input", value_name = "FILE")]
    pub input: PathBuf,

    /// Path to FFmpeg binary (if not in PATH)
    #[arg(long = "ffmpeg-path", value_name = "PATH")]
    pub ffmpeg_path: Option<PathBuf>,
}

#[derive(Parser, Debug)]
pub struct PreviewArgs {
    /// Input video file
    #[arg(short = 'i', long = "input", value_name = "FILE")]
    pub input: PathBuf,

    /// Output width in characters
    #[arg(short = 'w', long = "width", default_value = "80", value_name = "COLS")]
    pub width: u32,

    /// Character set to use
    #[arg(short = 'c', long = "charset", default_value = "standard", value_name = "SET")]
    pub charset: CharsetArg,

    /// Color output mode
    #[arg(long = "color", default_value = "none", value_name = "MODE")]
    pub color_mode: ColorModeArg,

    /// Frame rate (fps)
    #[arg(short = 'r', long = "fps", default_value = "10", value_name = "FPS")]
    pub fps: f64,

    /// Path to FFmpeg binary (if not in PATH)
    #[arg(long = "ffmpeg-path", value_name = "PATH")]
    pub ffmpeg_path: Option<PathBuf>,
}

#[derive(ValueEnum, Clone, Debug, Default)]
pub enum CharsetArg {
    #[default]
    Standard,
    Minimal,
    Blocks,
    Braille,
    Extended,
}

#[derive(ValueEnum, Clone, Debug, Default)]
pub enum ColorModeArg {
    #[default]
    None,
    Ansi256,
    Truecolor,
}

#[derive(ValueEnum, Clone, Debug, Default)]
pub enum EdgeAlgorithmArg {
    Sobel,
    #[default]
    Canny,
}

#[derive(ValueEnum, Clone, Debug)]
pub enum ResolutionArg {
    /// 40 columns (tiny)
    Tiny,
    /// 60 columns (small)
    Small,
    /// 80 columns (medium, default terminal width)
    Medium,
    /// 120 columns (large)
    Large,
    /// 160 columns (xlarge)
    Xlarge,
    /// 200 columns (huge)
    Huge,
}

impl ResolutionArg {
    pub fn to_width(&self) -> u32 {
        match self {
            ResolutionArg::Tiny => 40,
            ResolutionArg::Small => 60,
            ResolutionArg::Medium => 80,
            ResolutionArg::Large => 120,
            ResolutionArg::Xlarge => 160,
            ResolutionArg::Huge => 200,
        }
    }
}
