use super::{Climate, RATE, octave, parallel};
use nocturne_physics::{Piano, transfer::Path};
use std::io::{BufWriter, Write};

fn energy(mut p: Piano, name: &str, receiver: u8, seeded: bool) {
    if seeded {
        p.seed_fundamental(receiver).unwrap();
    } else {
        assert!(p.note_on(receiver, 0.));
        assert!(p.note_on(receiver - 12, f64::from(112f32 / 127.)));
    }
    let mut out =
        BufWriter::new(std::fs::File::create(format!("results/climate/{name}.f64")).unwrap());
    out.write_all(&p.pair_energy(receiver).unwrap().to_le_bytes())
        .unwrap();
    let mut frames = [[0.; 8]; 48];
    for ms in 0..3500 {
        if !seeded && ms == 200 {
            p.note_off(receiver - 12);
        }
        p.process(&mut frames);
        out.write_all(&p.pair_energy(receiver).unwrap().to_le_bytes())
            .unwrap();
    }
    out.flush().unwrap();
}

pub(super) fn run() {
    std::fs::create_dir_all("results/climate/paths").unwrap();
    let mut jobs = Vec::new();
    for note in [72, 84] {
        for rh in [50, 30, 70] {
            for tag in ["driven", "seed", "free", "first", "higher", "source"] {
                jobs.push((note, rh, tag));
            }
        }
    }
    parallel(&jobs, |(note, rh, tag)| {
        let r = Climate::default();
        let mut t = r;
        t.advance(20., f64::from(rh), 96.).unwrap();
        let name = format!("paths/{note}-{rh}-{tag}");
        let mut p = r.probe_modes(RATE, &t, [true; 9], &[]).unwrap();
        match tag {
            "driven" | "seed" => energy(p, &name, note, tag == "seed"),
            "free" => {
                p.select_path(note, Path::ReceiverOvertones).unwrap();
                energy(p, &name, note, true);
            }
            _ => {
                let path = match tag {
                    "first" => Path::ReceiverFundamental,
                    "higher" => Path::ReceiverOvertones,
                    "source" => Path::WithoutSourceSecond,
                    _ => unreachable!(),
                };
                p.select_path(note, path).unwrap();
                octave(&mut p, &name, note);
            }
        }
        eprintln!("{name}");
    });
}

pub(super) fn strength() {
    std::fs::create_dir_all("results/climate/strength").unwrap();
    let mut jobs = Vec::new();
    for key in [72, 84] {
        for rh in [50, 30, 70] {
            for (pitch, v) in [(440, 40u8), (440, 87), (440, 120), (442, 112)] {
                jobs.push((key, rh, pitch, v));
            }
        }
    }
    parallel(&jobs, |(key, rh, pitch, v)| {
        let r = Climate::default();
        let mut t = r;
        t.advance(20., f64::from(rh), 96.).unwrap();
        let mut p = r.probe_pitch(RATE, &t, pitch, &[]).unwrap();
        let name = format!("strength/{key}-{rh}-{pitch}-{v}");
        super::octave_at(&mut p, &name, key, v);
        eprintln!("{name}");
    });
}

pub(super) fn loss() {
    std::fs::create_dir_all("results/climate/loss").unwrap();
    let mut jobs = Vec::new();
    for (key, spread, lo, hi) in [
        (60, 185, 0, 110),
        (84, 75, 70, 210),
        (60, 175, 0, 140),
        (84, 80, 90, 240),
        (84, 85, 105, 270),
    ] {
        for v in [87u8, 40, 120] {
            jobs.push((key, spread, lo, hi, v));
        }
    }
    parallel(&jobs, |(key, spread, lo, hi, v)| {
        let name = format!("loss/{key}-{v}-{spread}-{lo}-{hi}");
        let mut p =
            Piano::partial_keyboard(RATE, 2., 1., &[(key, [f64::from(spread) / 100.; 2])]).unwrap();
        p.add_probe_loss(key, f64::from(lo) / 100., f64::from(hi) / 100.)
            .unwrap();
        assert!(p.note_on(key, f64::from(f32::from(v) / 127.)));
        super::write_take(&mut p, &name, "held", 800, |_, _| {});
        eprintln!("{name}");
    });
}

pub(super) fn validate() {
    std::fs::create_dir_all("results/climate/validate").unwrap();
    let mut jobs = Vec::new();
    for key in [60, 69, 72, 84] {
        for v in [40u8, 87, 120] {
            for (rh, pitch) in [(30, 440), (70, 440), (50, 442)] {
                jobs.push((key, v, rh, pitch));
            }
        }
    }
    parallel(&jobs, |(key, v, rh, pitch)| {
        let (spread, lower, upper) = match key {
            60 => (1.85, 0., 1.1),
            69 => (
                match v {
                    40 => 0.60,
                    87 => 0.85,
                    _ => 1.,
                },
                0.,
                0.,
            ),
            72 => (1.54, 0., 0.),
            84 => (0.85, 1.05, 2.7),
            _ => unreachable!(),
        };
        let r = Climate::default();
        let mut t = r;
        t.advance(20., f64::from(rh), 96.).unwrap();
        let mut p = r
            .probe_pitch(RATE, &t, pitch, &[(key, [spread; 2])])
            .unwrap();
        p.add_probe_loss(key, lower, upper).unwrap();
        assert!(p.note_on(key, f64::from(f32::from(v) / 127.)));
        let name = format!("validate/{key}-{v}-{rh}-{pitch}");
        super::write_take(&mut p, &name, "held", 800, |_, _| {});
        eprintln!("{name}");
    });
}
