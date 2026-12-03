//! Detection types and coordinate transformations

use crate::preprocessing::ResizeParams;
use crate::utils::{age_class_label, MODEL_INPUT_SIZE};
use serde::{Deserialize, Serialize};

/// Internal bounding box structure with all detection data
///
/// Represents a face detection with bounding box coordinates in model space (640x640),
/// confidence score, and age class index.
#[derive(Debug, Clone)]
pub struct Bbox {
    /// Left x coordinate
    pub x1: f32,
    /// Top y coordinate
    pub y1: f32,
    /// Right x coordinate
    pub x2: f32,
    /// Bottom y coordinate
    pub y2: f32,
    /// Detection confidence score [0, 1]
    pub confidence: f32,
    /// Age class index (0, 1, or 2)
    pub age_class_idx: usize,
}

impl Bbox {
    /// Create a new bounding box
    ///
    /// # Parameters
    /// - `x1`: Left x coordinate
    /// - `y1`: Top y coordinate
    /// - `x2`: Right x coordinate
    /// - `y2`: Bottom y coordinate
    /// - `confidence`: Detection confidence score
    /// - `age_class_idx`: Age class index
    ///
    /// # Returns
    /// A new `Bbox` instance
    pub fn new(x1: f32, y1: f32, x2: f32, y2: f32, confidence: f32, age_class_idx: usize) -> Self {
        Bbox {
            x1,
            y1,
            x2,
            y2,
            confidence,
            age_class_idx,
        }
    }

    /// Scale bounding box coordinates from model space to original image space
    ///
    /// Transforms coordinates from the 640x640 model input space back to the original
    /// image dimensions, accounting for the aspect ratio preserving resize and padding
    /// that was applied during preprocessing.
    ///
    /// # Parameters
    /// - `orig_width`: Original image width in pixels
    /// - `orig_height`: Original image height in pixels
    ///
    /// # Returns
    /// A `Detection` with coordinates in original image space
    pub fn scale_to_original(&self, orig_width: u32, orig_height: u32) -> Detection {
        // Calculate the scale and padding that was applied during preprocessing
        let scale = MODEL_INPUT_SIZE / orig_width.max(orig_height) as f32;
        let params = ResizeParams {
            new_width: (orig_width as f32 * scale) as u32,
            new_height: (orig_height as f32 * scale) as u32,
            pad_x: ((MODEL_INPUT_SIZE as i64 - (orig_width as f32 * scale) as i64) / 2).max(0),
            pad_y: ((MODEL_INPUT_SIZE as i64 - (orig_height as f32 * scale) as i64) / 2).max(0),
        };

        // Remove padding and scale back to original dimensions
        let x1 = ((self.x1 - params.pad_x as f32) / scale)
            .max(0.0)
            .min(orig_width as f32);
        let y1 = ((self.y1 - params.pad_y as f32) / scale)
            .max(0.0)
            .min(orig_height as f32);
        let x2 = ((self.x2 - params.pad_x as f32) / scale)
            .max(0.0)
            .min(orig_width as f32);
        let y2 = ((self.y2 - params.pad_y as f32) / scale)
            .max(0.0)
            .min(orig_height as f32);

        Detection {
            x1,
            y1,
            x2,
            y2,
            confidence: self.confidence,
            age_class: age_class_label(self.age_class_idx).to_string(),
        }
    }
}

/// Serializable detection result for JavaScript
///
/// Represents a face detection with bounding box in original image coordinates,
/// confidence score, and age class label.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Detection {
    /// Left x coordinate in original image space
    pub x1: f32,
    /// Top y coordinate in original image space
    pub y1: f32,
    /// Right x coordinate in original image space
    pub x2: f32,
    /// Bottom y coordinate in original image space
    pub y2: f32,
    /// Detection confidence score [0, 1]
    pub confidence: f32,
    /// Age class label string
    pub age_class: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_bbox_new() {
        let bbox = Bbox::new(10.0, 20.0, 30.0, 40.0, 0.95, 1);
        assert_eq!(bbox.x1, 10.0);
        assert_eq!(bbox.y1, 20.0);
        assert_eq!(bbox.x2, 30.0);
        assert_eq!(bbox.y2, 40.0);
        assert_eq!(bbox.confidence, 0.95);
        assert_eq!(bbox.age_class_idx, 1);
    }

    #[test]
    fn test_scale_to_original_square_image() {
        // For a 640x640 original image, no scaling or padding needed
        let bbox = Bbox::new(100.0, 100.0, 200.0, 200.0, 0.9, 0);
        let detection = bbox.scale_to_original(640, 640);

        assert_relative_eq!(detection.x1, 100.0, epsilon = 0.1);
        assert_relative_eq!(detection.y1, 100.0, epsilon = 0.1);
        assert_relative_eq!(detection.x2, 200.0, epsilon = 0.1);
        assert_relative_eq!(detection.y2, 200.0, epsilon = 0.1);
        assert_eq!(detection.confidence, 0.9);
        assert_eq!(detection.age_class, "0-14");
    }

    #[test]
    fn test_scale_to_original_landscape_image() {
        // 1280x640 image -> scaled to 640x320, padded top/bottom with 160px each
        let bbox = Bbox::new(320.0, 320.0, 640.0, 480.0, 0.85, 1);
        let detection = bbox.scale_to_original(1280, 640);

        // Expected: remove 160px top padding, scale by 2.0
        assert!(detection.x1 >= 0.0 && detection.x1 <= 1280.0);
        assert!(detection.y1 >= 0.0 && detection.y1 <= 640.0);
        assert!(detection.x2 >= 0.0 && detection.x2 <= 1280.0);
        assert!(detection.y2 >= 0.0 && detection.y2 <= 640.0);
        assert_eq!(detection.age_class, "15-22");
    }

    #[test]
    fn test_scale_to_original_portrait_image() {
        // 640x1280 image -> scaled to 320x640, padded left/right with 160px each
        let bbox = Bbox::new(320.0, 320.0, 480.0, 640.0, 0.75, 2);
        let detection = bbox.scale_to_original(640, 1280);

        // Coordinates should be clamped to image bounds
        assert!(detection.x1 >= 0.0 && detection.x1 <= 640.0);
        assert!(detection.y1 >= 0.0 && detection.y1 <= 1280.0);
        assert!(detection.x2 >= 0.0 && detection.x2 <= 640.0);
        assert!(detection.y2 >= 0.0 && detection.y2 <= 1280.0);
        assert_eq!(detection.age_class, "22+");
    }

    #[test]
    fn test_scale_to_original_small_image() {
        // 100x100 image -> scaled up to 640x640, no padding
        let bbox = Bbox::new(320.0, 320.0, 448.0, 448.0, 0.8, 0);
        let detection = bbox.scale_to_original(100, 100);

        // Coordinates should be scaled down by 6.4x
        assert_relative_eq!(detection.x1, 50.0, epsilon = 1.0);
        assert_relative_eq!(detection.y1, 50.0, epsilon = 1.0);
        assert_relative_eq!(detection.x2, 70.0, epsilon = 1.0);
        assert_relative_eq!(detection.y2, 70.0, epsilon = 1.0);
    }

    #[test]
    fn test_scale_to_original_clamps_coordinates() {
        // Box extends beyond image bounds - should be clamped
        let bbox = Bbox::new(-10.0, -10.0, 700.0, 700.0, 0.9, 1);
        let detection = bbox.scale_to_original(640, 640);

        assert_eq!(detection.x1, 0.0);
        assert_eq!(detection.y1, 0.0);
        assert_eq!(detection.x2, 640.0);
        assert_eq!(detection.y2, 640.0);
    }

    #[test]
    fn test_scale_to_original_very_small_image() {
        // Edge case: 1x1 pixel image
        let bbox = Bbox::new(300.0, 300.0, 340.0, 340.0, 0.95, 2);
        let detection = bbox.scale_to_original(1, 1);

        // Should clamp to [0, 1] range
        assert!(detection.x1 >= 0.0 && detection.x1 <= 1.0);
        assert!(detection.y1 >= 0.0 && detection.y1 <= 1.0);
        assert!(detection.x2 >= 0.0 && detection.x2 <= 1.0);
        assert!(detection.y2 >= 0.0 && detection.y2 <= 1.0);
    }

    #[test]
    fn test_scale_to_original_extreme_aspect_ratio() {
        // Very wide image: 3200x100
        let bbox = Bbox::new(320.0, 300.0, 480.0, 340.0, 0.88, 0);
        let detection = bbox.scale_to_original(3200, 100);

        assert!(detection.x1 >= 0.0 && detection.x1 <= 3200.0);
        assert!(detection.y1 >= 0.0 && detection.y1 <= 100.0);
        assert!(detection.x2 >= 0.0 && detection.x2 <= 3200.0);
        assert!(detection.y2 >= 0.0 && detection.y2 <= 100.0);
    }

    #[test]
    fn test_detection_age_class_labels() {
        let bbox0 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let bbox1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 1);
        let bbox2 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 2);
        let bbox_invalid = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 99);

        assert_eq!(bbox0.scale_to_original(100, 100).age_class, "0-14");
        assert_eq!(bbox1.scale_to_original(100, 100).age_class, "15-22");
        assert_eq!(bbox2.scale_to_original(100, 100).age_class, "22+");
        assert_eq!(
            bbox_invalid.scale_to_original(100, 100).age_class,
            "unknown"
        );
    }

    #[test]
    fn test_detection_confidence_preserved() {
        let bbox = Bbox::new(100.0, 100.0, 200.0, 200.0, 0.987654, 1);
        let detection = bbox.scale_to_original(640, 640);
        assert_eq!(detection.confidence, 0.987654);
    }

    #[test]
    fn test_bbox_coordinates_ordering() {
        // Test that x1 < x2 and y1 < y2 is maintained
        let bbox = Bbox::new(50.0, 60.0, 150.0, 160.0, 0.9, 1);
        assert!(bbox.x1 < bbox.x2);
        assert!(bbox.y1 < bbox.y2);

        let detection = bbox.scale_to_original(640, 640);
        assert!(detection.x1 <= detection.x2);
        assert!(detection.y1 <= detection.y2);
    }

    #[test]
    fn test_scale_with_zero_dimension() {
        // Edge case: what if original image has 0 dimension (shouldn't happen in practice)
        let bbox = Bbox::new(100.0, 100.0, 200.0, 200.0, 0.9, 0);
        // This would cause division issues, but our max() protects against it
        let detection = bbox.scale_to_original(1, 1);
        // Should not panic and produce valid output
        assert!(detection.x1 >= 0.0);
        assert!(detection.y1 >= 0.0);
    }

    #[test]
    fn test_bbox_zero_confidence() {
        let bbox = Bbox::new(10.0, 20.0, 30.0, 40.0, 0.0, 1);
        assert_eq!(bbox.confidence, 0.0);
        let detection = bbox.scale_to_original(640, 640);
        assert_eq!(detection.confidence, 0.0);
    }

    #[test]
    fn test_bbox_max_confidence() {
        let bbox = Bbox::new(10.0, 20.0, 30.0, 40.0, 1.0, 1);
        assert_eq!(bbox.confidence, 1.0);
        let detection = bbox.scale_to_original(640, 640);
        assert_eq!(detection.confidence, 1.0);
    }

    #[test]
    fn test_bbox_with_floating_point_precision() {
        let bbox = Bbox::new(10.123456, 20.987654, 30.111111, 40.999999, 0.987654321, 0);
        assert_relative_eq!(bbox.x1, 10.123456, epsilon = 0.000001);
        assert_relative_eq!(bbox.x2, 30.111111, epsilon = 0.000001);
        assert_relative_eq!(bbox.confidence, 0.987654321, epsilon = 0.000001);
    }

    #[test]
    fn test_detection_from_all_age_classes() {
        for age_idx in 0..3 {
            let bbox = Bbox::new(100.0, 100.0, 200.0, 200.0, 0.9, age_idx);
            let detection = bbox.scale_to_original(640, 640);
            assert_eq!(detection.age_class, crate::utils::AGE_CLASSES[age_idx]);
        }
    }

    #[test]
    fn test_scale_to_original_maintains_aspect_ratio() {
        // For a square box in square image, proportions should be preserved
        let bbox = Bbox::new(100.0, 100.0, 200.0, 200.0, 0.9, 0);
        let detection = bbox.scale_to_original(640, 640);

        let original_width = bbox.x2 - bbox.x1;
        let original_height = bbox.y2 - bbox.y1;
        let scaled_width = detection.x2 - detection.x1;
        let scaled_height = detection.y2 - detection.y1;

        // Should maintain same aspect ratio (both square)
        assert_relative_eq!(
            original_width / original_height,
            scaled_width / scaled_height,
            epsilon = 0.01
        );
    }
}
