//! The BMP decoder.

use crate::header::{self, Header};
use crate::info::{ColorType, Compression, Info};
use crate::pixels::Converter;
use crate::{rle, DecodeError};

/// A decoded image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// Size, format and color space of the file.
    pub info: Info,
    /// The format of `data`.
    pub color_type: ColorType,
    /// The pixels: rows from top to bottom, without padding.
    pub data: Vec<u8>,
    /// Whether a [tolerant](Decoder::tolerant) decoder found damage, so that
    /// pixels may be wrong or missing.
    pub damaged: bool,
}

/// Decodes a BMP held in memory.
///
/// Channels of more or fewer than 8 bits are scaled to 8. Indices without a
/// color in the palette are black.
///
/// Pixels are opaque unless the file says where to find alpha. In files with 32
/// bits per pixel that do not, the fourth byte has no defined meaning and is
/// ignored. If alpha is zero in the whole image, its writer did not mean it, and
/// the image is opaque too. Web browsers do the same.
#[derive(Clone, Debug)]
pub struct Decoder<'a> {
    file: &'a [u8],
    max_bytes: usize,
    tolerant: bool,
}

impl<'a> Decoder<'a> {
    /// A decoder for the given file contents. Nothing is read yet.
    pub fn new(file: &'a [u8]) -> Self {
        Decoder { file, max_bytes: 1 << 30, tolerant: false }
    }

    /// Sets the most bytes the pixels of an image may take up, as a guard
    /// against files that claim to be huge. The default is 1 GiB. Images with
    /// run lengths need four bytes per pixel while they are decoded.
    pub fn max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    /// Whether to get what can be got from damaged files. Pixels that cannot be
    /// read are left zero, which is black, or transparent in RGBA. Meant for
    /// viewers. [`Image::damaged`] tells whether that happened.
    pub fn tolerant(mut self, tolerant: bool) -> Self {
        self.tolerant = tolerant;
        self
    }

    /// Reads everything but the pixels. The start of a file is enough, except
    /// for an ICC profile, which comes after the pixels.
    pub fn read_info(&self) -> Result<Info, DecodeError> {
        Ok(header::read(self.file)?.info)
    }

    /// Decodes the image to RGBA if it can have pixels that are not opaque, and
    /// to RGB otherwise.
    ///
    /// Those are images with an alpha channel, and ones with run lengths that
    /// skip pixels, which are then transparent.
    pub fn decode(&self) -> Result<Image, DecodeError> {
        let header = header::read(self.file)?;
        if header.info.compression != Compression::None {
            let (mut image, is_complete) = self.run_lengths(header)?;
            if is_complete {
                drop_alpha(&mut image);
            }
            Ok(image)
        } else if header.info.masks.is_some_and(|m| m.alpha != 0) {
            self.uncompressed::<4>(header)
        } else {
            self.uncompressed::<3>(header)
        }
    }

    /// Decodes the image to RGBA in any case.
    pub fn decode_rgba8(&self) -> Result<Image, DecodeError> {
        let header = header::read(self.file)?;
        if header.info.compression != Compression::None {
            Ok(self.run_lengths(header)?.0)
        } else {
            self.uncompressed::<4>(header)
        }
    }

    /// Also tells whether there is a color for every pixel.
    fn run_lengths(&self, header: Header) -> Result<(Image, bool), DecodeError> {
        let Header { info, pixels } = header;
        let size = self.checked_size(&info, 4)?;
        let input = self.input(pixels)?;
        let mut data = vec![0; size];
        let outcome = rle::read(&info, input, data.as_chunks_mut().0);
        let damaged = outcome.error.is_some();
        if let Some(error) = outcome.error.filter(|_| !self.tolerant) {
            return Err(error);
        }
        let image = Image { info, color_type: ColorType::Rgba8, data, damaged };
        Ok((image, outcome.is_complete))
    }

    /// `N` is the number of bytes per pixel to return.
    fn uncompressed<const N: usize>(&self, header: Header) -> Result<Image, DecodeError> {
        let Header { info, pixels } = header;
        let size = self.checked_size(&info, N)?;
        let input = self.input(pixels)?;
        let row_bits = info.width as u64 * info.bits_per_pixel as u64;
        // Rows are padded to four bytes. Nobody misses the padding of the last.
        let stride = row_bits.div_ceil(32) * 4;
        let needed = (stride as u128 * (info.height as u128 - 1)) + row_bits.div_ceil(8) as u128;
        let damaged = (input.len() as u128) < needed;
        if damaged && !self.tolerant {
            return Err(DecodeError::Truncated);
        }

        let (width, height) = (info.width as usize, info.height as usize);
        let place = |y: usize| if info.top_down { y } else { height - 1 - y };
        let stride = usize::try_from(stride).unwrap_or(usize::MAX);
        let rows = || input.chunks(stride).take(height).enumerate();
        let converter = Converter::<N>::new(&info);
        let mut data = vec![0; size];
        let out = data.as_chunks_mut::<N>().0;
        let mut has_alpha = info.masks.is_none_or(|m| m.alpha == 0);
        for (y, row) in rows() {
            let to = &mut out[place(y) * width..][..width];
            let count = converter.convert(row, to);
            has_alpha = has_alpha || to[..count].iter().any(|p| p[N - 1] != 0);
        }
        if !has_alpha {
            for (y, row) in rows() {
                let count = row.len() * 8 / info.bits_per_pixel as usize;
                for pixel in out[place(y) * width..][..width].iter_mut().take(count) {
                    pixel[N - 1] = 255;
                }
            }
        }
        let color_type = if N == 4 { ColorType::Rgba8 } else { ColorType::Rgb8 };
        Ok(Image { info, color_type, data, damaged })
    }

    /// The pixels as stored, and whatever follows them.
    fn input(&self, start: usize) -> Result<&'a [u8], DecodeError> {
        self.file.get(start..).filter(|input| !input.is_empty()).ok_or(DecodeError::Truncated)
    }

    /// The size of the pixels, if it is within the limit.
    fn checked_size(&self, info: &Info, bytes_per_pixel: usize) -> Result<usize, DecodeError> {
        let size = info.width as u128 * info.height as u128 * bytes_per_pixel as u128;
        usize::try_from(size)
            .ok()
            .filter(|&size| size <= self.max_bytes)
            .ok_or(DecodeError::TooLarge)
    }
}

/// Turns RGBA into RGB in place.
fn drop_alpha(image: &mut Image) {
    let count = image.data.len() / 4;
    for i in 0..count {
        image.data.copy_within(4 * i..4 * i + 3, 3 * i);
    }
    image.data.truncate(3 * count);
    image.data.shrink_to_fit();
    image.color_type = ColorType::Rgb8;
}
