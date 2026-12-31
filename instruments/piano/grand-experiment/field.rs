//! Offline, shared instrument. Every active hammer and every passive wire
//! sees velocities from the same panel. No per-note output normalization.
use crate::{
    Axial,
    action::Action,
    board::{
        Board,
        ports::{P, Plate, Ports, Tap},
    },
    hammer::Hammer,
    wire::{Return, Wire, count, pitch},
};
use std::{
    f64::consts::TAU,
    fs::File,
    io::{BufWriter, Write},
};

struct Key {
    notch: crate::notch::Notch,
    k: u8,
    action: Action,
    h: Hammer,
    w: Vec<Wire>,
    taps: Vec<Tap>,
    axial: Axial,
    off: u32,
    last: u32,
    first: u32,
    power: f64,
    brake: f64,
    catch: Option<(u32, f64)>,
    path: crate::return_path::ReturnPath,
    strain: f64,
    lever: f64,
    speed: f64,
}
struct Event {
    time: u32,
    k: u8,
    vel: u8,
    gate: u32,
}
fn pattern(name: &str, k: u8) -> (Vec<Event>, u32, u8, u32) {
    let mut notes = vec![];
    let mut push = |time, k, vel, gate| notes.push(Event { time, k, vel, gate });
    let (len, pedal, end) = match name {
        "Stress" => {
            for i in 0..96 {
                push(
                    150 + i * 127,
                    k,
                    [38, 115, 76, 76][i as usize % 4],
                    [54, 98, 65][i as usize % 3],
                );
            }
            (14000, 127, 12500)
        }
        "Solo" => {
            push(150, k, 76, 120);
            (4000, 127, 3220)
        }
        "R107" | "R159" | "R197" | "R232" | "R233" | "R234" | "R250" | "R251" | "R252" | "R311"
        | "Two232" | "Two233" | "Two234" | "Two251" => {
            // EXP-PNO-1862: truncate only the event list, never the pedal or tail.
            let gap: u32 = name[name.len() - 3..].parse().unwrap();
            let hits = if name.starts_with("Two") { 2 } else { 9 };
            for i in 0..hits {
                push(150 + gap * i, k, 76, 120);
            }
            (4000, 127, 3220)
        }
        "Repeat" => {
            for i in 0..9 {
                push(150 + 251 * i, k, 76, 120);
            }
            (4000, 127, 3220)
        }
        "Scatter" => {
            for t in [150, 401, 649, 912, 1148, 1414, 1671, 1920, 2155] {
                push(t, k, 76, 120);
            }
            (6000, 0, 0)
        }
        "Touch" => {
            for (i, v) in [115, 38, 38, 38, 76, 115, 38, 38, 38]
                .into_iter()
                .enumerate()
            {
                push(150 + 330 * i as u32, k, v, 120);
            }
            (4000, 64, 3220)
        }
        "Chord" => {
            for (key, v) in [(48, 76), (55, 68), (60, 65), (64, 70), (67, 76)] {
                push(150, key, v, 700);
            }
            push(1140, 68, 76, 460);
            (6000, 127, 3700)
        }
        "Open" | "Lift" => {
            push(150, k, 76, 350);
            (6000, if name == "Open" { 127 } else { 0 }, 3700)
        }
        _ => {
            push(150, k, name.parse().unwrap(), 5000);
            (6000, 0, 0)
        }
    };
    (notes, len, pedal, end)
}
#[test]
fn two_strikes_keep_pedal_and_timing() {
    for gap in [232, 233, 234, 251] {
        let (short, a, b, c) = pattern(&format!("Two{gap}"), 67);
        let (long, d, e, f) = pattern(&format!("R{gap}"), 67);
        assert_eq!((a, b, c), (d, e, f));
        assert_eq!((short.len(), long.len()), (2, 9));
        for (x, y) in short.iter().zip(long) {
            assert_eq!((x.k, x.time, x.vel, x.gate), (y.k, y.time, y.vel, y.gate));
        }
    }
}
pub fn run(a: &[String]) {
    let rate: u32 = a[2].parse().unwrap();
    let sr = rate as f64;
    let key: u8 = a[3].parse().unwrap();
    assert!([48000, 96000, 192000].contains(&rate) && (33..=84).contains(&key));
    let (events, length, mut pedal, release) = pattern(&a[4], key);
    let has = |s: &str| a[5].split('+').any(|x| x == s);
    let option = |s: &str, default: f64| {
        a[5].split('+')
            .find_map(|x| x.strip_prefix(s))
            .map_or(default, |x| x.parse().unwrap())
    };
    // EXP-PNO-1863. Identical deterministic prefixes, with a fork
    // before finger excitation. State deletion is a diagnostic only.
    let probe = has("probe");
    let n = option("strikes=", 9.);
    assert!(n.fract() == 0.);
    let n = n as usize;
    let decouple = option("zeroReturn=", 0.);
    assert!([0., 2., 3.].contains(&decouple));
    let decouple = decouple as usize;
    let reach = option("reach=", 1.);
    // Diagnostic injection in mm, second strike only.
    let shift = option("shift2=", 0.);
    assert!((-1.2..=0.25).contains(&shift) && (probe || shift == 0.));
    let memory = has("pad");
    let travel = has("travel");
    let compliance = option("padSec=", 0.0007);
    let partial = option("partial=", 0.);
    let free = option("unload=", 0.22);
    assert!(
        (0.0..=0.002).contains(&compliance)
            && (0.0..=1.).contains(&partial)
            && (0.02..=0.60).contains(&free)
    );
    assert!(!memory || (!has("held") && !has("reverse") && option("check=", 0.) > 0.));
    let loaded = (-1. / (sr * 0.34)).exp();
    let unloaded = (-1. / (sr * free)).exp();
    let mut events = events;
    if has("gates") {
        assert!(probe && events.len() == 9);
        let cc = option("cc64=", 127.);
        assert!(cc.fract() == 0. && (0.0..=127.).contains(&cc));
        pedal = cc as u8;
        let gap = events[1].time - events[0].time;
        for (i, event) in events.iter_mut().enumerate() {
            let h = option(if i == 0 { "gate1=" } else { "gate2=" }, 120.);
            assert!(h.fract() == 0. && h >= 32. && h < gap as f64);
            event.gate = h as u32;
            let intensity = option("midiVel=", 76.);
            assert!(intensity.fract() == 0. && (1.0..=127.).contains(&intensity));
            event.vel = intensity as u8;
        }
    }
    let mut forces = (probe && has("forces")).then(|| {
        BufWriter::new(File::create(std::path::Path::new(&a[1]).with_extension("forces")).unwrap())
    });
    let mut fork = u32::MAX;
    let mut length = length;
    assert!((-1.0..=1.).contains(&reach));
    let reverse = has("reverse");
    let held = has("held");
    assert!(!held || (!reverse && option("check=", 0.) > 0.));
    if probe {
        assert!(a[4].starts_with('R') && events.len() == 9 && (1..=9).contains(&n));
        fork = (events[2].time - 8) * (rate / 1000);
        if has("short") {
            length = events[2].time + 115;
        }
        events.truncate(n);
    } else {
        assert!(
            n == 9
                && decouple == 0
                && !has("short")
                && !has("restWire")
                && !has("restBoard")
                && !has("restFelt")
                && !has("forces")
        );
    }
    let mass = option("mass=", 1.);
    let pos = option("pos=", 0.126);
    // Additional obliquity per string (fraction of speaking length).
    // Wire::axis already adds 0.0015 per string.
    let skew = option("skew=", 0.);
    assert!(skew.abs() <= 0.01);
    let spread = option("spread=", 1.);
    let speed = option("velocity=", 1.);
    let loss = option("loss=", 0.28);
    let lever = option("lever=", 0.065);
    let carry = option("carry=", 0.);
    assert!((0.0..=1.).contains(&carry));
    let check = option("check=", 0.);
    assert!((0.0..=1.).contains(&check));
    let damping = option("damper=", 34.);
    let strength = option("support=", 0.4);
    let width = option("width=", 1.);
    let sym = option("sym=", 0.68);
    let recovery = option("recovery=", 0.);
    // Separate the velocity term without changing the height limiter.
    let return_speed = if has("noVelocity") { 0. } else { recovery };
    let stiffness = option("pivot=", 6.);
    let viscous = option("drag=", 18.);
    if check != 0. {
        // A bounded offline experiment, not a live control. This checks
        // the free return integrator only, not the externally driven loop.
        assert!(check <= 0.18 && (0.0..=2.5).contains(&recovery));
        assert!(
            stiffness > 0.
                && viscous > 0.
                && (TAU * stiffness / sr).powi(2) + 2. * viscous / sr < 4.
        );
    } else {
        assert!(carry == 0.);
    }
    let maxwell = has("maxwell");
    assert!(!maxwell || (!memory && !held && check > 0. && recovery > 0.));
    let mx = crate::return_path::Maxwell::new(
        sr,
        TAU * stiffness,
        viscous,
        option("tau=", 0.012),
        option("ratio=", 0.65),
    );
    let gain = option("deflection=", 1.);
    assert!((0.0..=3.).contains(&gain));
    let slope = option("curve=", 0.);
    let fixed = has("point");
    let single = has("dry");
    let axial = !has("noaxial");
    let touch = option("touch=", 1.);
    let exponent = option("pedal=", 1.45);
    assert!((0.0..=1.).contains(&touch) && exponent > 0.);
    let finger = !has("nofinger");
    let shear = option("shear=", damping);
    let seating = option("close=", 0.009);
    let frame = option("frame=", 0.0);
    assert!(frame >= 0. && shear >= 0. && damping >= 0. && seating > 0. && loss >= 0. && mass > 0.);

    let contrast = option("rigidity=", 0.);
    let arm = option("arm=", 0.);
    let flat = option("flat=", 1.);
    let extra = option("curveLoss=", 0.);
    let curve_loss = |k| extra * 415. / pitch(k);
    let mut z = [[0.; P]; P];
    let mut keys = Vec::new();
    let mut passive = vec![];
    for k in 21..=108 {
        if events.iter().any(|x| x.k == k) {
            let mut w = vec![];
            let mut taps = vec![];
            for i in 0..count(k) {
                let offset = skew * (i as f64 - 0.5 * (count(k) - 1) as f64);
                let mut v = Wire::geometry(sr, k, i, false, true, pos + offset, spread, contrast);
                v.steel();
                v.stretch(sr, option("strain=", 0.));
                v.material(flat, curve_loss(k));
                if has("matched") {
                    v.rate_fir(sr);
                }
                let tap = Tap::at(k as f64 + if fixed { 0. } else { (i as f64 - 1.) * 0.22 });

                if arm != 0. {
                    tap.roll().load(&mut z, v.z);
                }
                w.push(v);
                taps.push(tap);
                if k >= 48 && !has("noduplex") {
                    let mut r = Return::duplex(sr, k, i);
                    if has("matched") {
                        r.rate_fir(sr);
                    }
                    tap.load(&mut z, r.z());
                    passive.push((r, tap));
                }
            }
            let mut h = Hammer::new(sr, k, a[6].parse().unwrap());
            h.crown = !has("round");
            h.blend = option("blend=", 0.);
            assert!((0.0..=1.0).contains(&h.blend));
            h.set_mass_ratio(mass);
            h.shank(
                option("rod=", 0.),
                option("rodHz=", 264.),
                option("rodLoss=", 13.),
            );
            h.memory(option("felt=", 0.));
            let axial = Axial::new(sr, &w[0]);
            let mu =
                [option("sum=", 0.), option("tilt=", 0.), option("bend=", 0.)].map(|x| x * 1e-6);
            let notch = crate::notch::Notch::new(
                sr,
                w.len(),
                w[0].z,
                mu,
                option("knee=", 0.),
                option("resQ=", 0.),
            );
            notch.load(&taps, w[0].z, &mut z);
            let mut action = Action::new(sr, k);
            action.case(k, option("case=", 0.), option("caseLoss=", 1.));
            keys.push(Key {
                notch,
                k,
                action,
                h,
                w,
                taps,
                axial,
                off: 0,
                last: 0,
                first: 0,
                power: 0.,
                brake: if pedal > 0 { 0. } else { 1. },
                catch: None,
                path: Default::default(),
                strain: 0.,
                lever: 0.,
                speed: 0.,
            });
        } else if !single {
            for i in 0..count(k) {
                let mut r = if has("matched") {
                    let mut r = if contrast == 0. {
                        Return::matched(sr, k, i, pos, spread)
                    } else {
                        Return::geometry(sr, k, i, pos, spread, contrast)
                    };
                    r.set_damping(damping);
                    r.material(flat, curve_loss(k));
                    r.rate_fir(sr);
                    r
                } else {
                    Return::unison(sr, k, i, key)
                };
                if !fixed {
                    r.set_ratio(sym);
                }
                let tap = Tap::at(k as f64);
                tap.load(&mut z, r.z());
                passive.push((r, tap));
            }
        }
    }
    // Parallel loss to the rim. Each dashpot removes frame*v_i^2 watts.
    for (i, row) in z.iter_mut().take(crate::board::ports::NODES).enumerate() {
        row[i] += frame;
    }
    let base = Board::plate(sr, key, !has("open"), false, has("dense"));
    let option_slip = option("seat=", 0.) * 1e-6;
    let mut surface = Plate::new(
        base,
        z,
        fixed,
        strength,
        width,
        option_slip,
        arm,
        option("direction=", 0.8760580505981934),
        crate::board::ports::Footprint {
            local: option("local=", 0.),
            angle: option("oblique=", 0.),
        },
        has("basis").then(|| {
            assert!(has("dense") && arm != 0.);
            std::fs::read(&a[7]).unwrap()
        }),
    );
    let stem = std::path::Path::new(&a[1]);
    let mut log = if has("dump") {
        surface.dump(BufWriter::new(
            File::create(stem.with_extension("plate")).unwrap(),
        ));
        Some(BufWriter::new(
            File::create(stem.with_extension("ports")).unwrap(),
        ))
    } else {
        None
    };
    let stages = has("stages");
    if stages {
        assert!(a[4].parse::<u8>().is_ok() && keys.len() == 1 && has("trace") && has("dump"));
        let end = option("endMs=", 480.);
        assert!(end.fract() == 0. && (300.0..=1800.).contains(&end));
        length = end as u32;
    }
    let mut audit = if has("trace") {
        Some(BufWriter::new(
            File::create(stem.with_extension("trace")).unwrap(),
        ))
    } else {
        None
    };
    let mut ledger =
        has("ledger").then(|| BufWriter::new(File::create(stem.with_extension("flow")).unwrap()));
    let mut out = BufWriter::new(File::create(stem).unwrap());
    let mut path = vec![0.; (0.85 * sr / 343.).round() as usize];
    // Open-loop diagnostic. External forces replace the complete hammer,
    // while both string polarizations, damper, action and plate keep state.
    let forced = has("forced").then(|| {
        assert!(probe && !has("basis") && keys.len() == 1 && keys[0].w.len() == 3);
        let raw = std::fs::read(&a[7]).unwrap();
        assert_eq!(raw.len(), length as usize * (rate / 1000) as usize * 24);
        raw.chunks_exact(8)
            .map(|b| {
                let f = f64::from_le_bytes(b.try_into().unwrap());
                assert!(f.is_finite() && f >= 0.);
                f
            })
            .collect::<Vec<_>>()
    });
    let mut first = 0;
    let mut contact = 0;
    let ms = rate / 1000;
    let mut bank = if pedal > 0 { 0. } else { 1. };
    let mut peak = 0.0_f64;
    let mut e = 0.;
    let scale = 1. - (-1. / (seating * sr)).exp();
    let slow = 1. - (-1. / (0.015 * sr)).exp();
    for t in 0..ms * length {
        if t == fork {
            if has("restBoard") {
                surface.diagnostic_rest();
            }
            for v in &mut keys {
                if has("restWire") {
                    for s in &mut v.w {
                        s.diagnostic_rest();
                    }
                }
                if has("restFelt") {
                    v.h.forget_imprint();
                }
            }
        }
        let cc = if t < ms * release {
            pedal as f64 / 127.
        } else {
            0.
        };
        let target = (1. - cc).powf(exponent);
        bank += (target - bank) * scale;
        while first < events.len() && t == (events[first].time - 8) * ms {
            let ev = &events[first];
            if finger {
                keys.iter_mut()
                    .find(|x| x.k == ev.k)
                    .unwrap()
                    .action
                    .finger((touch * f64::from(ev.vel)).round() as u8);
            }
            first += 1;
        }
        while contact < events.len() && t == events[contact].time * ms {
            let ev = &events[contact];
            let v = keys.iter_mut().find(|x| x.k == ev.k).unwrap();
            assert!(!v.h.active);
            if contact + 1 == decouple {
                v.path.launch();
                v.strain = 0.;
                v.lever = 0.;
                v.speed = 0.;
            }
            v.h.start(ev.vel, false);
            v.h.v *= speed * (ev.vel as f64 / 76.).powf(slope);
            // Incomplete key return changes effective release height. Smooth
            // travel bound in the recovery trial, no per-hit detuning.
            v.h.y += reach
                * if recovery > 0. {
                    let displacement = if maxwell { -gain * v.strain } else { v.lever };
                    0.0011 * (displacement / 0.0011).tanh()
                } else {
                    v.lever.clamp(-0.00065, 0.00065)
                };
            if recovery > 0. {
                v.h.v = (v.h.v + return_speed * v.speed).max(0.12);
            }
            if memory {
                v.h.y -= v.path.project(t, sr, partial);
            }
            v.path.launch();
            if contact == 1 && shift != 0. {
                v.h.y += shift * 0.001;
            }
            if probe {
                let mut incident = 0.;
                for s in &v.w {
                    incident += s.incident();
                }
                println!(
                    "state {} {} {} {} {}",
                    contact + 1,
                    t.saturating_sub(v.off),
                    v.brake,
                    incident / v.w.len() as f64,
                    v.h.y
                );
                println!(
                    "launch {} {} {} {} {}",
                    contact + 1,
                    v.h.y,
                    v.h.v,
                    v.lever,
                    v.speed
                );
                for (i, s) in v.w.iter().enumerate() {
                    let [a, b] = s.energy(sr);
                    println!(
                        "wire {} {} {} {} {} {}",
                        contact + 1,
                        i,
                        s.q,
                        s.incident(),
                        a,
                        b
                    );
                }
            }
            v.catch = None;
            // Retained motion of the support at escapement. This
            // fraction scales amplitude, not energy. Launch is driven.
            v.strain *= carry;
            v.lever *= carry;
            v.speed *= carry;
            v.action.down(ev.vel);
            v.off = t + ms * ev.gate;
            v.last = t;
            v.first = 0;
            contact += 1;
        }
        let mut drive: Ports = [0.; P];
        let mut direct = 0.;
        let mut bed = 0.;
        let mut hammer = 0.;
        let mut active = 0.;
        let mut string = 0.;
        for v in &mut keys {
            if t == v.off && t > 0 {
                v.action.up();
                v.path.release(t);
                if held {
                    // At key release let the compressed support relax.
                    v.speed = -check * v.h.v.abs();
                } else if check == 0. {
                    v.speed = -lever * v.h.v;
                }
            }
            if let Some((due, speed)) = v.catch {
                if t >= due {
                    if memory {
                        v.path.catch(speed, compliance);
                    } else {
                        v.speed += speed;
                    }
                    v.catch = None;
                }
            }
            if memory {
                v.path.relax(loaded, unloaded);
            } else if maxwell {
                mx.step(&mut v.lever, &mut v.speed, &mut v.strain, t >= v.off);
            } else if t >= v.off || check != 0. {
                v.speed -= ((TAU * stiffness).powi(2) * v.lever + viscous * v.speed) / sr;
                v.lever += v.speed / sr;
            }
            if t >= v.off {
                let aim = if travel && v.off > 0 {
                    let position = v.path.travel(t, sr);
                    target * ((position - 0.30) / 0.70).clamp(0., 1.)
                } else {
                    target
                };
                v.brake += (aim - v.brake) * scale;
            } else {
                v.brake = 0.;
            }
            let was_active = v.h.active;
            let force = if let Some(seq) = &forced {
                v.h.active = false;
                let i = 3 * t as usize;
                for (s, &f) in v.w.iter_mut().zip(&seq[i..i + 3]) {
                    s.hit = f;
                }
                seq[i..i + 3].iter().sum()
            } else {
                v.h.step(&mut v.w)
            };
            // Before any wave advance. F is current, incident does not include F.
            if let Some(file) = &mut forces {
                for s in &v.w {
                    for x in [s.hit, s.incident(), s.z] {
                        file.write_all(&x.to_le_bytes()).unwrap();
                    }
                }
            }
            if !held && check != 0. && was_active && !v.h.active {
                // Ballistic return from the end of free contact to the
                // backcheck. Reduced lever mode receives an impulse at
                // capture, even while the key is still held.
                let d = (0.014 + v.h.y).max(0.);
                let u = (v.h.v.powi(2) + 2. * 9.81 * d).sqrt();
                let delay = 2. * d / (u - v.h.v);
                v.catch = Some((
                    t + (sr * delay).round().max(1.) as u32,
                    if memory {
                        u
                    } else if reverse {
                        -check * u
                    } else {
                        check * u
                    },
                ));
            }
            if force > 0. && v.first == 0 {
                v.first = t - v.last;
            }
            if forced.is_none() && v.last > 0 && t == v.last + 25 * ms {
                assert!(v.first > 0 && v.h.work.is_finite());
                println!(
                    "hit {} {} {:.6} {:.6} {:.9}",
                    v.k, v.first, v.h.peak, v.h.duration, v.h.work
                );
            }
            hammer += force;
            string += v.w[v.w.len() / 2].arriving();
            let [b, y] = v.action.step(force, v.brake);
            bed += b;
            direct += y;
            let u = std::array::from_fn(|i| v.w.get(i).map_or(0., Wire::arriving));
            let f = v.notch.drive(u);
            for ((s, tap), q) in v.w.iter().zip(&v.taps).zip(f) {
                active += 2. * s.z * s.arriving();
                tap.add(&mut drive, s.z * q);
                if arm != 0. {
                    tap.roll().add(&mut drive, 2. * s.z * s.side());
                }
            }
            if axial {
                v.taps[0].add(&mut drive, v.axial.step(&v.w));
            }
        }
        let direct_force = drive[..crate::board::ports::NODES].iter().sum::<f64>();
        for (r, tap) in &passive {
            tap.add(&mut drive, r.drive());
        }
        let j = t as usize % path.len();
        let direct = std::mem::replace(&mut path[j], direct);
        let (velocity, p) = surface.step(drive, bed);
        if let Some(audit) = &mut audit {
            // Total felt N; centre wire arrival m/s; active, sympathetic and
            // reaction forces N; bridge m/s at first wire; bed N and direct Pa.
            for x in [
                hammer,
                string,
                active,
                drive[..crate::board::ports::NODES].iter().sum::<f64>() - direct_force,
                surface.force[..crate::board::ports::NODES].iter().sum(),
                keys[0].taps[0].read(&velocity),
                bed,
                direct,
            ] {
                audit.write_all(&(x as f32).to_le_bytes()).unwrap();
            }
            if stages {
                let k = &keys[0];
                let normal = std::array::from_fn(|i| {
                    velocity[i]
                        - if i < crate::board::ports::NODES {
                            option_slip * surface.force[i]
                        } else {
                            0.
                        }
                });
                let mut sample = [0.; 8];
                sample[0] = k.taps[0].read(&normal);
                sample[1] = k.taps[0].roll().read(&velocity);
                for (j, s) in k.w.iter().enumerate() {
                    sample[2 + j] = s.hit;
                    sample[5 + j] = s.incident() + s.hit / (2. * s.z);
                }
                for x in sample {
                    audit.write_all(&(x as f32).to_le_bytes()).unwrap();
                }
            }
        }
        for v in &mut keys {
            let sq = v.w.iter().map(|s| s.arriving().powi(2)).sum::<f64>() / v.w.len() as f64;
            v.power += (sq - v.power) * slow;
            let factor = ((-damping * v.brake - loss * v.power) / pitch(v.k)).exp();
            let u = std::array::from_fn(|i| v.w.get(i).map_or(0., Wire::arriving));
            let base = std::array::from_fn(|i| v.taps.get(i).map_or(0., |tap| tap.read(&velocity)));
            let (w, heat) = v.notch.step(u, base);
            if let Some(file) = &mut ledger {
                if v.k == key {
                    let z = v.w[0].z;
                    let mut row = [0.; 13];
                    for (i, s) in v.w.iter().enumerate() {
                        row[i] = u[i];
                        let [a, b] = s.axes();
                        row[3 + i] = a;
                        row[6 + i] = b;
                        row[9] += s.hit * (s.incident() + s.hit / (2. * z));
                        row[10] += z * (2. * u[i] - w[i]) * base[i];
                        let r = v.taps[i].roll().read(&velocity);
                        row[10] += z * (2. * s.side() - r) * r;
                    }
                    row[11] = z * heat;
                    row[12] = z * v.notch.storage() / sr;
                    for x in row {
                        file.write_all(&(x as f32).to_le_bytes()).unwrap();
                    }
                }
            }
            for ((s, tap), wi) in v.w.iter_mut().zip(&v.taps).zip(w) {
                s.felt(v.brake, sr, true);
                let lateral = ((-shear * v.brake - loss * v.power) / pitch(v.k)).exp();
                s.terminate(sr, wi, tap.roll().read(&velocity), factor, lateral);
            }
            if let Some(file) = &mut ledger {
                if v.k == key && (t + 1) % ms == 0 {
                    let mut e = [0., 0.];
                    for s in &v.w {
                        let ab = s.energy(sr);
                        e[0] += ab[0];
                        e[1] += ab[1];
                    }
                    for x in e {
                        file.write_all(&x.to_le_bytes()).unwrap();
                    }
                }
            }
        }
        for (r, tap) in &mut passive {
            r.step(
                tap.read(&velocity),
                if r.key == 0 || r.key >= 89 { 0. } else { bank },
            );
        }
        if let Some(log) = &mut log {
            for sample in surface
                .force
                .into_iter()
                .take(surface.channels)
                .chain([bed, direct])
            {
                log.write_all(&(sample as f32).to_le_bytes()).unwrap();
            }
        }
        for a in p {
            let sample = a + direct;
            assert!(sample.is_finite() && sample.abs() < 1e4);
            peak = peak.max(sample.abs());
            e += sample * sample / sr;
            out.write_all(&(sample as f32).to_le_bytes()).unwrap();
        }
    }
    println!("total {} {peak:.8} {e:.9}", passive.len());
}
