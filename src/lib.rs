//! A BMP decoder and encoder with no dependencies and no unsafe code.
//!
//! ```
//! let pixels = [255, 0, 0, 255, 0, 0, 255, 128]; // two RGBA pixels
//! let file = bmp_tracer::encode_rgba8(2, 1, &pixels)?;
//!
//! let image = bmp_tracer::decode(&file)?;
//! assert_eq!((image.info.width, image.info.height), (2, 1));
//! assert_eq!(image.data, pixels);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! [`Decoder`] and [`Encoder`] offer the details: limits, damaged files, the
//! choice of RGBA, palettes and run lengths.
//!
//! Pixels are never color managed. What a file says about its color space is in
//! [`Info::color_space`] for the caller to apply.

mod decoder;
mod encoder;
mod error;
mod header;
mod info;
mod pixels;
mod rle;
mod rle_encoder;

pub use decoder::{Decoder, Image};
pub use encoder::{encode_rgb8, encode_rgba8, Encoder, Format};
pub use error::{DecodeError, EncodeError};
pub use info::*;

/// Decodes a BMP with default settings.
pub fn decode(file: &[u8]) -> Result<Image, DecodeError> {
    Decoder::new(file).decode()
}
