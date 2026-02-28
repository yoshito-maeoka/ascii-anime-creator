use image::GrayImage;

/// Unicode Braille patterns: U+2800 to U+28FF
/// Each braille character represents a 2x4 dot matrix
/// Dot positions and their bit values:
/// [0][3]  -> bits 0, 3
/// [1][4]  -> bits 1, 4
/// [2][5]  -> bits 2, 5
/// [6][7]  -> bits 6, 7

const BRAILLE_BASE: u32 = 0x2800;

/// Braille dot bit positions (row, col) -> bit
const DOT_MAP: [(usize, usize, u8); 8] = [
    (0, 0, 0), // top-left
    (1, 0, 1),
    (2, 0, 2),
    (0, 1, 3), // top-right
    (1, 1, 4),
    (2, 1, 5),
    (3, 0, 6), // bottom-left
    (3, 1, 7), // bottom-right
];

/// Convert a 2x4 pixel block to a braille character
pub fn pixels_to_braille(pixels: &[[f32; 2]; 4], threshold: f32) -> char {
    let mut pattern: u8 = 0;

    for (row, col, bit) in DOT_MAP {
        if pixels[row][col] > threshold {
            pattern |= 1 << bit;
        }
    }

    char::from_u32(BRAILLE_BASE + pattern as u32).unwrap_or(' ')
}

/// Convert image region to braille character
pub fn region_to_braille(img: &GrayImage, x: u32, y: u32, threshold: f32, inverted: bool) -> char {
    let mut pixels = [[0.0f32; 2]; 4];

    for dy in 0..4 {
        for dx in 0..2 {
            let px = x + dx;
            let py = y + dy;
            if px < img.width() && py < img.height() {
                let lum = img.get_pixel(px, py).0[0] as f32 / 255.0;
                pixels[dy as usize][dx as usize] = if inverted { 1.0 - lum } else { lum };
            }
        }
    }

    pixels_to_braille(&pixels, threshold)
}

/// Convert entire image to braille string
/// Each braille char represents 2x4 pixels, giving 4x higher resolution
pub fn image_to_braille(img: &GrayImage, threshold: f32, inverted: bool) -> Vec<String> {
    let mut rows = Vec::new();

    // Process in 4-row blocks
    for y in (0..img.height()).step_by(4) {
        let mut row = String::new();

        // Process in 2-column blocks
        for x in (0..img.width()).step_by(2) {
            let c = region_to_braille(img, x, y, threshold, inverted);
            row.push(c);
        }

        rows.push(row);
    }

    rows
}

/// Calculate braille output dimensions
/// Since each braille char is 2x4 pixels, output is (width/2, height/4)
pub fn braille_dimensions(source_width: u32, source_height: u32) -> (u32, u32) {
    let out_width = (source_width + 1) / 2;
    let out_height = (source_height + 3) / 4;
    (out_width, out_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_braille_empty() {
        let pixels = [[0.0; 2]; 4];
        assert_eq!(pixels_to_braille(&pixels, 0.5), '\u{2800}');
    }

    #[test]
    fn test_braille_full() {
        let pixels = [[1.0; 2]; 4];
        assert_eq!(pixels_to_braille(&pixels, 0.5), '\u{28FF}');
    }

    #[test]
    fn test_braille_single_dot() {
        let mut pixels = [[0.0; 2]; 4];
        pixels[0][0] = 1.0; // Top-left dot -> bit 0
        assert_eq!(pixels_to_braille(&pixels, 0.5), '\u{2801}');
    }

    #[test]
    fn test_braille_dimensions() {
        assert_eq!(braille_dimensions(80, 40), (40, 10));
        assert_eq!(braille_dimensions(81, 41), (41, 11));
    }
}
