use serde::{Deserialize, Serialize};

/// Simple animation format (compatible with GhosttyFetch style)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsciiAnimation {
    /// Source description
    pub source: String,

    /// Total frame count
    pub frame_count: usize,

    /// Lines per frame
    pub lines_per_frame: usize,

    /// Maximum width in characters
    pub max_width: usize,

    /// Frames per second
    pub fps: f64,

    /// Color mode: "none", "ansi", "truecolor"
    #[serde(default = "default_color_mode")]
    pub color_mode: String,

    /// All frames as strings (each frame has lines joined by \n)
    /// Colors are embedded as <span class="X"> tags
    pub frames: Vec<String>,
}

fn default_color_mode() -> String {
    "none".to_string()
}

impl AsciiAnimation {
    pub fn new(
        source: String,
        max_width: usize,
        lines_per_frame: usize,
        fps: f64,
        color_mode: String,
    ) -> Self {
        Self {
            source,
            frame_count: 0,
            lines_per_frame,
            max_width,
            fps,
            color_mode,
            frames: Vec::new(),
        }
    }

    pub fn add_frame(&mut self, frame: String) {
        self.frames.push(frame);
        self.frame_count = self.frames.len();
    }
}

/// Color class names for span tags
pub struct ColorClass;

impl ColorClass {
    /// Brand/accent color
    pub const BRAND: &'static str = "b";
    /// Red
    pub const RED: &'static str = "r";
    /// Green
    pub const GREEN: &'static str = "g";
    /// Blue
    pub const BLUE: &'static str = "bl";
    /// Yellow
    pub const YELLOW: &'static str = "y";
    /// Cyan
    pub const CYAN: &'static str = "c";
    /// Magenta
    pub const MAGENTA: &'static str = "m";
    /// White
    pub const WHITE: &'static str = "w";
    /// Dim/gray
    pub const DIM: &'static str = "d";
}

/// Wrap text with color span
pub fn color_span(text: &str, class: &str) -> String {
    format!("<span class=\"{}\">{}</span>", class, text)
}

/// Build a frame string from rows
pub fn build_frame(rows: Vec<String>) -> String {
    rows.join("\n")
}

// Keep old types for internal use during conversion
#[derive(Debug, Clone)]
pub struct ProcessedFrame {
    pub index: usize,
    pub rows: Vec<ProcessedRow>,
}

#[derive(Debug, Clone)]
pub struct ProcessedRow {
    pub text: String,
    pub cells: Option<Vec<ProcessedCell>>,
}

impl ProcessedRow {
    pub fn from_text(text: String) -> Self {
        Self { text, cells: None }
    }

    pub fn from_cells(cells: Vec<ProcessedCell>) -> Self {
        let text = cells.iter().map(|c| c.character).collect();
        Self {
            text,
            cells: Some(cells),
        }
    }

    /// Convert to output string with color spans
    pub fn to_colored_string(&self) -> String {
        if let Some(ref cells) = self.cells {
            let mut result = String::new();
            let mut current_color: Option<String> = None;
            let mut buffer = String::new();

            for cell in cells {
                let cell_color = cell.fg.as_ref().map(|c| c.to_class());

                if cell_color != current_color {
                    // Flush buffer
                    if !buffer.is_empty() {
                        if let Some(ref color) = current_color {
                            result.push_str(&color_span(&buffer, color));
                        } else {
                            result.push_str(&buffer);
                        }
                        buffer.clear();
                    }
                    current_color = cell_color;
                }
                buffer.push(cell.character);
            }

            // Flush remaining
            if !buffer.is_empty() {
                if let Some(ref color) = current_color {
                    result.push_str(&color_span(&buffer, color));
                } else {
                    result.push_str(&buffer);
                }
            }

            result
        } else {
            self.text.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessedCell {
    pub character: char,
    pub fg: Option<CellColor>,
}

impl ProcessedCell {
    pub fn new(character: char) -> Self {
        Self {
            character,
            fg: None,
        }
    }

    pub fn with_color(mut self, color: CellColor) -> Self {
        self.fg = Some(color);
        self
    }
}

#[derive(Debug, Clone)]
pub struct CellColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl CellColor {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Convert RGB to a color class based on dominant color
    pub fn to_class(&self) -> String {
        let (r, g, b) = (self.r as f32, self.g as f32, self.b as f32);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let lum = (max + min) / 2.0 / 255.0;

        // Check for grayscale
        if max - min < 30.0 {
            return if lum > 0.7 {
                ColorClass::WHITE.to_string()
            } else if lum < 0.3 {
                ColorClass::DIM.to_string()
            } else {
                ColorClass::DIM.to_string()
            };
        }

        // Determine dominant color
        if r >= g && r >= b {
            if g > b * 1.5 {
                ColorClass::YELLOW.to_string()
            } else if b > g * 1.5 {
                ColorClass::MAGENTA.to_string()
            } else {
                ColorClass::RED.to_string()
            }
        } else if g >= r && g >= b {
            if b > r * 1.5 {
                ColorClass::CYAN.to_string()
            } else {
                ColorClass::GREEN.to_string()
            }
        } else {
            if r > g * 1.5 {
                ColorClass::MAGENTA.to_string()
            } else {
                ColorClass::BLUE.to_string()
            }
        }
    }

    /// Convert to hex string
    pub fn to_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}
