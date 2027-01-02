//! 弦を張った楽器。弦が胴を揺らし、胴がほかの弦を揺らす
use crate::body::{Body, Shape, Wood};
use crate::even::even;
use crate::string::{Lane, Line, Span};
use grand_engine::{conv::Conv, design::room, keys::chance};
use std::f32::consts::{PI, TAU};

/// 弦。鍵、長さ m、張力 N、曲げ硬さ N m²、太さ m、減り方 [一定, 1 kHz ごと, 曲げ]
#[derive(Clone, Copy)]
pub struct Wire(pub f64, pub f64, pub f64, pub f64, pub f64, pub [f64; 3]);
#[derive(Clone, Copy)]
pub struct Make {
    pub name: &'static str,
    pub strings: &'static [Wire], // フレットのある楽器では低い弦から。ない楽器では、間の鍵は補間する
    pub frets: f64,               // 1 本で押さえられる半音の数。0 なら 1 鍵に 1 本
    pub copies: &'static [(f64, f32, f32)], // 1 コースの弦：ずれ 半音、強さ、遅れ ms
    pub wood: Wood,
    pub point: f64,            // はじく位置。m。負なら弦の長さに対する割合
    pub width: f64,            // m
    pub force: (f32, f32),     // 弱・強ではじく力 N
    pub slip: (f32, f32),      // 弱・強で離れる時間 ms
    pub lean: f32,             // 縦揺れの割合
    pub side: f64,             // 横揺れの駒への伝わり方
    pub buzz: (f64, f32), // さわりの位置 m、すき間 m。負の位置は、指か上駒からの長さ。弦の外ならさわらない
    pub slap: (f32, f32, f32), // ばちが胴を打つ：力 N、長さ ms、雑音の割合
    pub click: f32,       // 触れて止める音 N
    pub direct: (f32, f32), // 駒の下からまっすぐ出る音：強さ、低い側の境目 Hz
    pub stop: (f32, f32), // 鍵を離した後の減り方 1/s：低い鍵、高い鍵。0 なら鳴らし続ける
    pub open: &'static [u8], // つられて鳴る弦
    pub apart: f64,       // となりの弦との駒の上の間隔 m
    pub young: f64,       // 弦の芯の硬さ Pa
}
#[derive(Default, Clone, Copy)]
struct Pick {
    at: f32,
    rise: f32,
    slip: f32,
    force: f32,
    from: f32,
    now: f32,
    on: bool,
}
impl Pick {
    fn next(&mut self) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.at += 1.0;
        if self.at < 0.0 {
            return 0.0;
        }
        self.now = if self.at < self.rise {
            let u = self.at / self.rise;
            self.from + (self.force - self.from) * u * u * (3.0 - 2.0 * u)
        } else {
            let u = (self.at - self.rise) / self.slip;
            if u >= 1.0 {
                self.on = false;
                self.now = 0.0;
                return 0.0;
            }
            self.force * (0.5 + 0.5 * (PI * u).cos())
        };
        self.now
    }
}
#[derive(Clone)]
struct Part {
    up: Line,
    side: Line,
    pick: Pick,
    size: f32,
    late: f32,
}
struct Voice {
    parts: Vec<Part>,
    weights: Vec<Lane>,
    place: usize,
    key: u8,
    on: bool,
    keep: f32,
    touch: usize,
    stretch: f32,
    tension: f32,
    tense: f32,
    ajar: f32,
    leaving: bool,
    pan: [f32; 2],
    extra: f32, // いま使っている余韻の長さ
}
struct Open {
    line: Line,
    weights: Vec<Lane>,
    moved: f32,
    key: u8,
    extra: f32,
}
const NONE: u16 = u16::MAX;
pub struct Player {
    pub hands: bool, // 鍵ごとの手加減を使うか
    m: Make,
    rate: f32,
    shape: Shape,
    voices: Vec<Voice>,
    map: Vec<[u16; 8]>,
    live: Vec<u16>,
    open: Vec<Open>,
    near: Body,
    after: Body,
    hall: Conv,
    slow: [f32; 2],
    slap: (usize, usize, f32),
    pub click: f32,
    noise: u32,
    soft: f32,
    count: usize,
    low: [f32; 2],
    last: usize,
    all: Vec<Lane>,
    turn: u64,
    slowest: f64,
    pub bend: f32,
    pub together: bool, // ピッチベンドを、最後に弾いた弦だけでなく、鳴っている全部の弦に掛ける
    pub extra: f32,     // 余韻の長さ。1 が標準
    pub room: f32,
}
impl Player {
    pub fn new(m: Make, rate: f64) -> Player {
        let shape = Shape::new(&m.wood, rate);
        let mut p = Player {
            hands: true,
            near: Body::new(&shape, rate),
            after: Body::new(&shape, rate),
            hall: Conv::new(&room(rate)),
            all: shape.weights(0.02, f64::MAX),
            shape,
            m,
            rate: rate as f32,
            voices: Vec::new(),
            map: vec![[NONE; 8]; 128],
            live: Vec::new(),
            open: Vec::new(),
            slow: [0.0; 2],
            slap: (0, 1, 0.0),
            click: 0.0,
            noise: 1,
            soft: 0.0,
            count: 0,
            low: [0.0; 2],
            last: 0,
            turn: 0,
            slowest: f64::MAX,
            bend: 0.0,
            together: false,
            extra: 1.0,
            room: 0.6,
        };
        p.open = m
            .open
            .iter()
            .map(|&key| {
                let (i, w) = p.pick(key, 0);
                let mut line = p.part(i, w, key, 0.0, 24).0;
                line.gap = 0.0; // つられた揺れは小さいので、さわりは計算しない
                line.wake();
                Open {
                    line,
                    weights: p.shape.weights(p.at(i, key), 5000.0),
                    moved: 0.0,
                    key,
                    extra: 1.0,
                }
            })
            .collect();
        // 演奏中にメモリを確保しないように、押さえられる場所を全部用意しておく
        let (low, high) = (
            m.strings[0].0 as u8,
            (m.strings[m.strings.len() - 1].0 + m.frets) as u8,
        );
        for key in low..=high {
            for i in 0..if m.frets > 0.0 { m.strings.len() } else { 1 } {
                let w = if m.frets > 0.0 {
                    p.string(i, key)
                } else {
                    p.pick(key, 0).1
                };
                let down = f64::from(key) - m.strings[i].0;
                if m.frets > 0.0 && !(-0.01..=m.frets).contains(&down) {
                    continue;
                }
                p.map[usize::from(key)][i] = p.voices.len() as u16;
                let v = p.voice(i, w, key);
                p.voices.push(v);
            }
        }
        p.live = Vec::with_capacity(p.voices.len());
        let lines = p.voices.iter().flat_map(|v| &v.parts);
        let lines = lines.flat_map(|p| [&p.up, &p.side]);
        p.slowest = lines
            .chain(p.open.iter().map(|o| &o.line))
            .map(|l| l.slowest)
            .fold(f64::MAX, f64::min);
        p
    }
    /// 出せる高さ
    #[cfg(test)]
    pub fn keys(&self) -> Vec<u8> {
        (0..128)
            .filter(|&k| self.map[usize::from(k)].iter().any(|&n| n != NONE))
            .collect()
    }
    fn voice(&self, i: usize, w: Wire, key: u8) -> Voice {
        let m = self.m;
        let parts = m
            .copies
            .iter()
            .map(|c| {
                let (up, side) = self.part(i, w, key, c.0, 400);
                Part {
                    up,
                    side,
                    pick: Pick::default(),
                    size: c.1,
                    late: c.2,
                }
            })
            .collect();
        let turn = if m.frets > 0.0 {
            (i as f32 / m.strings.len() as f32 - 0.5) * 0.3
        } else {
            ((key as f32 - 60.0) / 40.0).clamp(-1.0, 1.0) * 0.5
        };
        Voice {
            parts,
            weights: self.shape.weights(self.at(i, key), f64::MAX),
            place: i,
            key,
            on: false,
            keep: 1.0,
            touch: 0,
            stretch: ((4.0 * std::f64::consts::PI * m.young * w.3).sqrt() / 4.0) as f32,
            tension: w.2 as f32,
            tense: 0.0,
            ajar: 0.0,
            leaving: false,
            pan: [(1.0 - turn).sqrt(), (1.0 + turn).sqrt()],
            extra: 1.0,
        }
    }
    fn at(&self, i: usize, key: u8) -> f64 {
        0.02 + self.m.apart
            * if self.m.frets > 0.0 {
                i as f64
            } else {
                f64::from(key) - 20.0
            }
    }
    #[cfg(test)]
    pub fn rings(&self, key: u8) -> bool {
        self.live.iter().any(|&n| {
            let v = &self.voices[usize::from(n)];
            v.on && v.key == key && v.keep == 1.0
        })
    }
    /// 鍵を弾く弦
    fn pick(&self, key: u8, busy: u32) -> (usize, Wire) {
        let s = self.m.strings;
        let k = f64::from(key);
        if self.m.frets > 0.0 {
            let mut can = (0..s.len())
                .rev()
                .filter(|&i| k >= s[i].0 - 0.01 && k <= s[i].0 + self.m.frets);
            let i = can
                .clone()
                .find(|i| busy >> i & 1 == 0)
                .or(can.next())
                .unwrap_or(0);
            let w = s[i];
            let down = (k - w.0).max(0.0);
            return (i, Wire(k, w.1 * (-down / 12.0).exp2(), w.2, w.3, w.4, w.5));
        }
        let j = s
            .iter()
            .position(|w| w.0 >= k)
            .unwrap_or(s.len() - 1)
            .max(1);
        let (a, b) = (s[j - 1], s[j]);
        let u = ((k - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        let mix = |a: f64, b: f64| (a.max(1e-12).ln() * (1.0 - u) + b.max(1e-12).ln() * u).exp();
        (
            0,
            Wire(
                k,
                mix(a.1, b.1),
                mix(a.2, b.2),
                mix(a.3, b.3),
                mix(a.4, b.4),
                std::array::from_fn(|i| mix(a.5[i], b.5[i])),
            ),
        )
    }
    fn part(&self, i: usize, w: Wire, key: u8, off: f64, most: usize) -> (Line, Line) {
        let x = self.at(i, key);
        let drain = |hz: f64| self.shape.drain(x, hz);
        let point = if self.m.point < 0.0 {
            -self.m.point * w.1
        } else {
            self.m.point.min(0.45 * w.1)
        };
        let touch = self.m.buzz.0 + if self.m.buzz.0 < 0.0 { w.1 } else { 0.0 };
        let hz = 440.0 * ((w.0 + off - 69.0) / 12.0).exp2();
        let span = Span {
            hz,
            length: w.1,
            tension: w.2 * (off / 6.0).exp2().min(1.5),
            ei: w.3,
            thick: w.4,
            eta: w.5,
            point,
            width: self.m.width,
            touch,
            gap: if touch > 0.0 && touch < w.1 {
                self.m.buzz.1
            } else {
                0.0
            },
            most,
            couple: 0.0,
            drain: &drain,
        };
        let up = Line::new(&span, f64::from(self.rate));
        let side = Line::new(
            &Span {
                hz: hz * (1.0 + 2.5e-4 * (0.5 + chance(300 + key as u64))),
                couple: self.m.side,
                gap: 0.0,
                ..span
            },
            f64::from(self.rate),
        );
        (up, side)
    }
    pub fn on(&mut self, key: u8, force: f32) {
        self.turn += 1;
        let lucky = |j: u64| chance(self.turn * 8 + j) as f32 - 0.5; // 人の手のばらつき
        if self.map[usize::from(key)].iter().all(|&n| n == NONE) {
            return;
        } // この楽器では出ない高さ
        let (mut busy, mut others, mut old) = (0u32, 0u32, None);
        for v in self
            .live
            .iter()
            .map(|&n| &self.voices[usize::from(n)])
            .filter(|v| v.on)
        {
            if v.keep == 1.0 {
                busy |= 1 << v.place;
                if v.key != key {
                    others |= 1 << v.place;
                }
            }
            if v.key == key {
                old = Some(v.place);
            }
        }
        // 同じ弦で弾き直す。その弦を別の鍵が使っていたら、空いた弦を選ぶ
        let old = old.filter(|&i| others >> i & 1 == 0);
        let i = if self.m.frets > 0.0 {
            old.unwrap_or_else(|| self.pick(key, busy).0)
        } else {
            0
        };
        let land = (-520.0 / self.rate).exp();
        if self.m.frets > 0.0 {
            for &n in &self.live {
                let v = &mut self.voices[usize::from(n)];
                if v.place == i && v.key != key && v.on {
                    v.keep = land;
                }
            }
        }
        let (m, rate) = (self.m, self.rate);
        let u = force.clamp(0.02, 1.0);
        let hand = if self.hands { even(m.name, key) } else { 1.0 };
        let n = self.map[usize::from(key)][i];
        let v = &mut self.voices[usize::from(n)];
        let again = v.on;
        if !self.live.contains(&n) {
            self.live.push(n);
        }
        for p in &mut v.parts {
            p.pick = Pick {
                at: -p.late * 1.0e-3 * rate * (1.3 - 0.6 * u),
                rise: (0.012 - 0.006 * u) * rate,
                slip: (m.slip.0 + (m.slip.1 - m.slip.0) * u.sqrt())
                    * (1.0 + 0.3 * lucky(0))
                    * 1.0e-3
                    * rate,
                force: (m.force.0 + (m.force.1 - m.force.0) * u.powf(1.5))
                    * p.size
                    * (1.0 + 0.1 * lucky(1))
                    * hand,
                from: p.pick.now,
                now: p.pick.now,
                on: true,
            };
            p.up.wake();
            p.side.wake();
        }
        (v.touch, v.keep, v.on, v.leaving) = (
            if again { (0.004 * rate) as usize } else { 0 },
            1.0,
            true,
            false,
        );
        let length = (m.slap.1 * 1.0e-3 * rate).max(1.0) as usize;
        self.slap = (length, length, m.slap.0 * (0.3 + 0.7 * u));
        self.click = m.click * (0.3 + 0.7 * u) * if again { 1.6 } else { 1.0 };
        self.last = usize::from(n);
    }
    fn string(&self, i: usize, key: u8) -> Wire {
        let w = self.m.strings[i];
        Wire(
            key.into(),
            w.1 * (-(f64::from(key) - w.0) / 12.0).exp2(),
            w.2,
            w.3,
            w.4,
            w.5,
        )
    }
    /// key の音を、すぐに止める
    pub fn cut(&mut self, key: u8) {
        for &n in &self.live {
            let v = &mut self.voices[usize::from(n)];
            if v.key == key {
                (v.on, v.ajar, v.tense, v.touch) = (false, 0.0, 0.0, 0);
                v.parts.iter_mut().for_each(|p| {
                    p.up.stop();
                    p.side.stop();
                    p.pick = Pick::default();
                });
            }
        }
    }
    /// 弦と胴の揺れを消す。部屋の響きは残す
    pub fn hush(&mut self) {
        for o in &mut self.open {
            o.line.stop();
            o.line.wake();
            o.moved = 0.0;
        }
        self.near.stop();
        self.after.stop();
        (self.slow, self.low, self.slap, self.click) = ([0.0; 2], [0.0; 2], (0, 1, 0.0), 0.0);
    }
    /// 部屋の響きを消す
    pub fn dry(&mut self) {
        self.hall.reset();
    }
    /// 弾いた弦が、まだ鳴っているか
    pub fn busy(&self) -> bool {
        let on = |&n: &u16| self.voices[usize::from(n)].on;
        self.live.iter().any(on)
    }
    /// いちばん長く残る倍音の減り方 1/s
    pub fn slowest(&self) -> f64 {
        self.slowest
    }
    /// 音を全部止める
    pub fn reset(&mut self) {
        for v in &mut self.voices {
            (v.on, v.ajar, v.tense, v.touch) = (false, 0.0, 0.0, 0);
            v.parts.iter_mut().for_each(|p| {
                p.up.stop();
                p.side.stop();
                p.pick = Pick::default();
            });
        }
        for o in &mut self.open {
            o.line.stop();
            o.line.wake();
            o.moved = 0.0;
        }
        self.near.stop();
        self.after.stop();
        self.hall.reset();
        self.live.clear();
        (
            self.slow, self.low, self.slap, self.click, self.soft, self.noise, self.count,
            self.turn,
        ) = ([0.0; 2], [0.0; 2], (0, 1, 0.0), 0.0, 0.0, 1, 0, 0);
    }
    pub fn off(&mut self, key: u8) {
        let s = self.m.stop;
        if s.0 == 0.0 {
            return;
        }
        let u = ((f32::from(key) - 40.0) / 50.0).clamp(0.0, 1.0);
        let keep = (-(s.0 + (s.1 - s.0) * u) / self.rate).exp();
        for &n in &self.live {
            let v = &mut self.voices[usize::from(n)];
            if v.key == key && v.keep == 1.0 {
                v.keep = keep;
            }
        }
    }
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let (m, rate) = (self.m, self.rate);
        let part = 1.0 - (-TAU * m.direct.1 / rate).exp();
        let slow = 1.0 - (-1.0 / (0.006 * rate)).exp();
        let calm = (-1.0 / (0.003 * rate)).exp();
        let soft = 1.0 - (-TAU * 5000.0 / rate).exp();
        let land = (-520.0 / rate).exp();
        let (ajar, shut) = (1.0 / (0.004 * rate), 1.0 / (0.02 * rate));
        let bend = (self.bend / 12.0).exp2() - 1.0;
        let extra = self.extra.clamp(0.05, 2.0);
        for &n in &self.live {
            let v = &mut self.voices[usize::from(n)];
            if v.extra != extra {
                v.extra = extra;
                v.parts.iter_mut().for_each(|p| {
                    p.up.ring(1.0 / extra - 1.0);
                    p.side.ring(1.0 / extra - 1.0);
                });
            }
        }
        for o in self.open.iter_mut().filter(|o| o.extra != extra) {
            o.extra = extra;
            o.line.ring(1.0 / extra - 1.0);
        }
        let mut dry = [[0.0f32; 32]; 2];
        for t in 0..n {
            self.count += 1;
            self.noise = self
                .noise
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let hiss = self.noise as i32 as f32 / 2_147_483_648.0;
            self.soft += soft * (hiss - self.soft);
            let mut hit = self.click * self.soft;
            self.click *= calm;
            if self.click < 1.0e-9 {
                self.click = 0.0;
            }
            if self.slap.0 > 0 {
                let u = 1.0 - self.slap.0 as f32 / self.slap.1 as f32;
                hit += self.slap.2 * (PI * u).sin() * (1.0 - m.slap.2 + m.slap.2 * 2.0 * self.soft);
                self.slap.0 -= 1;
            }
            if hit != 0.0 {
                self.near.push(&self.all, hit);
            }
            let mut under = [0.0f32; 2];
            for &n in &self.live {
                let v = &mut self.voices[usize::from(n)];
                if v.on {
                    let keep = if v.touch > 0 {
                        v.touch -= 1;
                        land
                    } else {
                        v.keep
                    };
                    let up = if self.together || usize::from(n) == self.last {
                        bend
                    } else {
                        0.0
                    };
                    let high = (1.0 + up) * (1.0 + v.tense / (2.0 * v.tension)) - 1.0;
                    let (mut f, mut s) = (0.0, 0.0);
                    for p in &mut v.parts {
                        let x = p.pick.next();
                        let (a, sa) = p.up.next(x * m.lean, 0.0, high, keep);
                        let (b, sb) =
                            p.side
                                .next(x * (1.0 - m.lean * m.lean).sqrt(), 0.0, high, keep);
                        f += a + b;
                        s += sa + sb;
                    }
                    v.tense += slow * (s * v.stretch - v.tense);
                    let moved = self.near.moving(&v.weights);
                    v.ajar = if v.leaving {
                        v.ajar - shut
                    } else {
                        (v.ajar + ajar).min(1.0)
                    };
                    if v.ajar <= 0.0 {
                        v.on = false;
                        v.tense = 0.0;
                        v.parts.iter_mut().for_each(|p| {
                            p.up.stop();
                            p.side.stop();
                        });
                        continue;
                    }
                    let heard = moved * v.ajar * v.ajar * (3.0 - 2.0 * v.ajar);
                    under[0] += heard * v.pan[0];
                    under[1] += heard * v.pan[1];
                    self.near.push(&v.weights, f);
                }
            }
            for o in &mut self.open {
                let moved = self.near.moving(&o.weights);
                let shake = moved - o.moved;
                o.moved = moved;
                let own = self.map[usize::from(o.key)]
                    .iter()
                    .any(|&n| n != NONE && self.voices[usize::from(n)].on);
                let (f, _) = o.line.next(0.0, shake, 0.0, if own { land } else { 1.0 });
                self.after.push(&o.weights, f);
            }
            let (x, y) = (self.near.next(), self.after.next());
            for c in 0..2 {
                self.slow[c] += part * (under[c] - self.slow[c]);
                let s = x[c] + y[c] + m.direct.0 * (under[c] - self.slow[c]);
                self.low[c] += (TAU * 30.0 / rate) * (s - self.low[c]);
                dry[c][t] = s - self.low[c];
            }
            if self.count.is_multiple_of(512) {
                self.live.retain(|&n| self.voices[usize::from(n)].on);
                for &n in &self.live {
                    let v = &mut self.voices[usize::from(n)];
                    if v.parts.iter().any(|p| p.pick.on) {
                        continue;
                    }
                    v.parts.iter_mut().for_each(|p| {
                        p.up.check();
                        p.side.check();
                    });
                    v.leaving = v.parts.iter().all(|p| !p.up.alive && !p.side.alive);
                }
            }
        }
        let mut far = [[0.0f32; 32]; 2];
        self.hall.next(&dry, n, &mut far);
        for c in 0..2 {
            for t in 0..n {
                out[c][t] = dry[c][t] + self.room * 0.085 * far[c][t];
            }
        }
    }
}
