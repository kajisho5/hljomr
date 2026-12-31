// Probe the unloaded board at three work-conjugate inputs, one impulse each.
fn impulse(mut r: Rig, count: usize, out: &mut impl Write) {
    for i in 0..3 {
        for (m, _) in &mut r.board {
            m.v = 0.;
            m.q = 0.;
        }
        let mut heat = 0.;
        let mut work = 0.;
        let mut err = 0_f64;
        for sample in 0..count {
            let force = if sample == 0 { 1. } else { 0. };
            let mut dx = [0.; 3];
            for (m, g) in &mut r.board {
                m.free();
                heat += m.finish(g[i] * force);
                inc(&mut dx, *g, m.dx);
            }
            dx[0] += if i == 0 {
                r.resistance * force * r.dt
            } else {
                0.
            };
            heat += r.resistance * force * force * r.dt * if i == 0 { 1. } else { 0. };
            work += force * dx[i];
            for x in dx {
                out.write_all(&(x / r.dt).to_le_bytes()).unwrap();
            }
            if sample % 32 == 0 || sample + 1 == count {
                let stored = r.board.iter().map(|(m, _)| m.energy(0.)).sum::<f64>();
                err = err.max((stored + heat - work).abs() / work.max(1e-30));
            }
        }
        eprintln!("{i},{work},{heat},{err}");
        assert!(err < 1e-8);
    }
}
fn same(r: &Rig, t: &Rig) {
    assert_eq!(r.bridge, t.bridge);
    assert_eq!(r.transfer, t.transfer);
    assert_eq!(r.audit(), t.audit());
    let check = |x: &Mode, y: &Mode| assert_eq!((x.q, x.v), (y.q, y.v));
    for ((x, _), (y, _)) in r.board.iter().zip(&t.board) {
        check(x, y);
    }
    for (s, b) in r.strings.iter().zip(&t.strings) {
        assert_eq!((s.heat, s.export, s.drive), (b.heat, b.export, b.drive));
        for (x, y) in s.modes.iter().zip(&b.modes) {
            check(x, y);
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let sr: usize = args[2].parse().unwrap();
    let n: usize = args[3].parse().unwrap();
    let mut r = Rig::new(args[1].parse().unwrap(), sr as u32, &args[4]);
    let mut out = BufWriter::new(std::io::stdout().lock());
    if args.len() > 5 {
        return impulse(r, n, &mut out);
    }
    let mut info = BufWriter::new(std::io::stderr().lock());
    let pulse = args[4].contains("pulse");
    let pol = if args[4].contains("two") || args[4].contains("sym") {
        2
    } else {
        1
    };
    for s in &mut r.strings {
        s.drive = s.modes.iter().map(|m| m.energy(0.)).sum();
    }
    let input = r.audit().0;
    let mut prior = input;
    let (mut defect, mut growth, mut exchange, mut passive) = (0_f64, 0_f64, 0_f64, 0_f64);
    let mut shadow = None;
    let mut checks = 0;
    let split = sr / 80;
    let mut last = 0;
    for step in 0..n {
        if step == split && !pulse {
            assert!(r.compress().iter().all(|x| *x < 0.) && r.vh < 0.);
            shadow = Some(r.clone());
        }
        let old = r.bridge;
        let y = r.advance(step < split && !pulse);
        if r.force.iter().any(|x| *x > 0.) {
            last = step + 1;
        }
        if let Some(ref mut t) = shadow {
            assert_eq!(y, t.advance(true));
            same(&r, t);
            checks += 1;
            if checks == sr / 200 {
                shadow = None;
            }
        }
        for x in [y[0], y[1], (r.bridge[0] - old[0]) / r.dt] {
            out.write_all(&(x as f32).to_le_bytes()).unwrap();
        }
        let j = step + 1;
        let sample = j % (sr / 10) == 0;
        if j % 8 == 0 || j < sr / 40 || sample || j == n {
            let (e, h, d, p) = r.audit();
            assert!(e.is_finite() && h.is_finite() && d.is_finite());
            defect = defect.max(((e + h - input) / input).abs());
            growth = growth.max((e - prior) / input);
            exchange = exchange.max(d / input);
            passive = passive.max(p / input);
            prior = e;
            if sample {
                for (id, s) in r.strings.iter().enumerate() {
                    let b = dot(r.bridge, s.arm);
                    let total = s.modes.iter().map(|m| m.energy(b)).sum::<f64>();
                    writeln!(
                        info,
                        "B,{j},{},{},{},{},{},{}",
                        id / pol,
                        id % pol,
                        total,
                        s.heat,
                        s.drive,
                        s.export
                    )
                    .unwrap();
                }
                for h in 0..6 {
                    let (mut energy, mut magnitude, mut re, mut im) = (0., 0., 0., 0.);
                    let mut common = [0_f64; 2];
                    let mut count = 0.;
                    let mut main = 0.;
                    for (id, s) in r.strings.iter().enumerate() {
                        if id / pol >= 3 {
                            continue;
                        }
                        let m = s.modes[h];
                        let b = dot(r.bridge, s.arm);
                        let x = m.q - m.port * b / m.k;
                        let z = m.v * (m.m / m.k).sqrt();
                        energy += m.energy(b);
                        if id % pol == 0 {
                            main += m.energy(b);
                            magnitude += m.port.abs() * x.hypot(z);
                            re += m.port * x;
                            im += m.port * z;
                            common[0] += x * m.k.sqrt();
                            common[1] += z * m.k.sqrt();
                            count += 1.;
                        }
                    }
                    let in_phase = 0.5 * (common[0].powi(2) + common[1].powi(2)) / count;
                    writeln!(
                        info,
                        "H,{j},{},{energy},{main},{in_phase},{re},{im},{magnitude}",
                        h + 1
                    )
                    .unwrap();
                }
            }
        }
    }
    assert!(defect < 1e-8 && growth < 1e-8 && exchange < 1e-8);
    writeln!(
        info,
        "M,{input},{defect},{growth},{exchange},{passive},{},{},{last},{checks},{},{},{},{},{},{}",
        r.peak,
        r.contact,
        r.loss,
        r.board_heat,
        r.transfer[0],
        r.transfer[1],
        r.transfer[2],
        r.board.len()
    )
    .unwrap();
}
