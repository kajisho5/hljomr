//! keisan-strike 楽器 演奏データ 出力.wav [--room 0〜2] / 楽器 show 鍵 / 楽器 levels / 楽器 force 鍵 強さ / 楽器 scan 出力.f32 [--flat] / list
//! scan は、全部の鍵を 3 つの強さで 1 秒ずつ、部屋の響きなしで書く。--flat は音量の直しなし
//! 出力の最大値は 0.5 にそろえる
mod build;
mod engine;
mod levels;
mod makes;
mod modes;
#[cfg(test)]
mod tests;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "list" {
        makes::ALL
            .iter()
            .for_each(|m| println!("{} {} {}", m.name, m.keys.0, m.keys.1));
        return;
    }
    let m = *makes::ALL
        .iter()
        .find(|m| m.name == a[1])
        .expect("その楽器はありません");
    let rate = 48_000.0;
    if a[2] == "show" {
        let key: u8 = a[3].parse().unwrap();
        let p = engine::Player::new(
            engine::Make {
                keys: (key, key),
                ..m
            },
            rate,
        );
        for m in p.modes(key).iter().take(24) {
            println!(
                "{:8.1} Hz  T60 {:6.2} s  叩く所 {:+.2}  耳 {:+.5} {:+.5}",
                m.w / std::f64::consts::TAU,
                6.9 / m.fall,
                m.push,
                m.out[0],
                m.out[1]
            );
        }
        println!("揺れ {} 個", p.modes(key).len());
        return;
    }
    let mut p = engine::Player::new(m, rate);
    if a[2] == "force" {
        // ばちが面を押す力 N を、1 サンプルごとに書く
        let (key, force) = (a[3].parse().unwrap(), a[4].parse::<f32>().unwrap());
        p.on(key, force);
        for i in 0..480 {
            let mut out = [[0.0; 32]; 2];
            p.next(1, &mut out);
            println!("{:.5},{:.3}", i as f64 / rate, p.force(key));
        }
        return;
    }
    if a[2] == "scan" {
        (p.level, p.room) = (!a.iter().any(|w| w == "--flat"), 0.0);
        let mut all = Vec::new();
        for key in m.keys.0..=m.keys.1 {
            for force in [0.24, 0.6, 0.94] {
                p.reset();
                p.on(key, force);
                for _ in 0..1500 {
                    let mut y = [[0.0; 32]; 2];
                    p.next(32, &mut y);
                    (0..32)
                        .for_each(|i| all.extend([y[0][i].to_le_bytes(), y[1][i].to_le_bytes()]));
                }
            }
        }
        std::fs::write(&a[3], all.concat()).unwrap();
        return;
    }
    if a[2] == "levels" {
        // 出だし 0.4 秒の大きさ。低すぎる音は耳に届きにくいので、150 Hz より下を弱めて測る
        p.level = false;
        p.room = 0.0;
        let mut loud = |key: u8, force: f32, range: Option<f32>| {
            p.range = range;
            p.reset();
            p.on(key, force);
            let (mut sum, mut low) = (0.0f64, [0.0f32; 2]);
            for _ in 0..600 {
                let mut out = [[0.0; 32]; 2];
                p.next(32, &mut out);
                for c in 0..2 {
                    for x in out[c] {
                        low[c] += 0.0194 * (x - low[c]);
                        sum += f64::from(x - low[c]).powi(2);
                    }
                }
            }
            10.0 * (sum / 19200.0 + 1.0e-20).log10()
        };
        let keys: Vec<u8> = (m.keys.0..=m.keys.1).collect();
        // 弱く（0.24）と強く（0.94）の差が 22 dB になる速さの幅を、5 つの鍵の平均で探す
        let (mut a, mut b) = (1.2f32.ln(), 2000.0f32.ln());
        for _ in 0..11 {
            let c = 0.5 * (a + b);
            let wide = (0..5)
                .map(|i| keys[i * (keys.len() - 1) / 4])
                .map(|k| loud(k, 0.94, Some(c.exp())) - loud(k, 0.24, Some(c.exp())))
                .sum::<f64>()
                / 5.0;
            if wide < 22.0 { a = c } else { b = c }
        }
        let range = (0.5 * (a + b)).exp();
        let all: Vec<f64> = keys.iter().map(|&k| loud(k, 0.6, None)).collect();
        let row: Vec<String> = all
            .iter()
            .map(|l| format!("{:.0}", 10.0 * (-22.0 - l)))
            .collect();
        println!(
            "    (\"{}\", {}, {range:.1}, &[{}]),",
            m.name,
            m.keys.0,
            row.join(", ")
        );
        let wide = all.iter().copied().fold(f64::MIN, f64::max)
            - all.iter().copied().fold(f64::MAX, f64::min);
        let (low, high) = (m.hit.speed.0, m.hit.speed.1);
        let middle = low * (high / low).powf(0.6);
        eprintln!(
            "{:22} 速さ {:.2}〜{:.1} m/s  鍵の幅 {wide:5.1} dB",
            m.name,
            middle * range.powf(-0.6),
            middle * range.powf(0.4)
        );
        return;
    }
    if let Some(i) = a.iter().position(|x| x == "--room") {
        p.room = a[i + 1].parse().unwrap();
    }
    let mut ev: Vec<(usize, Vec<String>)> = std::fs::read_to_string(&a[2])
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let w: Vec<String> = l.split_whitespace().map(String::from).collect();
            (
                (w[0].parse::<f64>().unwrap() * rate) as usize,
                w[1..].to_vec(),
            )
        })
        .collect();
    ev.sort_by_key(|e| e.0);
    let (mut out, mut at, start) = (Vec::<f32>::new(), 0, std::time::Instant::now());
    for (time, w) in ev {
        while at < time {
            let n = (time - at).min(32);
            let mut y = [[0.0; 32]; 2];
            p.next(n, &mut y);
            (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
            at += n;
        }
        let v = |i: usize| w[i].parse::<f32>().unwrap();
        match w[0].as_str() {
            "on" => p.on(v(1) as u8, v(2) / 127.0),
            "off" => p.off(v(1) as u8),
            _ => {}
        }
    }
    let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    println!(
        "{}\tpeak {peak:.5}\tload {:.0} %",
        m.name,
        start.elapsed().as_secs_f64() / (at as f64 / rate) * 100.0
    );
    assert!(peak.is_finite() && peak > 0.0);
    let gain = 0.5 / peak;
    let b: Vec<u8> = out.iter().flat_map(|x| (x * gain).to_le_bytes()).collect();
    let mut w = b"RIFF".to_vec();
    w.extend((36 + b.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([3u16, 2].iter().flat_map(|x| x.to_le_bytes()));
    w.extend([48_000u32, 384_000].iter().flat_map(|x| x.to_le_bytes()));
    w.extend([8u16, 32].iter().flat_map(|x| x.to_le_bytes()));
    w.extend(b"data");
    w.extend((b.len() as u32).to_le_bytes());
    w.extend(b);
    std::fs::write(&a[3], w).unwrap();
}
