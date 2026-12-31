//! 実際の音で動かした窓を、画像の列にする。film 楽器 出力フォルダ [--dark] [--zoom 倍率] [--seconds 秒] [--every コマ]
//! 出力フォルダに、コマの列 frames.rgb（RGB 24 ビット、毎秒 60 コマ）と音 sound.f32（32 ビット、2 チャンネル、48 kHz）を書く
#[allow(dead_code)] // 試験だけが使う関数がある
#[path = "../tests/common/mod.rs"]
mod common;
use common::Seat;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let number = |name: &str, usual: f32| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args[i + 1].parse().ok())
            .unwrap_or(usual)
    };
    let (name, out) = (&args[1], std::path::Path::new(&args[2]));
    let mut seat = Seat::new(
        name,
        args.iter().any(|a| a == "--dark"),
        number("--zoom", 1.0),
    );
    let (seconds, every) = (number("--seconds", 3.0), number("--every", 1.0) as usize);
    // 音域の中ほどの 6 音。押さえて鳴らす楽器は長く弾く
    let (low, high) = (i32::from(seat.keys.0), i32::from(seat.keys.1));
    let base = low + (high - low) * 2 / 5;
    let step = if common::is_held(name) { 34 } else { 26 };
    let line: Vec<u8> = [0, 4, 7, 12, 9, 5]
        .map(|k| (base + k).clamp(low, high) as u8)
        .into();
    std::fs::create_dir_all(out)?;
    let mut frames = std::io::BufWriter::new(std::fs::File::create(out.join("frames.rgb"))?);
    let mut sound = std::io::BufWriter::new(std::fs::File::create(out.join("sound.f32"))?);
    let (mut tiles, mut count, mut spent) = (0, 0, std::time::Duration::ZERO);
    for frame in 0..(seconds * 60.0) as usize {
        if let Some(time) = frame.checked_sub(12) {
            let (i, place) = (time / step, time % step);
            if let Some(&key) = line.get(i) {
                match place {
                    0 => seat.on(key, 0.55 + 0.07 * i as f32),
                    p if p == step - 4 => seat.off(key),
                    _ => {}
                }
            }
        }
        let y = seat.frame(800);
        for (l, r) in y[0].iter().zip(&y[1]) {
            sound.write_all(&l.to_le_bytes())?;
            sound.write_all(&r.to_le_bytes())?;
        }
        let start = std::time::Instant::now();
        let (pixels, painted) = seat.window.paint();
        spent += start.elapsed();
        (tiles, count) = (tiles + painted, count + 1);
        if frame % every == every - 1 {
            let bytes: Vec<u8> = pixels
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect();
            frames.write_all(&bytes)?;
        }
    }
    let (w, h) = seat.window.size();
    println!(
        "{name} {w}x{h} 塗り直し 平均 {} 枚 {:.2} ms",
        tiles / count,
        spent.as_secs_f64() * 1000.0 / count as f64
    );
    Ok(())
}
