//! Arguments: key, velocity, internal Hz, seconds, model.
//! stdout: headerless little-endian f32 L, R, contact force, string velocity.
//! stderr: one comma-separated mechanics and energy record.
use chamber_reference::{Piano, Trial};
use std::io::{BufWriter, Write};
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let (k, v, sr, t) = (
        a[1].parse().unwrap(),
        a[2].parse().unwrap(),
        a[3].parse::<u32>().unwrap(),
        a[4].parse::<f64>().unwrap(),
    );
    let trial = match a[5].as_str() {
        "initial" => Trial::Initial,
        "dense" => Trial::Dense,
        "slow" => Trial::ReducedLoss,
        "full" => Trial::Full,
        "lossless" => Trial::Lossless,
        "locked" => Trial::NoSpread,
        "vertical" => Trial::Vertical,
        "light" => Trial::LightBoard,
        "softer" => Trial::Softer,
        _ => panic!("bad trial"),
    };
    let mut p = Piano::new(k, v, sr, trial);
    let mut trace = a
        .get(6)
        .map(|path| chamber_reference::trace::Trace::new(path));
    let mut sink = BufWriter::with_capacity(1 << 18, std::io::stdout().lock());
    let mut last = p.e0;
    let mut increase = 0.0_f64;
    for i in 0..(t * f64::from(sr)).round() as usize {
        let o = p.step();
        if let Some(trace) = &mut trace {
            trace.observe(&p, i + 1, sr as usize);
        }
        if i < sr as usize / 100 || i % 64 == 0 {
            let stored = p.audit().iter().sum::<f64>();
            increase = increase.max((stored - last) / p.e0);
            last = stored;
            assert!(stored.is_finite() && p.worst < 1e-7);
        }
        for x in [o.l, o.r, o.f, o.direct] {
            sink.write_all(&(x as f32).to_le_bytes()).unwrap();
        }
    }
    if let Some(trace) = trace {
        trace.finish();
    }
    let e = p.audit();
    assert!(p.worst < 1e-7 && increase < 1e-7 && p.gain < 1e-7);
    eprintln!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        p.size().0,
        p.size().1,
        p.f0,
        p.rigidity,
        p.e0,
        p.contact * 1e3,
        p.peak_force,
        p.rebound(),
        p.worst,
        p.gain,
        increase,
        p.max_cross,
        e[0],
        e[2],
        e[3],
        e[4],
        p.loss[0],
        p.loss[1],
        p.loss[2]
    );
}
