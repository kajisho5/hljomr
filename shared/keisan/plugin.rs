//! 計算だけで鳴る楽器。音の計算は shared/keisan にあり、ここは VOLUND とのつなぎ
#![forbid(unsafe_code)]

use keisan_engine::{Player, family::*, set::*};
use volund::prelude::*;

volund::params!();

static INSTRUMENT: Instrument = include!("SETTING");

struct Keisan(Player);
impl Default for Keisan {
    fn default() -> Self {
        Keisan(Player::new(&INSTRUMENT))
    }
}

impl Effect for Keisan {
    type Params = Params;

    fn prepare(&mut self, _: &Params, s: &Setup) {
        self.0.prepare(s.rate);
    }
    fn reset(&mut self) {
        self.0.reset();
    }
    fn control(&mut self, p: &Params, cx: &Context) {
        self.0.room = p.room.now() * 0.01;
        self.0.extra = p.EXTRA.now() * 0.01;
        self.0.bend = cx.bend();
        self.0.wheel = cx.wheel();
    }
    fn note(&mut self, p: &Params, _: &Context, note: &Note) {
        if note.on {
            let touch = (p.touch.now() * 0.01).exp2();
            self.0.on(note.key, note.force, touch, note.channel);
        } else {
            self.0.off(note.key, note.channel);
        }
    }
    fn cut(&mut self, channel: Option<u8>, key: Option<u8>) {
        self.0.cut(channel, key);
    }
    fn process(&mut self, _: &Params, b: &mut Block) {
        let mut out = [[0.0; 32]; 2];
        let n = b.frames();
        self.0.next(n, &mut out);
        for i in 0..n {
            b.put(i, [out[0][i], out[1][i]]);
        }
    }
    fn latency(&self, _: &Params) -> usize {
        self.0.latency()
    }
    fn tail(&self, p: &Params) -> f64 {
        self.0.tail(p.EXTRA.now() * 0.01)
    }
}

volund::plugin!(Keisan);
