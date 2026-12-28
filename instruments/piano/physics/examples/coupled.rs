//! Dry listening probes. Run from instruments/piano. No DAW or WAV writer.
//! The keyboard API can raise a single damper with zero hammer force. This
//! is deliberately not encoded as a zero-velocity MIDI Note On (Note Off).
use nocturne_physics::Piano;
use std::io::{BufWriter, Write};

const RATE: u32 = 48000;

fn take(p: &mut Piano, name: &str, lead: usize, end: usize) {
    let mut frames = vec![[0.; 8]; end];
    p.process(&mut frames[..lead]);
    if lead != 0 {
        p.note_off(60);
    }
    p.process(&mut frames[lead..]);
    let file = std::fs::File::create(format!("results/{name}.f32")).unwrap();
    let mut out = BufWriter::new(file);
    for frame in frames {
        let value = (4. * frame[0]) as f32;
        assert!(value.is_finite() && value.abs() < 0.95);
        out.write_all(&value.to_le_bytes()).unwrap();
    }
    out.flush().unwrap();
}

fn main() {
    let mut p = Piano::keyboard(RATE).unwrap();
    let force = |v: u8| f64::from(f32::from(v) / 127.);
    for key in [60, 69] {
        p.reset();
        p.damper(1.);
        p.note_on(key, force(87));
        take(&mut p, &format!("beat-{key}"), 0, 216000);
    }
    for (name, receiver) in [
        ("damped", None),
        ("octave", Some(72)),
        ("neighbor", Some(73)),
    ] {
        p.reset();
        if let Some(key) = receiver {
            p.note_on(key, 0.);
        }
        p.note_on(60, force(112));
        take(&mut p, name, 9600, 144000);
    }
}
