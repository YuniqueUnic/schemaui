use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "web-types", derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ImageError {
    RemoteDisabled,
    OutsideRoot,
    TooLarge { limit_bytes: usize },
    PixelLimit { limit_pixels: u32 },
    CountLimit,
    Unsupported,
    Unavailable { message: String },
    Fetch { message: String },
    Decode { message: String },
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RemoteDisabled => f.write_str("Remote images are disabled"),
            Self::OutsideRoot => f.write_str("Image path is outside the asset root"),
            Self::TooLarge { limit_bytes } => {
                write!(f, "Image exceeds the byte limit of {limit_bytes}")
            }
            Self::PixelLimit { limit_pixels } => {
                write!(f, "Image exceeds the pixel limit of {limit_pixels}")
            }
            Self::CountLimit => f.write_str("Session limit of 256 distinct images reached"),
            Self::Unsupported => {
                f.write_str("Unsupported image format; use PNG, JPEG, GIF, WebP or SVG")
            }
            Self::Unavailable { message } | Self::Fetch { message } | Self::Decode { message } => {
                f.write_str(message)
            }
        }
    }
}

impl std::error::Error for ImageError {}

/// An authored image that could not be embedded in an offline export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "web-types", derive(ts_rs::TS))]
pub struct ImageDiagnostic {
    pub source: String,
    pub reason: ImageError,
}

impl ImageDiagnostic {
    pub(crate) fn new(src: &str, reason: ImageError) -> Self {
        let source = if super::is_data_url(src) || src.starts_with("embedded:") {
            format!(
                "embedded image {}",
                crate::rich::RichContentId::from_source("image", src).0
            )
        } else if let Some((_, remainder)) = src.split_once("://")
            && remainder
                .split('/')
                .next()
                .is_some_and(|host| host.contains('@'))
        {
            "image URL with credentials".to_owned()
        } else {
            src.to_owned()
        };
        Self { source, reason }
    }
}
