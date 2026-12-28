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

fn probes(mut p: Piano, prefix: &str) {
    let force = |v: u8| f64::from(f32::from(v) / 127.);
    for key in [60, 69] {
        p.reset();
        p.damper(1.);
        p.note_on(key, force(87));
        take(&mut p, &format!("{prefix}beat-{key}"), 0, 216000);
    }
    for (name, receiver) in [
        ("damped", None),
        ("octave", Some(72)),
        ("neighbor", Some(73)),
    ] {
        if !prefix.is_empty() && name == "neighbor" {
            continue;
        }
        p.reset();
        if let Some(key) = receiver {
            p.note_on(key, 0.);
        }
        p.note_on(60, force(112));
        take(&mut p, &format!("{prefix}{name}"), 9600, 144000);
    }
}

// Keep the other 86 keys at the reference setting. Measure the receiving
// octave independently so its own beating cannot be attributed to the strike.
fn partials(first: u8, second: u8) {
    let force = |v: u8| f64::from(f32::from(v) / 127.);
    for (receiver, scale) in [(2, 100), (0, 100), (2, 0)] {
        let mut p = Piano::partial_keyboard(
            RATE,
            2.,
            f64::from(scale) / 100.,
            &[
                (60, [first.into(), second.into()]),
                (72, [f64::from(receiver); 2]),
            ],
        )
        .unwrap();
        let prefix = format!("partials/{first}-{second}-{receiver}-{scale}");
        if receiver == 2 && scale == 100 {
            p.damper(1.);
            p.note_on(60, force(87));
            take(&mut p, &format!("{prefix}-held"), 0, 216000);
        }
        for name in ["damped", "octave"] {
            p.reset();
            if name == "octave" {
                p.note_on(72, 0.);
            }
            p.note_on(60, force(112));
            take(&mut p, &format!("{prefix}-{name}"), 9600, 144000);
        }
        eprintln!("{prefix}");
    }
}

fn main() {
    std::fs::create_dir_all("results").unwrap();
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => probes(Piano::keyboard(RATE).unwrap(), ""),
        [flag] if flag == "--sweep" => {
            std::fs::create_dir_all("results/coupling").unwrap();
            for cents in [2, 0, 1, 3] {
                for scale in [100, 0, 50] {
                    let p =
                        Piano::voiced_keyboard(RATE, cents as f64, scale as f64 / 100.).unwrap();
                    probes(p, &format!("coupling/{cents}-{scale}-"));
                    eprintln!("{cents} cents, {scale}% coupling");
                }
            }
        }
        [flag] if flag == "--partials" => {
            std::fs::create_dir_all("results/partials").unwrap();
            std::thread::scope(|scope| {
                for (a, b) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
                    scope.spawn(move || partials(a, b));
                }
            });
        }
        _ => panic!("expected no arguments, --sweep or --partials"),
    }
}
