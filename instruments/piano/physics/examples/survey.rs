//! Numerical experiments with the same Live engine as the audition room.
use nocturne_physics::live::{Live, Scale};
fn db(e: f64, n: usize) -> f64 {
    10. * (e.max(1e-32) / n as f64).log10()
}
fn main() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    p.registers(7);
    p.study(511);
    if std::env::args().nth(1).as_deref() == Some("bridge") {
        println!("key,kg,height_m,span_m,bass_dBFS,long_dBFS");
        for key in [33, 45, 46] {
            for (kg, height, span) in [
                (0.8, 0.035, 0.055),
                (1., 0.035, 0.055),
                (0.8, 0.04, 0.055),
                (0.8, 0.035, 0.065),
            ] {
                p.reset();
                p.bass_bridge_trial(kg, height, span);
                p.note_on(key, 87);
                let mut e = [0.; 2];
                for _ in 0..24000 {
                    p.process(&mut [[0.; 3]]);
                    for (x, v) in e.iter_mut().zip(p.bridge_outputs()) {
                        *x += f64::from(v).powi(2);
                    }
                }
                println!(
                    "{key},{kg},{height},{span},{:.3},{:.3}",
                    db(e[0], 24000),
                    db(e[1], 24000)
                );
            }
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("links") {
        println!("source,target,omit,rms_h1_dB_re_m_s");
        for (key, target, partial) in [
            (48, 60, 1),
            (48, 67, 2),
            (60, 79, 2),
            (72, 91, 2),
            (45, 57, 1),
            (46, 58, 1),
            (58, 70, 1),
            (59, 71, 1),
        ] {
            for omit in ["none", "partial", "panel"] {
                let mut q = Live::new(48000, 2., 1.).unwrap();
                q.registers(7);
                q.study(511);
                if omit == "partial" {
                    q.omit_link(key, partial);
                }
                if omit == "panel" {
                    q.omit_panel(if key < 48 { 5 } else { 2 });
                }
                q.note_on(target, 0);
                q.note_on(key, 100);
                let mut e = 0.;
                for _ in 0..24000 {
                    q.process(&mut [[0.; 3]]);
                    e += q.observe(target)[0].powi(2);
                }
                println!("{key},{target},{omit},{:.3}", db(e, 24000));
            }
        }
        return;
    }
    let tail = std::env::args().nth(1).as_deref() == Some("tail");
    if tail {
        println!("midi,end_ms,mix_dBFS,pair_mean_dB,pair_difference_dB,H2_dB,H3_dB,bridge_dB");
    } else {
        println!(
            "midi,velocity,length_mm,core_mm,outer_mm,layers,pitch_mm,tension_N,B,stretch_cent,point_mm,width_mm,hammer_g,contact_ms,exit_m_s,attack_dBFS,early_dBFS,body_dBFS,tail_dBFS,board_early_dBFS,first_valley_ms,recovery_dB"
        );
    }
    for key in 21..=108 {
        if tail && ![21, 33, 60, 72, 96].contains(&key) {
            continue;
        }
        for velocity in if tail { &[87][..] } else { &[40, 87, 120][..] } {
            p.reset();
            p.note_on(key, *velocity);
            let mut energy = [0.; 5];
            let mut len = [0; 5];
            let mut blocks = vec![];
            let mut m = [0.; 6];
            let mut contact = [0.; 8];
            let total = if tail { 500000 / 4800 * 4800 } else { 115200 };
            let latency = p.latency();
            for i in 0..total + latency {
                let mut frame = [[0.; 3]];
                p.process(&mut frame);
                if i < latency {
                    continue;
                }
                let j = i - latency;
                let y = frame[0].iter().sum::<f32>() as f64;
                assert!(y.is_finite() && y.abs() < 1.);
                let slot = match j {
                    0..1440 => 0,
                    1440..12000 => 1,
                    12000..96000 => 2,
                    _ => 3,
                };
                energy[slot] += y * y;
                len[slot] += 1;
                if slot == 1 {
                    energy[4] += f64::from(frame[0][2]).powi(2);
                    len[4] += 1;
                }
                if j == 1440 {
                    contact = p.observe(key);
                }
                m[0] += y * y;
                if tail {
                    for (a, b) in m[1..].iter_mut().zip(p.observe(key)) {
                        *a += b * b;
                    }
                }
                if (j + 1) % 2400 == 0 {
                    blocks.push(db(m[0], 2400));
                    if tail {
                        print!("{key},{}", (j + 1) / 48);
                        for x in m {
                            print!(",{:.3}", db(x, 2400));
                        }
                        println!();
                    }
                    m = [0.; 6];
                }
            }
            if tail {
                continue;
            }
            let g = Scale::model(key);
            print!("{key},{velocity}");
            for value in [
                g.length * 1000.,
                g.core * 1000.,
                g.outer * 1000.,
                g.layers.into(),
                g.pitch * 1000.,
                g.tension,
                g.rigidity,
                1200. * Scale::stretch(key).log2(),
                g.location * g.length * 1000.,
                g.width * 1000.,
                contact[7],
                contact[5],
                contact[6],
            ] {
                print!(",{value:.7}");
            }
            for (x, n) in energy.into_iter().zip(len) {
                print!(",{:.3}", db(x, n));
            }
            let valley = (4..blocks.len() - 2).find(|&i| {
                blocks[i - 1] > blocks[i] && blocks[i + 1..].iter().any(|v| *v > blocks[i] + 1.)
            });
            if let Some(i) = valley {
                println!(
                    ",{},{:.3}",
                    i * 50 + 25,
                    blocks[i + 1..]
                        .iter()
                        .copied()
                        .fold(f64::NEG_INFINITY, f64::max)
                        - blocks[i]
                );
            } else {
                println!(",,");
            }
        }
    }
}
