/// ANSI 256 color palette mapping
/// Colors 0-15: Standard colors
/// Colors 16-231: 6x6x6 color cube
/// Colors 232-255: Grayscale ramp

/// Convert RGB to ANSI 256 color index
pub fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    // Check if close to grayscale
    if is_grayscale(r, g, b) {
        return rgb_to_ansi256_gray(r, g, b);
    }

    // Map to 6x6x6 color cube (colors 16-231)
    let r_idx = (r as f32 / 255.0 * 5.0).round() as u8;
    let g_idx = (g as f32 / 255.0 * 5.0).round() as u8;
    let b_idx = (b as f32 / 255.0 * 5.0).round() as u8;

    16 + 36 * r_idx + 6 * g_idx + b_idx
}

fn is_grayscale(r: u8, g: u8, b: u8) -> bool {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    (max - min) < 10 // Tolerance threshold
}

fn rgb_to_ansi256_gray(r: u8, g: u8, b: u8) -> u8 {
    let gray = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) as u8;

    if gray < 8 {
        16 // Black from color cube
    } else if gray > 248 {
        231 // White from color cube
    } else {
        // Map to grayscale ramp (232-255)
        ((gray - 8) as f32 / 247.0 * 23.0).round() as u8 + 232
    }
}

/// Convert RGB to hex color string
pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

/// Extract dominant color from a pixel region
pub fn average_color(pixels: &[(u8, u8, u8)]) -> (u8, u8, u8) {
    if pixels.is_empty() {
        return (0, 0, 0);
    }

    let (r_sum, g_sum, b_sum) = pixels.iter().fold((0u32, 0u32, 0u32), |(r, g, b), pixel| {
        (r + pixel.0 as u32, g + pixel.1 as u32, b + pixel.2 as u32)
    });

    let count = pixels.len() as u32;
    (
        (r_sum / count) as u8,
        (g_sum / count) as u8,
        (b_sum / count) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ansi256_black() {
        let result = rgb_to_ansi256(0, 0, 0);
        assert_eq!(result, 16);
    }

    #[test]
    fn test_ansi256_white() {
        let result = rgb_to_ansi256(255, 255, 255);
        assert_eq!(result, 231);
    }

    #[test]
    fn test_ansi256_red() {
        let result = rgb_to_ansi256(255, 0, 0);
        // Should map to red area of color cube (16 + 36*5 = 196)
        assert_eq!(result, 196);
    }

    #[test]
    fn test_ansi256_gray() {
        let result = rgb_to_ansi256(128, 128, 128);
        // Should map to grayscale ramp (232-255)
        assert!(result >= 232 && result <= 255);
    }

    #[test]
    fn test_rgb_to_hex() {
        assert_eq!(rgb_to_hex(255, 0, 128), "#FF0080");
        assert_eq!(rgb_to_hex(0, 0, 0), "#000000");
    }

    #[test]
    fn test_average_color() {
        let pixels = vec![(255, 0, 0), (0, 255, 0), (0, 0, 255)];
        let (r, g, b) = average_color(&pixels);
        assert_eq!(r, 85);
        assert_eq!(g, 85);
        assert_eq!(b, 85);
    }
}
