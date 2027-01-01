//! 弦を、磁石の拾い手か響板で聴く楽器。弦は揺れ方の集まりとして、1 刻みずつ正確に進める
use crate::body::{Body, Shape, Wood};
use crate::levels::level;
use crate::string::{LANES, Lane};
use grand_engine::{conv::Conv, design::room};
use std::f64::consts::{PI, TAU};

/// 弦：鍵、長さ m、1 m の重さ kg、芯の太さ m
#[derive(Clone, Copy)]
pub struct Wire(pub f64, pub f64, pub f64, pub f64);
#[derive(Clone, Copy)]
pub enum Play {
    /// はじく：端からの長さ m、弱・強の力 N、離れる時間 ms
    Pluck {
        at: f64,
        force: (f32, f32),
        slip: (f32, f32),
    },
    /// 金具が弦を突き上げて、そのまま弦の端になる：弱・強の速さ m/s、止まるまでの時間 ms
    Push { speed: (f32, f32), stop: (f32, f32) },
}
#[derive(Clone, Copy)]
pub enum Hear {
    /// 磁石と巻き線：端からの位置 m と強さ、弦までのすき間 m、磁石の中心からのずれ m、巻き線の共鳴 Hz と Q
    Coil {
        at: &'static [(f64, f32)],
        gap: f32,
        side: f32,
        hz: f32,
        q: f32,
    },
    Board(Wood),
}
/// 巻き線を通る磁束。x は、弦が離れた分の、すき間に対する比
fn flux(x: f32) -> f32 {
    1.0 / (1.0 + x.clamp(-0.7, 4.0)).powi(2)
}
impl Hear {
    /// 弦が止まっているときの磁束
    fn rest(&self) -> f32 {
        match self {
            Hear::Coil { gap, side, .. } => flux(side / gap),
            Hear::Board(_) => 0.0,
        }
    }
}
/// 増幅器とスピーカー。drive が 0 なら通さない
#[derive(Clone, Copy)]
pub struct Amp {
    pub drive: f32,
    pub low: f32,           // これより低い音を減らす Hz
    pub cone: f32,          // スピーカーの低い共鳴 Hz
    pub bright: (f32, f32), // 明るい山 Hz、dB
    pub top: f32,           // これより高い音は出ない Hz
}
#[derive(Clone, Copy)]
pub struct Make {
    pub name: &'static str,
    pub keys: (u8, u8),
    pub wires: &'static [Wire],
    pub frets: f64, // 0 なら 1 鍵に 1 組
    pub pair: f32,  // 2 本目の弦の高さのずれ セント。0 なら 1 本
    pub play: Play,
    pub hear: Hear,
    pub loss: (f64, f64, f64), // 減り方 1/s：一定、1 kHz での増え方（周波数の 1 乗、2 乗）
    pub off: f64,              // 離した後の減り方 1/s
    pub amp: Amp,
    pub room: f32,
}

#[derive(Clone, Copy, Default)]
struct Filter {
    c: [f32; 5],
    s: [f32; 2],
}
impl Filter {
    fn next(&mut self, x: f32) -> f32 {
        let y = self.c[0] * x + self.s[0];
        self.s[0] = self.c[1] * x - self.c[3] * y + self.s[1];
        self.s[1] = self.c[2] * x - self.c[4] * y;
        y
    }
    fn new(kind: Kind, hz: f32, q: f32, db: f32, rate: f32) -> Filter {
        let w = TAU as f32 * hz.min(0.45 * rate) / rate;
        let (s, c) = w.sin_cos();
        let (a, k) = (s / (2.0 * q), 10.0f32.powf(db / 40.0));
        let (b, d) = match kind {
            Kind::Low => (
                [0.5 * (1.0 - c), 1.0 - c, 0.5 * (1.0 - c)],
                [1.0 + a, -2.0 * c, 1.0 - a],
            ),
            Kind::High => (
                [0.5 * (1.0 + c), -1.0 - c, 0.5 * (1.0 + c)],
                [1.0 + a, -2.0 * c, 1.0 - a],
            ),
            Kind::Peak => (
                [1.0 + a * k, -2.0 * c, 1.0 - a * k],
                [1.0 + a / k, -2.0 * c, 1.0 - a / k],
            ),
        };
        Filter {
            c: [
                b[0] / d[0],
                b[1] / d[0],
                b[2] / d[0],
                d[1] / d[0],
                d[2] / d[0],
            ],
            s: [0.0; 2],
        }
    }
}
enum Kind {
    Low,
    High,
    Peak,
}

/// 1 本の弦の、1 方向の揺れ
#[derive(Clone)]
struct Line {
    now: Vec<[Lane; 2]>,  // 速さ、角周波数 × 位置
    turn: Vec<[Lane; 2]>, // 1 刻みで回る量
    w: Vec<Lane>,
    push: Vec<Lane>,     // 力 1 が速さに足す量
    see: Vec<Vec<Lane>>, // 拾う場所ごとの、位置の出方
}
impl Line {
    fn step(&mut self, force: f32, out: &mut [f32]) {
        for ((n, t), p) in self.now.iter_mut().zip(&self.turn).zip(&self.push) {
            for i in 0..LANES {
                let (v, x) = (n[0][i] + force * p[i], n[1][i]);
                n[0][i] = t[0][i] * v - t[1][i] * x;
                n[1][i] = t[1][i] * v + t[0][i] * x;
            }
        }
        for (o, see) in out.iter_mut().zip(&self.see) {
            let mut sum = [0.0f32; LANES];
            for (n, s) in self.now.iter().zip(see) {
                (0..LANES).for_each(|i| sum[i] += s[i] * n[1][i]);
            }
            *o += sum.iter().sum::<f32>();
        }
    }
}
struct Voice {
    lines: Vec<(Line, f32)>, // 揺れと、はたらく力の割合
    key: u8,
    place: usize,
    at: f64, // 響板の上の位置
    hz: f64,
    fall: Vec<f64>,
    held: bool,
    on: bool,
    age: f32,
    force: f32,
    from: f32, // 突き上げた量 m
    old: f32,  // 離した後、0 へ戻っていく量 m
    dice: u32,
    was: Vec<f32>,
    quiet: f32,
    gain: f32,
}

pub struct Player {
    m: Make,
    rate: f32,
    voices: Vec<Voice>,
    body: Option<(Shape, Body)>,
    weights: Vec<(Vec<Lane>, [f32; 2])>, // 鍵ごとの響板の押し方と、押した力の半刻み分の速さ
    coil: Filter,
    tone: [Filter; 5],
    was: f32, // 増幅器の前の入力
    hall: Conv,
    pub bend: f32,
    bent: f32,
    pub room: f32,
    pub even: bool,
    pub clean: bool, // 増幅器を曲げない。音量をそろえる表を作るときに使う
    count: usize,
}
fn mix(p: (f32, f32), x: f32) -> f32 {
    p.0 + (p.1 - p.0) * x
}
impl Make {
    /// 鍵を出す弦：何本目か、弦、押さえた後の長さ
    fn wire(&self, key: u8, busy: u32) -> (usize, Wire, f64) {
        let k = f64::from(key);
        if self.frets > 0.0 {
            let can = |i: &usize| (0.0..=self.frets).contains(&(k - self.wires[*i].0));
            let all: Vec<usize> = (0..self.wires.len()).rev().filter(can).collect();
            let i = all
                .iter()
                .copied()
                .find(|i| busy >> i & 1 == 0)
                .unwrap_or(all[0]);
            let w = self.wires[i];
            return (i, w, w.1 * (-(k - w.0) / 12.0).exp2());
        }
        let j = self
            .wires
            .iter()
            .position(|w| w.0 >= k)
            .unwrap_or(self.wires.len() - 1)
            .max(1);
        let (a, b) = (self.wires[j - 1], self.wires[j]);
        let u = (k - a.0) / (b.0 - a.0);
        let go = |a: f64, b: f64| (a.ln() * (1.0 - u) + b.ln() * u).exp();
        let w = Wire(k, go(a.1, b.1), go(a.2, b.2), go(a.3, b.3));
        (0, w, w.1)
    }
}
impl Player {
    pub fn new(m: Make, rate: f64) -> Player {
        let body = if let Hear::Board(wood) = m.hear {
            let shape = Shape::new(&wood, rate);
            let body = Body::new(&shape, rate);
            Some((shape, body))
        } else {
            None
        };
        let r = rate as f32;
        let coil = if let Hear::Coil { hz, q, .. } = m.hear {
            Filter::new(Kind::Low, hz, q, 0.0, r)
        } else {
            Filter::default()
        };
        let a = m.amp;
        let mut p = Player {
            m,
            rate: r,
            voices: Vec::new(),
            body,
            weights: Vec::new(),
            coil,
            tone: [
                Filter::new(Kind::High, a.low, 0.7, 0.0, r),
                Filter::new(Kind::Peak, a.cone, 1.2, 4.0, r),
                Filter::new(Kind::Peak, a.bright.0, 1.0, a.bright.1, r),
                Filter::new(Kind::Low, a.top, 0.6, 0.0, r),
                Filter::new(Kind::Low, a.top, 1.2, 0.0, r),
            ],
            was: 0.0,
            hall: Conv::new(&room(rate)),
            bend: 0.0,
            bent: 0.0,
            room: 1.0,
            even: true,
            clean: false,
            count: 0,
        };
        // 演奏中にメモリを確保しないように、押さえられる場所を全部用意しておく
        for key in m.keys.0..=m.keys.1 {
            let places = if m.frets > 0.0 { m.wires.len() } else { 1 };
            for i in 0..places {
                if m.frets > 0.0 && !(0.0..=m.frets).contains(&(f64::from(key) - m.wires[i].0)) {
                    continue;
                }
                let busy = if m.frets > 0.0 { !(1u32 << i) } else { 0 };
                let v = p.voice(key, busy);
                if let Some((shape, _)) = &p.body {
                    let w = shape.weights(v.at, f64::MAX);
                    // 響板は力を加える前の速さを返すので、刻みの真ん中の値になるように半刻み分を足す
                    let mut quick = Body::new(shape, 1.0e9);
                    quick.push(&w, 1.0);
                    let half = quick.next().map(|x| x * 0.5e9 / r);
                    p.weights.push((w, half));
                }
                p.voices.push(v);
            }
        }
        p
    }
    fn voice(&self, key: u8, busy: u32) -> Voice {
        let (place, wire, long) = self.m.wire(key, busy);
        let hz = 440.0 * ((f64::from(key) - 69.0) / 12.0).exp2();
        let Wire(_, _, mu, core) = wire;
        let tension = mu * (2.0 * long * hz).powi(2);
        // 曲げ硬さで、高い倍音ほど上へずれる
        let ei = 2.0e11 * PI * core.powi(4) / 64.0;
        let stiff = PI * PI * ei / (tension * long * long);
        let rate = f64::from(self.rate);
        let count = (1..200)
            .take_while(|&n| {
                hz * n as f64 * (1.0 + stiff * (n * n) as f64).sqrt() < 0.42 * rate.min(48_000.0)
            })
            .count();
        let full = count.next_multiple_of(LANES);
        let (loss, lin, sq) = self.m.loss;
        let wave = |n: usize| hz * n as f64 * (1.0 + stiff * (n * n) as f64).sqrt();
        let fall: Vec<f64> = (1..=full)
            .map(|n| loss + lin * wave(n) * 1.0e-3 + sq * (wave(n) * 1.0e-3).powi(2))
            .collect();
        let lanes = |f: &dyn Fn(usize) -> f64| -> Vec<Lane> {
            (0..full / LANES)
                .map(|j| {
                    std::array::from_fn(|i| {
                        let n = j * LANES + i + 1;
                        if n <= count { f(n) as f32 } else { 0.0 }
                    })
                })
                .collect()
        };
        let line = |side: bool, cents: f64| {
            let up = (cents / 1200.0).exp2();
            // 揺れ方 n の重さは、弦の半分
            let mass = 0.5 * mu * long;
            let push = match self.m.play {
                Play::Pluck { at, .. } => {
                    let at = at.min(0.45 * long);
                    lanes(&|n| {
                        let wide = 0.0015 * n as f64 * PI / long;
                        (n as f64 * PI * at / long).sin() * (-0.5 * wide * wide).exp() / mass / rate
                    })
                }
                // 端の動き y は、揺れ方 n を T nπ/L y の力で押すのと同じ。
                // 位置は駒から測り、金具は反対の端にあるので、偶数番目は向きが逆になる
                Play::Push { .. } => lanes(&|n| {
                    ((n % 2 * 2) as f64 - 1.0) * tension * n as f64 * PI / long / mass / rate
                }),
            };
            let see = match self.m.hear {
                Hear::Coil { at, .. } => at
                    .iter()
                    .map(|&(x, _)| {
                        lanes(&|n| {
                            let k = n as f64 * PI / long;
                            let wide = 0.5 * 0.007 * k; // 磁石が拾う幅
                            (k * x.min(0.9 * long)).sin() * wide.sin() / wide / (TAU * wave(n))
                        })
                    })
                    .collect(),
                // 駒を押す力
                Hear::Board(_) => {
                    vec![lanes(&|n| tension * n as f64 * PI / long / (TAU * wave(n)))]
                }
            };
            Line {
                now: vec![[[0.0; LANES]; 2]; full / LANES],
                turn: vec![[[0.0; LANES]; 2]; full / LANES],
                w: lanes(&|n| TAU * wave(n) * up * if side { 1.0004 } else { 1.0 }),
                push,
                see,
            }
        };
        let mut lines = vec![(line(false, 0.0), 1.0)];
        match self.m.play {
            // はじく向きは斜めなので、横にも揺れる。磁石は横の揺れをほとんど拾わない
            Play::Pluck { .. } => lines.push((line(true, 0.0), 0.45)),
            Play::Push { .. } if self.m.pair != 0.0 => {
                lines.push((line(false, f64::from(self.m.pair)), 0.9))
            }
            Play::Push { .. } => {}
        }
        let spots = lines[0].0.see.len();
        let mut v = Voice {
            lines,
            key,
            place,
            at: 0.05 + 0.006 * f64::from(key - self.m.keys.0),
            hz,
            fall,
            held: false,
            on: false,
            age: 0.0,
            force: 0.0,
            from: 0.0,
            old: 0.0,
            dice: u32::from(key) * 7919 + 1,
            was: vec![0.0; spots],
            quiet: 0.0,
            gain: 1.0,
        };
        self.tune(&mut v);
        v
    }
    /// いまの高さと減り方に合わせる
    fn tune(&self, v: &mut Voice) {
        let (up, rate) = (f64::from(self.bend / 12.0).exp2(), f64::from(self.rate));
        let extra = if v.held { 0.0 } else { self.m.off };
        for (l, _) in &mut v.lines {
            for (j, (t, w)) in l.turn.iter_mut().zip(&l.w).enumerate() {
                for i in 0..LANES {
                    let size = (-(v.fall[j * LANES + i] + extra) / rate).exp();
                    let (s, c) = (f64::from(w[i]) * up / rate).sin_cos();
                    (t[0][i], t[1][i]) = ((size * c) as f32, (size * s) as f32);
                }
            }
        }
    }
    pub fn keys(&self) -> std::ops::RangeInclusive<u8> {
        self.m.keys.0..=self.m.keys.1
    }
    pub fn on(&mut self, key: u8, force: f32) {
        if !self.keys().contains(&key) {
            return;
        }
        let i = if self.m.frets > 0.0 {
            // 同じ高さを弾き直すときは同じ弦、ほかは空いた弦を、高い弦から選ぶ
            let mut busy = 0;
            self.voices
                .iter()
                .filter(|v| v.held && v.key != key)
                .for_each(|v| busy |= 1 << v.place);
            let again = self
                .voices
                .iter()
                .position(|v| v.key == key && v.on && busy >> v.place & 1 == 0);
            let place = self.m.wire(key, busy).0;
            again.unwrap_or_else(|| {
                self.voices
                    .iter()
                    .position(|v| v.key == key && v.place == place)
                    .unwrap()
            })
        } else {
            usize::from(key - self.m.keys.0)
        };
        let place = self.voices[i].place;
        for j in 0..self.voices.len() {
            // その弦で鳴っていたほかの音は、指が触れて消える
            if self.m.frets > 0.0 && j != i && self.voices[j].on && self.voices[j].place == place {
                let mut v = std::mem::replace(&mut self.voices[j], Voice::none());
                v.held = false;
                self.tune(&mut v);
                self.voices[j] = v;
            }
        }
        let gain = if self.even {
            level(self.m.name, key)
        } else {
            1.0
        };
        let mut v = std::mem::replace(&mut self.voices[i], Voice::none());
        if !v.on {
            v.was.fill(self.m.hear.rest());
            v.lines
                .iter_mut()
                .for_each(|l| l.0.now.fill([[0.0; LANES]; 2]));
            (v.from, v.old) = (0.0, 0.0);
        }
        // 金具は、いちど離れてから突き直す。前に突き上げた分は、離したときと同じように戻る
        (v.from, v.old) = (0.0, v.old + v.from);
        (v.held, v.on, v.age, v.force, v.quiet, v.gain) =
            (true, true, 0.0, force.clamp(0.02, 1.0), 1.0, gain);
        self.tune(&mut v);
        self.voices[i] = v;
    }
    /// 押さえられて鳴っている音の数
    #[cfg(test)]
    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|v| v.held).count()
    }
    pub fn off(&mut self, key: u8) {
        for i in 0..self.voices.len() {
            if self.voices[i].key == key && self.voices[i].held {
                let mut v = std::mem::replace(&mut self.voices[i], Voice::none());
                v.held = false;
                self.tune(&mut v);
                self.voices[i] = v;
            }
        }
    }
    pub fn reset(&mut self) {
        let rest = self.m.hear.rest();
        for v in &mut self.voices {
            (v.on, v.held, v.from, v.old) = (false, false, 0.0, 0.0);
            v.dice = u32::from(v.key) * 7919 + 1;
            v.lines
                .iter_mut()
                .for_each(|l| l.0.now.fill([[0.0; LANES]; 2]));
            v.was.fill(rest);
        }
        if let Some((_, b)) = &mut self.body {
            b.stop();
        }
        self.coil.s = [0.0; 2];
        self.tone.iter_mut().for_each(|f| f.s = [0.0; 2]);
        (self.was, self.count) = (0.0, 0);
        self.hall.reset();
    }
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        if self.bend != self.bent {
            self.bent = self.bend;
            for i in 0..self.voices.len() {
                if !self.voices[i].on {
                    continue;
                }
                let mut v = std::mem::replace(&mut self.voices[i], Voice::none());
                self.tune(&mut v);
                self.voices[i] = v;
            }
        }
        let (m, rate) = (self.m, self.rate);
        let mut dry = [[0.0f32; 32]; 2];
        for y in 0..n {
            let (mut sum, mut near) = (0.0, [0.0f32; 2]);
            for (j, v) in self.voices.iter_mut().enumerate().filter(|v| v.1.on) {
                let f = v.drive(m.play, rate);
                let mut seen = [0.0f32; 2];
                let spots = v.was.len();
                match m.hear {
                    Hear::Coil { at, gap, side, .. } => {
                        for (l, part) in &mut v.lines {
                            let mut one = [0.0f32; 2];
                            l.step(f * *part, &mut one[..spots]);
                            // 横の揺れは、磁石にはわずかにしか見えない
                            let k = if *part < 0.5 { 0.15 } else { 1.0 };
                            (0..spots).for_each(|i| seen[i] += k * one[i]);
                        }
                        for i in 0..spots {
                            // 磁束は、弦が磁石に近いほど強い。その変化が電圧になる
                            let flux = flux((seen[i] + side) / gap);
                            sum += v.gain * at[i].1 * (flux - v.was[i]) * rate * 1.0e-3;
                            v.was[i] = flux;
                        }
                    }
                    Hear::Board(_) => {
                        for (l, part) in &mut v.lines {
                            l.step(f * *part, &mut seen[..1]);
                        }
                        let (_, body) = self.body.as_mut().unwrap();
                        let (w, half) = &self.weights[j];
                        body.push(w, v.gain * seen[0]);
                        (0..2).for_each(|c| near[c] += half[c] * v.gain * seen[0]);
                    }
                }
                v.age += 1.0;
                v.quiet = (v.quiet * 0.998).max(v.loud());
            }
            if let Some((_, body)) = &mut self.body {
                let [a, b] = body.next();
                (dry[0][y], dry[1][y]) = (a + near[0], b + near[1]);
            } else {
                let mut x = self.coil.next(sum);
                if m.amp.drive > 0.0 {
                    x = self.tone[0].next(x) * m.amp.drive;
                    // 真空管の曲がり。2 点の間の平均を使うと、折り返しの雑音が減る
                    let area = |x: f32| x.abs() + (-2.0 * x.abs()).exp().ln_1p();
                    let d = x - self.was;
                    let bent = if self.clean {
                        x
                    } else if d.abs() < 1.0e-2 {
                        (0.5 * (x + self.was)).tanh()
                    } else {
                        (area(x) - area(self.was)) / d
                    };
                    self.was = x;
                    x = self.tone[1..]
                        .iter_mut()
                        .fold(bent / m.amp.drive, |x, f| f.next(x));
                }
                (dry[0][y], dry[1][y]) = (x, x);
            }
            self.count += 1;
            if self.count.is_multiple_of(256) {
                // ごく小さい値は計算を遅くするので、決まった時刻に 0 にする
                for l in self
                    .voices
                    .iter_mut()
                    .filter(|v| v.on)
                    .flat_map(|v| &mut v.lines)
                {
                    for x in l.0.now.as_flattened_mut().as_flattened_mut() {
                        if x.abs() < 1.0e-12 {
                            *x = 0.0;
                        }
                    }
                }
            }
            if self.count.is_multiple_of(32) {
                self.voices
                    .iter_mut()
                    .filter(|v| v.on && !v.held && v.quiet < 1.0e-7)
                    .for_each(|v| v.on = false);
            }
        }
        let mut wet = [[0.0; 32]; 2];
        self.hall.next(&dry, n, &mut wet);
        for c in 0..2 {
            (0..n)
                .for_each(|i| out[c][i] = 0.7 * dry[c][i] + 0.085 * self.room * m.room * wet[c][i]);
        }
    }
}
impl Voice {
    fn none() -> Voice {
        Voice {
            lines: Vec::new(),
            key: 255,
            place: 0,
            at: 0.0,
            hz: 0.0,
            fall: Vec::new(),
            held: false,
            on: false,
            age: 0.0,
            force: 0.0,
            from: 0.0,
            old: 0.0,
            dice: 0,
            was: Vec::new(),
            quiet: 0.0,
            gain: 1.0,
        }
    }
    fn loud(&self) -> f32 {
        // 基音の側の 8 つだけを見る
        self.lines
            .iter()
            .map(|(l, _)| l.now[0][0].iter().fold(0.0f32, |m, x| m.max(x.abs())))
            .fold(0.0, f32::max)
    }
    /// 指・爪・金具のはたらき。はじく力 N、または端の位置 m
    fn drive(&mut self, play: Play, rate: f32) -> f32 {
        let t = self.age / rate * 1000.0;
        let u = self.force;
        match play {
            Play::Pluck { force, slip, .. } => {
                let (rise, slip) = (
                    10.0 - 4.0 * u,
                    mix(slip, u.sqrt()) * (330.0 / self.hz as f32).powf(0.25).min(1.4),
                );
                let size = mix(force, u.powf(1.5));
                if t < rise {
                    let x = t / rise;
                    size * x * x * (3.0 - 2.0 * x)
                } else if t < rise + slip {
                    size * (0.5 + 0.5 * (std::f32::consts::PI * (t - rise) / slip).cos())
                } else {
                    0.0
                }
            }
            Play::Push { speed, stop } => {
                // 金具が離れると、端は元へ戻る
                self.old *= (-1000.0 / (2.0 * rate)).exp();
                if !self.held {
                    self.old += std::mem::take(&mut self.from);
                    return self.old;
                }
                let stop = mix(stop, u);
                let far = mix(speed, u * u) * stop * 1.0e-3;
                let x = (t / stop).min(1.0);
                // ぶつかった瞬間の速さから、なめらかに止まる
                self.from = far * 0.5 * (1.0 - (1.0 - x) * (1.0 - x));
                self.from + self.old
            }
        }
    }
}
