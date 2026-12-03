//! Pure Rust face detection core functionality

use crate::console_log;
use crate::postprocessing::{non_maximum_suppression, postprocess_output};
use crate::preprocessing::preprocess_image;
use crate::types::Detection;
use crate::utils::{DEFAULT_CONF_THRESHOLD, DEFAULT_IOU_THRESHOLD};
use anyhow::Result;
use image::DynamicImage;
use tract_onnx::prelude::*;

/// Canvas transformation for scaling and offsetting coordinates
pub struct CanvasTransform {
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}

impl CanvasTransform {
    /// Create a new canvas transform for fitting an image in a canvas
    pub fn new(img_width: f64, img_height: f64, canvas_width: f64, canvas_height: f64) -> Self {
        let scale = (canvas_width / img_width).min(canvas_height / img_height);
        let scaled_width = img_width * scale;
        let scaled_height = img_height * scale;

        let offset_y = (canvas_height - scaled_height) / 2.0;
        let offset_x = (canvas_width - scaled_width) / 2.0;

        Self {
            scale,
            offset_x,
            offset_y,
        }
    }

    /// Apply the transformation to coordinates
    pub fn apply(&self, x: f32, y: f32) -> (f64, f64) {
        (
            x as f64 * self.scale + self.offset_x,
            y as f64 * self.scale + self.offset_y,
        )
    }
}

/// Trait for model runners (allows testing without real models)
pub trait ModelRunner {
    fn run(&mut self, input: TVec<TValue>) -> Result<TVec<TValue>, String>;
}

impl ModelRunner for TypedRunnableModel<TypedModel> {
    fn run(&mut self, input: TVec<TValue>) -> Result<TVec<TValue>, String> {
        TypedRunnableModel::run(self, input).map_err(|e| e.to_string())
    }
}

/// Validate model bytes size
///
/// # Parameters
/// - `model_bytes`: Raw model file bytes
///
/// # Returns
/// `Ok(())` if valid, `Err` with message if invalid
pub fn validate_model_bytes_internal(model_bytes: &[u8]) -> Result<(), String> {
    if model_bytes.is_empty() {
        return Err("Model bytes are empty".to_string());
    }

    if model_bytes.len() < 100 {
        return Err(format!(
            "Model bytes too small: {} bytes",
            model_bytes.len()
        ));
    }

    Ok(())
}

/// Decode image data from bytes
///
/// # Parameters
/// - `image_data`: Raw image file bytes
///
/// # Returns
/// Decoded image or error
pub fn decode_image_internal(image_data: &[u8]) -> Result<DynamicImage, String> {
    image::load_from_memory(image_data).map_err(|e| format!("Failed to decode image: {}", e))
}

/// Run model inference on input image
///
/// Performs the complete detection pipeline: preprocessing, inference,
/// postprocessing, NMS, and coordinate scaling.
///
/// # Parameters
/// - `model`: Loaded and optimized model
/// - `img`: Input image (will be preprocessed internally)
/// - `orig_width`: Original image width
/// - `orig_height`: Original image height
///
/// # Returns
/// Vector of detections or error
pub fn run_inference_internal(
    model: &mut impl ModelRunner,
    img: &DynamicImage,
    orig_width: u32,
    orig_height: u32,
) -> Result<Vec<Detection>, String> {
    // Preprocess image
    let input_tensor = preprocess_image(img).map_err(|e| e.to_string())?;
    console_log!("Input tensor shape: {:?}", input_tensor.shape());

    // Run inference
    console_log!("Running inference...");
    let output_tensors = model.run(tvec![input_tensor.into()])?;

    console_log!("Inference completed, extracting output...");

    let output_tensor = output_tensors
        .into_iter()
        .next()
        .ok_or_else(|| "No output tensor".to_string())?;

    // Create detections with NMS and scaling
    create_detections_internal(&output_tensor.into_tensor(), orig_width, orig_height)
}

/// Create final detections with NMS and coordinate scaling
///
/// # Parameters
/// - `output`: Raw model output tensor
/// - `orig_width`: Original image width
/// - `orig_height`: Original image height
///
/// # Returns
/// Vector of detections in original image coordinates
pub fn create_detections_internal(
    output: &Tensor,
    orig_width: u32,
    orig_height: u32,
) -> Result<Vec<Detection>, String> {
    // Postprocess output
    let detections =
        postprocess_output(output, DEFAULT_CONF_THRESHOLD).map_err(|e| e.to_string())?;

    console_log!("Found {} face(s) before NMS", detections.len());

    // Apply non-maximum suppression
    let nms_detections = non_maximum_suppression(detections, DEFAULT_IOU_THRESHOLD);
    console_log!("Found {} face(s) after NMS", nms_detections.len());

    // Scale detections to original image size
    let final_detections: Vec<Detection> = nms_detections
        .iter()
        .map(|bbox| bbox.scale_to_original(orig_width, orig_height))
        .collect();

    Ok(final_detections)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_canvas_transform_square() {
        let transform = CanvasTransform::new(100.0, 100.0, 100.0, 100.0);
        assert_eq!(transform.scale, 1.0);
        assert_eq!(transform.offset_x, 0.0);
        assert_eq!(transform.offset_y, 0.0);
    }

    #[test]
    fn test_canvas_transform_landscape_image() {
        // Image wider than tall, canvas square
        let transform = CanvasTransform::new(200.0, 100.0, 100.0, 100.0);
        assert_eq!(transform.scale, 0.5);
        assert_eq!(transform.offset_x, 0.0);
        assert_eq!(transform.offset_y, 25.0);
    }

    #[test]
    fn test_canvas_transform_portrait_image() {
        // Image taller than wide, canvas square
        let transform = CanvasTransform::new(100.0, 200.0, 100.0, 100.0);
        assert_eq!(transform.scale, 0.5);
        assert_eq!(transform.offset_x, 25.0);
        assert_eq!(transform.offset_y, 0.0);
    }

    #[test]
    fn test_canvas_transform_large_canvas() {
        // Small image, large canvas
        let transform = CanvasTransform::new(100.0, 100.0, 800.0, 600.0);
        assert_eq!(transform.scale, 6.0);
        assert_eq!(transform.offset_x, 100.0);
        assert_eq!(transform.offset_y, 0.0);
    }

    #[test]
    fn test_canvas_transform_apply() {
        let transform = CanvasTransform::new(100.0, 100.0, 200.0, 200.0);

        let (x, y) = transform.apply(50.0, 50.0);
        assert_relative_eq!(x, 100.0, epsilon = 0.001);
        assert_relative_eq!(y, 100.0, epsilon = 0.001);
    }

    #[test]
    fn test_canvas_transform_apply_with_offset() {
        let transform = CanvasTransform::new(100.0, 50.0, 100.0, 100.0);

        let (x, y) = transform.apply(0.0, 0.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 25.0);
    }

    #[test]
    fn test_canvas_transform_apply_scaling() {
        let transform = CanvasTransform::new(100.0, 100.0, 200.0, 200.0);

        // Point (10, 20) should scale to (20, 40)
        let (x, y) = transform.apply(10.0, 20.0);
        assert_relative_eq!(x, 20.0, epsilon = 0.001);
        assert_relative_eq!(y, 40.0, epsilon = 0.001);
    }

    #[test]
    fn test_canvas_transform_extreme_aspect_ratio() {
        // Very wide image
        let transform = CanvasTransform::new(1000.0, 100.0, 640.0, 640.0);
        assert_relative_eq!(transform.scale, 0.64, epsilon = 0.001);
        assert_eq!(transform.offset_x, 0.0);
        assert_relative_eq!(transform.offset_y, 288.0, epsilon = 0.001);
    }

    #[test]
    fn test_canvas_transform_maintains_aspect_ratio() {
        let transform = CanvasTransform::new(200.0, 100.0, 400.0, 400.0);

        // Original aspect ratio: 2:1
        // After scaling by 2.0: 400x200
        // Should have vertical padding
        assert_eq!(transform.scale, 2.0);
        assert_eq!(transform.offset_x, 0.0);
        assert_eq!(transform.offset_y, 100.0);
    }

    #[test]
    fn test_canvas_transform_zero_coordinates() {
        let transform = CanvasTransform::new(100.0, 100.0, 200.0, 200.0);
        let (x, y) = transform.apply(0.0, 0.0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn test_canvas_transform_negative_coordinates() {
        let transform = CanvasTransform::new(100.0, 100.0, 200.0, 200.0);
        let (x, y) = transform.apply(-10.0, -10.0);
        assert_relative_eq!(x, -20.0, epsilon = 0.001);
        assert_relative_eq!(y, -20.0, epsilon = 0.001);
    }

    #[test]
    fn test_validate_model_bytes_error_messages() {
        let empty = vec![];
        let result = validate_model_bytes_internal(&empty);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("empty"));

        let too_small = vec![0; 50];
        let result = validate_model_bytes_internal(&too_small);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("too small"));
    }

    #[test]
    fn test_validate_model_bytes_edge_cases() {
        // Exactly 99 bytes - should fail
        let bytes_99 = vec![0; 99];
        assert!(validate_model_bytes_internal(&bytes_99).is_err());

        // Exactly 101 bytes - should pass
        let bytes_101 = vec![0; 101];
        assert!(validate_model_bytes_internal(&bytes_101).is_ok());
    }

    #[test]
    fn test_validate_model_bytes_empty() {
        let bytes: Vec<u8> = vec![];
        assert!(validate_model_bytes_internal(&bytes).is_err());
    }

    #[test]
    fn test_validate_model_bytes_too_small() {
        let bytes: Vec<u8> = vec![1, 2, 3];
        assert!(validate_model_bytes_internal(&bytes).is_err());
    }

    #[test]
    fn test_validate_model_bytes_valid() {
        let bytes: Vec<u8> = vec![0; 1000];
        assert!(validate_model_bytes_internal(&bytes).is_ok());
    }

    #[test]
    fn test_validate_model_bytes_minimum() {
        let bytes: Vec<u8> = vec![0; 100];
        assert!(validate_model_bytes_internal(&bytes).is_ok());
    }

    #[test]
    fn test_validate_model_bytes_boundary_conditions() {
        // Test exactly at boundary
        let bytes_100 = vec![0; 100];
        assert!(validate_model_bytes_internal(&bytes_100).is_ok());

        let bytes_99 = vec![0; 99];
        assert!(validate_model_bytes_internal(&bytes_99).is_err());
    }

    #[test]
    fn test_validate_model_bytes_large() {
        let large_bytes = vec![0; 1_000_000];
        assert!(validate_model_bytes_internal(&large_bytes).is_ok());
    }

    #[test]
    fn test_decode_image_internal_valid_png() {
        // Create a simple 1x1 PNG image
        use image::{ImageBuffer, Rgb};
        let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(1, 1, Rgb([255, 0, 0]));
        let mut png_bytes = Vec::new();
        img_buffer
            .write_to(
                &mut std::io::Cursor::new(&mut png_bytes),
                image::ImageFormat::Png,
            )
            .unwrap();

        let result = decode_image_internal(&png_bytes);
        assert!(result.is_ok());
        let img = result.unwrap();
        assert_eq!(img.width(), 1);
        assert_eq!(img.height(), 1);
    }

    #[test]
    fn test_decode_image_internal_valid_jpeg() {
        // Create a simple JPEG image
        use image::{ImageBuffer, Rgb};
        let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(10, 10, Rgb([128, 128, 128]));
        let mut jpeg_bytes = Vec::new();
        img_buffer
            .write_to(
                &mut std::io::Cursor::new(&mut jpeg_bytes),
                image::ImageFormat::Jpeg,
            )
            .unwrap();

        let result = decode_image_internal(&jpeg_bytes);
        assert!(result.is_ok());
        let img = result.unwrap();
        assert_eq!(img.width(), 10);
        assert_eq!(img.height(), 10);
    }

    #[test]
    fn test_decode_image_internal_various_sizes() {
        use image::{ImageBuffer, Rgb};

        let sizes = vec![(1, 1), (10, 10), (50, 50)];

        for (width, height) in sizes {
            let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
                ImageBuffer::from_pixel(width, height, Rgb([100, 150, 200]));
            let mut png_bytes = Vec::new();
            img_buffer
                .write_to(
                    &mut std::io::Cursor::new(&mut png_bytes),
                    image::ImageFormat::Png,
                )
                .unwrap();

            let result = decode_image_internal(&png_bytes);
            assert!(result.is_ok(), "Failed to decode {}x{}", width, height);
            let img = result.unwrap();
            assert_eq!(img.width(), width);
            assert_eq!(img.height(), height);
        }
    }

    #[test]
    fn test_validate_model_bytes_message_content() {
        let empty = vec![];
        let err = validate_model_bytes_internal(&empty).unwrap_err();
        assert!(err.contains("empty"));
        assert!(err.contains("Model bytes"));

        let small = vec![0; 50];
        let err = validate_model_bytes_internal(&small).unwrap_err();
        assert!(err.contains("small"));
        assert!(err.contains("50 bytes"));
    }

    #[test]
    fn test_decode_image_internal_different_formats() {
        use image::{ImageBuffer, Rgb};
        let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(20, 20, Rgb([64, 128, 192]));

        // Test PNG
        let mut png_bytes = Vec::new();
        img_buffer
            .write_to(
                &mut std::io::Cursor::new(&mut png_bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        assert!(decode_image_internal(&png_bytes).is_ok());

        // Test JPEG
        let mut jpeg_bytes = Vec::new();
        img_buffer
            .write_to(
                &mut std::io::Cursor::new(&mut jpeg_bytes),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        assert!(decode_image_internal(&jpeg_bytes).is_ok());

        // Test WebP
        let mut webp_bytes = Vec::new();
        img_buffer
            .write_to(
                &mut std::io::Cursor::new(&mut webp_bytes),
                image::ImageFormat::WebP,
            )
            .unwrap();
        assert!(decode_image_internal(&webp_bytes).is_ok());
    }

    #[test]
    fn test_create_detections_internal_with_real_tensor() {
        use tract_ndarray::Array3;

        // Create a tensor with 2 detections
        let mut array = Array3::<f32>::zeros((1, 7, 2));

        // Detection 0: high confidence, class 0
        array[[0, 0, 0]] = 100.0; // x
        array[[0, 1, 0]] = 100.0; // y
        array[[0, 2, 0]] = 50.0; // w
        array[[0, 3, 0]] = 50.0; // h
        array[[0, 4, 0]] = 0.9; // class_0
        array[[0, 5, 0]] = 0.1; // class_1
        array[[0, 6, 0]] = 0.05; // class_2

        // Detection 1: high confidence, overlapping with detection 0
        array[[0, 0, 1]] = 105.0;
        array[[0, 1, 1]] = 105.0;
        array[[0, 2, 1]] = 50.0;
        array[[0, 3, 1]] = 50.0;
        array[[0, 4, 1]] = 0.85;
        array[[0, 5, 1]] = 0.1;
        array[[0, 6, 1]] = 0.05;

        let tensor: Tensor = array.into();
        let result = create_detections_internal(&tensor, 640, 640);

        assert!(result.is_ok());
        let detections = result.unwrap();
        // Should have 1 detection after NMS (overlapping boxes removed)
        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].age_class, "0-14");
    }

    #[test]
    fn test_create_detections_internal_no_overlap() {
        use tract_ndarray::Array3;

        // Create a tensor with 2 non-overlapping detections
        let mut array = Array3::<f32>::zeros((1, 7, 2));

        // Detection 0
        array[[0, 0, 0]] = 100.0;
        array[[0, 1, 0]] = 100.0;
        array[[0, 2, 0]] = 50.0;
        array[[0, 3, 0]] = 50.0;
        array[[0, 4, 0]] = 0.9;
        array[[0, 5, 0]] = 0.1;
        array[[0, 6, 0]] = 0.05;

        // Detection 1: far from detection 0
        array[[0, 0, 1]] = 300.0;
        array[[0, 1, 1]] = 300.0;
        array[[0, 2, 1]] = 50.0;
        array[[0, 3, 1]] = 50.0;
        array[[0, 4, 1]] = 0.1;
        array[[0, 5, 1]] = 0.85;
        array[[0, 6, 1]] = 0.05;

        let tensor: Tensor = array.into();
        let result = create_detections_internal(&tensor, 640, 640);

        assert!(result.is_ok());
        let detections = result.unwrap();
        // Should have 2 detections (no overlap)
        assert_eq!(detections.len(), 2);
    }

    #[test]
    fn test_create_detections_internal_scales_to_original_size() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 1));
        array[[0, 0, 0]] = 320.0; // Center of 640x640 image
        array[[0, 1, 0]] = 320.0;
        array[[0, 2, 0]] = 100.0;
        array[[0, 3, 0]] = 100.0;
        array[[0, 4, 0]] = 0.9;
        array[[0, 5, 0]] = 0.1;
        array[[0, 6, 0]] = 0.05;

        let tensor: Tensor = array.into();
        let result = create_detections_internal(&tensor, 1280, 1280);

        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 1);

        // Coordinates should be scaled up from 640x640 to 1280x1280
        assert!(detections[0].x1 > 0.0 && detections[0].x1 <= 1280.0);
        assert!(detections[0].y1 > 0.0 && detections[0].y1 <= 1280.0);
        assert!(detections[0].x2 > 0.0 && detections[0].x2 <= 1280.0);
        assert!(detections[0].y2 > 0.0 && detections[0].y2 <= 1280.0);
    }

    #[test]
    fn test_create_detections_internal_below_threshold() {
        use tract_ndarray::Array3;

        // Create a tensor with low confidence detections
        let mut array = Array3::<f32>::zeros((1, 7, 2));

        // Both detections below 0.5 threshold
        array[[0, 4, 0]] = 0.3;
        array[[0, 5, 0]] = 0.2;
        array[[0, 6, 0]] = 0.1;

        array[[0, 4, 1]] = 0.4;
        array[[0, 5, 1]] = 0.2;
        array[[0, 6, 1]] = 0.1;

        let tensor: Tensor = array.into();
        let result = create_detections_internal(&tensor, 640, 640);

        assert!(result.is_ok());
        let detections = result.unwrap();
        // Should have 0 detections (all below threshold)
        assert_eq!(detections.len(), 0);
    }

    #[test]
    fn test_decode_image_internal_invalid_data() {
        // Test with completely invalid data
        let invalid_data = vec![0xFF, 0xD8, 0xFF, 0xE0]; // Incomplete JPEG header
        let result = decode_image_internal(&invalid_data);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to decode image"));
    }

    #[test]
    fn test_decode_image_internal_empty_data() {
        let empty_data: Vec<u8> = vec![];
        let result = decode_image_internal(&empty_data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_image_internal_corrupted_data() {
        // Create some random corrupted data
        let corrupted_data = vec![0x89, 0x50, 0x4E, 0x47, 0x00, 0x00]; // PNG signature but incomplete
        let result = decode_image_internal(&corrupted_data);
        assert!(result.is_err());
    }

    // Mock ModelRunner for testing
    struct MockModelRunner {
        should_fail: bool,
        return_empty: bool,
    }

    impl ModelRunner for MockModelRunner {
        fn run(&mut self, _input: TVec<TValue>) -> Result<TVec<TValue>, String> {
            if self.should_fail {
                return Err("Mock inference error".to_string());
            }

            if self.return_empty {
                return Ok(tvec![]);
            }

            // Create a valid output tensor with one detection
            use tract_ndarray::Array3;
            let mut array = Array3::<f32>::zeros((1, 7, 1));
            // Detection 0: high confidence, class 0
            array[[0, 0, 0]] = 320.0; // x
            array[[0, 1, 0]] = 320.0; // y
            array[[0, 2, 0]] = 100.0; // w
            array[[0, 3, 0]] = 100.0; // h
            array[[0, 4, 0]] = 0.9; // class_0
            array[[0, 5, 0]] = 0.1; // class_1
            array[[0, 6, 0]] = 0.05; // class_2

            let tensor: Tensor = array.into();
            Ok(tvec![tensor.into()])
        }
    }

    #[test]
    fn test_run_inference_internal_success() {
        use image::{ImageBuffer, Rgb};

        // Create a test image
        let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(640, 640, Rgb([128, 128, 128]));
        let img = DynamicImage::ImageRgb8(img_buffer);

        let mut mock_model = MockModelRunner {
            should_fail: false,
            return_empty: false,
        };

        let result = run_inference_internal(&mut mock_model, &img, 640, 640);
        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 1);
    }

    #[test]
    fn test_run_inference_internal_model_error() {
        use image::{ImageBuffer, Rgb};

        // Create a test image
        let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(640, 640, Rgb([128, 128, 128]));
        let img = DynamicImage::ImageRgb8(img_buffer);

        let mut mock_model = MockModelRunner {
            should_fail: true,
            return_empty: false,
        };

        let result = run_inference_internal(&mut mock_model, &img, 640, 640);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Mock inference error"));
    }

    #[test]
    fn test_run_inference_internal_no_output_tensor() {
        use image::{ImageBuffer, Rgb};

        // Create a test image
        let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(640, 640, Rgb([128, 128, 128]));
        let img = DynamicImage::ImageRgb8(img_buffer);

        let mut mock_model = MockModelRunner {
            should_fail: false,
            return_empty: true,
        };

        let result = run_inference_internal(&mut mock_model, &img, 640, 640);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No output tensor"));
    }

    #[test]
    fn test_run_inference_internal_different_image_sizes() {
        use image::{ImageBuffer, Rgb};

        let sizes = vec![(100, 100), (640, 480), (1920, 1080)];

        for (width, height) in sizes {
            let img_buffer: ImageBuffer<Rgb<u8>, Vec<u8>> =
                ImageBuffer::from_pixel(width, height, Rgb([128, 128, 128]));
            let img = DynamicImage::ImageRgb8(img_buffer);

            let mut mock_model = MockModelRunner {
                should_fail: false,
                return_empty: false,
            };

            let result = run_inference_internal(&mut mock_model, &img, width, height);
            assert!(result.is_ok(), "Failed for size {}x{}", width, height);
        }
    }

    #[test]
    fn test_create_detections_internal_invalid_tensor_shape() {
        use tract_ndarray::Array3;

        // Create tensor with wrong shape - should be (1, 7, N) but create (1, 5, 2)
        let array = Array3::<f32>::zeros((1, 5, 2));
        let tensor: Tensor = array.into();

        let result = create_detections_internal(&tensor, 640, 640);
        assert!(result.is_err());
    }
}
