//! Paired, unnormalized, isolated strikes. Mono 48 kHz f32le, 1.5 s each.
use nocturne_physics::Piano;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    for midi in [33, 60, 86, 96] {
        for strength in [0.36, 0.85] {
            for loss in [0., 0.18] {
                let mut piano = Piano::felt_keyboard(48000, loss).unwrap();
                piano.note_on(midi, strength);
                let mut block = [[0.; 8]; 240];
                for i in 0..300 {
                    if i == 180 {
                        piano.note_off(midi);
                    }
                    piano.process(&mut block);
                    for f in block {
                        output.write_all(&(f[0] as f32).to_le_bytes())?;
                    }
                }
            }
        }
    }
    output.flush()
}
