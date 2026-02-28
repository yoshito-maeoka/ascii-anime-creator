use image::{GrayImage, Luma};
use imageproc::edges::canny;
use imageproc::gradients::sobel_gradient_map;

use crate::cli::EdgeAlgorithmArg;

/// Edge detection configuration
#[derive(Debug, Clone)]
pub struct EdgeConfig {
    pub algorithm: EdgeAlgorithmArg,
    pub low_threshold: f32,
    pub high_threshold: f32,
    pub blend_factor: f32,
}

impl Default for EdgeConfig {
    fn default() -> Self {
        Self {
            algorithm: EdgeAlgorithmArg::Canny,
            low_threshold: 50.0,
            high_threshold: 100.0,
            blend_factor: 0.3,
        }
    }
}

/// Apply edge detection to an image
pub fn detect_edges(gray: &GrayImage, config: &EdgeConfig) -> GrayImage {
    match config.algorithm {
        EdgeAlgorithmArg::Canny => canny(gray, config.low_threshold, config.high_threshold),
        EdgeAlgorithmArg::Sobel => compute_sobel_magnitude(gray),
    }
}

/// Compute Sobel gradient magnitude using gradient map
fn compute_sobel_magnitude(gray: &GrayImage) -> GrayImage {
    // Use imageproc's sobel_gradient_map which computes gradient magnitude directly
    let gradient = sobel_gradient_map(gray, |p| {
        let v = p[0] as u16;
        Luma([v])
    });

    // Convert u16 to u8 with normalization
    let (width, height) = gray.dimensions();
    let mut result = GrayImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let val = gradient.get_pixel(x, y).0[0];
            // Normalize u16 to u8 (max value ~1440 for Sobel on 8-bit image)
            let normalized = ((val as f32 / 1440.0) * 255.0).min(255.0) as u8;
            result.put_pixel(x, y, Luma([normalized]));
        }
    }

    result
}

/// Blend edge-detected image with original grayscale
pub fn blend_edges(gray: &GrayImage, edges: &GrayImage, factor: f32) -> GrayImage {
    let (width, height) = gray.dimensions();
    let mut result = GrayImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let original = gray.get_pixel(x, y).0[0] as f32 / 255.0;
            let edge = edges.get_pixel(x, y).0[0] as f32 / 255.0;

            // Additive blending with clamping
            let blended = (original + edge * factor).min(1.0);
            result.put_pixel(x, y, Luma([(blended * 255.0) as u8]));
        }
    }

    result
}

/// Apply edge detection and blend with original
pub fn apply_edge_enhancement(gray: &GrayImage, config: &EdgeConfig) -> GrayImage {
    let edges = detect_edges(gray, config);
    blend_edges(gray, &edges, config.blend_factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blend_edges() {
        let mut gray = GrayImage::new(2, 2);
        gray.put_pixel(0, 0, Luma([128]));
        gray.put_pixel(1, 0, Luma([128]));
        gray.put_pixel(0, 1, Luma([128]));
        gray.put_pixel(1, 1, Luma([128]));

        let mut edges = GrayImage::new(2, 2);
        edges.put_pixel(0, 0, Luma([255]));
        edges.put_pixel(1, 0, Luma([0]));
        edges.put_pixel(0, 1, Luma([0]));
        edges.put_pixel(1, 1, Luma([255]));

        let result = blend_edges(&gray, &edges, 0.5);

        // Pixel with edge should be brighter
        assert!(result.get_pixel(0, 0).0[0] > 128);
        // Pixel without edge should be same
        assert_eq!(result.get_pixel(1, 0).0[0], 128);
    }
}
