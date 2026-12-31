//! 計算だけで鳴るグランドピアノ。音の計算は engine/ にあり、ここは VOLUND とのつなぎ
#![forbid(unsafe_code)]

use grand_engine::Grand;
use keisan_window::Fingers;
use volund::prelude::*;

volund::params!();

struct KeisanGrand {
    grand: Grand,
    held: Channels,
    owners: Channels, // 鳴っている音を弾いたチャンネル
    fingers: Fingers, // 画面の図へ送る、いま弾いた鍵
}

impl Default for KeisanGrand {
    fn default() -> Self {
        KeisanGrand {
            grand: Grand::default(),
            held: Channels::default(),
            owners: Channels::default(),
            fingers: Fingers::new(KEYS),
        }
    }
}

/// 鳴る鍵の範囲
const KEYS: (u8, u8) = (21, 108);

/// 鍵ごとの、16 チャンネルの印
struct Channels([u16; 88]);
impl Default for Channels {
    fn default() -> Self {
        Channels([0; 88])
    }
}

fn index(key: u8) -> Option<usize> {
    usize::from(key).checked_sub(21).filter(|&i| i < 88)
}

impl Effect for KeisanGrand {
    type Params = Params;
    const PHYSICAL_PEDAL: bool = true;
    const STAGE: Option<fn() -> volund::view::stage::Stage> = Some(|| {
        let picture = include_str!("../../../../shared/keisan/window/pictures/piano.svg");
        keisan_window::open(picture, KEYS)
    });

    fn prepare(&mut self, _: &Params, s: &Setup) {
        self.grand.prepare(s.rate);
    }
    fn reset(&mut self) {
        // 鍵とペダルは、離した状態から始まる。VOLUND も、このときに忘れる
        self.grand.reset();
        self.fingers.cut(None, None);
        (self.held, self.owners) = Default::default();
    }
    fn control(&mut self, p: &Params, _: &Context) {
        self.grand.room = p.room.now() * 0.01;
        self.grand.resonance = p.resonance.now() * 0.01;
    }
    fn damper(&mut self, depth: u8) {
        self.grand.pedal(f32::from(depth) / 127.0);
    }
    fn note(&mut self, p: &Params, _: &Context, note: &Note) {
        let (Some(i), Some(bit)) = (index(note.key), 1u16.checked_shl(note.channel.into())) else {
            return;
        };
        if note.on {
            self.owners.0[i] = if self.held.0[i] == 0 {
                bit
            } else {
                self.owners.0[i] | bit
            };
            self.held.0[i] |= bit;
            self.fingers.on(note.key, note.force, note.channel);
            self.grand
                .note_on(note.key, note.force, (p.touch.now() * 0.01).exp2());
        } else if self.held.0[i] & bit != 0 {
            self.fingers.off(note.key, note.channel);
            // 同じ鍵を、ほかのチャンネルがまだ押さえていれば、離さない
            self.held.0[i] &= !bit;
            if self.held.0[i] == 0 {
                self.grand.note_off(note.key);
            }
        }
    }
    /// 強制的に音を止める知らせ。そのチャンネルだけが鳴らしている弦を止める
    fn cut(&mut self, channel: Option<u8>, key: Option<u8>) {
        self.fingers.cut(channel, key);
        let mask = channel.map_or(u16::MAX, |channel| {
            1u16.checked_shl(channel.into()).unwrap_or(0)
        });
        for one in (21..=108).filter(|&one| key.is_none_or(|key| key == one)) {
            let i = usize::from(one) - 21;
            // このチャンネルが弾いていない鍵は、つられて鳴っている分も含めて、そのままにする
            if channel.is_some() && self.owners.0[i] & mask == 0 {
                continue;
            }
            self.held.0[i] &= !mask;
            self.owners.0[i] &= !mask;
            if self.owners.0[i] == 0 {
                self.grand.cut(Some(one));
            } else if self.held.0[i] == 0 {
                self.grand.note_off(one);
            }
        }
    }
    fn process(&mut self, p: &Params, b: &mut Block) {
        b.show(&p.played, self.fingers.show());
        let mut out = [[0.0; 32]; 2];
        let n = b.frames();
        self.grand.next(n, &mut out);
        for i in 0..n {
            b.put(i, [out[0][i], out[1][i]]);
        }
    }
    fn latency(&self, _: &Params) -> usize {
        self.grand.latency()
    }
    fn tail(&self, _: &Params) -> f64 {
        25.0 // ダンパーのない高い弦と、低い弦の余韻
    }
}

volund::plugin!(KeisanGrand);
