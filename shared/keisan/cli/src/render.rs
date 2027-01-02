//! 鳴らして、32 ビットの WAV にする
use crate::{
    Fail,
    score::{Event, What},
};
use grand_engine::Grand;
use keisan_engine::{BANK, Player};

const RATE: u32 = 48_000;

enum Any {
    Keisan(Box<Player>),
    Grand(Box<Grand>),
}

/// 左右を交互に並べた音
pub fn play(name: &str, events: &[Event]) -> Result<Vec<f32>, Fail> {
    let mut any = if name == "piano" {
        let mut grand = Grand::default();
        (grand.room, grand.resonance) = (1.0, 1.0);
        grand.prepare(RATE.into());
        Any::Grand(Box::new(grand))
    } else {
        let set = &BANK
            .iter()
            .find(|b| b.0 == name)
            .ok_or("no such instrument")?
            .1;
        let mut player = Player::new(set);
        (player.extra, player.room, player.gain) = (set.usual(), 0.6, 1.0);
        player.prepare(RATE.into());
        Any::Keisan(Box::new(player))
    };
    let (mut out, mut at) = (Vec::new(), 0);
    for &(time, what) in events {
        let time = (time * f64::from(RATE)) as usize;
        while at < time {
            let n = (time - at).min(32);
            let mut y = [[0.0; 32]; 2];
            match &mut any {
                Any::Keisan(p) => p.next(n, &mut y),
                Any::Grand(g) => g.next(n, &mut y),
            }
            (0..n).for_each(|i| out.extend([y[0][i], y[1][i]]));
            at += n;
        }
        match (&mut any, what) {
            (Any::Keisan(p), What::On(k, f)) => p.on(k, f / 127.0, 1.0, 0),
            (Any::Keisan(p), What::Off(k)) => p.off(k, 0),
            (Any::Keisan(p), What::Bend(x)) => p.bend = x,
            (Any::Grand(g), What::On(k, f)) => g.note_on(k, f / 127.0, 1.0),
            (Any::Grand(g), What::Off(k)) => g.note_off(k),
            (Any::Grand(g), What::Pedal(x)) => g.pedal(x / 127.0),
            _ => {}
        }
        if what == What::End {
            break;
        }
    }
    Ok(out)
}

pub fn wav(sound: &[f32]) -> Vec<u8> {
    let size = (sound.len() * 4) as u32;
    let mut out = Vec::with_capacity(44 + sound.len() * 4);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([3u16, 2].iter().flat_map(|x| x.to_le_bytes()));
    out.extend([RATE, RATE * 8].iter().flat_map(|x| x.to_le_bytes()));
    out.extend([8u16, 32].iter().flat_map(|x| x.to_le_bytes()));
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(sound.iter().flat_map(|x| x.to_le_bytes()));
    out
}
