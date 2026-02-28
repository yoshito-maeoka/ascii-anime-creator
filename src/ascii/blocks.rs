use image::GrayImage;

/// Block character levels (full, 3/4, 1/2, 1/4, empty)
const BLOCK_FULL: char = '\u{2588}'; // █
const BLOCK_DARK: char = '\u{2593}'; // ▓
const BLOCK_MEDIUM: char = '\u{2592}'; // ▒
const BLOCK_LIGHT: char = '\u{2591}'; // ░
const BLOCK_EMPTY: char = ' ';

/// Half blocks for higher resolution
const BLOCK_UPPER_HALF: char = '\u{2580}'; // ▀
const BLOCK_LOWER_HALF: char = '\u{2584}'; // ▄
const BLOCK_LEFT_HALF: char = '\u{258C}'; // ▌
const BLOCK_RIGHT_HALF: char = '\u{2590}'; // ▐

/// Block characters array for 5-level shading
const BLOCKS: [char; 5] = [BLOCK_FULL, BLOCK_DARK, BLOCK_MEDIUM, BLOCK_LIGHT, BLOCK_EMPTY];

/// Convert luminance to block character (5 levels)
pub fn luminance_to_block(luminance: f32, inverted: bool) -> char {
    let lum = if inverted { 1.0 - luminance } else { luminance };
    let index = (lum * 4.0).round() as usize;
    BLOCKS[index.min(4)]
}

/// Convert image to block characters
pub fn image_to_blocks(img: &GrayImage, inverted: bool) -> Vec<String> {
    let mut rows = Vec::new();

    for y in 0..img.height() {
        let mut row = String::new();

        for x in 0..img.width() {
            let lum = img.get_pixel(x, y).0[0] as f32 / 255.0;
            let c = luminance_to_block(lum, inverted);
            row.push(c);
        }

        rows.push(row);
    }

    rows
}

/// Convert image to half-block characters (2x resolution vertically)
/// Each output character represents 2 vertical pixels
pub fn image_to_half_blocks(img: &GrayImage, threshold: f32, inverted: bool) -> Vec<String> {
    let mut rows = Vec::new();

    // Process in pairs of rows
    for y in (0..img.height()).step_by(2) {
        let mut row = String::new();

        for x in 0..img.width() {
            let upper_lum = img.get_pixel(x, y).0[0] as f32 / 255.0;
            let lower_lum = if y + 1 < img.height() {
                img.get_pixel(x, y + 1).0[0] as f32 / 255.0
            } else {
                0.0
            };

            let upper = if inverted {
                upper_lum < threshold
            } else {
                upper_lum > threshold
            };
            let lower = if inverted {
                lower_lum < threshold
            } else {
                lower_lum > threshold
            };

            let c = match (upper, lower) {
                (true, true) => BLOCK_FULL,
                (true, false) => BLOCK_UPPER_HALF,
                (false, true) => BLOCK_LOWER_HALF,
                (false, false) => BLOCK_EMPTY,
            };

            row.push(c);
        }

        rows.push(row);
    }

    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_luminance_to_block() {
        // Black -> full block
        assert_eq!(luminance_to_block(0.0, false), BLOCK_FULL);

        // White -> empty
        assert_eq!(luminance_to_block(1.0, false), BLOCK_EMPTY);

        // Mid-gray -> medium
        assert_eq!(luminance_to_block(0.5, false), BLOCK_MEDIUM);
    }

    #[test]
    fn test_luminance_to_block_inverted() {
        // Black inverted -> empty
        assert_eq!(luminance_to_block(0.0, true), BLOCK_EMPTY);

        // White inverted -> full block
        assert_eq!(luminance_to_block(1.0, true), BLOCK_FULL);
    }
}
