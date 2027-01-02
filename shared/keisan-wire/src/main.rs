//! クラヴィコード、クラヴィネット、エレキギター、エレキベースの試作。録音は使わない
#[path = "../../keisan-pluck/src/body.rs"]
#[allow(dead_code)]
mod body;
mod engine;
mod levels;
mod makes;
#[path = "../../keisan-pluck/src/string.rs"]
#[allow(dead_code)]
mod string;
#[cfg(test)]
mod tests;
use engine::Player;

const RATE: usize = 48_000;
const FORCES: [f32; 3] = [0.24, 0.6, 0.94];

fn play(p: &mut Player, samples: usize, out: &mut Vec<f32>) {
    let mut left = samples;
    while left > 0 {
        let n = left.min(32);
        let mut y = [[0.0; 32]; 2];
        p.next(n, &mut y);
        (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
        left -= n;
    }
}
/// 鳴り始めから 0.4 秒の大きさ dB。約 150 Hz より低い音は小さく数える
fn loud(x: &[f32]) -> f32 {
    let (mut sum, mut low) = (0.0f64, [0.0f32; 2]);
    for (i, x) in x.iter().take(2 * RATE * 2 / 5).enumerate() {
        low[i % 2] += 0.0194 * (x - low[i % 2]);
        sum += f64::from(x - low[i % 2]).powi(2);
    }
    10.0 * (sum.max(1.0e-30) as f32).log10()
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let word = |i: usize| a.get(i).map_or("", String::as_str);
    if word(0) == "list" {
        makes::ALL
            .iter()
            .for_each(|m| println!("{} {} {}", m.name, m.keys.0, m.keys.1));
        return;
    }
    let Some(make) = makes::ALL.iter().find(|m| m.name == word(0)) else {
        eprintln!(
            "usage: keisan-wire list | NAME levels | NAME scan OUT.f32 [--flat] | NAME pulse KEY STRENGTH | NAME SCORE OUT.wav [--room 0..1]"
        );
        std::process::exit(2);
    };
    let mut p = Player::new(*make, RATE as f64);
    p.even = !a.iter().any(|x| x == "--flat");
    match word(1) {
        "levels" => {
            (p.even, p.clean, p.room) = (false, true, 0.0);
            let all: Vec<f32> = p
                .keys()
                .map(|key| {
                    p.reset();
                    p.on(key, 0.6);
                    let mut x = Vec::new();
                    play(&mut p, RATE / 2, &mut x);
                    loud(&x)
                })
                .collect();
            let rows: Vec<String> = all
                .iter()
                .map(|x| format!("{:.0}", 10.0 * (26.0 - x)))
                .collect();
            println!(
                "    (\"{}\", {}, &[{}]),",
                make.name,
                make.keys.0,
                rows.join(", ")
            );
        }
        "pulse" => {
            // 鳴り始めから 0.1 秒後の 3 周期
            p.room = 0.0;
            let (key, mut x) = (word(2).parse::<u8>().unwrap(), Vec::new());
            p.on(key, word(3).parse().unwrap());
            play(&mut p, RATE / 5, &mut x);
            let long = 3.0 * RATE as f32 / (440.0 * ((f32::from(key) - 69.0) / 12.0).exp2());
            (0..long as usize).for_each(|i| {
                println!(
                    "{:.4},{:.5}",
                    i as f32 * 1000.0 / RATE as f32,
                    x[2 * (RATE / 10 + i)]
                )
            });
        }
        "scan" => {
            p.room = 0.0;
            let mut x = Vec::new();
            for key in p.keys() {
                for force in FORCES {
                    p.reset();
                    p.on(key, force);
                    play(&mut p, RATE, &mut x);
                }
            }
            std::fs::write(
                word(2),
                x.iter()
                    .step_by(2)
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<u8>>(),
            )
            .unwrap();
        }
        score => {
            if let Some(i) = a.iter().position(|x| x == "--room") {
                p.room = a[i + 1].parse().unwrap();
            }
            let text = std::fs::read_to_string(score).expect("score");
            let (mut x, start) = (Vec::new(), std::time::Instant::now());
            let mut rows: Vec<(usize, Vec<&str>)> = text
                .lines()
                .map(|l| l.split_whitespace().collect::<Vec<&str>>())
                .filter(|w| !w.is_empty())
                .map(|w| ((w[0].parse::<f64>().unwrap() * RATE as f64) as usize, w))
                .collect();
            rows.sort_by_key(|r| r.0); // 同じ時刻では、書かれた順
            for (at, w) in rows {
                let wait = at.saturating_sub(x.len() / 2);
                play(&mut p, wait, &mut x);
                let value = |i: usize| w[i].parse::<f32>().unwrap();
                match w[1] {
                    "on" => p.on(value(2) as u8, value(3) / 127.0),
                    "off" => p.off(value(2) as u8),
                    "bend" => p.bend = value(2),
                    _ => {}
                }
            }
            let peak = x.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak.is_finite() && peak > 0.0);
            println!(
                "{}\tpeak {peak:.4}\tload {:.0} %",
                make.name,
                start.elapsed().as_secs_f64() / (x.len() as f64 / 2.0 / RATE as f64) * 100.0
            );
            let data: Vec<u8> = x
                .iter()
                .flat_map(|x| (x * 0.5 / peak).to_le_bytes())
                .collect();
            let mut w = b"RIFF".to_vec();
            w.extend((36 + data.len() as u32).to_le_bytes());
            w.extend(b"WAVEfmt \x10\0\0\0\x03\0\x02\0");
            w.extend([48_000u32, 384_000].iter().flat_map(|x| x.to_le_bytes()));
            w.extend(b"\x08\0\x20\0data");
            w.extend((data.len() as u32).to_le_bytes());
            w.extend(data);
            std::fs::write(word(2), w).unwrap();
        }
    }
}
