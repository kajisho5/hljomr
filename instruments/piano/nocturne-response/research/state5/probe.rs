//! Deep copies at target key-down. All diagnostics run in a standalone example.
use super::{Bank, K, Live, N, Radiation, dot};
use std::io::{BufWriter, Write};
use std::{fs::File, path::Path};
const FS: usize = 48000;
const OBS: usize = 576 + 9600;
type Output = BufWriter<File>;
fn out(path: &Path, f: &str) -> Output {
    BufWriter::new(File::create(path.join(f)).unwrap())
}
fn player() -> Live {
    let mut p = Live::new(FS as u32, 2., 1.).unwrap();
    p.bridge_response(true);
    assert!(p.prepare_profile(1761));
    p.reset();
    assert!(p.action(0., 0., 0.25));
    p
}
fn stereo(y: Radiation) -> [f32; 2] {
    [
        (y[0] + 0.68 * y[1] + 0.86 * y[2]) * 7.15,
        (0.68 * y[0] + y[1] + 0.86 * y[2]) * 7.15,
    ]
}
fn advance(p: &mut Live, n: usize) {
    let mut frame = [[0.; 3]; 32];
    for i in (0..n).step_by(32) {
        p.process(&mut frame[..32.min(n - i)])
    }
}
fn main_energy(b: &Bank, m: f64) -> f64 {
    (0..N)
        .map(|i| {
            let modal = if i == 0 || i == K {
                m / 3.
            } else if i == 1 || i == K + 1 {
                m / 2.
            } else {
                m
            };
            kinetic(b.x[i], b.delta[i], b.spring[i], modal)
        })
        .sum()
}
// x_n, delta_n = x_n - x_(n-1). Modified energy of the undamped difference step.
fn kinetic(x: f32, v: f32, g: f32, m: f64) -> f64 {
    let (a, d) = (f64::from(x), f64::from(v));
    0.5 * m * (d * d + f64::from(g) * a * (a - d)) * (FS * FS) as f64
}
fn energy(p: &Live, i: usize) -> [f64; 6] {
    let b = &p.banks[i];
    let m = p.piano.keys[i].string.mass;
    let e1 = main_energy(b, m);
    let e2 = kinetic(b.transverse[0], b.transverse[1], b.transverse_g, m);
    let e3 = kinetic(b.side.x[0], b.side.v[0], b.side.g[0], m * 1.013 / 3.);
    let e4 = p
        .piano
        .panel
        .iter()
        .chain(std::iter::once(&p.piano.floor))
        .map(|r| 0.5 * r.m * (r.v * r.v + r.w * r.w * r.x * (r.x - r.v * p.dt)))
        .sum();
    let e5 = p.board.iter().map(|r| kinetic(r.x, r.v, r.g, 1.)).sum();
    let e6 = (0..4)
        .map(|j| kinetic(b.course.x[j], b.course.v[j], b.course.g[j], 1.))
        .sum();
    [e1, e2, e3, e4, e5, e6]
}
fn clear(p: &mut Live, key: u8, branch: &str) {
    let i = usize::from(key - 21);
    let b = &mut p.banks[i];
    let k = &mut p.piano.keys[i];
    p.packed = false;
    match branch {
        "strings" => {
            b.x.fill(0.);
            b.delta.fill(0.);
            b.sync = true;
            b.previous = b.side.reaction();
        }
        "side" => {
            b.side.clear();
            b.previous = dot(&b.bridge, &b.x);
        }
        "transverse" => {
            b.transverse = [0.; 2];
        }
        "course" => b.course.clear(),
        "panel" => {
            for mode in &mut p.piano.panel {
                mode.clear();
            }
            p.piano.floor.clear();
        }
        "case" => {
            for r in &mut p.board {
                r.clear();
            }
        }
        "felt" => {
            b.compression = 0.;
        }
        "fast" => {
            b.last_hit = None;
            b.compression = 0.;
        }
        "lever" => {
            b.released = None;
            k.pos = 0.;
            k.speed = 0.;
            b.shank = [0.; 2];
        }
        "micro" => {
            b.last_gap = 0.;
            b.course.memory = 0.;
            b.shank = [0.; 2];
        }
        "predictor" => {
            b.skip_predictor = true;
        }
        "damper" => {
            k.env = if k.held || p.piano.pedal >= 0.87 {
                0.
            } else {
                1.
            };
            b.release = 1.;
        }
        _ => {}
    }
}
fn trace(p: &Live, key: u8, t: usize, w: &mut Output, label: &str) {
    let i = usize::from(key - 21);
    let (b, k) = (&p.banks[i], &p.piano.keys[i]);
    let m = k.string.mass;
    let write = |name: &str, x: f32, v: f32, g: f32, m: f64, w: &mut Output| {
        let omega = (f64::from(g).sqrt() / 2.).asin() * 2. * FS as f64;
        let u = (f64::from(v) - 0.5 * f64::from(g) * f64::from(x)) * FS as f64;
        let a = (-u).atan2(omega * f64::from(x));
        writeln!(
            w,
            "{label},{t},{name},{x},{u},{a},{},{}",
            kinetic(x, v, g, m),
            omega / std::f64::consts::TAU
        )
        .unwrap();
    };
    for j in [0, 1, 2, 3, 4, 5, K, K + 1] {
        let name = match j {
            0 => "H1a",
            1 => "H2a",
            2 => "H3",
            3 => "H4",
            4 => "H5",
            5 => "H6",
            K => "H1b",
            _ => "H2b",
        };
        let mass = match j {
            0 | K => m / 3.,
            1 | 15 => m / 2.,
            _ => m,
        };
        write(name, b.x[j], b.delta[j], b.spring[j], mass, w);
    }
    write(
        "H1c",
        b.side.x[0],
        b.side.v[0],
        b.side.g[0],
        1.013 * m / 3.,
        w,
    );
    write(
        "H3pol",
        b.transverse[0],
        b.transverse[1],
        b.transverse_g,
        m,
        w,
    );
}
fn vector_test(results: &Path) {
    let mut p = player();
    p.control(64, 127);
    advance(&mut p, 7200);
    // Enter the guarded free flight path only after every key is sounding.
    for key in 21..=108 {
        assert!(p.score_on(key, 64));
    }
    advance(&mut p, 2400);
    let mut diag = out(results, "vector.csv");
    writeln!(diag, "block,packed_calls,blocks,max_ch_delta,peak").unwrap();
    let mut scalar = p.clone();
    let mut reference = vec![[0.; 3]; 10240];
    for y in reference.chunks_mut(1) {
        scalar.process(y);
    }
    for size in [1, 17, 32, 64, 128, 256, 480] {
        let mut v = p.clone();
        let mut tested = vec![[0.; 3]; 10240];
        let mut packed = 0;
        let mut total = 0;
        for block in tested.chunks_mut(size) {
            v.process(block);
            packed += usize::from(v.packed);
            total += 1;
        }
        let peak = tested
            .iter()
            .flatten()
            .map(|v| v.abs())
            .fold(0f32, f32::max);
        let err = reference
            .iter()
            .flatten()
            .zip(tested.iter().flatten())
            .map(|(a, b)| (a - b).abs())
            .fold(0f32, f32::max);
        writeln!(diag, "{size},{packed},{total},{err},{peak}").unwrap();
    }
}
fn cycles(results: &Path) {
    let mut w = out(results, "cycle.csv");
    writeln!(w,"pedal,trial,hit,velocity,relative_level_db,error_vs_control_db,diff_from_prior_db,force_peak_N,work_J,compression_after").unwrap();
    let rmsdb = |v: f64, reference: f64| 10. * (v.max(1e-32) / reference).log10();
    let mag = |a: &Vec<[f32; 2]>| {
        a.iter()
            .flatten()
            .map(|v| f64::from(*v).powi(2))
            .sum::<f64>()
    };
    let diff = |a: &Vec<[f32; 2]>, b: &Vec<[f32; 2]>| {
        a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .map(|(x, y)| (f64::from(*x) - f64::from(*y)).powi(2))
            .sum::<f64>()
    };
    let i = 68 - 21;
    for pedal in [0, 127] {
        let mut common = player();
        common.control(64, pedal);
        advance(&mut common, 7200);
        let mut test = common.clone();
        let mut previous = [vec![], vec![]];
        let mut reference = 0.;
        for n in 1..=14 {
            let mut control = vec![];
            for (trial, p) in [&mut common, &mut test].into_iter().enumerate() {
                let v = if trial == 1 && n == 7 { 100 } else { 76 };
                assert!(p.score_on(68, v));
                let mut y = vec![[0.; 3]; 5760];
                for block in y.chunks_mut(32) {
                    p.process(block);
                }
                let a = y[576..5376].iter().copied().map(stereo).collect::<Vec<_>>();
                if trial == 0 {
                    control = a.clone();
                    if n == 1 {
                        reference = mag(&a);
                    }
                }
                let err = diff(&a, &control);
                let d = if n == 1 {
                    String::new()
                } else {
                    format!("{}", rmsdb(diff(&a, &previous[trial]), mag(&a)))
                };
                let b = &p.banks[i];
                writeln!(
                    w,
                    "{pedal},{trial},{n},{v},{},{},{d},{},{},{}",
                    rmsdb(mag(&a), reference),
                    if err == 0. {
                        String::new()
                    } else {
                        rmsdb(err, mag(&control)).to_string()
                    },
                    b.monitor_peak,
                    b.monitor_work,
                    b.compression
                )
                .unwrap();
                previous[trial] = a;
                p.score_release(68, 64);
                advance(p, 6240);
            }
        }
    }
}
fn execute(tmp: &Path, results: &Path) {
    vector_test(results);
    cycles(results);
    let mut levels = out(results, "branches.csv");
    let mut coords = out(results, "coordinates.csv");
    let mut contacts = out(results, "contact.csv");
    let mut state = out(results, "launch.csv");
    writeln!(levels,"case,branch,key,hammer_mass,hit,stiffness,peak_N,contact_us,contacts,work_J,baseEnergy_J,sideEnergy_J,polEnergy_J,plateEnergy_J,caseEnergy_proxy,courseEnergy_proxy,mainRemoved_J,sideRemoved_J,polRemoved_J,plateRemoved_J,caseRemoved_proxy,courseRemoved_proxy,peak_raw,peakclamps").unwrap();
    writeln!(coords, "case,sample,mode,x,u,phase_rad,energy_J,hz").unwrap();
    writeln!(contacts,"case,sample,active,gap_m,relative_m_s,hammer_m_s,force_N,force_peak_N,cumulative_contact_us,work_J,bridge_reaction,termination_x,bridge_signal,direct,panel,stage_l,stage_r").unwrap();
    writeln!(state,"case,key,prekey,prevel,vel,gap_ms,held_ms,pedal,env,compression_before,compression_effective,course_asleep,dragH1_per_s,dragH2_per_s,dragH3_per_s,padH1,reset_diff,partition_diff,packed_calls").unwrap();
    let settings = [
        ("short", 68, 68, 76, 76, 150, 120, 0),
        ("usual", 68, 68, 76, 76, 250, 120, 0),
        ("wide", 68, 68, 76, 76, 420, 120, 0),
        ("open", 68, 68, 76, 76, 250, 120, 127),
        ("half", 68, 68, 76, 76, 250, 120, 88),
        ("edge", 68, 68, 76, 76, 130, 120, 0),
        ("released", 68, 68, 76, 76, 123, 120, 0),
        ("octave", 68, 56, 76, 76, 250, 120, 127),
        ("contrast", 68, 68, 115, 38, 250, 120, 0),
        ("B4", 71, 71, 76, 76, 250, 120, 0),
        ("B4open", 71, 71, 76, 76, 250, 120, 127),
        ("long", 68, 68, 76, 76, 5500, 3500, 0),
    ];
    for (label, key, prekey, prevel, vel, gap, held, pedal) in settings {
        let i = usize::from(key - 21);
        let mut start = player();
        start.control(64, pedal);
        advance(&mut start, 7200);
        let mut played = start.clone();
        assert!(played.score_on(prekey, prevel));
        advance(&mut played, held * 48);
        played.score_release(prekey, 64);
        advance(&mut played, (gap - held) * 48);
        advance(&mut start, gap * 48);
        let b = &played.banks[i];
        let mut def = played.clone();
        def.reset();
        let mut blank = player();
        let testpair = |p: &mut Live| {
            assert!(p.score_on(key, vel));
            let mut a = vec![[0.; 3]; OBS];
            for chunk in a.chunks_mut(32) {
                p.process(chunk);
            }
            a
        };
        let delta = |a: &[Radiation], b: &[Radiation]| {
            a.iter()
                .flatten()
                .zip(b.iter().flatten())
                .map(|(x, y)| (x - y).abs())
                .fold(0f32, f32::max)
        };
        let reset = delta(&testpair(&mut def), &testpair(&mut blank));
        let mut test = played.clone();
        let out32 = testpair(&mut test);
        let mut test = played.clone();
        assert!(test.score_on(key, vel));
        let mut out1 = vec![[0.; 3]; OBS];
        let mut count = 0;
        for chunk in out1.chunks_mut(1) {
            test.process(chunk);
        }
        let mut check = played.clone();
        assert!(check.score_on(key, vel));
        for _ in 0..OBS / 32 {
            check.process(&mut [[0.; 3]; 32]);
            count += usize::from(check.packed);
        }
        writeln!(state,"{label},{key},{prekey},{prevel},{vel},{gap},{held},{pedal},{},{},{},{},{},{},{},{},{reset},{},{count}",played.piano.keys[i].env,b.compression,b.compression*(-(gap as f64)/580.).exp(),b.course.silent,b.drag[0]*24000.,b.drag[1]*24000.,b.drag[2]*24000.,b.pad[0]*24000.,delta(&out1,&out32)).unwrap();
        for branch in [
            "both",
            "first",
            "only",
            "silent",
            "freeLift",
            "lift",
            "strings",
            "side",
            "transverse",
            "course",
            "panel",
            "case",
            "felt",
            "fast",
            "predictor",
            "lever",
            "micro",
            "damper",
        ] {
            let mut p = if matches!(branch, "only" | "silent" | "freeLift") {
                start.clone()
            } else {
                played.clone()
            };
            let e = energy(&p, i);
            clear(&mut p, key, branch);
            let post = energy(&p, i);
            let mut hit = 0.;
            let mut stiff = 0.;
            if matches!(branch, "freeLift" | "lift") {
                // Silent key lift. No hammer or pickup change.
                p.piano.keys[i].held = true;
                p.piano.keys[i].cut_until = 0;
                p.banks[i].release = 1.;
            } else if !matches!(branch, "first" | "silent") {
                if !matches!(branch, "only" | "both") {
                    let mut q = p.clone();
                    let mut ctl = vec![[0.; 3]; OBS];
                    for frame in ctl.chunks_mut(1) {
                        q.process(frame);
                    }
                    let mut raw = Vec::with_capacity(OBS * 8);
                    for frame in ctl {
                        for v in stereo(frame) {
                            raw.extend(v.to_le_bytes());
                        }
                    }
                    std::fs::write(tmp.join(format!("{label}_{branch}_omit.raw")), raw).unwrap();
                }
                assert!(p.score_on(key, vel));
                let s = p.piano.keys[i].stroke.unwrap();
                hit = s.hit;
                stiff = s.stiffness;
            }
            // The counters refer exclusively to the current strike.
            if hit == 0. {
                let b = &mut p.banks[i];
                b.monitor_peak = 0.;
                b.monitor_work = 0.;
                b.contact_time = 0.;
                b.course.touches = 0;
            }
            let mut peak = 0f32;
            let mut limit = 0;
            let mut bytes = Vec::with_capacity(8 * OBS);
            for t in 0..OBS {
                let mut a = [[0.; 3]; 1];
                p.process(&mut a);
                if branch == "both" {
                    assert_eq!(a[0], out1[t]);
                }
                let y = stereo(a[0]);
                for v in y {
                    assert!(v.is_finite());
                    peak = peak.max(v.abs());
                    limit += usize::from(v.abs() >= 0.95);
                    bytes.extend(v.to_le_bytes());
                }
                if branch == "both" {
                    if matches!(
                        t,
                        0 | 575
                            | 576
                            | 580
                            | 583
                            | 590
                            | 600
                            | 610
                            | 622
                            | 647
                            | 675
                            | 696
                            | 728
                            | 890
                            | 1000
                            | 1152
                            | 1536
                            | 2976
                            | 5376
                            | 10175
                    ) {
                        trace(&p, key, t, &mut coords, label);
                    }
                    if (576..1152).contains(&t) {
                        let (b, k) = (&p.banks[i], &p.piano.keys[i]);
                        writeln!(
                            contacts,
                            "{label},{t},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                            k.stroke.is_some(),
                            b.last_gap,
                            b.monitor_relative,
                            k.speed,
                            b.monitor_force,
                            b.monitor_peak,
                            b.contact_time * 1e6,
                            b.monitor_work,
                            b.monitor_reaction,
                            b.monitor_position,
                            b.monitor_bridge,
                            b.monitor_direct,
                            p.last_paths[3][2],
                            y[0],
                            y[1]
                        )
                        .unwrap();
                    }
                }
            }
            let b = &p.banks[i];
            write!(
                levels,
                "{label},{branch},{key},{},{hit},{stiff},{},{},{},{}",
                p.piano.keys[i].hammer_mass,
                b.monitor_peak,
                b.contact_time * 1e6,
                b.course.touches,
                b.monitor_work
            )
            .unwrap();
            for a in [0, 2, 1, 3, 4, 5] {
                write!(levels, ",{}", e[a]).unwrap();
            }
            for a in [0, 2, 1, 3, 4, 5] {
                write!(levels, ",{}", e[a] - post[a]).unwrap();
            }
            writeln!(levels, ",{peak},{limit}").unwrap();
            std::fs::write(tmp.join(format!("{label}_{branch}.raw")), bytes).unwrap();
        }
        levels.flush().unwrap();
        println!("Done {label}");
    }
}
pub fn run() {
    let a = std::env::args().collect::<Vec<_>>();
    execute(Path::new(&a[1]), Path::new(&a[2]));
}
