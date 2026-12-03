# Assignment 3 – Face Age Detection with YOLO11n

## Overview

Build a browser-based face detection and age estimation application using YOLO11n ONNX model compiled to WebAssembly.
This assignment demonstrates ONNX model inference in WASM using tract, image preprocessing, post-processing with NMS, and real-time computer vision in the browser.

No need to edit `index.html` nor `app.js`, focus only on the Rust files under `src` folder and possibly on `Cargo.toml` file.

**Remember not to touch on anything under `.github` folder.**

## Features

- **Real-time face detection** in uploaded images
- **Age estimation** with three age groups: 0-14, 15-22, 22+
- **Drag-and-drop** image upload interface
- **WASM inference** for client-side processing
- **Visual bounding boxes** with age labels and confidence scores
- **Responsive UI** with semantic HTML and accessible design

## Learning Outcomes

- Implement ONNX model inference with tract-onnx in Rust/WASM
- Perform image preprocessing for computer vision models (resize, normalize, format conversion)
- Apply post-processing techniques (confidence filtering, NMS, coordinate transformation)
- Handle multi-output ONNX models with class predictions and confidence scores
- Optimize performance for real-time inference in WebAssembly
- Write comprehensive tests for both native Rust and WASM code

## Model Specifications

- **Model**: YOLO11n Face Age (INT8 quantized)
- **Input**: 640×640×3 RGB tensor, normalized [0.0, 1.0]
- **Output**: Bounding boxes with class predictions (3 age classes)
- **Source**: [AdamCodd/yolo11n-face-age](https://huggingface.co/AdamCodd/yolo11n-face-age)
- **License**: CC-BY-NC-4.0 (Non-commercial use only)

The model file `yolo11n-face-age-opset14-int8-dynamic.onnx` (~3MB) is included directly in the repository. The model was converted from the original PyTorch weights to ONNX with opset 14 and INT8 quantization for optimal compatibility with tract-onnx and minimal file size.

## Requirements

### Functional

- Load YOLO11n ONNX model (INT8 quantized, ~3MB) into WASM module
- Accept image upload via drag-and-drop or file input
- Preprocess images to 640×640 RGB format with normalization
- Run inference to detect faces and estimate ages (3 classes: 0-14, 15-22, 22+)
- Apply NMS (Non-Maximum Suppression) to filter overlapping detections
- Display bounding boxes with age labels and confidence scores
- Support confidence threshold adjustment (0.1-0.9 range)
- Handle errors gracefully (model load failures, invalid images, processing errors)

### Algorithms Required

**Image Preprocessing**:

- Decode JPEG/PNG/WebP to RGB
- Resize to 640×640 with aspect ratio preservation
- Normalize pixel values to [0.0, 1.0]
- Convert to NCHW format (batch, channels, height, width)

**Post-Processing**:

- Parse YOLO output tensor (detections with [x, y, w, h, class_0, class_1, class_2])
- Filter by confidence threshold (default 0.5)
- Apply NMS with IoU threshold (default 0.5)
- Convert coordinates from model space to image space

## Automated Evaluation

Your submission is graded by GitHub Actions across **10 points**:

| Criterion               | Points | Condition                                                                |
| ----------------------- | ------ | ------------------------------------------------------------------------ |
| **Code Formatting**     | 1      | `cargo fmt --check` passes without changes                               |
| **Linting**             | 1      | `cargo clippy -- -D warnings` produces no warnings                       |
| **Unit Test Coverage**  | 2      | `cargo tarpaulin` reports ≥95% coverage for native-testable code         |
| **Build Success**       | 1      | `wasm-pack build --release --target web` completes successfully          |
| **Browser Integration** | 3      | Playwright tests verify face detection works in browser with test images |
| **WASM Tests**          | 2      | `wasm-pack test --firefox` passes all WASM binding tests                 |
| **TOTAL**               | **10** |                                                                          |

Touch anything under the `.github` folder --> **Disqualified**.

## Resources

- [tract-onnx documentation](https://docs.rs/tract-onnx)
- [YOLO11 architecture](https://docs.ultralytics.com/models/yolo11/)
- [Non-Maximum Suppression](https://en.wikipedia.org/wiki/Object_detection#Non-maximum_suppression)
- [IoU (Intersection over Union)](https://en.wikipedia.org/wiki/Jaccard_index)
- [ONNX model format](https://onnx.ai/)
- [wasm-pack testing](https://wasm-bindgen.github.io/wasm-pack/book/commands/test.html)

## License

This project code is licensed under the MIT License.

The YOLO11n face age model is licensed under CC-BY-NC-4.0 (non-commercial use only) and incorporates data from IMDB-Wiki, Adience, UTKFace, and FairFace datasets.
