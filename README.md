<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/bmp-tracer-logo-dark.svg">
    <img src="assets/bmp-tracer-logo-light.svg" alt="bmp-tracer" width="480">
  </picture>
</p>

# bmp-tracer

A BMP decoder in Rust, with no dependencies and no `unsafe` code.

```rust
// Decode to 8-bit RGB, or RGBA if the image can have transparent pixels.
let image = bmp_tracer::decode(&file)?;
let (width, height, pixels) = (image.info.width, image.info.height, image.data);
```

With more control:

```rust
use bmp_tracer::Decoder;

// Always RGBA. A viewer may prefer half an image over none.
let image = Decoder::new(&file).max_bytes(200 << 20).tolerant(true).decode_rgba8()?;

// Size, format, palette, pixel density and color space, without the pixels.
let info = Decoder::new(&file).read_info()?;
```

`cargo doc --open` shows the rest.

## What it does

- Reads all versions of the Windows and OS/2 headers, and the first image of an OS/2 bitmap array.
- Reads 1, 2, 4, 8, 16, 24 and 32 bits per pixel, any color masks, and run lengths (RLE4, RLE8 and RLE24).
- Uses alpha where the file declares it. If it is zero in the whole image, the image is opaque, as in web browsers.
- Makes pixels transparent that run lengths skip.
- Accepts common mistakes, such as palettes that are too short or run lengths without an end.

What it does not do:

- It does not convert colors. The color space, such as an ICC profile, is in `Info`.
- It returns 8 bits per channel. Files with more are rounded.
- It does not read Huffman compression (OS/2), CMYK, or JPEG and PNG files inside a BMP. All of them are very rare, and
  give the error `Unsupported`.
- It works on whole files in memory, not on streams.

## Speed

Decoding images of 4000x3000 pixels on one x86-64 cloud machine, in million pixels per second. The machine was not quiet,
so only large differences mean anything.

| | bmp-tracer | image 0.25.10 |
|---|---:|---:|
| 8 bits, palette | 874 | 621 |
| 16 bits | 359 | 158 |
| 24 bits | 544 | 398 |
| 32 bits | 431 | 363 |
| RLE8, to RGB | 356 | 737 |
| RLE8, to RGBA | 808 | |

To try it on a file: `cargo run --release --example bmp2pam -- input.bmp output.pam`

## Tests

`cargo test` checks files made by hand and many damaged ones. To include the images of
[BMP Suite](https://entropymine.com/jason/bmpsuite/), which are not part of this repository, run
`tests/fetch-bmpsuite.sh` first. Their pixels were compared with what Pillow and ImageMagick make of them.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer.
