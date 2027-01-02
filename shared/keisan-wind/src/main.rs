//! 管楽器 41 種類の試作。録音は使わない
//!
//! keisan-wind list
//! keisan-wind 楽器 楽譜.txt 音.wav [--room 0〜1]
//! keisan-wind 楽器 learn 回数 [最低の鍵] [--like 手本]   全部の鍵（または、この鍵から上）の吹き方を探し、skills.rs の 1 行を書き出す
//! keisan-wind 楽器 hear 回数 [最低の鍵 最高の鍵 [雑音の始めの番号 [breath か soft か hard]]]   息の雑音を変えて、覚えてある吹き方で正しく鳴った数を CSV で出す
//! keisan-wind 楽器 practice 鍵おき 回数 [-v] [値=数…]   探した吹き方の採点
//! keisan-wind 楽器 slurs [-v]   つないだ音のうち、高さが外れた数
//! keisan-wind 楽器 scan 出力.f32 ／ tube 鍵 ／ modes 鍵 ／ show   測定
mod bore;
mod engine;
mod makes;
mod skills;
#[cfg(test)]
mod tests;
use engine::Touch;
/// 「名前=値」で、値を変える
fn change(m: &mut engine::Make, word: &str) {
    use engine::{Mouth::*, Shape::*};
    let Some((name, value)) = word.split_once('=') else {
        return;
    };
    let x: f32 = value.parse().unwrap();
    let y = f64::from(x);
    match (name, &mut m.mouth, &mut m.shape) {
        ("noise", ..) => m.noise = x,
        ("start0", ..) => m.start.0 = x,
        ("start1", ..) => m.start.1 = x,
        ("ranks", ..) => m.ranks = &m.ranks[..x as usize],
        ("steep", ..) => m.steep = x,
        ("edge", ..) => m.edge = x,
        ("gap0", Reed { gap, .. }, _) => gap.0 = x,
        ("gap1", Reed { gap, .. }, _) => gap.1 = x,
        ("hz", Reed { hz, .. }, _) => *hz = x,
        ("q", Reed { q, .. } | Lip { q, .. }, _) => *q = x,
        ("blow0", Reed { blow, .. } | Lip { blow, .. }, _) => blow.0 = x,
        ("blow1", Reed { blow, .. } | Lip { blow, .. }, _) => blow.1 = x,
        ("open0", Lip { open, .. }, _) => open.0 = x,
        ("open1", Lip { open, .. }, _) => open.1 = x,
        ("wide", Lip { wide, .. }, _) => *wide = x,
        ("ease", Lip { ease, .. }, _) => *ease = x,
        ("lip", Lip { lip, .. }, _) => *lip = x,
        ("blow0", Tongue { blow, .. }, _) => blow.0 = x,
        ("blow1", Tongue { blow, .. }, _) => blow.1 = x,
        ("rest", Tongue { rest, .. }, _) => *rest = x,
        ("thick", Tongue { thick, .. }, _) => *thick = x,
        ("deep", Tongue { deep, .. }, _) => *deep = x,
        ("q", Tongue { q, .. }, _) => *q = x,
        ("cell", Tongue { cell, .. }, _) => *cell = x,
        ("neck", Tongue { neck, .. }, _) => *neck = x,
        ("box", _, Box { long, .. }) => long.0 = y,
        ("bore", _, Box { wide, .. }) => *wide = y,
        ("far", Jet { far, .. }, _) => *far = x,
        ("thick", Jet { thick, .. }, _) => *thick = x,
        ("speed0", Jet { speed, .. }, _) => speed.0 = x,
        ("speed1", Jet { speed, .. }, _) => speed.1 = x,
        ("skew", Jet { skew, .. }, _) => *skew = x,
        ("cut", _, Holes { cut, .. }) => *cut = y,
        ("vent", _, Holes { vent, .. }) => *vent = y,
        ("bore", _, Holes { wide, .. } | Brass { wide, .. }) => *wide = y,
        ("open", _, Holes { open, .. }) => *open = y,
        ("cup0", _, Brass { cup, .. }) => cup.0 = y,
        ("cup1", _, Brass { cup, .. }) => cup.1 = y,
        ("throat0", _, Brass { throat, .. }) => throat.0 = y,
        ("throat1", _, Brass { throat, .. }) => throat.1 = y,
        ("cone0", _, Brass { cone, .. }) => cone.0 = y,
        ("cone1", _, Brass { cone, .. }) => cone.1 = y,
        ("bell0", _, Brass { bell, .. }) => bell.0 = y,
        ("bell1", _, Brass { bell, .. }) => bell.1 = y,
        ("bell2", _, Brass { bell, .. }) => bell.2 = y,
        _ => panic!("その値はありません: {name}"),
    }
}
/// 鳴っている音から、つないで次の鍵へ移る。0.35 秒後の高さが 40 セントより外れた組と、試した数
fn slurs(p: &mut engine::Player, jumps: &[i32]) -> (Vec<(u8, i32, f32, f32, f32)>, usize) {
    let keys = p.keys();
    p.vibrato = 0.0; // 揺れている途中の高さを、ずれとして数えない
    let (mut bad, mut count) = (Vec::new(), 0);
    for jump in jumps {
        for &from in &keys {
            let to = i32::from(from) + jump;
            if to < i32::from(keys[0]) || to > i32::from(*keys.last().unwrap()) {
                continue;
            }
            for force in [0.4, 0.8] {
                p.reset();
                p.on(from, force);
                let go = |p: &mut engine::Player, s: f64| {
                    (0..(s * 48_000.0) as usize / 32).for_each(|_| p.next(32, &mut [[0.0; 32]; 2]))
                };
                go(p, 0.3);
                let before = p.drift();
                p.on(to as u8, force);
                go(p, 0.35);
                count += 1;
                if p.drift().abs() > 40.0 {
                    bad.push((from, to, force, before.round(), p.drift().round()));
                }
            }
        }
    }
    (bad, count)
}
/// 楽譜と測定で使う、舌の使い方の名前
fn touch(word: &str) -> Touch {
    match word {
        "breath" => Touch::Breath,
        "soft" => Touch::Soft,
        "hard" => Touch::Hard,
        _ => panic!("舌の使い方は breath、soft、hard です：{word}"),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "list" {
        makes::ALL
            .iter()
            .for_each(|m| println!("{} {} {}", m.name, m.keys.0, m.keys.1));
        return;
    }
    let mut m = *makes::ALL
        .iter()
        .find(|m| m.name == a[1])
        .expect("その楽器はありません");
    a.iter().for_each(|w| change(&mut m, w));
    let rate = 48_000.0;
    if let Some(i) = a.iter().position(|x| x == "--like") {
        // 手本：1 行に、強さの番号、鍵、倍音 1〜12 の dB
        let rows = std::fs::read_to_string(&a[i + 1]).unwrap();
        let row = |l: &str| {
            let w: Vec<f32> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
            (
                w[0] as usize,
                w[1],
                std::array::from_fn(|i| w[i + 2]),
                [w[14], w[15]],
            )
        };
        engine::LIKE.set(rows.lines().map(row).collect()).unwrap();
    }
    if a[2] == "modes" {
        let key = a[3].parse().unwrap();
        m.ranks = &m.ranks[..1];
        let p = engine::Player::new(m, rate);
        p.waves(key).iter().for_each(|w| print!("{w:.4} "));
        print!("| ");
        p.peaks(key).iter().for_each(|w| print!("{w:.1} "));
        return;
    }
    let mut p = engine::Player::new(m, rate);
    if a[2] == "learn" {
        let from = a.get(4).and_then(|k| k.parse().ok()).unwrap_or(0);
        let all = p.practice(1, a[3].parse().unwrap(), from);
        let text = |x: f32| (x.log2() * 1000.0).round() as i16;
        let rows: Vec<String> = all
            .iter()
            .map(|(_, s, ..)| format!("{:?}", [s.grip, s.air, s.tune, s.level].map(text)))
            .collect();
        println!(
            "    (\"{}\", {}, &[{}]),",
            m.name,
            all[0].0,
            rows.join(", ")
        );
        eprintln!(
            "{} {}/{}",
            m.name,
            all.iter()
                .flat_map(|x| x.2)
                .filter(engine::Heard::good)
                .count(),
            4 * all.len()
        );
        return;
    }
    if a[2] == "hear" {
        let key = |i: usize, other: u8| a.get(i).map_or(other, |k| k.parse().unwrap());
        println!("instrument,key,notes,right,higher_note,lower_note,off_pitch,unsteady,rise_ms");
        let start: u32 = a.get(6).map_or(0, |k| k.parse().unwrap());
        let noises = start..start + a[3].parse::<u32>().unwrap();
        p.touch = a.get(7).map_or(Touch::Breath, |w| touch(w));
        for (at, right, all) in p.hear(noises, (key(4, 0), key(5, 127))) {
            let count = |f: fn(&engine::Heard) -> bool| all.iter().filter(|h| f(h)).count();
            let mut waits: Vec<f32> = all.iter().filter(|h| h.good()).map(|h| h.wait).collect();
            waits.sort_by(f32::total_cmp);
            println!(
                "{},{at},{},{right},{},{},{},{},{}",
                m.name,
                all.len(),
                count(|h| h.first < -22.0),
                count(|h| h.sub > -25.0 || h.cents < -300.0),
                count(|h| (15.0..300.0).contains(&h.cents.abs())),
                count(|h| h.sway >= 0.15 || h.same <= 0.9),
                waits
                    .get(waits.len() / 2)
                    .map_or(String::new(), |w| format!("{w:.1}"))
            );
        }
        return;
    }
    if a[2] == "practice" {
        let (every, tries) = (a[3].parse().unwrap(), a[4].parse().unwrap());
        let (mut good, mut count, mut score) = (0, 0, 0.0);
        for (key, s, heard, grade) in p.practice(every, tries, 0) {
            if a.iter().any(|a| a == "-v") {
                println!(
                    "{key} 締め {:.2} 息 {:.2} 高さ {:.3}",
                    s.grip, s.air, s.tune
                );
                heard
                    .iter()
                    .for_each(|h| println!("    {} {h:.1?}", if h.good() { "o" } else { "x" }));
            }
            good += heard.iter().filter(|h| h.good()).count();
            score += grade * 4.0;
            count += heard.len();
        }
        println!(
            "{} 良い {good}/{count} 点 {:.3}",
            m.name,
            score / count as f32
        );
        return;
    }
    if a[2] == "slurs" {
        let (bad, count) = slurs(&mut p, &[-12, -7, -2, -1, 1, 2, 7, 12]);
        println!("{} つないだ音 {count} のうち外れ {}", m.name, bad.len());
        if a.iter().any(|a| a == "-v") {
            bad.iter().for_each(|b| println!("  {b:?}"));
        }
        return;
    }
    if a[2] == "scan" {
        // どの鍵も、弱く・中くらい・強く 1 秒ずつ。部屋の響きとビブラートなし、片側の音だけ
        (p.room, p.vibrato) = (0.0, 0.0);
        let mut out = Vec::new();
        for key in p.keys() {
            for force in [0.24, 0.6, 0.94] {
                p.reset();
                p.on(key, force);
                for _ in 0..1_500 {
                    let mut y = [[0.0; 32]; 2];
                    p.next(32, &mut y);
                    out.extend(y[0].iter().flat_map(|x| x.to_le_bytes()));
                }
            }
        }
        std::fs::write(&a[3], out).unwrap();
        return;
    }
    if a[2] == "tube" {
        // 管の入口の響きやすさ。a[3] は鍵
        p.look(a[3].parse().unwrap())
            .iter()
            .for_each(|(hz, z)| println!("{hz:.1},{z:.3}"));
        return;
    }
    if a[2] == "show" {
        p.keys()
            .iter()
            .step_by(a.get(3).map_or(1, |x| x.parse().unwrap()))
            .for_each(|&k| println!("{}", p.show(k)));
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
            "tongue" => p.touch = touch(&w[1]),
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
