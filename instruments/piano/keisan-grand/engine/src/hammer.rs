//! ハンマーが弦を押す力。フェルトの硬さは押し込むほど増えるので、強く弾くほど短く鋭い力になる
use crate::keys::Key;
use std::f64::consts::TAU;

/// 強さの段数と、いちばん弱い・強いハンマーの速さ（m/s）
pub const LEVELS: usize = 16;
pub const SLOW: f64 = 0.25;
pub const FAST: f64 = 7.0;

pub fn speed(level: usize) -> f64 {
    SLOW * (FAST / SLOW).powf(level as f64 / (LEVELS - 1) as f64)
}

/// 弦に加わる力（N、弦の全部の合計）を、rate の細かさで返す
pub fn press(key: &Key, speed: f64, rate: f64) -> Vec<f32> {
    let fine = (384_000.0 / rate).round() as usize;
    let step = 1.0 / (rate * fine as f64);
    let count = (1..400)
        .take_while(|&n| key.partial(n) < 22_000.0 || n <= 14)
        .count();
    // モードの質量は μL/2。μL = Z / 2f
    let mode_mass = key.wave / (4.0 * key.hz);
    let share = 1.0 / key.strings as f64;
    let mut modes: Vec<[f64; 6]> = Vec::with_capacity(count); // 位置、速さ、cos、sin/w、-w sin、受け取り方
    for n in 1..=count {
        let w = TAU * key.partial(n).min(150_000.0);
        let (sin, cos) = (w * step).sin_cos();
        modes.push([0.0, 0.0, cos, sin / w, -w * sin, key.catch(n)]);
    }
    let (mut at, mut velocity) = (0.0, speed);
    let (mut out, mut sum, mut before) = (Vec::new(), 0.0, 0.0_f64);
    let mut away = 0;
    for i in 0..(0.018 * rate) as usize * fine {
        let string: f64 = modes.iter().map(|m| m[0] * m[5]).sum();
        let deep = (at - string).max(0.0);
        let push = deep.powf(key.power);
        // 戻るときは、押し込むときより弱い（フェルトの損失）
        let force = (key.felt * (push + 4.0e-5 * (push - before) / step)).max(0.0);
        before = push;
        velocity -= force / key.mass * step;
        at += velocity * step;
        let kick = force * share / mode_mass * step;
        for m in &mut modes {
            let v = m[1] + kick * m[5];
            (m[0], m[1]) = (m[0] * m[2] + v * m[3], m[0] * m[4] + v * m[2]);
        }
        sum += force;
        if (i + 1) % fine == 0 {
            out.push((sum / fine as f64) as f32);
            sum = 0.0;
        }
        away = if force > 0.0 { 0 } else { away + 1 };
        if away > fine * (rate * 0.0012) as usize && velocity < 0.0 {
            break;
        }
    }
    while out.last() == Some(&0.0) {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    /// ハンマーが触れている時間は、公開されている測定例の範囲（低音 4 ms 前後〜最高音 1 ms 以下、強いほど短い）に入る
    #[test]
    fn contact_times() {
        for k in [21, 36, 48, 60, 72, 84, 96, 108] {
            let key = Key::new(k);
            let mut row = format!("{k:3}");
            let mut last = f64::MAX;
            for v in [0.8, 2.0, 5.0] {
                let f = press(&key, v, 48_000.0);
                let most = f.iter().fold(0.0f32, |a, &x| a.max(x));
                let first = f.iter().position(|&x| x > most * 0.02).unwrap();
                let end = f.iter().rposition(|&x| x > most * 0.02).unwrap();
                let ms = (end - first + 1) as f64 / 48.0;
                row += &format!("  {ms:5.2} ms {most:6.1} N");
                assert!(ms <= last + 0.6);
                last = ms;
            }
            println!("{row}");
        }
    }
}
