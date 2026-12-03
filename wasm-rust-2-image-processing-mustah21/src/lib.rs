use image::DynamicImage;
use wasm_bindgen::prelude::*;

mod filters;

// Initialize WASM module and ignore it from code coverage?
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

/// Image filter processor for WebAssembly
#[wasm_bindgen]
pub struct ImageProcessor {
    original_image: Option<DynamicImage>,
    width: u32,
    height: u32,
}

impl Default for ImageProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl ImageProcessor {
    /// Create a new image processor
    #[wasm_bindgen(constructor)]
    pub fn new() -> ImageProcessor {
        ImageProcessor {
            original_image: None,
            width: 0,
            height: 0,
        }
    }
    /// Load image from bytes (JPEG, PNG, WebP)
    #[wasm_bindgen]
    pub fn load_image_from_bytes(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| JsValue::from_str(&format!("Error loading image: {}", e)))?;

        self.width = img.width();
        self.height = img.height();
        self.original_image = Some(img);

        Ok(())
    }

    /// Get image dimensions
    #[wasm_bindgen]
    pub fn get_dimensions(&self) -> Vec<u32> {
        vec![self.width, self.height]
    }

    /// Convert image to raw RGBA bytes for canvas display
    #[wasm_bindgen]
    pub fn get_image_rgba_bytes(&self) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let rgba_img = img.to_rgba8();
        Ok(rgba_img.into_raw())
    }

    /// Apply grayscale filter
    #[wasm_bindgen]
    pub fn apply_grayscale(&self) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::grayscale(img);
        Ok(filtered.to_rgba8().into_raw())
    }

    /// Apply sepia filter
    #[wasm_bindgen]
    pub fn apply_sepia(&self) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::sepia(img);
        Ok(filtered.to_rgba8().into_raw())
    }

    /// Apply blur filter
    #[wasm_bindgen]
    pub fn apply_blur(&self, radius: f32) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::blur(img, radius);
        Ok(filtered.to_rgba8().into_raw())
    }
    /// Apply sharpen filter
    #[wasm_bindgen]
    pub fn apply_sharpen(&self) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::sharpen(img);
        Ok(filtered.to_rgba8().into_raw())
    }
    /// Apply brightness adjustment
    #[wasm_bindgen]
    pub fn apply_brightness(&self, value: i32) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::brightness(img, value);
        Ok(filtered.to_rgba8().into_raw())
    }
    /// Apply contrast adjustment
    #[wasm_bindgen]
    pub fn apply_contrast(&self, value: f32) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::contrast(img, value);
        Ok(filtered.to_rgba8().into_raw())
    }
    /// Apply invert filter
    #[wasm_bindgen]
    pub fn apply_invert(&self) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::invert(img);
        Ok(filtered.to_rgba8().into_raw())
    }
    /// Apply edge detection filter
    #[wasm_bindgen]
    pub fn apply_edge_detection(&self) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered = filters::edge_detection(img);
        Ok(filtered.to_rgba8().into_raw())
    }
    /// Get processed image as bytes for download
    #[wasm_bindgen]
    pub fn get_image_bytes(&self, filter: &str, param: f32) -> Result<Vec<u8>, JsValue> {
        let img = self
            .original_image
            .as_ref()
            .ok_or_else(|| JsValue::from_str("No image loaded"))?;

        let filtered: DynamicImage = match filter {
            "grayscale" => filters::grayscale(img),
            "sepia" => filters::sepia(img),
            "blur" => filters::blur(img, param),
            "sharpen" => filters::sharpen(img),
            "brightness" => filters::brightness(img, param as i32),
            "contrast" => filters::contrast(img, param),
            "invert" => filters::invert(img),
            "edge" => filters::edge_detection(img),
            _ => return Err(JsValue::from_str("Unknown filter type")),
        };

        let mut bytes = Vec::new();
        filtered
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .map_err(|e| JsValue::from_str(&format!("Failed to encode image: {}", e)))?;

        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    // Helper: build a small valid PNG in memory to test load_image_from_bytes
    fn make_test_png_bytes(width: u32, height: u32) -> Vec<u8> {
        let img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_fn(width, height, |x, y| {
            Rgba([(x * 10) as u8, (y * 10) as u8, 100, 255])
        });
        let dynamic = DynamicImage::ImageRgba8(img);

        let mut bytes = Vec::new();
        dynamic
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .expect("failed to encode test PNG");
        bytes
    }

    #[test]
    fn test_new_processor_has_zero_dimensions() {
        let processor = ImageProcessor::new();
        assert_eq!(processor.get_dimensions(), vec![0, 0]);
    }

    #[test]
    fn test_default_matches_new() {
        let processor = ImageProcessor::default();
        assert_eq!(processor.get_dimensions(), vec![0, 0]);
    }

    #[test]
    fn test_load_valid_image_sets_dimensions() {
        let mut processor = ImageProcessor::new();
        let bytes = make_test_png_bytes(10, 8);

        let result = processor.load_image_from_bytes(&bytes);
        assert!(result.is_ok());
        assert_eq!(processor.get_dimensions(), vec![10, 8]);
    }

    #[test]
    fn test_get_rgba_bytes_after_loading() {
        let mut processor = ImageProcessor::new();
        let bytes = make_test_png_bytes(4, 4);
        processor.load_image_from_bytes(&bytes).unwrap();

        let result = processor.get_image_rgba_bytes();
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 4 * 4 * 4);
    }

    #[test]
    fn test_apply_grayscale_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_grayscale();
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_sepia_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_sepia();
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_blur_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_blur(2.0);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_sharpen_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_sharpen();
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_brightness_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_brightness(-50);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_contrast_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_contrast(2.0);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_invert_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_invert();
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_apply_edge_detection_after_loading() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();
        let result = processor.apply_edge_detection();
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5 * 5 * 4);
    }

    #[test]
    fn test_get_image_bytes_each_filter_succeeds() {
        let mut processor = ImageProcessor::new();
        processor
            .load_image_from_bytes(&make_test_png_bytes(5, 5))
            .unwrap();

        for filter in [
            "grayscale",
            "sepia",
            "blur",
            "sharpen",
            "brightness",
            "contrast",
            "invert",
            "edge",
        ] {
            let result = processor.get_image_bytes(filter, 1.5);
            assert!(result.is_ok(), "filter '{}' failed", filter);
            let bytes = result.unwrap();
            assert!(bytes.len() > 8);
            assert_eq!(
                &bytes[0..8],
                &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]
            );
        }
    }
}
