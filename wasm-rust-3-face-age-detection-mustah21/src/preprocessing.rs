//! Image preprocessing for model input

use crate::utils::MODEL_INPUT_SIZE;
use anyhow::Result;
use image::{imageops, DynamicImage, RgbImage};
use tract_onnx::prelude::*;

/// Resize parameters for aspect ratio preservation
#[derive(Debug, Copy, Clone)]
pub struct ResizeParams {
    pub new_width: u32,
    pub new_height: u32,
    pub pad_x: i64,
    pub pad_y: i64,
}

/// Calculate resize parameters for aspect ratio preservation
///
/// Determines the new dimensions and padding needed to resize an image
/// to fit within a square target size while preserving aspect ratio.
///
/// # Parameters
/// - `width`: Original image width
/// - `height`: Original image height
///
/// # Returns
/// `ResizeParams` containing new dimensions and padding
pub fn calculate_resize_params(width: u32, height: u32) -> ResizeParams {
    let scale = MODEL_INPUT_SIZE / width.max(height) as f32;
    let new_width = (width as f32 * scale) as u32;
    let new_height = (height as f32 * scale) as u32;
    let pad_x = ((MODEL_INPUT_SIZE as i64 - new_width as i64) / 2).max(0);
    let pad_y = ((MODEL_INPUT_SIZE as i64 - new_height as i64) / 2).max(0);

    ResizeParams {
        new_width,
        new_height,
        pad_x,
        pad_y,
    }
}

/// Create a padded and normalized tensor from an RGB image
/// Converts the image to a normalized tensor in NCHW format suitable
/// for model input. Pixel values are normalized to [0, 1].
/// # Parameters
/// - `img`: RGB image to convert
/// - `pad_x`: Horizontal padding offset
/// - `pad_y`: Vertical padding offset
/// # Returns
/// Tensor in NCHW format [1, 3, 640, 640] with normalized pixel values
pub fn create_normalized_tensor(img: &RgbImage, pad_x: i64, pad_y: i64) -> Result<Tensor> {
    let target_size = MODEL_INPUT_SIZE as u32;

    // Create padded image (black background)
    let mut padded = RgbImage::new(target_size, target_size);
    imageops::replace(&mut padded, img, pad_x, pad_y);

    // Convert to tensor in NCHW format: [1, 3, 640, 640]
    let tensor: Tensor = tract_ndarray::Array4::from_shape_fn(
        (1, 3, target_size as usize, target_size as usize),
        |(_, c, y, x)| padded.get_pixel(x as u32, y as u32)[c] as f32 / 255.0,
    )
    .into();

    Ok(tensor)
}

/// Preprocess image for YOLO11 model input
///
/// Performs the following steps:
/// 1. Resize with aspect ratio preservation
/// 2. Pad to square target size (640x640)
/// 3. Normalize pixel values to [0, 1]
/// 4. Convert to NCHW tensor format
///
/// # Parameters
/// - `img`: Input image in any format
///
/// # Returns
/// Tensor in NCHW format [1, 3, 640, 640] ready for model inference
pub fn preprocess_image(img: &DynamicImage) -> Result<Tensor> {
    let width = img.width();
    let height = img.height();

    let params = calculate_resize_params(width, height);

    // Resize image
    let resized = imageops::resize(
        &img.to_rgb8(),
        params.new_width,
        params.new_height,
        imageops::FilterType::Triangle,
    );

    create_normalized_tensor(&resized, params.pad_x, params.pad_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn test_calculate_resize_params_square() {
        let params = calculate_resize_params(640, 640);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 640);
        assert_eq!(params.pad_x, 0);
        assert_eq!(params.pad_y, 0);
    }

    #[test]
    fn test_calculate_resize_params_landscape() {
        let params = calculate_resize_params(1280, 640);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 320);
        assert_eq!(params.pad_x, 0);
        assert_eq!(params.pad_y, 160);
    }

    #[test]
    fn test_calculate_resize_params_portrait() {
        let params = calculate_resize_params(640, 1280);
        assert_eq!(params.new_width, 320);
        assert_eq!(params.new_height, 640);
        assert_eq!(params.pad_x, 160);
        assert_eq!(params.pad_y, 0);
    }

    #[test]
    fn test_calculate_resize_params_small_square() {
        let params = calculate_resize_params(100, 100);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 640);
        assert_eq!(params.pad_x, 0);
        assert_eq!(params.pad_y, 0);
    }

    #[test]
    fn test_calculate_resize_params_very_small() {
        let params = calculate_resize_params(1, 1);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 640);
        assert_eq!(params.pad_x, 0);
        assert_eq!(params.pad_y, 0);
    }

    #[test]
    fn test_calculate_resize_params_extreme_landscape() {
        let params = calculate_resize_params(3200, 100);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 20);
        assert_eq!(params.pad_x, 0);
        assert_eq!(params.pad_y, 310);
    }

    #[test]
    fn test_calculate_resize_params_extreme_portrait() {
        let params = calculate_resize_params(100, 3200);
        assert_eq!(params.new_width, 20);
        assert_eq!(params.new_height, 640);
        assert_eq!(params.pad_x, 310);
        assert_eq!(params.pad_y, 0);
    }

    #[test]
    fn test_create_normalized_tensor_shape() {
        let img = RgbImage::from_pixel(100, 100, Rgb([128u8, 128u8, 128u8]));
        let tensor = create_normalized_tensor(&img, 0, 0).unwrap();

        let shape = tensor.shape();
        assert_eq!(shape.len(), 4);
        assert_eq!(shape[0], 1); // Batch
        assert_eq!(shape[1], 3); // Channels
        assert_eq!(shape[2], 640); // Height
        assert_eq!(shape[3], 640); // Width
    }

    #[test]
    fn test_create_normalized_tensor_values() {
        // Create a small test image with known pixel values
        let img = RgbImage::from_pixel(10, 10, Rgb([255u8, 0u8, 128u8]));
        let tensor = create_normalized_tensor(&img, 0, 0).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        // Check that white pixels (255) are normalized to 1.0
        assert_eq!(array[[0, 0, 0, 0]], 1.0);
        // Check that black pixels (0) are normalized to 0.0
        assert_eq!(array[[0, 1, 0, 0]], 0.0);
        // Check that mid-gray pixels (128) are normalized to ~0.5
        assert!((array[[0, 2, 0, 0]] - 0.5019608).abs() < 0.001);
    }

    #[test]
    fn test_create_normalized_tensor_padding() {
        // Small image that will be padded
        let img = RgbImage::from_pixel(10, 10, Rgb([255u8, 255u8, 255u8]));
        let tensor = create_normalized_tensor(&img, 100, 100).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        // Check that padding area (before image) is black (0.0)
        assert_eq!(array[[0, 0, 50, 50]], 0.0);
        assert_eq!(array[[0, 1, 50, 50]], 0.0);
        assert_eq!(array[[0, 2, 50, 50]], 0.0);

        // Check that image area is white (1.0)
        assert_eq!(array[[0, 0, 100, 100]], 1.0);
        assert_eq!(array[[0, 1, 100, 100]], 1.0);
        assert_eq!(array[[0, 2, 100, 100]], 1.0);
    }

    #[test]
    fn test_preprocess_image_square() {
        let img =
            DynamicImage::ImageRgb8(RgbImage::from_pixel(640, 640, Rgb([128u8, 128u8, 128u8])));
        let result = preprocess_image(&img);

        assert!(result.is_ok());
        let tensor = result.unwrap();
        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_preprocess_image_landscape() {
        let img =
            DynamicImage::ImageRgb8(RgbImage::from_pixel(1280, 640, Rgb([100u8, 100u8, 100u8])));
        let result = preprocess_image(&img);

        assert!(result.is_ok());
        let tensor = result.unwrap();
        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_preprocess_image_portrait() {
        let img =
            DynamicImage::ImageRgb8(RgbImage::from_pixel(480, 800, Rgb([200u8, 200u8, 200u8])));
        let result = preprocess_image(&img);

        assert!(result.is_ok());
        let tensor = result.unwrap();
        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_preprocess_image_small() {
        let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(64, 64, Rgb([50u8, 100u8, 150u8])));
        let result = preprocess_image(&img);

        assert!(result.is_ok());
        let tensor = result.unwrap();
        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_preprocess_image_very_small() {
        let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(10, 10, Rgb([255u8, 0u8, 128u8])));
        let result = preprocess_image(&img);

        assert!(result.is_ok());
        let tensor = result.unwrap();
        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_preprocess_image_normalization() {
        // Create image with known pixel value
        let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(640, 640, Rgb([255u8, 128u8, 0u8])));
        let tensor = preprocess_image(&img).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        // Check normalized values
        assert_eq!(array[[0, 0, 320, 320]], 1.0); // 255 -> 1.0
        assert!((array[[0, 1, 320, 320]] - 0.5019608).abs() < 0.001); // 128 -> ~0.5
        assert_eq!(array[[0, 2, 320, 320]], 0.0); // 0 -> 0.0
    }

    #[test]
    fn test_preprocess_image_extreme_aspect_ratio() {
        let img =
            DynamicImage::ImageRgb8(RgbImage::from_pixel(3200, 100, Rgb([64u8, 128u8, 192u8])));
        let result = preprocess_image(&img);

        assert!(result.is_ok());
        let tensor = result.unwrap();
        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_create_normalized_tensor_different_sizes() {
        // Test with rectangular image
        let img = RgbImage::from_pixel(50, 30, Rgb([128u8, 64u8, 192u8]));
        let tensor = create_normalized_tensor(&img, 50, 50).unwrap();

        let shape = tensor.shape();
        assert_eq!(shape, &[1, 3, 640, 640]);
    }

    #[test]
    fn test_calculate_resize_params_already_640() {
        let params = calculate_resize_params(320, 320);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 640);
        assert_eq!(params.pad_x, 0);
        assert_eq!(params.pad_y, 0);
    }

    #[test]
    fn test_preprocess_maintains_channel_order() {
        // Create image with distinct RGB values
        let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(640, 640, Rgb([255u8, 0u8, 128u8])));
        let tensor = preprocess_image(&img).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        // Center pixel should have the same RGB pattern
        let r = array[[0, 0, 320, 320]];
        let g = array[[0, 1, 320, 320]];
        let b = array[[0, 2, 320, 320]];

        assert_eq!(r, 1.0);
        assert_eq!(g, 0.0);
        assert!((b - 0.5019608).abs() < 0.001);
    }

    #[test]
    fn test_calculate_resize_params_various_sizes() {
        // Test a range of input sizes
        let test_cases = vec![
            (100, 200, 320, 640, 160, 0),
            (200, 100, 640, 320, 0, 160),
            (400, 400, 640, 640, 0, 0),
            (800, 600, 640, 480, 0, 80),
        ];

        for (width, height, expected_w, expected_h, expected_px, expected_py) in test_cases {
            let params = calculate_resize_params(width, height);
            assert_eq!(
                params.new_width, expected_w,
                "Width mismatch for {}x{}",
                width, height
            );
            assert_eq!(
                params.new_height, expected_h,
                "Height mismatch for {}x{}",
                width, height
            );
            assert_eq!(
                params.pad_x, expected_px,
                "PadX mismatch for {}x{}",
                width, height
            );
            assert_eq!(
                params.pad_y, expected_py,
                "PadY mismatch for {}x{}",
                width, height
            );
        }
    }

    #[test]
    fn test_create_normalized_tensor_all_black() {
        let img = RgbImage::from_pixel(100, 100, Rgb([0u8, 0u8, 0u8]));
        let tensor = create_normalized_tensor(&img, 0, 0).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        // All pixels should be 0.0
        for c in 0..3 {
            for y in 0..100 {
                for x in 0..100 {
                    assert_eq!(array[[0, c, y, x]], 0.0);
                }
            }
        }
    }

    #[test]
    fn test_create_normalized_tensor_all_white() {
        let img = RgbImage::from_pixel(100, 100, Rgb([255u8, 255u8, 255u8]));
        let tensor = create_normalized_tensor(&img, 0, 0).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        // All pixels in image area should be 1.0
        for c in 0..3 {
            for y in 0..100 {
                for x in 0..100 {
                    assert_eq!(array[[0, c, y, x]], 1.0);
                }
            }
        }
    }

    #[test]
    fn test_preprocess_image_preserves_dimensions() {
        let sizes = vec![(100, 200), (640, 480), (1920, 1080), (50, 50)];

        for (width, height) in sizes {
            let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(
                width,
                height,
                Rgb([128u8, 128u8, 128u8]),
            ));
            let tensor = preprocess_image(&img).unwrap();
            let shape = tensor.shape();
            assert_eq!(
                shape,
                &[1, 3, 640, 640],
                "Failed for size {}x{}",
                width,
                height
            );
        }
    }

    #[test]
    fn test_calculate_resize_params_perfect_640() {
        // Input already 640 in one dimension
        let params = calculate_resize_params(640, 480);
        assert_eq!(params.new_width, 640);
        assert_eq!(params.new_height, 480);
        assert_eq!(params.pad_x, 0);
        assert!(params.pad_y > 0);
    }

    #[test]
    fn test_create_normalized_tensor_channel_independence() {
        // Test that each channel is normalized independently
        let img = RgbImage::from_pixel(50, 50, Rgb([255u8, 128u8, 0u8]));
        let tensor = create_normalized_tensor(&img, 0, 0).unwrap();

        let array = tensor.to_array_view::<f32>().unwrap();

        let r = array[[0, 0, 10, 10]];
        let g = array[[0, 1, 10, 10]];
        let b = array[[0, 2, 10, 10]];

        assert_eq!(r, 1.0);
        assert!((g - 0.5019608).abs() < 0.001);
        assert_eq!(b, 0.0);
    }

    #[test]
    fn test_preprocess_grayscale_conversion() {
        // Test with grayscale image
        let gray_img =
            DynamicImage::ImageLuma8(image::GrayImage::from_pixel(100, 100, image::Luma([128u8])));
        let result = preprocess_image(&gray_img);
        assert!(result.is_ok());
        let tensor = result.unwrap();
        assert_eq!(tensor.shape(), &[1, 3, 640, 640]);
    }
}
