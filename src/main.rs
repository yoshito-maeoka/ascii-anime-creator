use clap::Parser;
use std::process::ExitCode;

mod ascii;
mod cli;
mod error;
mod output;
mod processing;
mod progress;
mod video;

use cli::{check_ffmpeg, validate_fps, validate_input_file, validate_output_file, validate_width};
use cli::{Cli, Commands};
use error::Result;
use output::{write_animation, OutputFormat};
use processing::Pipeline;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Convert(args) => cmd_convert(args, cli.verbose, cli.quiet),
        Commands::Info(args) => cmd_info(args),
        Commands::Preview(args) => cmd_preview(args),
        Commands::Charsets => cmd_charsets(),
    }
}

fn cmd_convert(args: cli::ConvertArgs, verbose: bool, quiet: bool) -> Result<()> {
    // Validate inputs
    validate_input_file(&args.input)?;
    validate_output_file(&args.output, args.overwrite)?;
    validate_fps(args.fps)?;
    validate_width(args.width)?;

    if args.edge_detection {
        cli::validate_edge_thresholds(args.edge_low_threshold, args.edge_high_threshold)?;
    }

    // Check ffmpeg
    let ffmpeg_version = check_ffmpeg(args.ffmpeg_path.as_deref())?;

    let show_progress = verbose && !quiet;

    if show_progress {
        eprintln!("ascii-anime v{}", env!("CARGO_PKG_VERSION"));
        eprintln!("Using {}", ffmpeg_version);
        eprintln!();
        eprintln!("Input: {}", args.input.display());
        eprintln!("Output: {}", args.output.display());
        eprintln!();
    }

    // Create and run pipeline
    let pipeline = Pipeline::new(args.clone())?;
    let animation = pipeline.run(show_progress)?;

    // Write output
    let format = OutputFormat::from_path(&args.output)?;
    write_animation(&animation, &args.output, format, args.pretty)?;

    if show_progress {
        let duration_secs = animation.frame_count as f64 / animation.fps;
        eprintln!();
        eprintln!(
            "Done! Generated {} frames ({:.1}s at {} fps)",
            animation.frame_count,
            duration_secs,
            animation.fps
        );
        eprintln!(
            "Output size: {}x{} characters",
            animation.max_width, animation.lines_per_frame
        );
    }

    Ok(())
}

fn cmd_info(args: cli::InfoArgs) -> Result<()> {
    validate_input_file(&args.input)?;

    let meta = video::extract_metadata(&args.input, args.ffmpeg_path.as_deref())?;

    println!("Video Information");
    println!("=================");
    println!("File: {}", args.input.display());
    println!("Resolution: {}x{}", meta.width, meta.height);
    println!("Frame rate: {:.2} fps", meta.fps);
    println!("Duration: {:.2} seconds", meta.duration);
    println!("Codec: {}", meta.codec);
    println!();
    println!("Estimated frames at different rates:");
    for fps in [5.0, 10.0, 15.0, 24.0, 30.0] {
        let frames = (meta.duration * fps).ceil() as u32;
        println!("  {} fps: {} frames", fps, frames);
    }

    Ok(())
}

fn cmd_preview(args: cli::PreviewArgs) -> Result<()> {
    validate_input_file(&args.input)?;
    validate_fps(args.fps)?;
    validate_width(args.width)?;

    eprintln!("Preview mode is not yet implemented.");
    eprintln!("Use 'convert' command to generate output, then view with a web player.");

    Ok(())
}

fn cmd_charsets() -> Result<()> {
    println!("Available Character Sets");
    println!("========================");
    println!();
    println!("standard (default):");
    println!("  70 levels of shading using ASCII characters");
    println!(
        "  Characters: $@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\\|()1{{}}[]?-_+~<>i!lI;:,\"^`'. "
    );
    println!();
    println!("minimal:");
    println!("  10 levels of shading for simpler output");
    println!("  Characters: @%#*+=-:. ");
    println!();
    println!("blocks:");
    println!("  5 levels using Unicode block characters");
    println!(
        "  Characters: \u{2588}\u{2593}\u{2592}\u{2591} (full, dark, medium, light, empty)"
    );
    println!();
    println!("braille:");
    println!("  256 patterns using Unicode braille (U+2800-U+28FF)");
    println!("  Each character represents a 2x4 pixel block");
    println!("  Provides 4x higher resolution than standard charsets");
    println!();
    println!("extended:");
    println!("  60 levels optimized for visual clarity");
    println!();
    println!("Use --custom-charset \"CHARS\" to define your own (dark to light)");

    Ok(())
}
