use std::fmt;

/// Why a BMP could not be decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecodeError {
    /// The data does not start like a BMP file.
    NotBmp,
    /// The file ends too early.
    Truncated,
    /// The file breaks the format's rules.
    Invalid(&'static str),
    /// The file uses a rare part of the format that this decoder does not read.
    Unsupported(&'static str),
    /// The image is larger than [`Decoder::max_bytes`](crate::Decoder::max_bytes) allows.
    TooLarge,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::NotBmp => f.write_str("not a BMP file"),
            DecodeError::Truncated => f.write_str("the file ends too early"),
            DecodeError::Invalid(what) => write!(f, "invalid BMP: {what}"),
            DecodeError::Unsupported(what) => write!(f, "unsupported BMP: {what}"),
            DecodeError::TooLarge => f.write_str("the image exceeds the size limit"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Why an image could not be encoded.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncodeError {
    /// The description of the image is not one BMP can represent.
    Invalid(&'static str),
    /// The pixel data has the wrong length.
    WrongLength {
        /// Bytes the image needs.
        expected: usize,
        /// Bytes given.
        actual: usize,
    },
    /// The file would be larger than 4 GiB, the most a BMP can be.
    TooLarge,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncodeError::Invalid(what) => write!(f, "cannot encode: {what}"),
            EncodeError::WrongLength { expected, actual } => {
                write!(f, "pixel data is {actual} bytes long instead of {expected}")
            }
            EncodeError::TooLarge => f.write_str("the file would be larger than 4 GiB"),
        }
    }
}

impl std::error::Error for EncodeError {}
