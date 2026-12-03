//! Output postprocessing for face detection and age estimation

use crate::types::Bbox;
use anyhow::{anyhow, Result};
use std::cmp::Ordering;
use tract_onnx::prelude::*;

/// Convert center coordinates to corner coordinates
///
/// # Parameters
/// - `x`: Center x coordinate
/// - `y`: Center y coordinate
/// - `w`: Width
/// - `h`: Height
///
/// # Returns
/// Tuple of `(x1, y1, x2, y2)` corner coordinates
fn convert_center_to_corners(x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
    let x1 = x - w / 2.0;
    let y1 = y - h / 2.0;
    let x2 = x + w / 2.0;
    let y2 = y + h / 2.0;
    (x1, y1, x2, y2)
}

/// Validate YOLO11 output tensor shape
///
/// Expected format: [1, 7, N] where N is the number of detections
/// 7 = 4 bbox coords (x, y, w, h) + 3 age class scores
///
/// # Parameters
/// - `shape`: Tensor shape slice
///
/// # Returns
/// `Ok((num_outputs, num_detections))` if valid, `Err` otherwise
pub fn validate_output_shape(shape: &[usize]) -> Result<(usize, usize)> {
    if shape.len() != 3 {
        return Err(anyhow!(
            "Expected 3D output tensor, got {}D with shape {:?}",
            shape.len(),
            shape
        ));
    }

    if shape[0] != 1 {
        return Err(anyhow!(
            "Expected batch size 1, got {} (shape: {:?})",
            shape[0],
            shape
        ));
    }

    let num_outputs = shape[1];
    let num_detections = shape[2];

    if num_outputs != 7 {
        return Err(anyhow!(
            "Expected 7 outputs (4 bbox + 3 classes), got {} (shape: {:?})",
            num_outputs,
            shape
        ));
    }

    Ok((num_outputs, num_detections))
}

/// Parse a single detection from YOLO11 output
///
/// # Parameters
/// - `array`: Array view of output tensor with dynamic dimensions
/// - `idx`: Detection index
/// - `threshold`: Confidence threshold for filtering
///
/// # Returns
/// `Some(Bbox)` if detection meets threshold, `None` otherwise
pub fn parse_detection(
    array: &tract_ndarray::ArrayViewD<f32>,
    idx: usize,
    threshold: f32,
) -> Option<Bbox> {
    let x = array[[0, 0, idx]];
    let y = array[[0, 1, idx]];
    let w = array[[0, 2, idx]];
    let h = array[[0, 3, idx]];
    let class_0 = array[[0, 4, idx]];
    let class_1 = array[[0, 5, idx]];
    let class_2 = array[[0, 6, idx]];

    // Find max class score as confidence
    let confidence = class_0.max(class_1).max(class_2);

    if confidence >= threshold {
        // Convert center coordinates to corner coordinates
        let (x1, y1, x2, y2) = convert_center_to_corners(x, y, w, h);

        // Determine age class with highest score (prefer first on tie)
        let age_class_idx = {
            let mut max_idx = 0;
            let mut max_val = class_0;
            if class_1 > max_val {
                max_idx = 1;
                max_val = class_1;
            }
            if class_2 > max_val {
                max_idx = 2;
            }
            max_idx
        };

        Some(Bbox::new(x1, y1, x2, y2, confidence, age_class_idx))
    } else {
        None
    }
}

/// Parse YOLO11 output tensor and extract detections
///
/// YOLO11 output format: [1, 7, num_detections]
/// Each detection: [x, y, w, h, class_0, class_1, class_2]
///
/// # Parameters
/// - `output`: Output tensor from model inference
/// - `conf_threshold`: Minimum confidence threshold
///
/// # Returns
/// Vector of bounding boxes that meet the confidence threshold
pub fn postprocess_output(output: &Tensor, conf_threshold: f32) -> Result<Vec<Bbox>> {
    // Convert tensor to array view
    let output_array = output
        .to_array_view::<f32>()
        .map_err(|e| anyhow!("Failed to convert to array view: {}", e))?;

    let shape = output_array.shape();
    let (_num_outputs, num_detections) = validate_output_shape(shape)?;

    let mut detections = Vec::new();

    for i in 0..num_detections {
        if let Some(bbox) = parse_detection(&output_array, i, conf_threshold) {
            detections.push(bbox);
        }
    }
    Ok(detections)
}

/// Apply non-maximum suppression to remove overlapping detections
///
/// Iteratively keeps the highest confidence detection and removes
/// all overlapping detections above the IoU threshold.
///
/// # Parameters
/// - `boxes`: Vector of bounding boxes to process
/// - `iou_threshold`: IoU threshold for overlap suppression
///
/// # Returns
/// Filtered vector of non-overlapping bounding boxes
pub fn non_maximum_suppression(mut boxes: Vec<Bbox>, iou_threshold: f32) -> Vec<Bbox> {
    boxes.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(Ordering::Equal)
    });

    let mut keep = Vec::new();
    while !boxes.is_empty() {
        let current = boxes.remove(0);
        keep.push(current.clone());
        boxes.retain(|bbox| calculate_iou(&current, bbox) <= iou_threshold);
    }

    keep
}

/// Calculate Intersection over Union (IoU) between two bounding boxes
///
/// IoU measures the overlap between two boxes as the ratio of their
/// intersection area to their union area.
///
/// # Parameters
/// - `box1`: First bounding box
/// - `box2`: Second bounding box
///
/// # Returns
/// IoU value in range [0, 1], where 0 means no overlap and 1 means perfect overlap
pub fn calculate_iou(box1: &Bbox, box2: &Bbox) -> f32 {
    let x1 = box1.x1.max(box2.x1);
    let y1 = box1.y1.max(box2.y1);
    let x2 = box1.x2.min(box2.x2);
    let y2 = box1.y2.min(box2.y2);

    let intersection = (x2 - x1).max(0.0) * (y2 - y1).max(0.0);
    let area1 = (box1.x2 - box1.x1) * (box1.y2 - box1.y1);
    let area2 = (box2.x2 - box2.x1) * (box2.y2 - box2.y1);
    let union = area1 + area2 - intersection;

    if union > 0.0 {
        intersection / union
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_calculate_iou_no_overlap() {
        let box1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(20.0, 20.0, 30.0, 30.0, 0.9, 0);
        assert_eq!(calculate_iou(&box1, &box2), 0.0);
    }

    #[test]
    fn test_calculate_iou_perfect_overlap() {
        let box1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        assert_eq!(calculate_iou(&box1, &box2), 1.0);
    }

    #[test]
    fn test_calculate_iou_partial_overlap() {
        let box1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(5.0, 5.0, 15.0, 15.0, 0.9, 0);

        // Intersection: 5x5 = 25
        // Union: 100 + 100 - 25 = 175
        // IoU: 25/175 = 0.142857
        assert_relative_eq!(calculate_iou(&box1, &box2), 0.142857, epsilon = 0.001);
    }

    #[test]
    fn test_calculate_iou_contained() {
        let box1 = Bbox::new(0.0, 0.0, 20.0, 20.0, 0.9, 0);
        let box2 = Bbox::new(5.0, 5.0, 15.0, 15.0, 0.9, 0);

        // Intersection: 10x10 = 100
        // Union: 400 + 100 - 100 = 400
        // IoU: 100/400 = 0.25
        assert_relative_eq!(calculate_iou(&box1, &box2), 0.25, epsilon = 0.001);
    }

    #[test]
    fn test_calculate_iou_touching_edges() {
        let box1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(10.0, 0.0, 20.0, 10.0, 0.9, 0);
        assert_eq!(calculate_iou(&box1, &box2), 0.0);
    }

    #[test]
    fn test_calculate_iou_zero_area_boxes() {
        let box1 = Bbox::new(5.0, 5.0, 5.0, 5.0, 0.9, 0);
        let box2 = Bbox::new(5.0, 5.0, 5.0, 5.0, 0.9, 0);
        assert_eq!(calculate_iou(&box1, &box2), 0.0);
    }

    #[test]
    fn test_non_maximum_suppression_no_overlap() {
        let boxes = vec![
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0),
            Bbox::new(20.0, 20.0, 30.0, 30.0, 0.8, 1),
            Bbox::new(40.0, 40.0, 50.0, 50.0, 0.7, 2),
        ];
        let result = non_maximum_suppression(boxes, 0.5);
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_non_maximum_suppression_high_overlap() {
        let boxes = vec![
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0),
            Bbox::new(1.0, 1.0, 11.0, 11.0, 0.8, 0),
            Bbox::new(2.0, 2.0, 12.0, 12.0, 0.7, 0),
        ];
        let result = non_maximum_suppression(boxes, 0.5);
        // Box1 vs Box2: IoU = 81/119 = 0.68 > 0.5, remove Box2
        // Box1 vs Box3: IoU = 64/136 = 0.47 <= 0.5, keep Box3
        // Result: keep Box1 (0.9) and Box3 (0.7)
        assert_eq!(result.len(), 2);
        assert_relative_eq!(result[0].confidence, 0.9, epsilon = 0.001);
        assert_relative_eq!(result[1].confidence, 0.7, epsilon = 0.001);
    }

    #[test]
    fn test_non_maximum_suppression_threshold_effect() {
        let boxes = vec![
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0),
            Bbox::new(5.0, 5.0, 15.0, 15.0, 0.8, 0),
        ];

        // With high threshold, both kept
        let result_high = non_maximum_suppression(boxes.clone(), 0.9);
        assert_eq!(result_high.len(), 2);

        // With low threshold, only highest kept
        let result_low = non_maximum_suppression(boxes, 0.1);
        assert_eq!(result_low.len(), 1);
    }

    #[test]
    fn test_non_maximum_suppression_empty() {
        let boxes: Vec<Bbox> = vec![];
        let result = non_maximum_suppression(boxes, 0.5);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_non_maximum_suppression_single() {
        let boxes = vec![Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0)];
        let result = non_maximum_suppression(boxes, 0.5);
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_validate_output_shape_valid() {
        let shape = [1, 7, 100];
        let result = validate_output_shape(&shape);
        assert!(result.is_ok());
        let (num_outputs, num_detections) = result.unwrap();
        assert_eq!(num_outputs, 7);
        assert_eq!(num_detections, 100);
    }

    #[test]
    fn test_validate_output_shape_wrong_dimensions() {
        let shape = [7, 100]; // 2D instead of 3D
        assert!(validate_output_shape(&shape).is_err());
    }

    #[test]
    fn test_validate_output_shape_wrong_batch() {
        let shape = [2, 7, 100]; // Batch size 2 instead of 1
        assert!(validate_output_shape(&shape).is_err());
    }

    #[test]
    fn test_validate_output_shape_wrong_outputs() {
        let shape = [1, 5, 100]; // 5 outputs instead of 7
        assert!(validate_output_shape(&shape).is_err());
    }

    #[test]
    fn test_validate_output_shape_zero_detections() {
        let shape = [1, 7, 0];
        let result = validate_output_shape(&shape);
        assert!(result.is_ok());
        let (_num_outputs, num_detections) = result.unwrap();
        assert_eq!(num_detections, 0);
    }

    #[test]
    fn test_parse_detection_above_threshold() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 1));
        array[[0, 0, 0]] = 320.0; // x
        array[[0, 1, 0]] = 240.0; // y
        array[[0, 2, 0]] = 100.0; // w
        array[[0, 3, 0]] = 100.0; // h
        array[[0, 4, 0]] = 0.9; // class_0
        array[[0, 5, 0]] = 0.1; // class_1
        array[[0, 6, 0]] = 0.05; // class_2

        let view = array.view().into_dyn();
        let result = parse_detection(&view, 0, 0.5);

        assert!(result.is_some());
        let bbox = result.unwrap();
        assert_eq!(bbox.x1, 270.0);
        assert_eq!(bbox.y1, 190.0);
        assert_eq!(bbox.x2, 370.0);
        assert_eq!(bbox.y2, 290.0);
        assert_eq!(bbox.confidence, 0.9);
        assert_eq!(bbox.age_class_idx, 0);
    }

    #[test]
    fn test_parse_detection_below_threshold() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 1));
        array[[0, 4, 0]] = 0.3; // class_0
        array[[0, 5, 0]] = 0.2; // class_1
        array[[0, 6, 0]] = 0.1; // class_2

        let view = array.view().into_dyn();
        let result = parse_detection(&view, 0, 0.5);

        assert!(result.is_none());
    }

    #[test]
    fn test_parse_detection_age_class_selection() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 3));

        // Detection 0: class_1 is highest
        array[[0, 4, 0]] = 0.3;
        array[[0, 5, 0]] = 0.9;
        array[[0, 6, 0]] = 0.2;

        // Detection 1: class_2 is highest
        array[[0, 4, 1]] = 0.2;
        array[[0, 5, 1]] = 0.3;
        array[[0, 6, 1]] = 0.95;

        // Detection 2: class_0 is highest
        array[[0, 4, 2]] = 0.88;
        array[[0, 5, 2]] = 0.1;
        array[[0, 6, 2]] = 0.1;

        let view = array.view().into_dyn();

        let bbox0 = parse_detection(&view, 0, 0.5).unwrap();
        assert_eq!(bbox0.age_class_idx, 1);

        let bbox1 = parse_detection(&view, 1, 0.5).unwrap();
        assert_eq!(bbox1.age_class_idx, 2);

        let bbox2 = parse_detection(&view, 2, 0.5).unwrap();
        assert_eq!(bbox2.age_class_idx, 0);
    }

    #[test]
    fn test_postprocess_output_with_real_tensor() {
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

        // Detection 1: below threshold
        array[[0, 0, 1]] = 200.0;
        array[[0, 1, 1]] = 200.0;
        array[[0, 2, 1]] = 30.0;
        array[[0, 3, 1]] = 30.0;
        array[[0, 4, 1]] = 0.3; // Below threshold
        array[[0, 5, 1]] = 0.2;
        array[[0, 6, 1]] = 0.1;

        let tensor: Tensor = array.into();
        let result = postprocess_output(&tensor, 0.5);

        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].age_class_idx, 0);
        assert_relative_eq!(detections[0].confidence, 0.9, epsilon = 0.001);
    }

    #[test]
    fn test_postprocess_output_empty_detections() {
        use tract_ndarray::Array3;

        let array = Array3::<f32>::zeros((1, 7, 0));
        let tensor: Tensor = array.into();
        let result = postprocess_output(&tensor, 0.5);

        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 0);
    }

    #[test]
    fn test_postprocess_output_all_below_threshold() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 3));

        for i in 0..3 {
            array[[0, 4, i]] = 0.3; // All below 0.5
            array[[0, 5, i]] = 0.2;
            array[[0, 6, i]] = 0.1;
        }

        let tensor: Tensor = array.into();
        let result = postprocess_output(&tensor, 0.5);

        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 0);
    }

    #[test]
    fn test_calculate_iou_with_negative_coordinates() {
        // Boxes with negative coordinates (edge case)
        let box1 = Bbox::new(-10.0, -10.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(-5.0, -5.0, 15.0, 15.0, 0.9, 0);
        let iou = calculate_iou(&box1, &box2);
        // Should still calculate correctly
        assert!(iou > 0.0 && iou <= 1.0);
    }

    #[test]
    fn test_non_maximum_suppression_preserves_order() {
        let boxes = vec![
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0),
            Bbox::new(100.0, 100.0, 110.0, 110.0, 0.8, 1),
            Bbox::new(200.0, 200.0, 210.0, 210.0, 0.7, 2),
        ];
        let result = non_maximum_suppression(boxes, 0.5);

        // All boxes are far apart, all should be kept
        assert_eq!(result.len(), 3);
        // Should be sorted by confidence (descending)
        assert!(result[0].confidence >= result[1].confidence);
        assert!(result[1].confidence >= result[2].confidence);
    }

    #[test]
    fn test_parse_detection_with_equal_class_scores() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 1));
        array[[0, 0, 0]] = 320.0;
        array[[0, 1, 0]] = 240.0;
        array[[0, 2, 0]] = 100.0;
        array[[0, 3, 0]] = 100.0;
        array[[0, 4, 0]] = 0.8; // All equal
        array[[0, 5, 0]] = 0.8;
        array[[0, 6, 0]] = 0.8;

        let view = array.view().into_dyn();
        let result = parse_detection(&view, 0, 0.5);

        assert!(result.is_some());
        let bbox = result.unwrap();
        // When all equal, first one (class 0) should win
        assert_eq!(bbox.age_class_idx, 0);
    }

    #[test]
    fn test_calculate_iou_symmetry() {
        // IoU should be symmetric: IoU(A,B) == IoU(B,A)
        let box1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(5.0, 5.0, 15.0, 15.0, 0.9, 0);

        let iou_ab = calculate_iou(&box1, &box2);
        let iou_ba = calculate_iou(&box2, &box1);

        assert_relative_eq!(iou_ab, iou_ba, epsilon = 0.0001);
    }

    #[test]
    fn test_nms_removes_exact_duplicates() {
        let boxes = vec![
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0),
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.8, 0), // Exact duplicate with lower conf
        ];
        let result = non_maximum_suppression(boxes, 0.5);
        assert_eq!(result.len(), 1);
        assert_relative_eq!(result[0].confidence, 0.9, epsilon = 0.001);
    }

    #[test]
    fn test_postprocess_output_multiple_detections() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 5));

        // Add 5 detections with varying confidence
        for i in 0..5 {
            array[[0, 0, i]] = 100.0 + i as f32 * 50.0;
            array[[0, 1, i]] = 100.0 + i as f32 * 50.0;
            array[[0, 2, i]] = 50.0;
            array[[0, 3, i]] = 50.0;
            array[[0, 4, i]] = 0.5 + i as f32 * 0.1; // Increasing confidence
            array[[0, 5, i]] = 0.1;
            array[[0, 6, i]] = 0.05;
        }

        let tensor: Tensor = array.into();
        let result = postprocess_output(&tensor, 0.5);

        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 5);
    }

    #[test]
    fn test_validate_output_shape_4d_tensor() {
        let shape = [1, 1, 7, 100]; // 4D instead of 3D
        assert!(validate_output_shape(&shape).is_err());
    }

    #[test]
    fn test_parse_detection_exact_threshold() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 1));
        array[[0, 4, 0]] = 0.5; // Exactly at threshold
        array[[0, 5, 0]] = 0.3;
        array[[0, 6, 0]] = 0.2;

        let view = array.view().into_dyn();
        let result = parse_detection(&view, 0, 0.5);

        // At exact threshold, should be accepted
        assert!(result.is_some());
    }

    #[test]
    fn test_calculate_iou_large_boxes() {
        let box1 = Bbox::new(0.0, 0.0, 1000.0, 1000.0, 0.9, 0);
        let box2 = Bbox::new(0.0, 0.0, 1000.0, 1000.0, 0.9, 0);
        assert_eq!(calculate_iou(&box1, &box2), 1.0);
    }

    #[test]
    fn test_nms_with_different_classes() {
        // Boxes with different age classes but same location
        let boxes = vec![
            Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0),
            Bbox::new(1.0, 1.0, 11.0, 11.0, 0.8, 1), // Different class but overlapping
            Bbox::new(2.0, 2.0, 12.0, 12.0, 0.7, 2), // Another class, overlapping
        ];
        let result = non_maximum_suppression(boxes, 0.5);
        // Should still suppress based on IoU regardless of class
        assert!(result.len() <= 2);
    }

    #[test]
    fn test_postprocess_output_threshold_filtering() {
        use tract_ndarray::Array3;

        let mut array = Array3::<f32>::zeros((1, 7, 10));

        // Set half to be above threshold, half below
        for i in 0..10 {
            array[[0, 4, i]] = if i < 5 { 0.8 } else { 0.3 };
            array[[0, 5, i]] = 0.1;
            array[[0, 6, i]] = 0.05;
        }

        let tensor: Tensor = array.into();
        let result = postprocess_output(&tensor, 0.5);

        assert!(result.is_ok());
        let detections = result.unwrap();
        assert_eq!(detections.len(), 5);
    }

    #[test]
    fn test_calculate_iou_corner_overlap() {
        // Boxes touching at corner only
        let box1 = Bbox::new(0.0, 0.0, 10.0, 10.0, 0.9, 0);
        let box2 = Bbox::new(10.0, 10.0, 20.0, 20.0, 0.9, 0);
        assert_eq!(calculate_iou(&box1, &box2), 0.0);
    }
}
