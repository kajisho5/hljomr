//! 弓で弾く楽器。全部の弦がいつも駒でつながり、弾いていない弦も鳴る

use crate::body::{Body, Lane, Shape, Wood};
use crate::even::even;
use crate::string::{Hand, Line2};
use grand_engine::{conv::Conv, design::room};
use std::f32::consts::TAU;
use std::f64::consts::PI;
const FINE: f64 = 192_000.0; // 弦を計算する細かさ Hz
#[derive(Clone, Copy)]
pub struct Make {
    pub name: &'static str,
    pub strings: &'static [(f64, f64)], // 開放弦の鍵、張力 N。低い順
    pub length: f64,                    // m
    pub wood: Wood,
    pub dull: (f64, f64),         // 駒、指で高い音が減る境目 Hz
    pub q: (f32, f32),            // 指で押さえた弦、開放弦
    pub beta: (f32, f32),         // 弓の位置。弱く、強く
    pub speed: (f32, f32),        // 弓の速さ m/s
    pub press: (f32, f32),        // 弓の力。出せる上限に対する割合
    pub start: (f32, f32),        // 弓が速さに乗るまで ms。弱く、強く
    pub turn: f32,                // 弓を返す ms
    pub vibrato: (f32, f32, f32), // Hz、深さ セント、始まるまで s
    pub slide: (f32, f32),        // 指を動かす ms。基本、1 半音ごと
    pub grit: f32,                // 摩擦のむら
    pub open: bool,               // 開放弦を普通に使う
    pub room: f32,
    pub nip: f32,  // 音の頭で弓を食い込ませる分
    pub pace: f32, // これより高い音では、松やにの温まりと冷めが周期に合わせて速くなる Hz
}
struct Course {
    line: Line2,
    z: f32,
    open: f32,
    weights: Vec<Lane>,
    key: f32,
    goal: f32,
    glide: f32,
    held: bool,
    bowed: bool,
    since: f32,
    speed: f32,
    aim: f32,
    rate: f32,
    force: f32,
    level: f32,
    beta: f32,
    phase: f32,
    wander: [f32; 3],
    deep: f32,
    born: usize,
    number: u8,
    bridge: f32,
    tune: f32,
    ease: f32,
    bite: f32,
}
/// 弦が滑り終えた時刻の記録。測るときだけ使う（演奏中はメモリを確保しない）
#[derive(Default)]
pub struct Watch {
    pub tick: u64, // 弦の計算の刻みの数
    loose: u64,
    pub caught: Vec<u64>,
}
pub struct Player {
    pub watch: Option<Watch>,
    pub hands: bool,       // 鍵ごとの手加減を使うか
    down: [(u8, f32); 16], // 押している鍵と強さ。古い順
    downs: usize,
    m: Make,
    rate: f32,
    over: usize,
    strings: Vec<Course>,
    body: Body,
    hall: Conv,
    way: f32,
    noise: u32,
    count: usize,
    low: [f32; 2],
    last: usize,
    pub bend: f32,
    pub vibrato: f32,   // ビブラートの深さ。1 が標準
    pub together: bool, // ピッチベンドを、最後に弾いた弦だけでなく、鳴っている全部の弦に掛ける
    pub room: f32,
}
fn hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}
impl Player {
    pub fn new(m: Make, rate: f64) -> Player {
        let shape = Shape::new(&m.wood, rate);
        let over = (FINE / rate).round().max(1.0) as usize;
        let strings = m
            .strings
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let f = f64::from(hz(s.0 as f32));
                let z = s.1 / (2.0 * m.length * f);
                let mut line = Line2::new(z, rate * over as f64, m.dull, 7 + i as u32 * 977);
                line.hold(m.q.1);
                line.pace = m.pace;
                Course {
                    line,
                    z: z as f32,
                    open: s.0 as f32,
                    weights: shape.weights(0.02 + 0.011 * i as f64, f64::MAX),
                    key: s.0 as f32,
                    goal: s.0 as f32,
                    glide: 1.0,
                    held: false,
                    bowed: false,
                    since: 0.0,
                    speed: 0.0,
                    aim: 0.0,
                    rate: 1.0,
                    force: 0.0,
                    level: 0.0,
                    beta: 0.1,
                    phase: i as f32,
                    wander: [0.0; 3],
                    deep: 0.0,
                    born: 0,
                    number: 0,
                    bridge: 0.0,
                    tune: 7.0,
                    ease: 1.0,
                    bite: 0.0,
                }
            })
            .collect();
        Player {
            watch: None,
            hands: true,
            body: Body::new(&shape, rate),
            hall: Conv::new(&room(rate)),
            m,
            rate: rate as f32,
            over,
            strings,
            down: [(0, 0.0); 16],
            downs: 0,
            way: 1.0,
            noise: 1,
            count: 0,
            low: [0.0; 2],
            last: 0,
            bend: 0.0,
            vibrato: 1.0,
            together: false,
            room: m.room,
        }
    }
    #[cfg(test)]
    pub fn keys(&self) -> Vec<u8> {
        (self.m.strings[0].0 as u8..=self.m.strings[self.m.strings.len() - 1].0 as u8 + 24)
            .collect()
    }
    /// いま弾いている弦が、弓につかまれているか
    #[cfg(test)]
    pub fn stuck(&self) -> bool {
        self.strings[self.last].line.stuck
    }
    fn pick(&self, key: u8) -> usize {
        let k = f32::from(key);
        let n = self.m.strings.len();
        (0..n)
            .rev()
            .find(|&i| k > self.strings[i].open + if self.m.open || i == 0 { -0.5 } else { 0.5 })
            .unwrap_or(0)
    }
    /// 押している鍵の一覧から外す
    fn lift(&mut self, key: u8) {
        if let Some(i) = self.down[..self.downs].iter().position(|d| d.0 == key) {
            self.down.copy_within(i + 1..self.downs, i);
            self.downs -= 1;
        }
    }
    pub fn on(&mut self, key: u8, force: f32) {
        self.lift(key);
        if self.downs == self.down.len() {
            self.lift(self.down[0].0);
        }
        self.down[self.downs] = (key, force);
        self.downs += 1;
        let now = self.count;
        let soon = (0.03 * self.rate) as usize;
        let mut i = self.pick(key);
        let held = |c: &Course| c.held && c.bowed;
        let chord = self.strings.iter().any(|c| held(c) && now - c.born < soon);
        if chord && held(&self.strings[i]) {
            // 重音。空いている隣の弦で押さえる
            if let Some(j) = (0..self.strings.len())
                .rev()
                .find(|&j| !held(&self.strings[j]) && f32::from(key) >= self.strings[j].open)
            {
                i = j;
            }
        }
        let slur = !chord && self.strings.iter().any(held);
        let m = self.m;
        let u = force.clamp(0.02, 1.0);
        if !slur && !chord {
            self.way = -self.way;
        }
        let mut carry = None;
        if slur {
            for (j, c) in self
                .strings
                .iter_mut()
                .enumerate()
                .filter(|(j, c)| *j != i && c.bowed)
            {
                let _ = j;
                carry = Some((c.speed, c.key));
                c.held = false;
                c.aim = c.speed * 0.5;
                c.level = 0.0;
                c.rate = 1.0 - (-1.0 / (0.03 * self.rate)).exp();
            }
        }
        let way = self.way;
        let c = &mut self.strings[i];
        let fresh = !c.bowed;
        let stay = slur && c.held;
        let goal = f32::from(key);
        let ms = if stay {
            m.slide.0 + m.slide.1 * (goal - c.key).abs()
        } else {
            4.0
        };
        c.glide = 1.0 - (-1.0 / (ms * 0.35e-3 * self.rate)).exp();
        c.goal = goal;
        if fresh {
            c.key = goal;
        }
        c.line.hold(if goal - c.open < 0.5 { m.q.1 } else { m.q.0 });
        if !stay {
            c.born = now;
            c.deep = if slur { 0.4 } else { 0.0 };
        }
        let speed = m.speed.0 + (m.speed.1 - m.speed.0) * u;
        c.beta = m.beta.0 + (m.beta.1 - m.beta.0) * u;
        c.level = m.press.0 + (m.press.1 - m.press.0) * u;
        // 力の上限は速さに比例するので、力も同じだけ加減される。0.05 m/s より遅い弓では、力は 0.05 m/s のときから下がらない
        let hand = if self.hands { even(m.name, key) } else { 1.0 };
        c.aim = way * speed * hand;
        let ms = if stay {
            60.0
        } else if slur {
            14.0
        } else if fresh {
            m.start.0 + (m.start.1 - m.start.0) * u
        } else {
            m.turn
        };
        c.rate = 1.0 - (-1.0 / (ms * 0.5e-3 * self.rate)).exp();
        if let (Some((v, _)), true) = (carry, fresh) {
            c.speed = v * 0.6;
        }
        (c.held, c.bowed, c.since, c.number) = (true, true, if stay { c.since } else { 0.0 }, key);
        c.bite = 1.0;
        self.last = i;
    }
    /// key の音を、すぐに止める
    pub fn cut(&mut self, key: u8) {
        self.lift(key);
        for c in self
            .strings
            .iter_mut()
            .filter(|c| c.bowed && c.number == key)
        {
            c.line.stop();
            (c.held, c.bowed) = (false, false);
            (c.speed, c.aim, c.force, c.level) = (0.0, 0.0, 0.0, 0.0);
        }
    }
    /// 弦と胴の揺れを消す。部屋の響きは残す
    pub fn hush(&mut self) {
        for c in &mut self.strings {
            c.line.stop();
            c.bridge = 0.0;
        }
        self.body.stop();
        self.low = [0.0; 2];
    }
    /// 部屋の響きを消す
    pub fn dry(&mut self) {
        self.hall.reset();
    }
    /// 弓が弦に触れているか
    pub fn busy(&self) -> bool {
        self.strings.iter().any(|c| c.bowed)
    }
    /// 弓を離したあと、いちばん長く残る弦の減り方 1/s
    pub fn slowest(&self) -> f64 {
        let fall = |c: &Course| f64::from(hz(c.open)) * (0.002 + PI / f64::from(self.m.q.1));
        self.strings.iter().map(fall).fold(f64::MAX, f64::min)
    }
    /// 音を全部止める
    pub fn reset(&mut self) {
        for (i, c) in self.strings.iter_mut().enumerate() {
            c.line.stop();
            c.line.hold(self.m.q.1);
            (c.bite, c.glide, c.rate, c.beta, c.number) = (0.0, 1.0, 1.0, 0.1, 0);
            (
                c.key, c.goal, c.held, c.bowed, c.since, c.speed, c.aim, c.force, c.level,
            ) = (c.open, c.open, false, false, 0.0, 0.0, 0.0, 0.0, 0.0);
            (c.phase, c.wander, c.deep, c.born, c.bridge, c.tune, c.ease) =
                (i as f32, [0.0; 3], 0.0, 0, 0.0, 7.0, 1.0);
        }
        self.downs = 0;
        self.body.stop();
        self.hall.reset();
        (self.way, self.noise, self.count, self.low, self.last) = (1.0, 1, 0, [0.0; 2], 0);
    }
    pub fn off(&mut self, key: u8) {
        self.lift(key);
        let sounding = |key: u8| self.strings.iter().any(|c| c.held && c.number == key);
        if sounding(key) {
            // 前から押している鍵があれば、つないで戻る
            let back = self.down[..self.downs].iter().rev();
            if let Some(&(key, force)) = back.clone().find(|d| !sounding(d.0)) {
                self.on(key, force);
                return;
            }
        }
        let rate = self.rate;
        for c in self
            .strings
            .iter_mut()
            .filter(|c| c.held && c.number == key)
        {
            c.held = false;
            c.aim = 0.0;
            c.level *= 0.5;
            c.rate = 1.0 - (-1.0 / (0.045 * rate)).exp();
        }
    }
    pub fn next(&mut self, n: usize, out: &mut [[f32; 32]; 2]) {
        let (m, rate, over) = (self.m, self.rate, self.over);
        let pass = 48_000.0 / rate; // 手のゆらぎは、レートによらず同じ速さで動かす
        let calm = (-1.0 / (0.05 * rate)).exp();
        let fast = 1.0 - (-1.0 / (0.008 * rate)).exp();
        let mut dry = [[0.0f32; 32]; 2];
        for t in 0..n {
            self.count += 1;
            self.noise = self
                .noise
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let chance = self.noise as i32 as f32 / 2_147_483_648.0;
            for (i, c) in self.strings.iter_mut().enumerate() {
                c.since += 1.0 / rate;
                // 手のゆらぎ。高さ、速さ、力
                let k = (i * 3 + self.count) % 16;
                if k < 3 {
                    c.wander[k] += 0.0016 * pass * (chance * 9.0 / pass.sqrt() - c.wander[k]);
                }
                c.key += c.glide * (c.goal - c.key);
                let stopped = c.goal - c.open > 0.5;
                let late = ((c.since - m.vibrato.2) / 0.35).clamp(0.0, 1.0);
                let deep = if stopped && c.held {
                    m.vibrato.1
                        * self.vibrato
                        * (0.15 + 0.85 * late * late * (3.0 - 2.0 * late))
                        * (1.0 + 0.8 * c.wander[1])
                } else {
                    0.0
                };
                c.deep += 0.0004 * pass * (deep - c.deep);
                c.phase += TAU * m.vibrato.0 * (1.0 + 0.5 * c.wander[2]) / rate;
                if c.phase > TAU {
                    c.phase -= TAU;
                }
                let sway = (c.phase.sin() + 0.12 * (2.0 * c.phase).sin() - 0.25) * c.deep;
                let bend = if i == self.last || (self.together && c.number != 0) {
                    self.bend
                } else {
                    0.0
                };
                let pitch = hz(c.key + bend + (sway + 5.0 * c.wander[0]) / 100.0);
                // 耳。弓で低くなった分を指で直す
                if c.line.heard > 0.0 && c.held {
                    let off = 1200.0 * (pitch / c.line.heard).log2();
                    c.tune = (c.tune + off.clamp(-40.0, 40.0) / (0.15 * rate)).clamp(-15.0, 80.0);
                }
                // 音が荒れたら力を抜く
                if c.since > 0.06 && c.held {
                    c.ease += if c.line.harsh > 0.25 { -6.0 } else { 0.25 } / rate;
                    c.ease = c.ease.clamp(0.45, 1.0);
                }
                // 弓
                c.speed += c.rate * (c.aim - c.speed);
                let beta = c.beta * (1.0 + 0.1 * c.wander[1]);
                let most = 2.0 * c.z * c.aim.abs().max(c.speed.abs()).max(0.05) / (beta * 0.8);
                c.bite *= calm;
                let bite = 1.0 + m.nip * c.bite;
                let want = if c.bowed {
                    most * c.level * c.ease * bite * (1.0 + 0.12 * c.wander[2])
                } else {
                    0.0
                };
                c.force += fast * (want - c.force);
                if c.bowed
                    && !c.held
                    && (c.speed.abs() < 0.012 || c.level == 0.0 && c.force < 0.003)
                {
                    c.bowed = false;
                    c.force = 0.0;
                    c.speed = 0.0;
                }
                let h = Hand {
                    hz: pitch * (1.0 + c.tune * 5.778e-4),
                    speed: c.speed * (1.0 + 0.1 * c.wander[1]),
                    force: c.force,
                    beta,
                };
                let moved = self.body.moving(&c.weights);
                let (mut f, step) = (0.0, (moved - c.bridge) / over as f32);
                for _ in 0..over {
                    c.bridge += step;
                    let stuck = c.line.stuck;
                    f += c.line.next(&h, c.bridge, m.grit);
                    if let (Some(w), true) = (&mut self.watch, i == self.last) {
                        w.tick += 1;
                        if stuck && !c.line.stuck {
                            w.loose = w.tick;
                        }
                        // 1 周期の 5 % より短い離れは、滑りに数えない
                        let least = 0.05 * rate * over as f32 / h.hz;
                        if !stuck && c.line.stuck && (w.tick - w.loose) as f32 > least {
                            w.caught.push(w.tick);
                        }
                    }
                }
                c.bridge = moved;
                self.body.push(&c.weights, f / over as f32);
            }
            let s = self.body.next();
            for c in 0..2 {
                self.low[c] += (TAU * 25.0 / rate) * (s[c] - self.low[c]);
                dry[c][t] = s[c] - self.low[c];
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
