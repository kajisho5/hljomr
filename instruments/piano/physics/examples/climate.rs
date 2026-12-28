//! EXP-PNO-20 through 24 and 26 onward. Run from instruments/piano. No wall clock or random offsets.
#[path = "climate/transfer.rs"]
mod transfer;
use nocturne_physics::{
    Piano,
    climate::{Climate, PanelCoordinate, PanelFactors},
};
use std::io::{BufWriter, Write};

const RATE: u32 = 48000;

fn record(p: &mut Piano, name: &str, tag: &str, key: u8, lift: Option<u8>, blocks: usize) {
    p.reset();
    if let Some(note) = lift {
        assert!(p.note_on(note, 0.));
    }
    let velocity = if key == 60 { 112f32 } else { 87f32 };
    assert!(p.note_on(key, f64::from(velocity / 127.)));
    write_take(p, name, tag, blocks, |p, i| {
        if key == 60 && i == 20 {
            p.note_off(60);
        }
    });
}

fn write_take(
    p: &mut Piano,
    name: &str,
    tag: &str,
    blocks: usize,
    event: impl Fn(&mut Piano, usize),
) {
    let file = |suffix: &str| {
        BufWriter::new(
            std::fs::File::create(format!("results/climate/{name}-{suffix}.f32")).unwrap(),
        )
    };
    let mut out = file(tag);
    let mut motion = (tag == "open").then(|| file("motion"));
    let mut frames = [[0.; 8]; 480];
    for i in 0..blocks {
        event(p, i);
        if let Some(m) = motion.as_mut() {
            for one in frames.chunks_mut(1) {
                p.process(one);
                let state = p.motion(72).unwrap();
                for x in [state.mean, state.half_diff, state.contact] {
                    m.write_all(&(x as f32).to_le_bytes()).unwrap();
                }
            }
        } else {
            p.process(&mut frames);
        }
        for frame in &frames {
            let v = (4. * frame[0]) as f32;
            assert!(v.is_finite() && v.abs() < 0.95);
            out.write_all(&v.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
    if let Some(mut m) = motion {
        m.flush().unwrap();
    }
}

fn render(name: &str, c: Climate) {
    let mut p = c.keyboard(RATE, 2., 1., &[]).unwrap();
    record(&mut p, name, "a4", 69, None, 400);
    for (tag, lift) in [("open", Some(72)), ("damped", None), ("neighbor", Some(73))] {
        record(&mut p, name, tag, 60, lift, 350);
    }
    let mut tuned = c.keyboard(RATE, 2., 1., &[(72, [1.54; 2])]).unwrap();
    record(&mut tuned, name, "c5", 72, None, 800);
    if name == "combined" {
        let mut isolated = c.keyboard(RATE, 2., 0., &[]).unwrap();
        record(&mut isolated, name, "isolated", 60, Some(72), 350);
        record(&mut isolated, name, "closed", 60, None, 350);
    }
    eprintln!("{name}");
}

// Counterfactuals: change either the speaking length and tension, or the panel
// modes. The open/damped difference always uses the standard 2-cent pair.
fn controls(name: &str, strings: Climate, panel: Climate) {
    measure(name, |overrides| {
        strings.probe_with_panel(RATE, &panel, overrides).unwrap()
    });
}

fn measure(name: &str, prepare: impl Fn(&[(u8, [f64; 2])]) -> Piano) {
    let mut p = prepare(&[]);
    record(&mut p, name, "lift", 60, Some(72), 350);
    record(&mut p, name, "damped", 60, None, 350);
    let mut tuned = prepare(&[(72, [1.54; 2])]);
    record(&mut tuned, name, "c5", 72, None, 800);
    eprintln!("{name}");
}

fn panel_sweep() {
    std::fs::create_dir_all("results/climate/panel").unwrap();
    let mut jobs = vec![(50, 0)];
    for rh in [30, 70] {
        jobs.extend((1..8).map(|mask| (rh, mask)));
    }
    parallel(&jobs, |(rh, mask)| {
        let reference = Climate::default();
        let mut target = reference;
        target.advance(20., f64::from(rh), 96.).unwrap();
        let factors = PanelFactors {
            mass: mask & 1 != 0,
            stiffness: mask & 2 != 0,
            loss: mask & 4 != 0,
        };
        measure(&format!("panel/{rh}-{mask}"), |overrides| {
            reference
                .probe_factors(RATE, &target, factors, overrides)
                .unwrap()
        });
    });
}

fn matched_sweep() {
    std::fs::create_dir_all("results/climate/panel").unwrap();
    let jobs = [30, 70].map(|rh| {
        [
            (rh, "freq", PanelCoordinate::Frequency),
            (rh, "mass", PanelCoordinate::Mass),
        ]
    });
    parallel(jobs.as_flattened(), |(rh, label, coordinate)| {
        let reference = Climate::default();
        let mut target = reference;
        target.advance(20., f64::from(rh), 96.).unwrap();
        measure(&format!("panel/{rh}-{label}"), |overrides| {
            reference
                .probe_coordinate(RATE, &target, coordinate, overrides)
                .unwrap()
        });
    });
}

fn modes_sweep() {
    std::fs::create_dir_all("results/climate/modes").unwrap();
    let mut jobs = vec![("50-base".to_string(), 50, [false; 9])];
    for rh in [30, 70] {
        jobs.push((format!("{rh}-all"), rh, [true; 9]));
        for (kind, invert) in [("one", false), ("keep", true)] {
            let pair = Climate::PANEL_HZ.map(|hz| matches!(hz, 481. | 565.) != invert);
            jobs.push((format!("{rh}-{kind}-pair"), rh, pair));
            for (i, hz) in Climate::PANEL_HZ.into_iter().enumerate() {
                let mut selected = [invert; 9];
                selected[i] = !invert;
                jobs.push((format!("{rh}-{kind}-{hz}"), rh, selected));
            }
        }
    }
    let refs: Vec<_> = jobs.iter().collect();
    parallel(&refs, |(name, rh, selected)| {
        let reference = Climate::default();
        let mut target = reference;
        target.advance(20., f64::from(*rh), 96.).unwrap();
        measure(&format!("modes/{name}"), |overrides| {
            reference
                .probe_modes(RATE, &target, *selected, overrides)
                .unwrap()
        });
    });
}

fn octave(p: &mut Piano, name: &str, note: u8) {
    octave_at(p, name, note, 112);
}
fn octave_at(p: &mut Piano, name: &str, note: u8, velocity: u8) {
    for tag in ["damped", "lift"] {
        p.reset();
        if tag == "lift" {
            assert!(p.note_on(note, 0.));
        }
        assert!(p.note_on(note - 12, f64::from(f32::from(velocity) / 127.)));
        write_take(p, name, tag, 350, |p, i| {
            if i == 20 {
                p.note_off(note - 12)
            }
        });
    }
}

fn reversal_sweep() {
    std::fs::create_dir_all("results/climate/reversal").unwrap();
    let mut jobs = vec![("50-base".to_string(), 50, [false; 9])];
    for rh in [30, 70] {
        jobs.push((format!("{rh}-all"), rh, [true; 9]));
        for (i, hz) in Climate::PANEL_HZ.into_iter().enumerate().rev() {
            for (kind, invert) in [("one", false), ("keep", true)] {
                jobs.push((
                    format!("{rh}-{kind}-{hz}"),
                    rh,
                    std::array::from_fn(|j| (j == i) != invert),
                ));
            }
        }
    }
    let refs: Vec<_> = jobs.iter().collect();
    parallel(&refs, |(name, rh, selected)| {
        let r = Climate::default();
        let mut t = r;
        t.advance(20., f64::from(*rh), 96.).unwrap();
        let mut p = r.probe_modes(RATE, &t, *selected, &[]).unwrap();
        octave(&mut p, &format!("reversal/{name}"), 84);
        eprintln!("{name}");
    });
}

fn register_sweep() {
    std::fs::create_dir_all("results/climate/register").unwrap();
    let mut jobs = Vec::new();
    for note in [60u8, 69, 71, 73, 84] {
        for (rh, mode) in [(50, 0), (30, 0), (70, 0), (70, 481), (70, 565)] {
            jobs.push((note, rh, mode));
        }
    }
    parallel(&jobs, |(note, rh, mode)| {
        let name = format!("register/{note}-{rh}-{mode}");
        let reference = Climate::default();
        let mut target = reference;
        target.advance(20., f64::from(rh), 96.).unwrap();
        let selected = Climate::PANEL_HZ.map(|hz| mode == 0 || hz == f64::from(mode));
        let mut p = reference.probe_modes(RATE, &target, selected, &[]).unwrap();
        octave(&mut p, &name, note);
        let mut tuned = reference
            .probe_modes(RATE, &target, selected, &[(note, [1.54; 2])])
            .unwrap();
        assert!(tuned.note_on(note, f64::from(87f32 / 127.)));
        write_take(&mut tuned, &name, "held", 800, |_, _| {});
        eprintln!("{name}");
    });
}

fn release_sweep() {
    std::fs::create_dir_all("results/climate/release").unwrap();
    let mut jobs = Vec::new();
    for rh in [50, 30, 70] {
        for (tag, lift, depth) in [
            ("short", 20, 0),
            ("dip", 275, 0),
            ("peak", 310, 0),
            ("shallow", 20, 12),
            ("half", 20, 64),
            ("pedal", 20, 127),
            ("repeat", 20, 0),
        ] {
            jobs.push((rh, tag, lift, depth));
        }
    }
    parallel(&jobs, |(rh, tag, lift, depth)| {
        let reference = Climate::default();
        let mut target = reference;
        target.advance(20., f64::from(rh), 96.).unwrap();
        let mut p = reference
            .probe_modes(RATE, &target, [true; 9], &[(72, [1.54; 2])])
            .unwrap();
        let force = f64::from(87f32 / 127.);
        assert!(p.note_on(72, force));
        write_take(&mut p, &format!("release/{rh}"), tag, 400, |p, i| {
            if i == lift {
                p.note_off(72);
            }
            if depth > 0 && i == 10 {
                p.damper(f64::from(depth) / 127.);
            }
            if depth > 0 && i == 310 {
                p.damper(0.);
            }
            if tag == "repeat" {
                if i == 32 {
                    assert!(p.note_on(72, force));
                }
                if i == 52 {
                    p.note_off(72);
                }
            }
        });
        eprintln!("release/{rh}-{tag}");
    });
}

fn pitch_sweep() {
    std::fs::create_dir_all("results/climate/pitch").unwrap();
    parallel(
        &[
            (440, 50),
            (442, 50),
            (440, 30),
            (442, 30),
            (440, 70),
            (442, 70),
        ],
        |(a4, rh)| {
            let r = Climate::default();
            let mut target = r;
            target.advance(20., f64::from(rh), 96.).unwrap();
            let name = format!("pitch/{a4}-{rh}");
            let mut p = r.probe_pitch(RATE, &target, a4, &[]).unwrap();
            record(&mut p, &name, "a4", 69, None, 400);
            if a4 == 442 {
                measure(&name, |overrides| {
                    r.probe_pitch(RATE, &target, a4, overrides).unwrap()
                });
            }
        },
    );
}

fn main() {
    std::fs::create_dir_all("results/climate").unwrap();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--validate"] {
        return transfer::validate();
    }
    if args == ["--strength"] {
        return transfer::strength();
    }
    if args == ["--loss"] {
        return transfer::loss();
    }
    if args == ["--paths"] {
        return transfer::run();
    }
    if args == ["--reversal"] {
        return reversal_sweep();
    }
    if args == ["--pitch"] {
        return pitch_sweep();
    }
    if args == ["--register"] {
        return register_sweep();
    }
    if args == ["--release"] {
        return release_sweep();
    }
    if args == ["--modes"] {
        return modes_sweep();
    }
    if args == ["--matched"] {
        return matched_sweep();
    }
    if args == ["--panel"] {
        return panel_sweep();
    }
    assert!(args.is_empty() || args == ["--controls"]);
    if !args.is_empty() {
        std::thread::scope(|s| {
            for (prefix, rh) in [("dry96", 30.), ("humid96", 70.)] {
                let r = Climate::default();
                let mut c = r;
                c.advance(20., rh, 96.).unwrap();
                s.spawn(move || controls(&format!("{prefix}-strings"), c, r));
                s.spawn(move || controls(&format!("{prefix}-panel"), r, c));
            }
        });
        return;
    }
    let mut states = std::fs::File::create("results/climate/state.csv").unwrap();
    writeln!(
        states,
        "name,air,rh,hours,wire,plate,board,mc,c4,a4,c5,panel565"
    )
    .unwrap();
    let mut jobs = Vec::new();
    for (name, air, rh, hours) in [
        ("ref", 20., 50., 0.),
        ("warm30", 28., 50., 0.5),
        ("warm24", 28., 50., 24.),
        ("cold30", 12., 50., 0.5),
        ("cold24", 12., 50., 24.),
        ("dry2", 20., 30., 2.),
        ("dry96", 20., 30., 96.),
        ("humid2", 20., 70., 2.),
        ("humid96", 20., 70., 96.),
        ("combined", 28., 70., 24.),
        ("returned", 20., 50., 2.),
    ] {
        let mut c = Climate::default();
        if name == "returned" {
            c.advance(28., 70., 24.).unwrap();
        }
        c.advance(air, rh, hours).unwrap();
        let [w, p, b] = c.temperatures();
        writeln!(
            states,
            "{name},{air},{rh},{hours},{w},{p},{b},{},{},{},{},{}",
            c.moisture_percent(),
            c.cents(60).unwrap(),
            c.cents(69).unwrap(),
            c.cents(72).unwrap(),
            565. * c.panel_frequency_ratio()
        )
        .unwrap();
        jobs.push((name, c));
    }
    parallel(&jobs, |(name, c)| render(name, c));
}

fn parallel<T: Copy + Sync>(jobs: &[T], run: impl Fn(T) + Sync) {
    let run = &run;
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4);
    std::thread::scope(|s| {
        for k in 0..workers {
            let batch = jobs.iter().skip(k).step_by(workers);
            s.spawn(move || {
                for &job in batch {
                    run(job);
                }
            });
        }
    });
}
