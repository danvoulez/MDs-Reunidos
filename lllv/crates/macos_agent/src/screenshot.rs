/// Screenshot capture module
///
/// Captures screenshots from macOS displays.

use anyhow::{Context, Result};
use image::{ImageBuffer, ImageFormat, RgbaImage};
use macos_common::proto::{ScreenCaptureRequest, ScreenCaptureResponse};
use screenshots::Screen;
use std::io::Cursor;
use tracing::{debug, info};

pub struct ScreenshotCapture {
    enabled: bool,
}

impl ScreenshotCapture {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    /// Capture a screenshot from the specified display
    pub async fn capture(&self, request: ScreenCaptureRequest) -> Result<ScreenCaptureResponse> {
        if !self.enabled {
            anyhow::bail!("Screenshot capture is disabled");
        }

        info!("📸 Capturing screenshot from display {}", request.display_index);

        // Get all screens
        let screens = Screen::all().context("Failed to get screens")?;

        // Get the requested screen
        let screen = screens
            .get(request.display_index as usize)
            .context("Display index out of bounds")?;

        // Capture the screenshot
        let image = screen.capture().context("Failed to capture screenshot")?;

        let width = image.width();
        let height = image.height();

        // Convert to RGBA image
        let rgba_image: RgbaImage = ImageBuffer::from_raw(width, height, image.to_vec())
            .context("Failed to create image buffer")?;

        // Determine format and quality
        let format = request
            .format
            .as_deref()
            .unwrap_or("jpeg")
            .to_lowercase();
        let quality = request.quality.unwrap_or(85).clamp(1, 100);

        // Encode image
        let (encoded_data, final_format) = match format.as_str() {
            "png" => {
                let mut buffer = Cursor::new(Vec::new());
                rgba_image
                    .write_to(&mut buffer, ImageFormat::Png)
                    .context("Failed to encode PNG")?;
                (buffer.into_inner(), "png".to_string())
            }
            "jpeg" | "jpg" => {
                // Convert RGBA to RGB for JPEG
                let rgb_image = image::DynamicImage::ImageRgba8(rgba_image).to_rgb8();
                let mut buffer = Cursor::new(Vec::new());

                // Use JPEG encoder with quality
                let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, quality as u8);
                encoder
                    .encode(
                        &rgb_image,
                        rgb_image.width(),
                        rgb_image.height(),
                        image::ColorType::Rgb8,
                    )
                    .context("Failed to encode JPEG")?;
                (buffer.into_inner(), "jpeg".to_string())
            }
            _ => anyhow::bail!("Unsupported format: {}", format),
        };

        let size_bytes = encoded_data.len() as u64;

        debug!(
            "✅ Screenshot captured: {}x{} pixels, {} bytes, format: {}",
            width, height, size_bytes, final_format
        );

        Ok(ScreenCaptureResponse {
            image_data: encoded_data,
            width,
            height,
            format: final_format,
            size_bytes,
        })
    }

    /// Get available displays
    pub fn get_displays() -> Result<Vec<DisplayInfo>> {
        let screens = Screen::all().context("Failed to get screens")?;

        Ok(screens
            .into_iter()
            .enumerate()
            .map(|(index, screen)| DisplayInfo {
                index: index as u32,
                width: screen.display_info.width,
                height: screen.display_info.height,
                scale_factor: screen.display_info.scale_factor,
            })
            .collect())
    }
}

#[derive(Debug)]
pub struct DisplayInfo {
    pub index: u32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_displays() {
        let displays = ScreenshotCapture::get_displays();
        assert!(displays.is_ok());

        let displays = displays.unwrap();
        assert!(!displays.is_empty());

        for display in displays {
            println!("Display {}: {}x{}", display.index, display.width, display.height);
        }
    }

    #[tokio::test]
    #[ignore] // Only run manually as it requires a display
    async fn test_capture_screenshot() {
        let capture = ScreenshotCapture::new(true);

        let request = ScreenCaptureRequest {
            display_index: 0,
            quality: Some(80),
            format: Some("jpeg".to_string()),
        };

        let result = capture.capture(request).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert!(response.image_data.len() > 0);
        assert!(response.width > 0);
        assert!(response.height > 0);
    }
}
