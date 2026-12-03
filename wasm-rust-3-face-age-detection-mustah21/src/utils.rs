//! Utility constants and helper functions for the face age detector

use wasm_bindgen::prelude::*;

/// Model input size (width and height in pixels)
pub const MODEL_INPUT_SIZE: f32 = 640.0;

/// Default confidence threshold for detections
pub const DEFAULT_CONF_THRESHOLD: f32 = 0.5;

/// Default IoU threshold for non-maximum suppression
pub const DEFAULT_IOU_THRESHOLD: f32 = 0.5;

/// Age class labels indexed by class index
pub const AGE_CLASSES: [&str; 3] = ["0-14", "15-22", "22+"];

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
}

/// Console logging macro for WASM
#[macro_export]
macro_rules! console_log {
    ($($t:tt)*) => {
        #[cfg(target_arch = "wasm32")]
        $crate::utils::log(&format_args!($($t)*).to_string());

        #[cfg(not(target_arch = "wasm32"))]
        {
            // In non-WASM environments, just ignore logging
            let _ = format_args!($($t)*);
        }
    }
}

/// Map age class index to string label
///
/// # Parameters
/// - `class_idx`: The class index from model output
///
/// # Returns
/// String label for the age class, or "unknown" if index is invalid
pub fn age_class_label(class_idx: usize) -> &'static str {
    AGE_CLASSES.get(class_idx).copied().unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_age_class_label_valid() {
        assert_eq!(age_class_label(0), "0-14");
        assert_eq!(age_class_label(1), "15-22");
        assert_eq!(age_class_label(2), "22+");
    }

    #[test]
    fn test_age_class_label_invalid() {
        assert_eq!(age_class_label(3), "unknown");
        assert_eq!(age_class_label(100), "unknown");
    }

    #[test]
    fn test_constants_values() {
        assert_eq!(MODEL_INPUT_SIZE, 640.0);
        assert_eq!(DEFAULT_CONF_THRESHOLD, 0.5);
        assert_eq!(DEFAULT_IOU_THRESHOLD, 0.5);
        assert_eq!(AGE_CLASSES.len(), 3);
    }

    #[test]
    fn test_age_classes_content() {
        assert_eq!(AGE_CLASSES[0], "0-14");
        assert_eq!(AGE_CLASSES[1], "15-22");
        assert_eq!(AGE_CLASSES[2], "22+");
    }

    #[test]
    fn test_age_class_label_boundary() {
        // Test boundary values
        assert_eq!(age_class_label(0), "0-14");
        assert_eq!(age_class_label(2), "22+");
        assert_eq!(age_class_label(3), "unknown");
        assert_eq!(age_class_label(usize::MAX), "unknown");
    }

    #[test]
    fn test_constants_are_positive() {
        assert!(MODEL_INPUT_SIZE > 0.0);
        assert!(DEFAULT_CONF_THRESHOLD >= 0.0);
        assert!(DEFAULT_CONF_THRESHOLD <= 1.0);
        assert!(DEFAULT_IOU_THRESHOLD >= 0.0);
        assert!(DEFAULT_IOU_THRESHOLD <= 1.0);
    }
}
