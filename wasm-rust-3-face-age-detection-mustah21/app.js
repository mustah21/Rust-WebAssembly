import init, { FaceAgeDetector } from "./pkg/assignment_3.js";

class FaceAgeApp {
  constructor() {
    this.detector = null;
    this.canvas = document.getElementById("canvas");
    this.ctx = this.canvas.getContext("2d");
    this.uploadArea = document.getElementById("uploadArea");
    this.uploadBtn = document.getElementById("uploadBtn");
    this.fileInput = document.getElementById("fileInput");
    this.status = document.getElementById("status");
    this.canvasSection = document.getElementById("canvasSection");

    this.initializeEventListeners();
  }

  initializeEventListeners() {
    // File input change
    this.fileInput.addEventListener("change", (e) => this.handleFileSelect(e));

    // Upload button click
    this.uploadBtn.addEventListener("click", () => this.fileInput.click());

    // Upload area click
    this.uploadArea.addEventListener("click", (e) => {
      if (e.target !== this.uploadBtn) {
        this.fileInput.click();
      }
    });

    // Drag and drop
    this.uploadArea.addEventListener("dragover", (e) => {
      e.preventDefault();
      this.uploadArea.classList.add("drag-over");
    });

    this.uploadArea.addEventListener("dragleave", () => {
      this.uploadArea.classList.remove("drag-over");
    });

    this.uploadArea.addEventListener("drop", (e) => {
      e.preventDefault();
      this.uploadArea.classList.remove("drag-over");

      const files = e.dataTransfer.files;
      if (files.length > 0) {
        this.handleFile(files[0]);
      }
    });

    // Keyboard accessibility for upload area
    this.uploadArea.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        this.fileInput.click();
      }
    });
  }

  async initialize() {
    try {
      this.setStatus("Loading WASM module...", "loading");

      // Initialize WASM
      await init();

      // Create detector instance
      this.detector = new FaceAgeDetector();

      // Load model
      this.setStatus("Loading YOLO11n model...", "loading");
      await this.detector.load_model();

      this.setStatus("Ready! Upload an image to detect faces.", "success");
    } catch (error) {
      console.error("Initialization error:", error);
      this.setStatus(
        `Failed to initialize: ${error.message || error}`,
        "error"
      );
    }
  }

  handleFileSelect(event) {
    const file = event.target.files[0];
    if (file) {
      this.handleFile(file);
    }
  }

  async handleFile(file) {
    if (!file.type.match("image.*")) {
      this.setStatus("Please select an image file", "error");
      return;
    }

    if (!this.detector || !this.detector.is_model_loaded()) {
      this.setStatus("Model not loaded yet. Please wait.", "error");
      return;
    }

    try {
      this.setStatus("Processing image...", "loading");

      // Read file as ArrayBuffer
      const arrayBuffer = await file.arrayBuffer();
      const imageBytes = new Uint8Array(arrayBuffer);

      // Load image for display
      const imageUrl = URL.createObjectURL(file);
      const img = new Image();

      img.onload = async () => {
        try {
          // Run detection
          const detectionsJson = this.detector.detect_faces(
            Array.from(imageBytes)
          );
          const detections = JSON.parse(JSON.stringify(detectionsJson));

          console.log("Detections:", detections);

          // Draw results
          this.drawResults(img, detections);

          // Update status
          const faceCount = detections.length;
          const faceText = faceCount === 1 ? "face" : "faces";
          this.setStatus(
            `Detected ${faceCount} ${faceText}`,
            faceCount > 0 ? "success" : "error"
          );

          URL.revokeObjectURL(imageUrl);
        } catch (error) {
          console.error("Detection error:", error);
          this.setStatus(`Detection failed: ${error}`, "error");
          URL.revokeObjectURL(imageUrl);
        }
      };

      img.onerror = () => {
        this.setStatus("Failed to load image", "error");
        URL.revokeObjectURL(imageUrl);
      };

      img.src = imageUrl;
    } catch (error) {
      console.error("File processing error:", error);
      this.setStatus(`Error: ${error.message || error}`, "error");
    }
  }

  drawResults(img, detections) {
    // Show canvas
    this.canvasSection.classList.remove("hidden");

    // Call Rust draw_results method
    this.detector.draw_results(this.canvas, img, detections);
  }

  setStatus(message, type = "loading") {
    this.status.textContent = message;
    this.status.className = type;
  }
}

// Initialize app when DOM is ready
document.addEventListener("DOMContentLoaded", async () => {
  const app = new FaceAgeApp();
  await app.initialize();
});
