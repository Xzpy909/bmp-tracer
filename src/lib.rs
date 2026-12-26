//! A BMP decoder with no dependencies and no unsafe code.
//!
//! ```
//! # let file = [
//! #     b"BM".as_slice(), &[58, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0],
//! #     &[1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 24, 0], &[0; 24], &[0, 128, 255, 0],
//! # ].concat();
//! let image = bmp_tracer::decode(&file)?;
//! assert_eq!((image.info.width, image.info.height), (1, 1));
//! assert_eq!(image.data, [255, 128, 0]); // red, green, blue
//! # Ok::<(), bmp_tracer::DecodeError>(())
//! ```
//!
//! [`Decoder`] offers the details: limits, damaged files and the choice of RGBA.
//!
//! Pixels are never color managed. What a file says about its color space is in
//! [`Info::color_space`] for the caller to apply.

mod decoder;
mod error;
mod header;
mod info;
mod pixels;
mod rle;

pub use decoder::{Decoder, Image};
pub use error::DecodeError;
pub use info::*;

/// Decodes a BMP with default settings.
pub fn decode(file: &[u8]) -> Result<Image, DecodeError> {
    Decoder::new(file).decode()
}
