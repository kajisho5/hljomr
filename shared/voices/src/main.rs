use hljomr_voices::{BANK, Instrument};
use std::io::{self, Write};

fn render(
    out: &mut impl Write,
    i: &Instrument,
    rate: u32,
    midi: u8,
    touch: f64,
    preview: bool,
) -> Result<(), String> {
    let mut voice = i.start(rate, midi, touch)?;
    let mut block = [0f32; 256];
    let mut bytes = [0u8; 1024];
    for gate in [true, false] {
        if !gate {
            voice.release();
        }
        let mut left = rate as usize;
        while left > 0 {
            let n = left.min(block.len());
            voice.render(&mut block[..n]);
            // The probe always measures the raw release, including long tails.
            if preview && !gate {
                for (j, x) in block.iter_mut().take(n).enumerate() {
                    *x *= ((left - j) as f32 / (0.15 * rate as f32)).min(1.);
                }
            }
            for (b, x) in bytes.chunks_exact_mut(4).zip(&block[..n]) {
                b.copy_from_slice(&x.to_le_bytes());
            }
            out.write_all(&bytes[..n * 4]).map_err(|e| e.to_string())?;
            left -= n;
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    match args.first().map(String::as_str) {
        Some("list") => {
            for i in BANK {
                println!("{} {} {} {}", i.name, i.code(), i.family(), i.midi());
            }
        }
        Some("probe") => {
            for i in BANK {
                for (rate, touch) in [(48000, 0.72), (48000, 0.36), (44100, 1.), (96000, 0.72)] {
                    writeln!(
                        out,
                        "{} {} {} {} {} {}",
                        i.name,
                        i.code(),
                        i.family(),
                        i.midi(),
                        rate,
                        touch
                    )
                    .map_err(|e| e.to_string())?;
                    render(&mut out, i, rate, i.midi(), touch, false)?;
                }
            }
        }
        Some(name) if args.len() <= 3 => {
            let i = BANK
                .iter()
                .find(|i| i.name == name || i.code() == name)
                .ok_or("unknown instrument, use list")?;
            let midi = args
                .get(1)
                .map(|s| s.parse::<u8>())
                .transpose()
                .map_err(|_| "invalid MIDI")?
                .unwrap_or(i.midi());
            let touch = args
                .get(2)
                .map(|s| s.parse::<f64>())
                .transpose()
                .map_err(|_| "invalid touch")?
                .unwrap_or(0.72);
            render(&mut out, i, 48000, midi, touch, true)?;
        }
        _ => return Err("use list | probe | NAME [MIDI [TOUCH]] (mono f32le 48000 Hz)".into()),
    }
    out.flush().map_err(|e| e.to_string())
}
