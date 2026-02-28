/// Standard 70-level ASCII ramp (dark to light)
pub const STANDARD_CHARSET: &str =
    "$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\\|()1{}[]?-_+~<>i!lI;:,\"^`'. ";

/// Minimal 10-level ramp
pub const MINIMAL_CHARSET: &str = "@%#*+=-:. ";

/// Block characters (full, dark, medium, light, empty)
pub const BLOCKS_CHARSET: &str = "\u{2588}\u{2593}\u{2592}\u{2591} ";

/// Extended charset with more gradation
pub const EXTENDED_CHARSET: &str =
    "@#$%&8BMW*mwqpdbkhaoQ0OZXYUJCLtfjrxnuvcz{}[]?-_+~<>i!lI;:,\"^`'. ";

#[derive(Debug, Clone)]
pub struct Charset {
    chars: Vec<char>,
    inverted: bool,
}

impl Charset {
    pub fn new(chars: &str, inverted: bool) -> Self {
        let chars: Vec<char> = if inverted {
            chars.chars().rev().collect()
        } else {
            chars.chars().collect()
        };

        Self { chars, inverted }
    }

    pub fn standard(inverted: bool) -> Self {
        Self::new(STANDARD_CHARSET, inverted)
    }

    pub fn minimal(inverted: bool) -> Self {
        Self::new(MINIMAL_CHARSET, inverted)
    }

    pub fn blocks(inverted: bool) -> Self {
        Self::new(BLOCKS_CHARSET, inverted)
    }

    pub fn extended(inverted: bool) -> Self {
        Self::new(EXTENDED_CHARSET, inverted)
    }

    pub fn custom(chars: &str, inverted: bool) -> Self {
        Self::new(chars, inverted)
    }

    /// Map luminance (0.0-1.0) to character
    /// Luminance 0 = darkest, 1 = lightest
    pub fn luminance_to_char(&self, luminance: f32) -> char {
        let lum = luminance.clamp(0.0, 1.0);
        let index = (lum * (self.chars.len() - 1) as f32).round() as usize;
        self.chars[index.min(self.chars.len() - 1)]
    }

    pub fn len(&self) -> usize {
        self.chars.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn is_inverted(&self) -> bool {
        self.inverted
    }

    pub fn chars_string(&self) -> String {
        self.chars.iter().collect()
    }
}

/// Calculate weighted luminance from RGB (ITU-R BT.601)
pub fn rgb_to_luminance(r: u8, g: u8, b: u8) -> f32 {
    (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_luminance_to_char_standard() {
        let charset = Charset::standard(false);

        // Darkest (luminance = 0) should return first character
        assert_eq!(charset.luminance_to_char(0.0), '$');

        // Brightest (luminance = 1) should return last character (space)
        assert_eq!(charset.luminance_to_char(1.0), ' ');
    }

    #[test]
    fn test_luminance_inverted() {
        let charset = Charset::minimal(true);

        // Inverted: luminance = 0 should give lightest char
        assert_eq!(charset.luminance_to_char(0.0), ' ');
        // Inverted: luminance = 1 should give darkest char
        assert_eq!(charset.luminance_to_char(1.0), '@');
    }

    #[test]
    fn test_rgb_to_luminance() {
        // Black
        assert!((rgb_to_luminance(0, 0, 0) - 0.0).abs() < 0.01);

        // White
        assert!((rgb_to_luminance(255, 255, 255) - 1.0).abs() < 0.01);

        // Red should be around 0.299
        let red_lum = rgb_to_luminance(255, 0, 0);
        assert!((red_lum - 0.299).abs() < 0.01);
    }
}
