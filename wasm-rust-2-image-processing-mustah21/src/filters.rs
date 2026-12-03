use image::{DynamicImage, GenericImageView, Rgba, RgbaImage, imageops};

pub fn grayscale(img: &DynamicImage) -> DynamicImage {
    let width = img.width();
    let height = img.height();
    let mut new_grayscale_image = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y);
            let red = pixel[0] as f64;
            let green = pixel[1] as f64;
            let blue = pixel[2] as f64;
            let new_pixel = ((0.299 * red) + (0.587 * green) + (0.114 * blue)) as u8;

            new_grayscale_image.put_pixel(x, y, Rgba([new_pixel, new_pixel, new_pixel, pixel[3]]));
        }
    }

    DynamicImage::ImageRgba8(new_grayscale_image)
}

/// Apply sepia tone effect
/// Sepia formula: R' = R*0.393 + G*0.769 + B*0.189
///                G' = R*0.349 + G*0.686 + B*0.168  
///                B' = R*0.272 + G*0.534 + B*0.131
pub fn sepia(img: &DynamicImage) -> DynamicImage {
    let rgba_img = img.to_rgba8();
    let (width, height) = rgba_img.dimensions();

    let mut output = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y);

            let red = pixel[0] as f64;
            let blue = pixel[2] as f64;
            let green = pixel[1] as f64;

            let r_ = (red * 0.393) + (green * 0.769) + (blue * 0.189);
            let b_ = (red * 0.272) + (green * 0.534) + (blue * 0.131);
            let g_ = (red * 0.349) + (green * 0.686) + (blue * 0.168);

            let new_r = r_.clamp(0.0, 255.0) as u8;
            let new_g = g_.clamp(0.0, 255.0) as u8;
            let new_b = b_.clamp(0.0, 255.0) as u8;

            output.put_pixel(x, y, Rgba([new_r, new_g, new_b, pixel[3]]));
        }
    }

    DynamicImage::ImageRgba8(output)
}

/// Apply Gaussian blur with specified radius
pub fn blur(img: &DynamicImage, radius: f32) -> DynamicImage {
    let blurred: RgbaImage = imageops::blur(img, radius);
    DynamicImage::ImageRgba8(blurred)
}

/// Apply to sharpen filter using convolution
/// Kernel:
// [ 0, -1,  0]  up
// [-1,  5, -1] left, right
// [ 0, -1,  0] down
pub fn sharpen(img: &DynamicImage) -> DynamicImage {
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut output = rgba.clone();

    for y in 1..height - 1 {
        for x in 1..width - 1 {
            for c in 0..3 {
                let center = rgba.get_pixel(x, y)[c] as f64; // [-1, center, -1]
                let left = rgba.get_pixel(x - 1, y)[c] as f64; // [left, center, -1]
                let right = rgba.get_pixel(x + 1, y)[c] as f64; // [left, center, right]
                let up = rgba.get_pixel(x, y - 1)[c] as f64; // [0, up, 0]
                let down = rgba.get_pixel(x, y + 1)[c] as f64; // [0, down, 0]  0 values can be ignored

                let value = 5.0 * center - left - right - up - down;
                let clamped = value.clamp(0.0, 255.0) as u8;

                output.get_pixel_mut(x, y)[c] = clamped;
            }
        }
    }

    DynamicImage::ImageRgba8(output)
}

/// Adjust image brightness (-128 to +127)
pub fn brightness(img: &DynamicImage, value: i32) -> DynamicImage {
    let rgba_img = img.to_rgba8();
    let (width, height) = rgba_img.dimensions();

    let offset = value as f64;
    let mut output = rgba_img.clone();

    for y in 0..height {
        for x in 0..width {
            for c in 0..3 {
                let old_value = rgba_img.get_pixel(x, y)[c] as f64;
                let new_value = old_value + offset;
                let clamped = new_value.clamp(0.0, 255.0) as u8;
                output.get_pixel_mut(x, y)[c] = clamped;
            }
        }
    }
    DynamicImage::ImageRgba8(output)
}

/// Adjust image contrast (0.0 to 3.0, where 1.0 is no change)
pub fn contrast(img: &DynamicImage, factor: f32) -> DynamicImage {
    let rgba_img = img.to_rgba8();
    let (width, height) = rgba_img.dimensions();

    let mut output = rgba_img.clone();
    let new_factor = factor as f64;

    for y in 0..height {
        for x in 0..width {
            for c in 0..3 {
                let old_value = rgba_img.get_pixel(x, y)[c] as f64;

                let new_value = (old_value - 128.0) * new_factor + 128.0;
                let clamped = new_value.clamp(0.0, 255.0) as u8;
                output.get_pixel_mut(x, y)[c] = clamped;
            }
        }
    }

    DynamicImage::ImageRgba8(output)
}

/// Invert all pixel colors
pub fn invert(img: &DynamicImage) -> DynamicImage {
    let rgba_img = img.to_rgba8();
    let (width, height) = rgba_img.dimensions();

    let mut output = rgba_img.clone();

    for y in 0..height {
        for x in 0..width {
            for c in 0..3 {
                let old_value = rgba_img.get_pixel(x, y)[c] as f64;

                let new_value = (255.0 - old_value) as u8;
                output.get_pixel_mut(x, y)[c] = new_value;
            }
        }
    }

    DynamicImage::ImageRgba8(output)
}

/// Apply Sobel edge detection
/// Steps: grayscale first, compute Gx/Gy, magnitude = sqrt(Gx² + Gy²)
/// Border pixels set to black. Images smaller than 3x3 returned unchanged.
pub fn edge_detection(img: &DynamicImage) -> DynamicImage {
    let (width, height) = (img.width(), img.height());

    // Too small to have any interior pixel
    if width < 3 || height < 3 {
        return img.clone();
    }

    // Step 1: convert to grayscale first
    let gray_img = grayscale(img).to_rgba8();
    let mut output = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            // Border pixels -> black
            if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                output.put_pixel(x, y, Rgba([0, 0, 0, 255]));
                continue;
            }

            // Read the 3x3 neighborhood (grayscale, so R=G=B, just use channel 0)
            let tl = gray_img.get_pixel(x - 1, y - 1)[0] as f64;
            let t = gray_img.get_pixel(x, y - 1)[0] as f64;
            let tr = gray_img.get_pixel(x + 1, y - 1)[0] as f64;
            let l = gray_img.get_pixel(x - 1, y)[0] as f64;
            let r = gray_img.get_pixel(x + 1, y)[0] as f64;
            let bl = gray_img.get_pixel(x - 1, y + 1)[0] as f64;
            let b = gray_img.get_pixel(x, y + 1)[0] as f64;
            let br = gray_img.get_pixel(x + 1, y + 1)[0] as f64;

            // Gx kernel: [-1,0,1; -2,0,2; -1,0,1]
            let gx = (-tl)
                + (tr)
                + (-2.0 * l)
                + (0.0 * gray_img.get_pixel(x, y)[0] as f64)
                + (2.0 * r)
                + (-bl)
                + (br);

            // Gy kernel: [-1,-2,-1; 0,0,0; 1,2,1]
            let gy = (-tl) + (-2.0 * t) + (-tr) + (bl) + (2.0 * b) + (br);

            let magnitude = (gx * gx + gy * gy).sqrt();
            let clamped = magnitude.clamp(0.0, 255.0) as u8;

            output.put_pixel(x, y, Rgba([clamped, clamped, clamped, 255]));
        }
    }

    DynamicImage::ImageRgba8(output)
}
