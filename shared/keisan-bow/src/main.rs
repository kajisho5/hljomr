//! keisan-bow 楽器 演奏データ 出力.wav [--room 0〜2] [--hands 0] / 楽器 scan 出力.f32 低い鍵 高い鍵 強さ / 楽器 slips 低い鍵 高い鍵 間隔 / list
//! どれも最後に「press1=0.42」のように書くと、その楽器の値を変えられる
//! 出力の最大値は 0.5 にそろえる
mod body;
mod engine;
mod even;
mod makes;
mod string;
#[cfg(test)]
mod tests;
/// 「名前=値」で、弾き方の値を変える
fn change(m: &mut engine::Make, word: &str) {
    let Some((name, value)) = word.split_once('=') else {
        return;
    };
    let value = value.parse().expect("数ではありません");
    *match name {
        "press0" => &mut m.press.0,
        "press1" => &mut m.press.1,
        "beta0" => &mut m.beta.0,
        "beta1" => &mut m.beta.1,
        "speed0" => &mut m.speed.0,
        "speed1" => &mut m.speed.1,
        "start0" => &mut m.start.0,
        "start1" => &mut m.start.1,
        "nip" => &mut m.nip,
        "grit" => &mut m.grit,
        _ => panic!("その値はありません: {name}"),
    } = value;
}
/// 鍵と強さごとに、弦が 1 周期に 1 回ずつ滑っているかを測る。楽器全体を、揺らさずに鳴らす
/// 列：鍵、強さ、1 周期あたりの滑りの数、間隔が周期の ±10 % に入る割合、規則正しい滑りが 6 回続き始めるまで ms、規則正しい間隔の平均から出した音程のずれ セント
fn slips(m: engine::Make, rate: f64, low: u8, high: u8, every: usize, hands: bool) {
    println!("key,force,slips_per_period,regular,settle_ms,cents");
    for force in [0.15f32, 0.35, 0.55, 0.75, 0.95] {
        for k in (low..=high).step_by(every) {
            let mut p = engine::Player::new(m, rate);
            (p.room, p.hands, p.watch) = (0.0, hands, Some(engine::Watch::default()));
            p.on(k, force);
            let mut run = |blocks: usize| {
                let mut y = [[0.0; 32]; 2];
                (0..blocks).for_each(|_| p.next(32, &mut y));
                let w = p.watch.as_ref().unwrap();
                (w.tick, w.caught.len())
            };
            let (start, before) = run(450); // 0.3 秒たってから 0.3 秒ぶんを見る
            let (end, _) = run(450);
            let caught: Vec<f64> = p.watch.unwrap().caught.iter().map(|&t| t as f64).collect();
            let period =
                (end - start) as f64 / 0.3 / (440.0 * ((f64::from(k) - 69.0) / 12.0).exp2());
            let gaps =
                |c: &[f64]| -> Vec<f64> { c.windows(2).map(|w| (w[1] - w[0]) / period).collect() };
            let near = |g: &f64| (g - 1.0).abs() < 0.1;
            let late = gaps(&caught[before..]);
            let count = late.len().max(1) as f64;
            let even: Vec<f64> = late.iter().copied().filter(near).collect();
            let settle = gaps(&caught).windows(6).position(|g| g.iter().all(near));
            let text = |x: Option<f64>, digits: usize| {
                x.map_or(String::new(), |x| format!("{x:.digits$}"))
            };
            println!(
                "{k},{force},{:.3},{:.3},{},{}",
                (caught.len() - before) as f64 * period / (end - start) as f64,
                even.len() as f64 / count,
                text(settle.map(|i| caught[i] / (end - start) as f64 * 300.0), 1),
                text(
                    (!even.is_empty()).then(|| {
                        -1200.0 * (even.iter().sum::<f64>() / even.len() as f64).log2()
                    }),
                    1
                ),
            );
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "list" {
        makes::ALL.iter().for_each(|m| println!("{}", m.name));
        return;
    }
    let mut m = *makes::ALL
        .iter()
        .find(|m| m.name == a[1])
        .expect("その楽器はありません");
    // 演奏データと出力の名前に「=」が入っていてもよいように、その後ろだけを読む
    a.iter().skip(4).for_each(|word| change(&mut m, word));
    let hands = !a.windows(2).any(|w| w == ["--hands", "0"]);
    let rate = 48_000.0;
    if a[2] == "scan" || a[2] == "slips" {
        m.vibrato.1 = 0.0;
    } // 高さと荒れを測るので、揺らさない
    if a[2] == "slips" {
        let n = |i: usize| a[i].parse::<u8>().unwrap();
        slips(m, rate, n(3), n(4), usize::from(n(5)), hands);
        return;
    }
    let mut p = engine::Player::new(m, rate);
    p.hands = hands;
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
