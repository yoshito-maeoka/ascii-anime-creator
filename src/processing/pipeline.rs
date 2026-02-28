use crate::ascii::{resize_for_ascii, to_grayscale, AsciiConverter};
use crate::cli::{ColorModeArg, ConvertArgs};
use crate::error::Result;
use crate::output::{build_frame, AsciiAnimation};
use crate::processing::{apply_edge_enhancement, EdgeConfig};
use crate::video::{calculate_output_dimensions, extract_metadata, FrameExtractor, VideoMetadata};

use image::{DynamicImage, Rgb};
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::path::PathBuf;

pub struct Pipeline {
    args: ConvertArgs,
    video_meta: VideoMetadata,
    output_width: u32,
    output_height: u32,
}

impl Pipeline {
    pub fn new(args: ConvertArgs) -> Result<Self> {
        let video_meta = extract_metadata(&args.input, args.ffmpeg_path.as_deref())?;

        // Handle resolution preset
        let width = if let Some(ref res) = args.resolution {
            res.to_width()
        } else {
            args.width
        };

        let (output_width, output_height) = calculate_output_dimensions(
            width,
            args.height,
            &video_meta,
            args.aspect_ratio,
        );

        Ok(Self {
            args,
            video_meta,
            output_width,
            output_height,
        })
    }

    pub fn run(&self, verbose: bool) -> Result<AsciiAnimation> {
        // Setup converter
        let converter = AsciiConverter::new(
            &self.args.charset,
            self.args.custom_charset.as_deref(),
            self.args.invert,
        )
        .with_color_mode(&self.args.color_mode);

        // Adjust dimensions for braille (each char is 2x4 pixels)
        let (process_width, process_height) = if converter.is_braille() {
            (self.output_width * 2, self.output_height * 4)
        } else {
            (self.output_width, self.output_height)
        };

        // Extract frames
        let extractor = FrameExtractor::new(self.args.ffmpeg_path.as_deref())?;

        if verbose {
            eprintln!("Extracting frames from video...");
        }

        let frame_paths = extractor.extract(
            &self.args.input,
            self.args.fps,
            self.args.start_time.as_deref(),
            self.args.duration.as_deref(),
        )?;

        if verbose {
            eprintln!("Extracted {} frames", frame_paths.len());
        }

        // Setup edge detection config if enabled
        let edge_config = if self.args.edge_detection {
            Some(EdgeConfig {
                algorithm: self.args.edge_algorithm.clone(),
                low_threshold: self.args.edge_low_threshold,
                high_threshold: self.args.edge_high_threshold,
                blend_factor: self.args.edge_blend,
            })
        } else {
            None
        };

        // Image adjustment config
        let adjustments = ImageAdjustments {
            brightness: self.args.brightness,
            contrast: self.args.contrast,
            saturation: self.args.saturation,
        };

        // Setup progress bar
        let progress = if !verbose {
            None
        } else {
            let pb = ProgressBar::new(frame_paths.len() as u64);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} frames ({eta})")
                    .unwrap()
                    .progress_chars("#>-"),
            );
            Some(pb)
        };

        // Process frames in parallel
        let use_color = !matches!(self.args.color_mode, ColorModeArg::None);

        let frames: Vec<String> = frame_paths
            .par_iter()
            .enumerate()
            .map(|(idx, path)| {
                let frame = self.process_frame(
                    path,
                    idx,
                    process_width,
                    process_height,
                    &converter,
                    edge_config.as_ref(),
                    &adjustments,
                    use_color,
                );

                if let Some(ref pb) = progress {
                    pb.inc(1);
                }

                frame
            })
            .collect::<Result<Vec<_>>>()?;

        if let Some(pb) = progress {
            pb.finish_with_message("Processing complete");
        }

        // Build output in new format
        let color_mode = match self.args.color_mode {
            ColorModeArg::None => "none",
            ColorModeArg::Ansi256 => "ansi",
            ColorModeArg::Truecolor => "truecolor",
        };

        let source = format!(
            "{} ({}x{} -> {}x{} chars, {} fps)",
            self.args.input.file_name().and_then(|n| n.to_str()).unwrap_or("unknown"),
            self.video_meta.width,
            self.video_meta.height,
            self.output_width,
            self.output_height,
            self.args.fps
        );

        let mut animation = AsciiAnimation::new(
            source,
            self.output_width as usize,
            self.output_height as usize,
            self.args.fps,
            color_mode.to_string(),
        );

        for frame in frames {
            animation.add_frame(frame);
        }

        Ok(animation)
    }

    fn process_frame(
        &self,
        path: &PathBuf,
        index: usize,
        width: u32,
        height: u32,
        converter: &AsciiConverter,
        edge_config: Option<&EdgeConfig>,
        adjustments: &ImageAdjustments,
        use_color: bool,
    ) -> Result<String> {
        // Load and resize image
        let img = image::open(path).map_err(|e| crate::error::AsciiAnimeError::FrameLoadError {
            index,
            message: e.to_string(),
        })?;

        // Apply image adjustments
        let adjusted = adjustments.apply(&img);

        let resized = resize_for_ascii(&adjusted, width, height);
        let mut gray = to_grayscale(&resized);

        // Apply edge detection if enabled
        if let Some(config) = edge_config {
            gray = apply_edge_enhancement(&gray, config);
        }

        // Convert to ASCII rows
        let rows = converter.convert_to_processed(&resized, &gray, use_color);

        // Build frame string
        let row_strings: Vec<String> = rows
            .iter()
            .map(|row| {
                if use_color {
                    row.to_colored_string()
                } else {
                    row.text.clone()
                }
            })
            .collect();

        Ok(build_frame(row_strings))
    }
}

#[derive(Debug, Clone)]
struct ImageAdjustments {
    brightness: i32,
    contrast: i32,
    saturation: i32,
}

impl ImageAdjustments {
    fn apply(&self, img: &DynamicImage) -> DynamicImage {
        if self.brightness == 0 && self.contrast == 0 && self.saturation == 0 {
            return img.clone();
        }

        let mut rgb = img.to_rgb8();
        let (width, height) = rgb.dimensions();

        for y in 0..height {
            for x in 0..width {
                let pixel = rgb.get_pixel(x, y);
                let (mut r, mut g, mut b) = (pixel[0] as f32, pixel[1] as f32, pixel[2] as f32);

                // Apply brightness (-100 to 100 -> -255 to 255)
                if self.brightness != 0 {
                    let adj = self.brightness as f32 * 2.55;
                    r = (r + adj).clamp(0.0, 255.0);
                    g = (g + adj).clamp(0.0, 255.0);
                    b = (b + adj).clamp(0.0, 255.0);
                }

                // Apply contrast (-100 to 100)
                if self.contrast != 0 {
                    let factor = (259.0 * (self.contrast as f32 + 255.0)) / (255.0 * (259.0 - self.contrast as f32));
                    r = (factor * (r - 128.0) + 128.0).clamp(0.0, 255.0);
                    g = (factor * (g - 128.0) + 128.0).clamp(0.0, 255.0);
                    b = (factor * (b - 128.0) + 128.0).clamp(0.0, 255.0);
                }

                // Apply saturation (-100 to 100)
                if self.saturation != 0 {
                    let gray = 0.299 * r + 0.587 * g + 0.114 * b;
                    let sat = 1.0 + (self.saturation as f32 / 100.0);
                    r = (gray + sat * (r - gray)).clamp(0.0, 255.0);
                    g = (gray + sat * (g - gray)).clamp(0.0, 255.0);
                    b = (gray + sat * (b - gray)).clamp(0.0, 255.0);
                }

                rgb.put_pixel(x, y, Rgb([r as u8, g as u8, b as u8]));
            }
        }

        DynamicImage::ImageRgb8(rgb)
    }
}
