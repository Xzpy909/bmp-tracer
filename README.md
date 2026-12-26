<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bmp-tracer-logo-dark.svg">
    <img src="assets/bmp-tracer-logo-light.svg" alt="bmp-tracer" width="480">
  </picture>
</p>

# bmp-tracer

A BMP decoder and encoder in Rust, with no dependencies and no `unsafe` code.

```rust
// Decode to 8-bit RGB, or RGBA if the image can have transparent pixels.
let image = bmp_tracer::decode(&file)?;
let (width, height, pixels) = (image.info.width, image.info.height, image.data);

// Encode.
let file = bmp_tracer::encode_rgba8(width, height, &rgba)?;
```

With more control:

```rust
use bmp_tracer::{ColorType, Decoder, Encoder, Format};

// Always RGBA. A viewer may prefer half an image over none.
let image = Decoder::new(&file).max_bytes(200 << 20).tolerant(true).decode_rgba8()?;

// Size, format, palette, pixel density and color space, without the pixels.
let info = Decoder::new(&file).read_info()?;

// The smallest file, at 72 dpi.
let encoder = Encoder::new(width, height, ColorType::Rgb8);
let file = encoder.format(Format::RunLengths).pixels_per_metre(Some((2835, 2835))).encode(&rgb)?;
```

`cargo doc --open` shows the rest.

## What it reads

- All versions of the Windows and OS/2 headers, and the first image of an OS/2 bitmap array.
- 1, 2, 4, 8, 16, 24 and 32 bits per pixel, any color masks, and run lengths (RLE4, RLE8 and RLE24).
- Alpha where the file declares it. If it is zero in the whole image, the image is opaque, as in web browsers.
- Pixels that run lengths skip, which become transparent.
- Files with common mistakes, such as palettes that are too short or run lengths without an end.

## What it writes

All of these keep every pixel exactly.

- `Format::TrueColor`, the default: 24 bits per pixel, or 32 if any pixel is not opaque.
- `Format::Palette`: 1, 4 or 8 bits per pixel for images with up to 256 colors.
- `Format::RunLengths`: the same with RLE4 or RLE8 where that is smaller. It finds the smallest encoding of each row.
  Not every program reads these files.
- Pixel density and color space, such as an ICC profile.

An image that is transparent everywhere is the exception: programs take it for an opaque one.

## What it does not do

- It does not convert colors. The color space, such as an ICC profile, is in `Info`.
- It works with 8 bits per channel. Files with more are rounded.
- It does not read Huffman compression (OS/2), CMYK, or JPEG and PNG files inside a BMP. All of them are very rare, and
  give the error `Unsupported`.
- It works on whole files in memory, not on streams.

## Speed

Images of 4000x3000 pixels on one x86-64 cloud machine, decoded in million pixels per second. The machine was not quiet,
so only large differences mean anything.

| | bmp-tracer | image 0.25.10 |
|---|---:|---:|
| 8 bits, palette | 874 | 621 |
| 16 bits | 359 | 158 |
| 24 bits | 544 | 398 |
| 32 bits | 431 | 363 |
| RLE8, to RGB | 356 | 737 |
| RLE8, to RGBA | 808 | |

Encoding them takes about 600 million pixels per second as true color, 130 to 300 with a palette, and 40 to 80 with run
lengths.

To try your own images, `cargo run --release --example recode -- FILE...` encodes them in all formats and prints sizes and
speeds. `cargo run --release --example bmp2pam -- input.bmp output.pam` converts one to a format that others read.

## Tests

`cargo test` checks files made by hand and many damaged ones, and round trips. To include the images of
[BMP Suite](https://entropymine.com/jason/bmpsuite/), which are not part of this repository, run
`tests/fetch-bmpsuite.sh` first. Their pixels were compared with what Pillow and ImageMagick make of them.
Both also read what the encoder writes.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer.
