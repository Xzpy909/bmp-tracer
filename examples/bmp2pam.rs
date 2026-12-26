//! Decodes a BMP file to an RGBA PAM file, and prints what it is and the time.
//!
//! `cargo run --release --example bmp2pam -- input.bmp output.pam`

use bmp_tracer::Decoder;
use std::error::Error;
use std::io::Write;
use std::time::Instant;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, output] = args.as_slice() else {
        return Err("usage: bmp2pam <input.bmp> <output.pam>".into());
    };
    let file = std::fs::read(input)?;
    let start = Instant::now();
    let image = Decoder::new(&file).tolerant(true).decode_rgba8()?;
    let time = start.elapsed();

    let info = &image.info;
    let mut out = std::io::BufWriter::new(std::fs::File::create(output)?);
    write!(
        out,
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        info.width, info.height
    )?;
    out.write_all(&image.data)?;
    out.flush()?;
    println!(
        "{}x{}, {} bits per pixel, compression {:?}, {:.4} s{}",
        info.width,
        info.height,
        info.bits_per_pixel,
        info.compression,
        time.as_secs_f64(),
        if image.damaged { ", damaged" } else { "" }
    );
    Ok(())
}
