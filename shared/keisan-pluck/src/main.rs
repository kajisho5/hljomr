//! keisan-pluck 楽器 演奏データ 出力.wav [--room 0〜2] [--hands 0] / 楽器 scan 出力.f32 低い鍵 高い鍵 強さ / list
//! 出力の最大値は 0.5 にそろえる
mod body;
mod engine;
mod even;
mod makes;
mod string;
#[cfg(test)]
mod tests;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "list" {
        makes::ALL.iter().for_each(|m| println!("{}", m.name));
        return;
    }
    let m = *makes::ALL
        .iter()
        .find(|m| m.name == a[1])
        .expect("その楽器はありません");
    let rate = 48_000.0;
    let mut p = engine::Player::new(m, rate);
    p.hands = !a.windows(2).any(|w| w == ["--hands", "0"]);
    if a[2] == "scan" {
        // 鍵を 1 つずつ。1 秒ぶんを続けて書く
        let (low, high, force): (u8, u8, f32) = (
            a[4].parse().unwrap(),
            a[5].parse().unwrap(),
            a[6].parse().unwrap(),
        );
        let mut all = Vec::new();
        for k in low..=high {
            p.reset();
            p.room = 0.0;
            p.on(k, force);
            for _ in 0..1500 {
                let mut y = [[0.0; 32]; 2];
                p.next(32, &mut y);
                all.extend((0..32).map(|i| y[0][i] + y[1][i]));
            }
        }
        std::fs::write(
            &a[3],
            all.iter()
                .flat_map(|x: &f32| x.to_le_bytes())
                .collect::<Vec<u8>>(),
        )
        .unwrap();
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
            "bend" => p.bend = v(1),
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
