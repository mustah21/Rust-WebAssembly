//! Face age detection using YOLO11n model with WASM
//!
//! This library provides face detection and age estimation capabilities
//! that run in the browser via WebAssembly. The detector uses a YOLO11n
//! model quantized to INT8 for efficient inference.

// Module declarations
mod detector;
pub mod postprocessing;
pub mod preprocessing;
pub mod types;
pub mod utils;

mod testing_functions;
mod wasm_api;

// Re-export public API
pub use types::{Bbox, Detection};
pub use wasm_api::FaceAgeDetector;

/// Initialize WASM module
///
/// Sets up panic hook for better error messages in browser console.
/// This function is automatically called when the WASM module loads.
#[cfg(not(test))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
