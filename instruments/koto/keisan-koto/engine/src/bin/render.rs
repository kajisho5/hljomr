//! 演奏の一覧を鳴らして、32 ビットの WAV に書く。render 一覧 出力 [--room 0〜2] [--gain 倍率] [--rate Hz]
//! 1 行：秒 on 鍵 強さ(1-127) / 秒 bend 半音 / 秒 end。render press で、押し手の力と 6 つの試験条件を表にする
use koto_engine::{Koto, press};
use std::time::Instant;

fn table() {
    println!("セント,右の長さ mm,摩擦,深さ mm,力 N");
    for grip in [0.0, 0.06, 0.12] {
        for step in [90.22, 203.91] {
            let (d, f) = press::depth(press::Press::new(0.472, grip), step);
            println!("{step},472,{grip},{:.1},{f:.1}", d * 1.0e3);
        }
    }
    println!("条件,深さ mm,摩擦,最大セント,戻したあとのセント,滑った長さ mm");
    let rows = [
        (0.0, 0.0),
        (0.0, 0.12),
        (5.0, 0.0),
        (5.0, 0.12),
        (10.0, 0.0),
        (10.0, 0.12),
    ];
    for (i, (mm, grip)) in rows.into_iter().enumerate() {
        let mut p = press::Press::new(0.472, grip);
        let mut most = 0.0f64;
        for k in 0..=2000 {
            let u = f64::from(k) / 1000.0;
            p.to(mm * 1.0e-3 * (1.0 - (u - 1.0).abs()));
            most = most.max(p.cents());
        }
        println!(
            "KTO-0{},{mm},{grip},{most:.2},{:.2},{:.3}",
            i + 1,
            p.cents(),
            p.slip * 1.0e3
        );
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "press") {
        return table();
    }
    let get = |name: &str, d: f64| {
        args.iter()
            .position(|a| a == name)
            .map_or(d, |i| args[i + 1].parse().unwrap())
    };
    let rate = get("--rate", 48_000.0);
    let mut koto = Koto::default();
    koto.room = get("--room", 0.6) as f32;
    koto.gain = get("--gain", 1.0) as f32;
    koto.prepare(rate);
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let (start, mut out, mut at) = (Instant::now(), Vec::<f32>::new(), 0usize);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let v = |i: usize| w[i].parse::<f64>().unwrap();
        let time = (v(0) * rate) as usize;
        assert!(time >= at, "時刻の順に並べる: {line}");
        while at < time {
            let n = (time - at).min(32);
            let mut y = [[0.0; 32]; 2];
            koto.next(n, &mut y);
            (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
            at += n;
        }
        match w[1] {
            "on" => koto.on(v(2) as u8, (v(3) / 127.0) as f32),
            "bend" => koto.bend = v(2) as f32,
            _ => {}
        }
    }
    let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    println!(
        "peak {peak:.4}\tload {:.1} %",
        start.elapsed().as_secs_f64() / (at as f64 / rate) * 100.0
    );
    let bytes: Vec<u8> = out.iter().flat_map(|x| x.to_le_bytes()).collect();
    let (hz, size) = (rate as u32, bytes.len() as u32);
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([3u16, 2].iter().flat_map(|x| x.to_le_bytes()));
    wav.extend([hz, hz * 8].iter().flat_map(|x| x.to_le_bytes()));
    wav.extend([8u16, 32].iter().flat_map(|x| x.to_le_bytes()));
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    wav.extend(bytes);
    std::fs::write(&args[2], wav).unwrap();
}
