//! 演奏の一覧を読む
use crate::{Fail, bank::Row};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    On(u8, f32), // 鍵、強さ 1〜127
    Off(u8),
    Bend(f32),  // 半音
    Pedal(f32), // 0〜127
    End,
}
pub type Event = (f64, What); // 秒

pub fn number(text: &str, name: &str, low: f64, high: f64) -> Result<f64, Fail> {
    match text.parse::<f64>() {
        Ok(x) if x >= low && x <= high => Ok(x),
        _ => Err(format!("{name} must be a number from {low} to {high}, not {text}").into()),
    }
}
fn key(text: &str) -> Result<u8, Fail> {
    match text.parse::<u8>() {
        Ok(k) if k < 128 => Ok(k),
        _ => Err(format!("a key is a whole number from 0 to 127, not {text}").into()),
    }
}

/// 「60 64+67」：空白は次の音、+ は同時
pub fn notes(text: &str, seconds: f64, force: f32) -> Result<Vec<Event>, Fail> {
    let (mut out, mut at) = (Vec::new(), 0.0);
    for together in text.split_whitespace() {
        for k in together.split('+') {
            let k = key(k)?;
            out.extend([
                (at, What::On(k, force)),
                (at + seconds * 0.95, What::Off(k)),
            ]);
        }
        at += seconds;
    }
    if out.is_empty() {
        return Err("--notes is empty".into());
    }
    out.push((at + 1.5, What::End));
    Ok(sorted(out))
}

/// 1 行：秒 on 鍵 強さ / 秒 off 鍵 / 秒 bend 半音 / 秒 pedal 深さ / 秒 end
pub fn read(text: &str) -> Result<Vec<Event>, Fail> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let words: Vec<_> = line.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let what = || -> Result<Event, Fail> {
            let at = number(words[0], "the time", 0.0, 86_400.0)?;
            let what = match words[1..] {
                ["on", k, force] => {
                    What::On(key(k)?, number(force, "the force", 1.0, 127.0)? as f32)
                }
                ["off", k] => What::Off(key(k)?),
                ["bend", x] => What::Bend(number(x, "the bend", -48.0, 48.0)? as f32),
                ["pedal", x] => What::Pedal(number(x, "the pedal", 0.0, 127.0)? as f32),
                ["end"] => What::End,
                _ => return Err(format!("cannot read \"{line}\"").into()),
            };
            Ok((at, what))
        };
        out.push(what().map_err(|e| format!("score line {}: {e}", i + 1))?);
    }
    if !out.iter().any(|e| e.1 == What::End) {
        return Err("the score needs a last line such as: 3 end".into());
    }
    Ok(sorted(out))
}
fn sorted(mut events: Vec<Event>) -> Vec<Event> {
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    events
}

/// その楽器で鳴らせるか
pub fn check(events: &[Event], row: &Row) -> Result<(), Fail> {
    let (low, high) = row.keys;
    let mut wrong: Vec<u8> = events
        .iter()
        .filter_map(|e| {
            if let What::On(k, _) = e.1 {
                Some(k)
            } else {
                None
            }
        })
        .filter(|k| !(low..=high).contains(k))
        .collect();
    wrong.sort();
    wrong.dedup();
    if !wrong.is_empty() {
        return Err(format!(
            "{} plays keys {low} to {high}. Outside: {wrong:?}",
            row.folder
        )
        .into());
    }
    let piano = row.folder == "piano";
    for (_, what) in events {
        match what {
            What::Pedal(_) if !piano => return Err("only the piano has a pedal".into()),
            What::Bend(_) if piano => return Err("the piano cannot bend".into()),
            _ => {}
        }
    }
    Ok(())
}
