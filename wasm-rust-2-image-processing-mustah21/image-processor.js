// Image processor module for Assignment 2B
import init, { ImageProcessor } from "./pkg/assignment_2b.js";

class ImageFilterApp {
  constructor() {
    this.processor = null;
    this.wasm = null;
    this.currentFilter = "original";
    this.currentImageData = null;
    this.originalImageSrc = null;

    this.initializeEventListeners();
  }

  async initialize() {
    try {
      this.showLoading(true);
      this.showStatus("Loading WebAssembly module...");

      // Initialize WASM module
      this.wasm = await init();
      this.processor = new ImageProcessor();

      this.showLoading(false);
      this.showMainContent(true);
      this.showStatus("Ready! Upload an image to start filtering.");

      console.log("Image Filter App initialized successfully");
    } catch (error) {
      this.showError(`Failed to initialize: ${error.message}`);
      console.error("Initialization error:", error);
    }
  }

  initializeEventListeners() {
    // File input
    const fileInput = document.getElementById("fileInput");
    fileInput.addEventListener("change", (e) =>
      this.handleFileLoad(e.target.files[0]),
    );

    // URL loading
    const urlInput = document.getElementById("urlInput");
    const urlLoadBtn = document.getElementById("urlLoadBtn");
    urlLoadBtn.addEventListener("click", () =>
      this.handleUrlLoad(urlInput.value),
    );
    urlInput.addEventListener("keypress", (e) => {
      if (e.key === "Enter") this.handleUrlLoad(urlInput.value);
    });

    // Filter buttons
    document.querySelectorAll(".filter-btn").forEach((btn) => {
      btn.addEventListener("click", (e) =>
        this.applyFilter(e.target.dataset.filter),
      );
    });

    // Parameter controls
    this.setupParameterControls();

    // Drag and drop
    this.setupDragAndDrop();
  }

  setupParameterControls() {
    const blurRadius = document.getElementById("blurRadius");
    const blurValue = document.getElementById("blurValue");
    blurRadius.addEventListener("input", (e) => {
      blurValue.textContent = e.target.value;
      if (this.currentFilter === "blur") {
        this.applyFilter("blur");
      }
    });

    const brightnessValue = document.getElementById("brightnessValue");
    const brightnessDisplay = document.getElementById("brightnessValueDisplay");
    brightnessValue.addEventListener("input", (e) => {
      brightnessDisplay.textContent = e.target.value;
      if (this.currentFilter === "brightness") {
        this.applyFilter("brightness");
      }
    });

    const contrastValue = document.getElementById("contrastValue");
    const contrastDisplay = document.getElementById("contrastValueDisplay");
    contrastValue.addEventListener("input", (e) => {
      contrastDisplay.textContent = e.target.value;
      if (this.currentFilter === "contrast") {
        this.applyFilter("contrast");
      }
    });
  }

  setupDragAndDrop() {
    const imageContainer = document.getElementById("imageContainer");

    ["dragenter", "dragover", "dragleave", "drop"].forEach((eventName) => {
      imageContainer.addEventListener(eventName, (e) => {
        e.preventDefault();
        e.stopPropagation();
      });
    });

    imageContainer.addEventListener("drop", (e) => {
      const files = e.dataTransfer.files;
      if (files.length > 0) {
        this.handleFileLoad(files[0]);
      }
    });
  }

  async handleFileLoad(file) {
    if (!file) return;

    if (!file.type.startsWith("image/")) {
      this.showError("Please select a valid image file (JPEG, PNG, WebP).");
      return;
    }

    if (file.size > 4 * 1024 * 1024) {
      // 4MB limit
      this.showError("File size must be less than 4MB.");
      return;
    }

    try {
      this.showStatus("Loading image...");

      const arrayBuffer = await file.arrayBuffer();
      const uint8Array = new Uint8Array(arrayBuffer);

      await this.loadImageBytes(uint8Array);
      this.originalImageSrc = URL.createObjectURL(file);

      this.showStatus("Image loaded successfully! Select a filter to apply.");
    } catch (error) {
      this.showError(`Failed to load image: ${error.message}`);
    }
  }

  async handleUrlLoad(url) {
    if (!url) {
      this.showError("Please enter a valid URL.");
      return;
    }

    try {
      this.showStatus("Loading image from URL...");

      const response = await fetch(url);
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      const contentType = response.headers.get("content-type");
      if (!contentType || !contentType.startsWith("image/")) {
        throw new Error("URL does not point to a valid image file.");
      }

      const arrayBuffer = await response.arrayBuffer();
      const uint8Array = new Uint8Array(arrayBuffer);

      await this.loadImageBytes(uint8Array);
      this.originalImageSrc = url;

      this.showStatus(
        "Image loaded from URL successfully! Select a filter to apply.",
      );
    } catch (error) {
      this.showError(`Failed to load image from URL: ${error.message}`);
    }
  }

  async loadImageBytes(uint8Array) {
    try {
      this.processor.load_image_from_bytes(uint8Array);

      // Display original image
      const originalImageData = this.processor.get_image_rgba_bytes();
      this.currentImageData = originalImageData;
      this.displayImages(originalImageData, null);

      // Enable filter buttons
      document.querySelectorAll(".filter-btn").forEach((btn) => {
        btn.disabled = false;
      });

      // Reset to original filter
      this.currentFilter = "original";
      this.updateFilterButtons();
    } catch (error) {
      throw new Error(`Invalid image format: ${error.message}`);
    }
  }

  async applyFilter(filterType) {
    if (!this.processor) {
      this.showError("No image loaded.");
      return;
    }

    try {
      const startTime = performance.now();
      this.showStatus(`Applying ${filterType} filter...`);

      let filteredImageData;
      const originalImageData = this.processor.get_image_rgba_bytes();

      switch (filterType) {
        case "original":
          filteredImageData = null;
          break;
        case "grayscale":
          filteredImageData = this.processor.apply_grayscale();
          break;
        case "sepia":
          filteredImageData = this.processor.apply_sepia();
          break;
        case "blur":
          const blurRadius = parseFloat(
            document.getElementById("blurRadius").value,
          );
          filteredImageData = this.processor.apply_blur(blurRadius);
          break;
        case "sharpen":
          filteredImageData = this.processor.apply_sharpen();
          break;
        case "brightness":
          const brightnessValue = parseInt(
            document.getElementById("brightnessValue").value,
          );
          filteredImageData = this.processor.apply_brightness(brightnessValue);
          break;
        case "contrast":
          const contrastValue = parseFloat(
            document.getElementById("contrastValue").value,
          );
          filteredImageData = this.processor.apply_contrast(contrastValue);
          break;
        case "invert":
          filteredImageData = this.processor.apply_invert();
          break;
        case "edge":
          filteredImageData = this.processor.apply_edge_detection();
          break;
        default:
          throw new Error(`Unknown filter: ${filterType}`);
      }

      const endTime = performance.now();
      const processingTime = (endTime - startTime).toFixed(2);

      this.currentFilter = filterType;
      this.currentImageData = filteredImageData || originalImageData;

      this.displayImages(originalImageData, filteredImageData, processingTime);
      this.updateFilterButtons();
      this.updateParameterControls(filterType);

      const statusMsg = filteredImageData
        ? `${filterType} filter applied in ${processingTime}ms`
        : "Showing original image";
      this.showStatus(statusMsg);
    } catch (error) {
      this.showError(`Failed to apply filter: ${error.message}`);
    }
  }

  displayImages(originalData, filteredData, processingTime = null) {
    const container = document.getElementById("imageContainer");
    container.innerHTML = "";

    // Original image
    const originalPreview = this.createImagePreview(
      "Original",
      originalData,
      null,
      "original",
    );
    container.appendChild(originalPreview);

    // Filtered image (if any)
    if (filteredData) {
      const filteredPreview = this.createImagePreview(
        this.getFilterDisplayName(this.currentFilter),
        filteredData,
        processingTime,
        "filtered",
      );
      container.appendChild(filteredPreview);
    }
  }

  createImagePreview(title, rgbaData, processingTime = null, dataKey = null) {
    const preview = document.createElement("div");
    preview.className = "image-preview";
    if (dataKey) {
      preview.dataset.key = dataKey;
    }

    const titleElement = document.createElement("h3");
    titleElement.textContent = title;
    preview.appendChild(titleElement);

    // Get dimensions from processor
    const [width, height] = this.processor.get_dimensions();

    // Create ImageData from raw RGBA bytes
    const imageData = new ImageData(
      new Uint8ClampedArray(rgbaData),
      width,
      height,
    );

    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;

    const ctx = canvas.getContext("2d");
    ctx.putImageData(imageData, 0, 0);

    // Convert to img for better styling
    const img = document.createElement("img");
    img.src = canvas.toDataURL();
    img.alt = title;
    preview.appendChild(img);

    if (processingTime !== null) {
      const timeElement = document.createElement("div");
      timeElement.className = "processing-time";
      timeElement.textContent = `Processed in ${processingTime}ms`;
      preview.appendChild(timeElement);
    }

    return preview;
  }

  updateFilterButtons() {
    document.querySelectorAll(".filter-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.filter === this.currentFilter);
    });
  }

  updateParameterControls(filterType) {
    // Hide all parameter controls
    document.querySelectorAll(".parameter-control").forEach((control) => {
      control.classList.remove("visible");
    });

    // Show relevant control
    const controlMap = {
      blur: "blurControl",
      brightness: "brightnessControl",
      contrast: "contrastControl",
    };

    const controlId = controlMap[filterType];
    if (controlId) {
      document.getElementById(controlId).classList.add("visible");
    }
  }

  getFilterDisplayName(filter) {
    const names = {
      original: "Original",
      grayscale: "Grayscale",
      sepia: "Sepia",
      blur: "Blur",
      sharpen: "Sharpen",
      brightness: "Brightness",
      contrast: "Contrast",
      invert: "Invert",
      edge: "Edge Detection",
    };
    return names[filter] || filter;
  }

  // UI Helper Methods
  showLoading(show) {
    document.getElementById("loading").style.display = show ? "block" : "none";
  }

  showMainContent(show) {
    document.getElementById("mainContent").style.display = show
      ? "block"
      : "none";
  }

  showError(message) {
    const errorElement = document.getElementById("errorMessage");
    errorElement.textContent = message;
    errorElement.style.display = "block";
    setTimeout(() => {
      errorElement.style.display = "none";
    }, 5000);
    console.error("App Error:", message);
  }

  showStatus(message) {
    const statusElement = document.getElementById("statusMessage");
    statusElement.textContent = message;
    statusElement.style.display = "block";
    setTimeout(() => {
      statusElement.style.display = "none";
    }, 5000);
    console.log("Status:", message);
  }
}

// Initialize the application
const app = new ImageFilterApp();
app.initialize();
