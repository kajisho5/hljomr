//! EXP526–650 and 676–700. Stream short diagnostic frames on stdout.
use nocturne_physics::live::{Live, Scale, horizon};
use std::{
    io::{self, Write},
    time::Instant,
};

fn piano() -> Live {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    assert!(p.registers(7) && p.study(511) && p.horizon(horizon::ALL, 36, true));
    assert!(p.resonance(1048575) && p.treble(15) && p.grand(1048575));
    assert!(p.concert(2097151) && p.radiation(255) && p.action(0., 0.15, 0.25));
    assert!(p.voicing(63) && p.afterglow(255) && p.projection(255));
    p
}

fn main() {
    let group: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let f = |n: usize| n as f64 - 2.;
    if group == 551 {
        writeln!(
            out,
            "id,core,wrap,key,length,diameter,outer,pitch,tension,rigidity,strings"
        )
        .unwrap();
    }
    for i in 0..5 {
        for j in 0..5 {
            let id = group + i * 5 + j;
            if group == 551 {
                let (x, y) = (1. + f(i) * 0.02, 1. + f(j) * 0.04);
                for k in 21..=108 {
                    let g = Scale::gauge_probe(k, x, y);
                    assert!(g.tension > 0. && g.rigidity > 0.);
                    writeln!(
                        out,
                        "{id},{x:.2},{y:.2},{k},{:.6},{:.7},{:.7},{:.7},{:.3},{:.9},{}",
                        g.length, g.core, g.outer, g.pitch, g.tension, g.rigidity, g.strings
                    )
                    .unwrap();
                }
                continue;
            }
            let keys: &[u8] = match group {
                526 if i == 1 => &[[28, 40, 60, 86, 105][j], [50, 54, 58, 64, 67][j]],
                526 => &[[28, 40, 60, 86, 105][j]],
                576 => &[23, 29, 34, 40, 46],
                601 => &[40, 54, 67, 80, 93, 105],
                626 => &[29, 45, 54, 69, 86],
                676 => &[34, 60, 86, 105],
                _ => panic!("unknown matrix"),
            };
            for &k in keys {
                let mut p = piano();
                let (x, y) = match group {
                    526 => {
                        match i {
                            0 => assert!(p.voicing(62)),
                            1 => assert!(p.afterglow(247)),
                            2 => assert!(p.horizon(horizon::ALL, 0, true)),
                            3 => assert!(p.resonance(1023)),
                            _ => assert!(p.projection(0)),
                        }
                        (i as f64, k as f64)
                    }
                    576 => (0.2 + 0.2 * i as f64, j as f64 * 0.9),
                    601 => (0.004 * f(i), 1. + 0.20 * f(j)),
                    626 => (0.02 * f(i), 1. + 0.12 * f(j)),
                    _ => (i as f64 / 4., j as f64 / 4.),
                };
                match group {
                    576 => p.reduction_probe(1, x, y),
                    601 => p.reduction_probe(2, x, y),
                    626 => p.reduction_probe(4, x, y),
                    676 => assert!(p.hall(x as f32, 16., 0.35, y as f32)),
                    _ => {}
                }
                let v = if group == 526 && i == 1 { 38 } else { 115 };
                let n = if group == 676 { 30208 } else { 9984 };
                let mut a = vec![[0.; 3]; n];
                let start = Instant::now();
                p.note_on(k, v);
                for block in a.chunks_mut(128) {
                    p.process(block);
                }
                let ms = start.elapsed().as_secs_f64() * 1e3;
                let h = p.observe(k);
                eprintln!(
                    "{id},{x:.4},{y:.4},{k},{v},{ms:.3},{:.5},{:.6},{}",
                    h[5],
                    h[4],
                    p.contacts(k)
                );
                for y in a {
                    let v = y[0] + y[1] + y[2];
                    assert!(v.is_finite());
                    out.write_all(&v.to_le_bytes()).unwrap();
                }
            }
        }
    }
}
