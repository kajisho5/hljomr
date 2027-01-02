//! 弓で弾く 1 本の弦。駒へ向かう波と指へ向かう波を別々に進め、弓の下で摩擦を解く
use std::f32::consts::TAU;
const N: usize = 1 << 14;
#[derive(Clone)]
struct Line {
    x: Vec<f32>,
    head: usize,
}
impl Line {
    fn new() -> Line {
        Line {
            x: vec![0.0; N],
            head: 0,
        }
    }
    fn read(&self, delay: f32) -> f32 {
        let d = delay.clamp(2.0, (N - 4) as f32);
        let i = d as usize;
        let u = d - i as f32;
        let g = |k: usize| self.x[(self.head + N - i - k) & (N - 1)];
        let (a, b, c, e) = (self.x[(self.head + N + 1 - i) & (N - 1)], g(0), g(1), g(2));
        b * (1.0 + u) * (1.0 - u) * (2.0 - u) / 2.0 + c * u * (1.0 + u) * (2.0 - u) / 2.0
            - a * u * (1.0 - u) * (2.0 - u) / 6.0
            - e * u * (1.0 + u) * (1.0 - u) / 6.0
    }
    fn write(&mut self, v: f32) {
        self.head = (self.head + 1) & (N - 1);
        self.x[self.head] = v;
    }
}
#[derive(Clone)]
pub struct Line2 {
    down: Line,
    back: Line,
    nut: Line,
    twist: [Line; 2],
    pub z: f32,
    rate: f32,
    soft: [f32; 2],
    loss: [f32; 2],
    wet: [f32; 2],
    twisted: [f32; 2],
    warm: f32,
    pub quick: f32,
    pub pace: f32,
    first: u32, // seed の最初の値
    seed: u32,
    rough: f32,
    pub slip: f32,
    pub stuck: bool,
    run: f32,
    calm: u32,
    pub heard: f32,
    pub harsh: f32, // 押しすぎて、つかまれる間隔が乱れている割合
}
pub struct Hand {
    pub hz: f32,
    pub speed: f32,
    pub force: f32,
    pub beta: f32,
}
impl Line2 {
    /// z: 波の通りにくさ kg/s、dull: 指と駒で高い音が減る境目 Hz、q: 一番低い倍音の Q
    pub fn new(z: f64, rate: f64, dull: (f64, f64), seed: u32) -> Line2 {
        let k = |hz: f64| (1.0 - (-std::f64::consts::TAU * hz / rate).exp()) as f32;
        Line2 {
            down: Line::new(),
            back: Line::new(),
            nut: Line::new(),
            twist: [Line::new(), Line::new()],
            z: z as f32,
            rate: rate as f32,
            soft: [k(dull.0), k(dull.1)],
            loss: [1.0; 2],
            wet: [0.0; 2],
            twisted: [0.0; 2],
            warm: 0.0,
            quick: 1.0,
            pace: 1.0e9,
            first: seed,
            seed,
            rough: 0.0,
            slip: 0.0,
            stuck: false,
            run: 0.0,
            calm: 0,
            heard: 0.0,
            harsh: 0.0,
        }
    }
    pub fn hold(&mut self, q: f32) {
        self.loss = [0.998, (-std::f32::consts::PI / q).exp()];
    }
    /// bridge: 駒の動き m/s。返すのは駒を押す力 N
    #[inline]
    pub fn next(&mut self, h: &Hand, bridge: f32, grit: f32) -> f32 {
        let period = self.rate / h.hz;
        let lag = [0, 1].map(|i| (1.0 - self.soft[i]) / self.soft[i]);
        let near = (h.beta * period - lag[0]).max(4.0) * 0.5;
        let far = (1.0 - h.beta) * period - lag[1] - (2.0 * near + lag[0] - h.beta * period);
        // 駒
        let came = self.down.read(near - 1.0);
        self.wet[0] += self.soft[0] * (came - self.wet[0]);
        let sent = bridge - self.loss[0] * self.wet[0];
        self.back.write(sent);
        let push = self.z * (came - sent);
        // 弓の下に戻ってきた波
        let a = self.back.read(near - 1.0);
        let n = self.nut.read(far);
        self.wet[1] += self.soft[1] * (n - self.wet[1]);
        let c = -self.loss[1] * self.wet[1];
        // ねじれの波。横の波の 5 倍ほど速く、よく減る。弓が離れてしばらくすれば消えている
        if h.force > 1.0e-5 {
            self.calm = 0;
        } else {
            self.calm = self.calm.saturating_add(1);
        }
        if self.calm > 8192 {
            self.nut.write(a);
            self.down.write(c);
            self.run = 0.0;
            return push;
        }
        let t = [h.beta, 1.0 - h.beta].map(|b| (b * period / 5.2).max(3.0));
        let w = [0, 1].map(|i| {
            let x = self.twist[i].read(t[i]);
            self.twisted[i] += 0.35 * (x - self.twisted[i]);
            -0.93 * self.twisted[i]
        });
        let (y, yt) = (0.5 / self.z, 0.16 / self.z);
        let free = h.speed - (a + c) - (w[0] + w[1]);
        let f = if h.force > 1.0e-5 {
            self.seed = self
                .seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            self.rough += 0.12 * (self.seed as i32 as f32 / 2_147_483_648.0 - self.rough);
            // 松やに。滑ると温まって滑りやすくなり、止まると冷えて戻る
            let u = self.warm;
            let mu = 0.35 + 0.45 * (-u / 0.1).exp() + 0.4 * (-u / 0.01).exp();
            let most = h.force * mu * (1.0 + grit * self.rough);
            let need = free / (y + yt);
            let f = need.clamp(-most, most);
            let v = (free - f * (y + yt)).abs();
            self.slip = v;
            self.run += 1.0;
            let stuck = need.abs() <= most;
            if stuck && !self.stuck && self.run > 0.6 * period {
                let fine = (self.run / period - 1.0).abs() < 0.07;
                self.heard = if fine { self.rate / self.run } else { 0.0 };
                // 間隔が長すぎるのは押しすぎ。短いのは押し足りずに 2 回滑った音なので、力を抜く合図にしない
                let long = self.run > 1.07 * period;
                self.harsh += 0.12 * (if long { 1.0 } else { 0.0 } - self.harsh);
                self.run = 0.0;
            }
            self.stuck = stuck;
            let k = TAU
                * if v > self.warm { 2600.0 } else { 1100.0 }
                * self.quick.max(h.hz / self.pace)
                / self.rate;
            self.warm += k.min(1.0) * (v - self.warm);
            f
        } else {
            self.warm = 0.0;
            self.slip = 0.0;
            0.0
        };
        self.nut.write(a + f * y);
        self.down.write(c + f * y);
        self.twist[0].write(w[1] + f * yt);
        self.twist[1].write(w[0] + f * yt);
        push
    }
    pub fn stop(&mut self) {
        for l in [&mut self.down, &mut self.back, &mut self.nut] {
            l.x.fill(0.0);
        }
        self.twist.iter_mut().for_each(|l| l.x.fill(0.0));
        (self.wet, self.twisted, self.warm) = ([0.0; 2], [0.0; 2], 0.0);
        (self.seed, self.calm) = (self.first, 0);
        (
            self.rough, self.slip, self.stuck, self.run, self.heard, self.harsh,
        ) = (0.0, 0.0, false, 0.0, 0.0, 0.0);
    }
}
