//! Controlled A/B for a held bow, breath and damping. Mono f32le, 48 kHz.
use hljomr_voices::BANK;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut writer = io::BufWriter::new(io::stdout().lock());
    for code in ["VCL", "FLT", "TPT", "HRP", "VIB", "CYM"] {
        let i = BANK.iter().find(|i| i.code() == code).unwrap();
        for changed in [false, true] {
            let mut v = i.start(48000, i.midi(), 0.72).unwrap();
            let mut block = [0.; 240];
            for tick in 0..400 {
                if changed {
                    match tick {
                        70 if matches!(code, "VCL" | "FLT" | "TPT") => v.effort(0.32).unwrap(),
                        126 if matches!(code, "VCL" | "FLT" | "TPT") => v.effort(0.88).unwrap(),
                        100 if matches!(code, "HRP" | "VIB" | "CYM") => v.damp(0.52).unwrap(),
                        _ => (),
                    }
                }
                if tick == 200 {
                    v.release();
                }
                v.render(&mut block);
                for x in block {
                    writer.write_all(&x.to_le_bytes())?;
                }
            }
        }
    }
    writer.flush()
}
