use crate::ascii::{image_to_braille, luminance_to_block, Charset};
use crate::cli::{CharsetArg, ColorModeArg};
use crate::output::{CellColor, ProcessedCell, ProcessedRow};
use image::{DynamicImage, GrayImage};

#[derive(Debug, Clone, PartialEq)]
pub enum ColorMode {
    None,
    Ansi256,
    Truecolor,
}

pub struct AsciiConverter {
    charset: Charset,
    color_mode: ColorMode,
    use_braille: bool,
    use_blocks: bool,
    braille_threshold: f32,
}

impl AsciiConverter {
    pub fn new(charset_arg: &CharsetArg, custom_charset: Option<&str>, inverted: bool) -> Self {
        let (charset, use_braille, use_blocks) = match charset_arg {
            CharsetArg::Standard => (Charset::standard(inverted), false, false),
            CharsetArg::Minimal => (Charset::minimal(inverted), false, false),
            CharsetArg::Blocks => (Charset::blocks(inverted), false, true),
            CharsetArg::Braille => (Charset::standard(inverted), true, false),
            CharsetArg::Extended => (Charset::extended(inverted), false, false),
        };

        let charset = if let Some(custom) = custom_charset {
            Charset::custom(custom, inverted)
        } else {
            charset
        };

        Self {
            charset,
            color_mode: ColorMode::None,
            use_braille,
            use_blocks,
            braille_threshold: 0.5,
        }
    }

    pub fn with_color_mode(mut self, mode: &ColorModeArg) -> Self {
        self.color_mode = match mode {
            ColorModeArg::None => ColorMode::None,
            ColorModeArg::Ansi256 => ColorMode::Ansi256,
            ColorModeArg::Truecolor => ColorMode::Truecolor,
        };
        self
    }

    pub fn color_mode(&self) -> &ColorMode {
        &self.color_mode
    }

    pub fn is_braille(&self) -> bool {
        self.use_braille
    }

    /// Convert image to ProcessedRows for the new format
    pub fn convert_to_processed(
        &self,
        img: &DynamicImage,
        gray: &GrayImage,
        use_color: bool,
    ) -> Vec<ProcessedRow> {
        if self.use_braille {
            self.convert_braille_processed(gray)
        } else if use_color {
            self.convert_colored_processed(img, gray)
        } else {
            self.convert_monochrome_processed(gray)
        }
    }

    fn convert_monochrome_processed(&self, gray: &GrayImage) -> Vec<ProcessedRow> {
        let mut rows = Vec::new();

        for y in 0..gray.height() {
            let mut text = String::new();

            for x in 0..gray.width() {
                let lum = gray.get_pixel(x, y).0[0] as f32 / 255.0;
                let c = if self.use_blocks {
                    luminance_to_block(lum, self.charset.is_inverted())
                } else {
                    self.charset.luminance_to_char(lum)
                };
                text.push(c);
            }

            rows.push(ProcessedRow::from_text(text));
        }

        rows
    }

    fn convert_colored_processed(&self, img: &DynamicImage, gray: &GrayImage) -> Vec<ProcessedRow> {
        let rgb = img.to_rgb8();
        let mut rows = Vec::new();

        for y in 0..gray.height() {
            let mut cells = Vec::new();

            for x in 0..gray.width() {
                let lum = gray.get_pixel(x, y).0[0] as f32 / 255.0;
                let c = if self.use_blocks {
                    luminance_to_block(lum, self.charset.is_inverted())
                } else {
                    self.charset.luminance_to_char(lum)
                };

                let pixel = rgb.get_pixel(x, y);
                let color = CellColor::new(pixel[0], pixel[1], pixel[2]);

                cells.push(ProcessedCell::new(c).with_color(color));
            }

            rows.push(ProcessedRow::from_cells(cells));
        }

        rows
    }

    fn convert_braille_processed(&self, gray: &GrayImage) -> Vec<ProcessedRow> {
        let inverted = self.charset.is_inverted();
        let text_rows = image_to_braille(gray, self.braille_threshold, inverted);

        text_rows
            .into_iter()
            .map(ProcessedRow::from_text)
            .collect()
    }
}

/// Resize image maintaining aspect ratio with character correction
pub fn resize_for_ascii(img: &DynamicImage, width: u32, height: u32) -> DynamicImage {
    img.resize_exact(width, height, image::imageops::FilterType::Lanczos3)
}

/// Convert to grayscale
pub fn to_grayscale(img: &DynamicImage) -> GrayImage {
    img.to_luma8()
}
