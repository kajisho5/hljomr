//! 演奏の一覧（テキスト）を鳴らして、32 ビットの WAV に書く
//! 1 行：秒 on 鍵 強さ(1-127) / 秒 off 鍵 / 秒 pedal 深さ(0-127) / 秒 end
use grand_strike_engine::{Build, Grand};
use std::time::Instant;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rate = 48_000.0;
    let mut events: Vec<(usize, Vec<String>)> = std::fs::read_to_string(&args[1])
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
    let get = |name: &str, d: f32| {
        args.iter()
            .position(|a| a == name)
            .map_or(d, |i| args[i + 1].parse().unwrap())
    };
    let mut grand = Grand::default();
    (grand.room, grand.resonance) = (get("--room", 1.0), get("--resonance", 1.0));
    let usual = Build::default();
    grand.build = Build {
        board: get("--board", usual.board as f32) as u64,
        leak: f64::from(get("--leak", usual.leak as f32)),
        hard: f64::from(get("--hard", usual.hard as f32)),
        voicing: get("--voicing", 1.0) > 0.0,
    };
    let start = Instant::now();
    grand.prepare(rate);
    eprintln!("prepare {:?}", start.elapsed());
    let (start, mut out, mut at) = (Instant::now(), Vec::<f32>::new(), 0);
    let mut worst = 0.0f64;
    for (time, words) in events {
        while at < time {
            let n = (time - at).min(32);
            let mut y = [[0.0; 32]; 2];
            let t = Instant::now();
            grand.next(n, &mut y);
            worst = worst.max(t.elapsed().as_secs_f64());
            (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
            at += n;
        }
        let v = |i: usize| words[i].parse::<f32>().unwrap();
        match words[0].as_str() {
            "on" => grand.note_on(v(1) as u8, v(2) / 127.0, 1.0),
            "off" => grand.note_off(v(1) as u8),
            "pedal" => grand.pedal(v(1) / 127.0),
            _ => {}
        }
    }
    let seconds = at as f64 / rate;
    eprintln!(
        "{seconds:.1} s, load {:.1} %, worst block {:.2} ms",
        start.elapsed().as_secs_f64() / seconds * 100.0,
        worst * 1000.0
    );
    let bytes: Vec<u8> = out.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + bytes.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(3u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(48_000u32.to_le_bytes());
    wav.extend(384_000u32.to_le_bytes());
    wav.extend(8u16.to_le_bytes());
    wav.extend(32u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((bytes.len() as u32).to_le_bytes());
    wav.extend(bytes);
    std::fs::write(&args[2], wav).unwrap();
}
