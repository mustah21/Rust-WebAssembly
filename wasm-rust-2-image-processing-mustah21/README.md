# Assignment 2: Image Filter Application with WebAssembly

A web application that loads images and applies various filters using Rust compiled to WebAssembly. This assignment combines file handling, image processing, and WASM performance optimization for computationally intensive tasks.

No need to edit `index.html` nor `image-processor.js`, focus only on the Rust files under `src` folder and possibly on `Cargo.toml` file.
Remember not to touch on anything under `.github` folder.

## Learning Objectives

By completing this assignment, you will:

- Implement image processing techniques in Rust compiled to WASM
- Work with browser file handling APIs for image loading
- Optimize pixel manipulation for WebAssembly performance
- Handle binary data transfer between JavaScript and WASM
- Process images efficiently without blocking the UI

## Requirements

### Functional

- Support loading images from local file system using HTML file input
- Support loading images from URL with proper error handling
- Display original image alongside processed version
- Support common image formats: JPEG, PNG, WebP
- Drag and drop interface for image loading
- Display image dimensions when loaded
- Implement the image filters for already available UI elements
- Real-time parameter adjustment works smoothly

### Image Filters (8 Required)

The application implements 8 image filters using the `image` crate and custom convolution kernels:

- **[Grayscale](https://en.wikipedia.org/wiki/Grayscale)**: Convert color images to grayscale using luminance formula (Y = 0.299*R + 0.587*G + 0.114\*B)
- **[Sepia](https://en.wikipedia.org/wiki/Photographic_print_toning#Sepia_toning)**: Apply vintage sepia tone effect with standard sepia matrix (0.393, 0.769, 0.189, etc.)
- **[Blur](https://en.wikipedia.org/wiki/Gaussian_blur)**: Gaussian blur with configurable radius (1px to 20px range)
- **[Sharpen](https://en.wikipedia.org/wiki/Unsharp_masking)**: Enhance image edges using a 3x3 convolution kernel [0, -1, 0; -1, 5, -1; 0, -1, 0]
- **[Brightness](https://en.wikipedia.org/wiki/Brightness)**: Adjust image brightness by value range (-127 to +127)
- **[Contrast](<https://en.wikipedia.org/wiki/Contrast_(vision)>)**: Adjust image contrast by factor (0.1x to 3.0x, where 1.0 is no change)
- **[Invert](<https://en.wikipedia.org/wiki/Negative_(photography)>)**: Invert all pixel colors (255 - pixel value)
- **[Edge Detection](https://en.wikipedia.org/wiki/Sobel_operator)**: Sobel edge detection using 3x3 Sobel kernels (Gx and Gy)

### Code Quality

- **Formatting**: Code must pass `cargo fmt --check` without modifications
- **Linting**: Code must pass `cargo clippy -- -D warnings` with no warnings
- **Testing**: All exported functions must have unit tests achieving **minimum of 88% code coverage** (verified via `cargo tarpaulin`)
- **Build**: Must successfully build with `wasm-pack build --release --target web`
- **Browser tests**: Functionality and visual regression testing implemented with Playwright must fully pass

## Filter Algorithm Details

### Grayscale

**Purpose**: Remove all color information, leaving only brightness levels.

**Algorithm**: Convert RGB to grayscale using the luminance formula, which weights channels based on human eye sensitivity:

```
Y = 0.299*R + 0.587*G + 0.114*B
```

**Implementation**: For each pixel, calculate the grayscale value and set all three RGB channels to this value.

**Expected Result**: A single-channel grayscale image where brightness reflects original color information.

### Sepia

**Purpose**: Apply a vintage, warm-toned effect that mimics old photographs.

**Algorithm**: Apply a color transformation matrix that shifts the color spectrum toward warm tones:

```
R' = R*0.393 + G*0.769 + B*0.189
G' = R*0.349 + G*0.686 + B*0.168
B' = R*0.272 + G*0.534 + B*0.131
```

**Implementation**: For each pixel, multiply RGB channels by the transformation coefficients and clamp to 0-255.

**Important**: The new values can exceed 255, so clamp using `.max(0.0).min(255.0)`.

**Expected Result**: All colors shift toward warm brownish tones, similar to aged photographs.

### Blur

**Purpose**: Reduce image sharpness and smooth out details.

**Algorithm**: Gaussian blur replaces each pixel with a weighted average of nearby pixels. The weight follows a Gaussian distribution, so closer pixels have more influence.

**Parameter**: Radius (1-20 pixels) controls how many surrounding pixels influence the output.

**Implementation**: Use `imageops::blur()` from the `image` crate with the specified radius.

**Expected Result**: A smoothed image with soft transitions. Higher radius values create more blur.

### Sharpen

**Purpose**: Enhance edges and make details stand out.

**Algorithm**: Uses a 3x3 convolution kernel that emphasizes differences between pixels:

```
Kernel:
[ 0, -1,  0]
[-1,  5, -1]
[ 0, -1,  0]
```

**How It Works**: The center value (5) keeps the original pixel, while negative values (-1) subtract surrounding pixels, amplifying differences and highlighting edges.

**Implementation**: For each interior pixel, apply the kernel by multiplying each neighboring pixel by its kernel value and summing results. Clamp to 0-255. Copy border pixels unchanged (they lack full neighborhoods).

**Expected Result**: Edges become more defined and fine details are emphasized. Halos may appear around edges with excessive sharpening.

### Brightness

**Purpose**: Make the image lighter or darker uniformly.

**Algorithm**: Add an offset to all color channels:

```
new_value = old_value + brightness_offset
```

**Parameter**: Range from -127 to +127. Zero means no change.

**Implementation**: Add the brightness value to each R, G, B channel and clamp to 0-255.

**Expected Result**: The entire image becomes lighter (positive) or darker (negative) while maintaining color relationships.

### Contrast

**Purpose**: Increase or decrease the difference between light and dark areas.

**Algorithm**: Multiplicative adjustment centered around the midpoint (128):

```
new_value = (old_value - 128) * contrast_factor + 128
```

**Parameter**: Range from 0.1x to 3.0x. 1.0 = no change.

**How It Works**:

- Values > 1.0 make darks darker and lights lighter (more dramatic)
- Values < 1.0 flatten the image toward mid-gray tone

**Example**: A pixel with value 200 at 1.5x contrast: `(200 - 128) * 1.5 + 128 = 236`

**Implementation**: For each RGB channel, apply the formula and clamp to 0-255.

**Expected Result**: Higher contrast creates dramatic images; lower contrast produces muted, flat images.

### Invert

**Purpose**: Create a photographic negative where colors are reversed.

**Algorithm**: Subtract each color channel from 255:

```
R' = 255 - R
G' = 255 - G
B' = 255 - B
```

**Implementation**: For each pixel, subtract each RGB value from 255.

**Expected Result**: A photographic negative. White becomes black, blue becomes yellow, green becomes magenta. No adjustable parameters.

### Edge Detection

**Purpose**: Find and highlight boundaries and transitions in the image.

**Algorithm**: Sobel operator uses two 3x3 kernels to detect edges in horizontal and vertical directions:

```
Horizontal edges (Gx):        Vertical edges (Gy):
[-1,  0,  1]                  [-1, -2, -1]
[-2,  0,  2]                  [ 0,  0,  0]
[-1,  0,  1]                  [ 1,  2,  1]

Edge Magnitude = sqrt(Gx² + Gy²)
```

**Implementation Steps**:

1. Convert the image to grayscale
2. For each interior pixel, calculate Gx and Gy
3. Compute magnitude as sqrt(Gx² + Gy²)
4. Set border pixels to black (0, 0, 0)
5. For very small images (< 3×3), return original unchanged

**Expected Result**: Only edges appear as bright/white lines. Flat color areas become black. The result highlights image structure and shapes.

## Automated Evaluation

Your submission is graded by GitHub Actions across **10 points**:

| Requirement       | Points | Criteria                                          |
| ----------------- | ------ | ------------------------------------------------- |
| Code Formatting   | 1      | `cargo fmt` check passes                          |
| Linting           | 1      | `cargo clippy` passes with no warnings            |
| Unit Tests        | 3      | Minimum 88% test coverage required                |
| WASM Build        | 1      | `wasm-pack build --release --target web` succeeds |
| Integration Tests | 4      | Playwright browser tests pass on Firefox          |
| **Total**         | **10** | **All requirements met**                          |

## Performance Tips

- Use `imageops::blur()` for blur filter instead of manual implementation
- Implement sharpen and edge detection as vectorized operations
- Minimize WASM/JavaScript boundary crossings
- Cache processed images when testing parameter adjustments

## License

MIT License - See LICENSE file for details.
