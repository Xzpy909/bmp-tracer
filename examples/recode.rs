//! Re-encodes BMP files in every format and prints sizes and speeds.
//!
//! cargo run --release --example recode -- [--write DIR] FILE...

use bmp_tracer::{Decoder, Encoder, Format};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Shortest of several runs, within reason.
fn time<T>(mut f: impl FnMut() -> T) -> (T, Duration) {
    let begin = Instant::now();
    let mut result = f();
    let mut best = begin.elapsed();
    while begin.elapsed() < Duration::from_millis(300) {
        let start = Instant::now();
        result = f();
        best = best.min(start.elapsed());
    }
    (result, best)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1).peekable();
    let write = args.next_if(|a| a == "--write").and_then(|_| args.next()).map(PathBuf::from);
    for path in args.map(PathBuf::from) {
        let file = std::fs::read(&path)?;
        let image = Decoder::new(&file).decode()?;
        let info = &image.info;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        println!("{name}: {}x{}, {} bytes", info.width, info.height, file.len());
        for (label, format) in [
            ("true-color", Format::TrueColor),
            ("palette", Format::Palette),
            ("run-lengths", Format::RunLengths),
        ] {
            let encoder = Encoder::new(info.width, info.height, image.color_type)
                .format(format)
                .pixels_per_metre(info.pixels_per_metre)
                .color_space(info.color_space.clone());
            let (out, t) = time(|| encoder.encode(&image.data));
            let out = out?;
            let again = Decoder::new(&out).decode_rgba8()?;
            assert!(again.data == Decoder::new(&file).decode_rgba8()?.data, "pixels changed");
            let speed = info.width as f64 * info.height as f64 / 1e6 / t.as_secs_f64();
            println!("  {label:11} {:>9} bytes, encoded at {speed:>5.0} Mpixel/s", out.len());
            if let Some(dir) = &write {
                std::fs::write(dir.join(format!("{name}.{label}.bmp")), out)?;
            }
        }
    }
    Ok(())
}
