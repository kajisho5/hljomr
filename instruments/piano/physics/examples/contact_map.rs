//! EXP66. Count distinct positive-compression intervals within each stroke.
use nocturne_physics::live::{Live, horizon::ALL};
fn main() {
    let mut p = Live::new(48000, 2., 1.).unwrap();
    p.registers(7);
    p.study(511);
    p.horizon(ALL, 36, false);
    let mut buf = vec![[0.; 3]; 1280];
    println!("midi,velocity,pass,contacts,contact_ms,exit_m_s");
    for key in 21..=108 {
        for v in [20, 57, 87, 104, 127] {
            p.reset();
            for pass in 1..=2 {
                p.note_on(key, v);
                p.process(&mut buf);
                let y = p.observe(key);
                println!(
                    "{key},{v},{pass},{},{:.5},{:.6}",
                    p.contacts(key),
                    y[5],
                    y[6]
                );
                p.release(key, 70);
                p.process(&mut buf[..180]);
            }
        }
    }
}
