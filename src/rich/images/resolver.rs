#[cfg(not(target_arch = "wasm32"))]
use super::native;
use super::{
    Bitmap, IMAGE_PIXELS, ImageBytes, ImageError, ImageOptions, MAX_IMAGE_BYTES,
    MAX_IMAGE_SOURCE_BYTES, ResolvedFigure, SESSION_BYTES, SESSION_PIXELS, is_data_url,
};
use crate::rich::RichContentId;
use std::{collections::BTreeMap, sync::Arc};

const MAX_DECODE_BYTES: usize = 128 * 1024 * 1024;

/// Check the decoder's dimensions before asking it to allocate the pixel buffer.
pub(crate) fn raster_pixels(width: u32, height: u32, remaining: u64) -> Result<u64, ImageError> {
    let pixels = u64::from(width) * u64::from(height);
    let limit = IMAGE_PIXELS.min(remaining);
    if pixels == 0 || pixels > limit {
        return Err(ImageError::PixelLimit {
            limit_pixels: limit as u32,
        });
    }
    Ok(pixels)
}

pub(crate) struct ImageResolver {
    entries: BTreeMap<RichContentId, Result<ResolvedFigure, ImageError>>,
    bytes_left: usize,
    pixels_left: u64,
    #[cfg(not(target_arch = "wasm32"))]
    native: native::NativeImages,
}

impl ImageResolver {
    pub fn new(options: &ImageOptions) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = options;
        Self {
            entries: BTreeMap::new(),
            bytes_left: SESSION_BYTES,
            pixels_left: SESSION_PIXELS,
            #[cfg(not(target_arch = "wasm32"))]
            native: native::NativeImages::new(options),
        }
    }

    pub(crate) fn resolve(&mut self, src: &str) -> Result<ResolvedFigure, ImageError> {
        let id = RichContentId::from_source("image", src);
        if let Some(result) = self.entries.get(&id) {
            return result.clone();
        }
        if self.entries.len() >= 256 {
            return Err(ImageError::CountLimit);
        }
        let result = self.load(src);
        self.entries.insert(id, result.clone());
        result
    }

    fn load(&mut self, src: &str) -> Result<ResolvedFigure, ImageError> {
        if src.len() > MAX_IMAGE_SOURCE_BYTES {
            return Err(ImageError::TooLarge {
                limit_bytes: MAX_IMAGE_SOURCE_BYTES,
            });
        }
        let limit = self.bytes_left.min(MAX_IMAGE_BYTES);
        if limit == 0 {
            return Err(ImageError::TooLarge { limit_bytes: limit });
        }
        let bytes = if is_data_url(src) {
            let url = data_url::DataUrl::process(src).map_err(|_| ImageError::Decode {
                message: "Invalid image data URL".into(),
            })?;
            let mut bytes = Vec::new();
            url.decode(|chunk| {
                if chunk.len() > limit - bytes.len() {
                    return Err(ImageError::TooLarge { limit_bytes: limit });
                }
                bytes.extend_from_slice(chunk);
                Ok(())
            })
            .map_err(|err| match err {
                data_url::forgiving_base64::DecodeError::WriteError(limit) => limit,
                data_url::forgiving_base64::DecodeError::InvalidBase64(_) => ImageError::Decode {
                    message: "Invalid base64 image data".into(),
                },
            })?;
            bytes
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.native.read(src, limit)?
            }
            #[cfg(target_arch = "wasm32")]
            {
                if src
                    .get(..8)
                    .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
                {
                    return Err(ImageError::RemoteDisabled);
                }
                return Err(ImageError::Unavailable {
                    message: "In-memory images require a data URL or an inlined snapshot".into(),
                });
            }
        };
        self.bytes_left -= bytes.len();
        if let Ok(format) = image::guess_format(&bytes) {
            if !matches!(
                format,
                image::ImageFormat::Png
                    | image::ImageFormat::Jpeg
                    | image::ImageFormat::Gif
                    | image::ImageFormat::WebP
            ) {
                return Err(ImageError::Unsupported);
            }
            use image::ImageDecoder;
            let mut reader = image::ImageReader::with_format(std::io::Cursor::new(&bytes), format);
            let mut limits = image::Limits::default();
            limits.max_alloc = Some(MAX_DECODE_BYTES as u64);
            reader.limits(limits);
            let decoder = reader.into_decoder().map_err(|error| ImageError::Decode {
                message: format!("Invalid image: {error}"),
            })?;
            let (width, height) = decoder.dimensions();
            let pixels = raster_pixels(width, height, self.pixels_left)?;
            if decoder.total_bytes() > MAX_DECODE_BYTES as u64 {
                return Err(ImageError::TooLarge {
                    limit_bytes: MAX_DECODE_BYTES,
                });
            }
            image::DynamicImage::from_decoder(decoder).map_err(|error| ImageError::Decode {
                message: format!("Invalid image: {error}"),
            })?;
            self.pixels_left -= pixels;
            return Ok(ResolvedFigure::Bitmap(Bitmap {
                encoded: ImageBytes {
                    mime: format.to_mime_type(),
                    bytes: bytes.into(),
                },
                width,
                height,
            }));
        }
        let source = std::str::from_utf8(&bytes).map_err(|_| ImageError::Unsupported)?;
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        if !source.trim_start().starts_with('<') {
            return Err(ImageError::Unsupported);
        }
        if bytes.len() > crate::rich::MAX_SOURCE_BYTES {
            return Err(ImageError::TooLarge {
                limit_bytes: crate::rich::MAX_SOURCE_BYTES,
            });
        }
        let svg = crate::rich::sanitize::sanitize(source)
            .map_err(|message| ImageError::Decode { message })?;
        if let (Some(width), Some(height)) = (svg.width, svg.height) {
            let pixels = width.ceil() * height.ceil();
            if !pixels.is_finite()
                || width <= 0.0
                || height <= 0.0
                || pixels > IMAGE_PIXELS.min(self.pixels_left) as f64
            {
                return Err(ImageError::PixelLimit {
                    limit_pixels: IMAGE_PIXELS.min(self.pixels_left) as u32,
                });
            }
            self.pixels_left -= pixels as u64;
        }
        Ok(ResolvedFigure::Svg(Arc::new(svg)))
    }
}
