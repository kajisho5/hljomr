//! 演奏の一覧（テキスト）を鳴らして、32 ビットの WAV に書く。render 楽器 一覧 出力 [--room 0〜2] [--rate Hz]
//! 1 行：秒 on 鍵 強さ(1-127) / 秒 off 鍵 / 秒 bend 半音 / 秒 end。一覧の代わりに list で、楽器の表を出す
use keisan_engine::{BANK, Player};
use std::time::Instant;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "list" {
        for (folder, i) in BANK {
            println!(
                "{folder}\t{}\t{}\t{}\t{}",
                i.name, i.base, i.keys.0, i.keys.1
            );
        }
        return;
    }
    let get = |name: &str, d: f64| {
        args.iter()
            .position(|a| a == name)
            .map_or(d, |i| args[i + 1].parse().unwrap())
    };
    let rate = get("--rate", 48_000.0);
    let (_, set) = BANK
        .iter()
        .find(|(name, _)| *name == args[1])
        .expect("その楽器はありません");
    let mut events: Vec<(usize, Vec<String>)> = std::fs::read_to_string(&args[2])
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
    events.sort_by_key(|e| e.0);
    let mut player = Player::new(set);
    player.extra = get("--extra", set.usual().into()) as f32;
    player.room = get("--room", 0.6) as f32;
    player.gain = get("--gain", 1.0) as f32;
    let start = Instant::now();
    player.prepare(rate);
    let ready = start.elapsed();
    let (start, mut out, mut at) = (Instant::now(), Vec::<f32>::new(), 0);
    for (time, words) in events {
        while at < time {
            let n = (time - at).min(32);
            let mut y = [[0.0; 32]; 2];
            player.next(n, &mut y);
            (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
            at += n;
        }
        let v = |i: usize| words[i].parse::<f32>().unwrap();
        match words[0].as_str() {
            "on" => player.on(v(1) as u8, v(2) / 127.0, 1.0, 0),
            "off" => player.off(v(1) as u8, 0),
            "bend" => player.bend = v(1),
            _ => {}
        }
    }
    let seconds = at as f64 / rate;
    let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    println!(
        "{}\tprepare {:.2} s\tload {:.1} %\tpeak {peak:.3}",
        args[1],
        ready.as_secs_f64(),
        start.elapsed().as_secs_f64() / seconds * 100.0
    );
    let bytes: Vec<u8> = out.iter().flat_map(|x| x.to_le_bytes()).collect();
    let (hz, size) = (rate as u32, bytes.len() as u32);
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([3u16, 2].iter().flat_map(|x| x.to_le_bytes()));
    wav.extend([hz, hz * 8].iter().flat_map(|x| x.to_le_bytes()));
    wav.extend([8u16, 32].iter().flat_map(|x| x.to_le_bytes()));
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    wav.extend(bytes);
    std::fs::write(&args[3], wav).unwrap();
}
