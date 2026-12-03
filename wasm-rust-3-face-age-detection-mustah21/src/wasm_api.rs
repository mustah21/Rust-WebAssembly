//! WASM API bindings for face age detection

use crate::console_log;
use crate::detector::{
    decode_image_internal, run_inference_internal, validate_model_bytes_internal, CanvasTransform,
};
use crate::types::Detection;
use tract_onnx::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, RequestMode, Response};

/// Face age detector using YOLO11n model with tract runtime
#[wasm_bindgen]
pub struct FaceAgeDetector {
    model: Option<TypedRunnableModel<TypedModel>>,
}

impl Default for FaceAgeDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl FaceAgeDetector {
    /// Create a new face age detector
    ///
    /// # Returns
    /// New detector instance with no model loaded
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        console_log!("FaceAgeDetector initialized");
        FaceAgeDetector { model: None }
    }

    /// Load the ONNX model from bytes
    ///
    /// Validates, parses, and optimizes the ONNX model for inference.
    ///
    /// # Parameters
    /// - `model_bytes`: Raw ONNX model file bytes
    ///
    /// # Returns
    /// `Ok(())` on success, `Err(JsValue)` with error message on failure
    #[wasm_bindgen]
    pub fn load_model_from_bytes(&mut self, model_bytes: Vec<u8>) -> Result<(), JsValue> {
        console_log!(
            "Loading YOLO11n face age model from {} bytes...",
            model_bytes.len()
        );

        // Validate model bytes
        validate_model_bytes_internal(&model_bytes).map_err(|e| JsValue::from_str(&e))?;
        console_log!("Model bytes validation passed");

        // Load and optimize model
        let model = load_and_optimize_model(&model_bytes)?;
        self.model = Some(model);

        console_log!("Model loaded successfully with tract-onnx");
        Ok(())
    }

    /// Fetch and load the ONNX model from the web server
    ///
    /// Downloads the model file via HTTP and loads it into memory.
    ///
    /// # Returns
    /// `Ok(())` on success, `Err(JsValue)` with error message on failure
    #[wasm_bindgen]
    pub async fn load_model(&mut self) -> Result<(), JsValue> {
        console_log!("Fetching YOLO11n face model (INT8 quantized): yolo11n-face-age-opset14-int8-dynamic.onnx...");

        let request = create_model_fetch_request()?;
        let model_bytes = fetch_model_bytes(request).await?;

        self.load_model_from_bytes(model_bytes)
    }

    /// Check if model is loaded
    ///
    /// # Returns
    /// `true` if model is ready for inference, `false` otherwise
    #[wasm_bindgen]
    pub fn is_model_loaded(&self) -> bool {
        self.model.is_some()
    }

    /// Detect faces and estimate ages in the provided image
    ///
    /// Performs the complete detection pipeline: decode, preprocess,
    /// inference, postprocess, NMS, and coordinate scaling.
    ///
    /// # Parameters
    /// - `image_data`: Raw image file bytes (PNG, JPEG, etc.)
    ///
    /// # Returns
    /// `Ok(JsValue)` containing JSON array of detections, `Err(JsValue)` on failure
    #[wasm_bindgen]
    pub fn detect_faces(&mut self, image_data: Vec<u8>) -> Result<JsValue, JsValue> {
        // Get mutable reference to model or return error
        let model = self
            .model
            .as_mut()
            .ok_or_else(|| JsValue::from_str("Model not loaded"))?;

        // Decode and preprocess image
        let img = decode_image_internal(&image_data).map_err(|e| JsValue::from_str(&e))?;
        let orig_width = img.width();
        let orig_height = img.height();
        console_log!("Processing image: {}x{}", orig_width, orig_height);

        // Run detection pipeline
        let detections = run_inference_internal(model, &img, orig_width, orig_height)
            .map_err(|e| JsValue::from_str(&e))?;

        // Serialize to JSON
        serde_wasm_bindgen::to_value(&detections)
            .map_err(|e| JsValue::from_str(&format!("Serialization failed: {}", e)))
    }

    /// Draw detection results on canvas
    ///
    /// Draws the image and bounding boxes with labels on the provided canvas.
    ///
    /// # Parameters
    /// - `canvas`: HTML canvas element to draw on
    /// - `img`: HTML image element to draw
    /// - `detections`: JSON array of detections
    ///
    /// # Returns
    /// `Ok(())` on success, `Err(JsValue)` on failure
    #[wasm_bindgen]
    pub fn draw_results(
        &self,
        canvas: web_sys::HtmlCanvasElement,
        img: web_sys::HtmlImageElement,
        detections: JsValue,
    ) -> Result<(), JsValue> {
        use web_sys::CanvasRenderingContext2d;

        // Get 2D rendering context
        let ctx = canvas
            .get_context("2d")
            .map_err(|e| JsValue::from_str(&format!("Failed to get context: {:?}", e)))?
            .ok_or_else(|| JsValue::from_str("No 2d context"))?
            .dyn_into::<CanvasRenderingContext2d>()
            .map_err(|e| JsValue::from_str(&format!("Failed to cast context: {:?}", e)))?;

        // Get canvas and image dimensions
        let canvas_width = canvas.width() as f64;
        let canvas_height = canvas.height() as f64;
        let img_width = img.width() as f64;
        let img_height = img.height() as f64;

        // Clear canvas
        ctx.clear_rect(0.0, 0.0, canvas_width, canvas_height);

        // Calculate transformation for fitting image in canvas
        let transform = CanvasTransform::new(img_width, img_height, canvas_width, canvas_height);
        let scaled_width = img_width * transform.scale;
        let scaled_height = img_height * transform.scale;

        // Draw image centered on canvas
        ctx.draw_image_with_html_image_element_and_dw_and_dh(
            &img,
            transform.offset_x,
            transform.offset_y,
            scaled_width,
            scaled_height,
        )
        .map_err(|e| JsValue::from_str(&format!("Failed to draw image: {:?}", e)))?;

        // Parse detections
        let detections: Vec<Detection> = serde_wasm_bindgen::from_value(detections)
            .map_err(|e| JsValue::from_str(&format!("Failed to deserialize detections: {}", e)))?;

        // Draw each detection
        for detection in detections {
            draw_detection(&ctx, &detection, &transform)?;
        }
        Ok(())
    }
}

/// Get CSS custom property value
///
/// # Parameters
/// - `property`: CSS property name (e.g., "--color-bbox")
///
/// # Returns
/// Property value string or error
fn get_css_property(property: &str) -> Result<String, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("No document"))?;
    let document_element = document
        .document_element()
        .ok_or_else(|| JsValue::from_str("No document element"))?;
    let computed_style = window
        .get_computed_style(&document_element)
        .map_err(|e| JsValue::from_str(&format!("Failed to get computed style: {:?}", e)))?
        .ok_or_else(|| JsValue::from_str("No computed style"))?;
    computed_style
        .get_property_value(property)
        .map_err(|e| JsValue::from_str(&format!("Failed to get property {}: {:?}", property, e)))
}

/// Draw a single detection on canvas
///
/// # Parameters
/// - `ctx`: Canvas 2D rendering context
/// - `detection`: Detection to draw
/// - `transform`: Canvas transformation for coordinate scaling
///
/// # Returns
/// `Ok(())` on success, `Err(JsValue)` on failure
fn draw_detection(
    ctx: &web_sys::CanvasRenderingContext2d,
    detection: &Detection,
    transform: &CanvasTransform,
) -> Result<(), JsValue> {
    // Scale coordinates to canvas space
    let (canvas_x1, canvas_y1) = transform.apply(detection.x1, detection.y1);
    let (canvas_x2, canvas_y2) = transform.apply(detection.x2, detection.y2);
    let width = canvas_x2 - canvas_x1;
    let height = canvas_y2 - canvas_y1;

    // Get bbox color from CSS custom property
    let bbox_color = get_css_property("--color-bbox")?;

    // Draw bounding box
    ctx.set_stroke_style_str(&bbox_color);
    ctx.set_line_width(3.0);
    ctx.stroke_rect(canvas_x1, canvas_y1, width, height);

    // Draw label
    let confidence_pct = (detection.confidence * 100.0).round() as i32;
    let label = format!("{} ({}%)", detection.age_class, confidence_pct);
    ctx.set_font("bold 18px sans-serif");

    let text_metrics = ctx
        .measure_text(&label)
        .map_err(|e| JsValue::from_str(&format!("Failed to measure text: {:?}", e)))?;
    let text_width = text_metrics.width();
    let text_height = 26.0;
    let padding = 8.0;

    // Draw label background
    ctx.set_fill_style_str(&bbox_color);
    ctx.fill_rect(
        canvas_x1,
        canvas_y1 - text_height - padding,
        text_width + padding * 2.0,
        text_height + padding,
    );

    // Draw label text
    ctx.set_fill_style_str("#ffffff");
    ctx.fill_text(&label, canvas_x1 + padding, canvas_y1 - padding - 2.0)
        .map_err(|e| JsValue::from_str(&format!("Failed to draw text: {:?}", e)))?;
    Ok(())
}

/// Load and optimize ONNX model
///
/// # Parameters
/// - `model_bytes`: Raw ONNX model bytes
///
/// # Returns
/// Optimized runnable model or error
fn load_and_optimize_model(model_bytes: &[u8]) -> Result<TypedRunnableModel<TypedModel>, JsValue> {
    console_log!("Loading model with tract-onnx...");
    let model = tract_onnx::onnx()
        .model_for_read(&mut &model_bytes[..])
        .map_err(|e| JsValue::from_str(&format!("Failed to parse ONNX model: {}", e)))?;

    console_log!("Building runnable model with optimization...");
    let model = model
        .into_optimized()
        .map_err(|e| JsValue::from_str(&format!("Failed to optimize model: {}", e)))?
        .into_runnable()
        .map_err(|e| JsValue::from_str(&format!("Failed to build runnable model: {}", e)))?;

    Ok(model)
}

/// Create HTTP request for model fetch
/// # Returns
/// Configured Request object or error
fn create_model_fetch_request() -> Result<Request, JsValue> {
    let opts = RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(RequestMode::Cors);

    let request =
        Request::new_with_str_and_init("yolo11n-face-age-opset14-int8-dynamic.onnx", &opts)
            .map_err(|e| JsValue::from_str(&format!("Failed to create request: {:?}", e)))?;

    request
        .headers()
        .set("Accept", "application/octet-stream")
        .map_err(|e| JsValue::from_str(&format!("Failed to set header: {:?}", e)))?;

    Ok(request)
}

/// Fetch model bytes from server
///
/// # Parameters
/// - `request`: HTTP request object
///
/// # Returns
/// Model bytes or error
async fn fetch_model_bytes(request: Request) -> Result<Vec<u8>, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window object"))?;
    let resp_value = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| JsValue::from_str(&format!("Fetch failed: {:?}", e)))?;
    let resp: Response = resp_value
        .dyn_into()
        .map_err(|e| JsValue::from_str(&format!("Failed to convert response: {:?}", e)))?;

    if !resp.ok() {
        return Err(JsValue::from_str(&format!(
            "Failed to fetch model: HTTP {}. Make sure yolo11n-face-age-opset14-int8-dynamic.onnx exists in the assignment-7 directory.",
            resp.status()
        )));
    }

    console_log!("Model fetched, loading array buffer...");
    let array_buffer = JsFuture::from(
        resp.array_buffer()
            .map_err(|e| JsValue::from_str(&format!("Failed to get array_buffer: {:?}", e)))?,
    )
    .await
    .map_err(|e| JsValue::from_str(&format!("Failed to await array_buffer: {:?}", e)))?;

    let uint8_array = js_sys::Uint8Array::new(&array_buffer);
    Ok(uint8_array.to_vec())
}

#[cfg(all(test, target_arch = "wasm32"))]
mod wasm_tests {
    use super::*;
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn wasm_test_detector_new() {
        let detector = FaceAgeDetector::new();
        assert!(!detector.is_model_loaded());
    }

    #[wasm_bindgen_test]
    fn wasm_test_detector_load_empty_bytes() {
        let mut detector = FaceAgeDetector::new();
        let result = detector.load_model_from_bytes(vec![]);
        assert!(result.is_err());
        assert!(!detector.is_model_loaded());
    }

    #[wasm_bindgen_test]
    fn wasm_test_detector_load_small_bytes() {
        let mut detector = FaceAgeDetector::new();
        let result = detector.load_model_from_bytes(vec![0u8; 50]);
        assert!(result.is_err());
        assert!(!detector.is_model_loaded());
    }

    #[wasm_bindgen_test]
    fn wasm_test_detector_default() {
        let detector = FaceAgeDetector::default();
        assert!(!detector.is_model_loaded());
    }

    #[wasm_bindgen_test]
    fn wasm_test_detector_detect_without_model() {
        let mut detector = FaceAgeDetector::new();
        let test_image = vec![0u8; 100];
        let result = detector.detect_faces(test_image);
        assert!(result.is_err());
    }

    #[wasm_bindgen_test]
    fn wasm_test_multiple_instances() {
        let det1 = FaceAgeDetector::new();
        let det2 = FaceAgeDetector::new();
        assert!(!det1.is_model_loaded());
        assert!(!det2.is_model_loaded());
    }

    #[wasm_bindgen_test]
    fn wasm_test_model_load_status() {
        let mut detector = FaceAgeDetector::new();
        assert!(!detector.is_model_loaded());

        let _ = detector.load_model_from_bytes(vec![]);
        assert!(!detector.is_model_loaded());
    }

    #[wasm_bindgen_test]
    fn wasm_test_validate_bytes_empty_error_message() {
        let mut detector = FaceAgeDetector::new();
        let result = detector.load_model_from_bytes(vec![]);
        assert!(result.is_err());
        // Error message should contain "empty"
        if let Err(e) = result {
            let msg = format!("{:?}", e);
            assert!(msg.contains("empty") || msg.contains("Empty"));
        }
    }

    #[wasm_bindgen_test]
    fn wasm_test_validate_bytes_too_small_error_message() {
        let mut detector = FaceAgeDetector::new();
        let result = detector.load_model_from_bytes(vec![0u8; 50]);
        assert!(result.is_err());
        // Error message should contain "too small" or "bytes"
        if let Err(e) = result {
            let msg = format!("{:?}", e);
            assert!(msg.contains("small") || msg.contains("bytes"));
        }
    }

    #[wasm_bindgen_test]
    fn wasm_test_detect_faces_model_not_loaded_error() {
        let mut detector = FaceAgeDetector::new();
        let test_image = vec![0u8; 100];
        let result = detector.detect_faces(test_image);
        assert!(result.is_err());
        // Should have "Model not loaded" error
        if let Err(e) = result {
            let msg = format!("{:?}", e);
            assert!(msg.contains("Model not loaded") || msg.contains("model"));
        }
    }

    #[wasm_bindgen_test]
    fn wasm_test_detector_consistent_state() {
        let det1 = FaceAgeDetector::new();
        let det2 = FaceAgeDetector::new();

        // Both should start in same state
        assert_eq!(det1.is_model_loaded(), det2.is_model_loaded());
        assert!(!det1.is_model_loaded());
        assert!(!det2.is_model_loaded());
    }
}
