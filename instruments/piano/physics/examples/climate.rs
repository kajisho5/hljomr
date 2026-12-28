//! EXP-PNO-20 and 21. Run from instruments/piano. No wall clock or random offsets.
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
    let file = |suffix: &str| {
        BufWriter::new(
            std::fs::File::create(format!("results/climate/{name}-{suffix}.f32")).unwrap(),
        )
    };
    let mut out = file(tag);
    let mut motion = (tag == "open").then(|| file("motion"));
    let mut frames = [[0.; 8]; 480];
    for i in 0..blocks {
        if key == 60 && i == 20 {
            p.note_off(60);
        }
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

fn main() {
    std::fs::create_dir_all("results/climate").unwrap();
    let args: Vec<_> = std::env::args().skip(1).collect();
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
