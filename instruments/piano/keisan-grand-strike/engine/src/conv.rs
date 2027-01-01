//! 長い響きを畳み込む。遅延は HEAD サンプル。先頭は短い区切り、後ろは長い区切りで計算する
use std::f64::consts::TAU;

pub const HEAD: usize = 64;
const LONG: usize = 1024;

pub struct Fft {
    n: usize,
    turn: Vec<[f32; 2]>,
    swap: Vec<u32>,
}
impl Fft {
    pub fn new(n: usize) -> Fft {
        let bits = n.trailing_zeros();
        Fft {
            n,
            turn: (0..n / 2)
                .map(|i| {
                    let (s, c) = (-TAU * i as f64 / n as f64).sin_cos();
                    [c as f32, s as f32]
                })
                .collect(),
            swap: (0..n as u32)
                .map(|i| i.reverse_bits() >> (32 - bits))
                .collect(),
        }
    }
    pub fn run(&self, re: &mut [f32], im: &mut [f32]) {
        for i in 0..self.n {
            let j = self.swap[i] as usize;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut half = 1;
        while half < self.n {
            let skip = self.n / 2 / half;
            for base in (0..self.n).step_by(half * 2) {
                let (ra, rb) = re[base..base + half * 2].split_at_mut(half);
                let (ia, ib) = im[base..base + half * 2].split_at_mut(half);
                for k in 0..half {
                    let [c, s] = self.turn[k * skip];
                    let (x, y) = (rb[k] * c - ib[k] * s, rb[k] * s + ib[k] * c);
                    (rb[k], ib[k]) = (ra[k] - x, ia[k] - y);
                    (ra[k], ia[k]) = (ra[k] + x, ia[k] + y);
                }
            }
            half *= 2;
        }
    }
}

/// 同じ長さの区切りで計算する 1 段
struct Stage {
    size: usize,
    inputs: usize,
    parts: usize,
    fft: Fft,
    shape: Vec<f32>, // [出口][入口][区切り][実部 bins, 虚部 bins]
    past: Vec<f32>,  // [入口][区切り][実部, 虚部]
    now: usize,
    fill: usize,
    line: Vec<f32>, // [入口][2 * size]
    kept: Vec<f32>, // 計算に使う line の写し
    spread: bool,   // 計算を、次の区切りの間に少しずつ進める。結果は 1 区切りぶん遅れる
    done: usize,    // 終わった計算の数
    out: Vec<f32>,  // [出口][size]
    sum: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
}
impl Stage {
    /// sounds[出口][入口] の、from から to まで
    fn new(
        size: usize,
        spread: bool,
        sounds: &[Vec<Vec<f32>>; 2],
        from: usize,
        to: usize,
    ) -> Stage {
        let (inputs, bins) = (sounds[0].len(), size + 1);
        let parts = (to.saturating_sub(from)).div_ceil(size);
        let fft = Fft::new(size * 2);
        let mut shape = vec![0.0; 2 * inputs * parts * bins * 2];
        let (mut re, mut im) = (vec![0.0; size * 2], vec![0.0; size * 2]);
        for (o, side) in sounds.iter().enumerate() {
            for (i, sound) in side.iter().enumerate() {
                for part in 0..parts {
                    re.fill(0.0);
                    im.fill(0.0);
                    for j in 0..size {
                        let at = from + part * size + j;
                        re[j] = if at < to {
                            sound.get(at).copied().unwrap_or(0.0)
                        } else {
                            0.0
                        } / (size * 2) as f32;
                    }
                    fft.run(&mut re, &mut im);
                    let base = ((o * inputs + i) * parts + part) * bins * 2;
                    shape[base..base + bins].copy_from_slice(&re[..bins]);
                    shape[base + bins..base + bins * 2].copy_from_slice(&im[..bins]);
                }
            }
        }
        Stage {
            size,
            inputs,
            parts,
            fft,
            shape,
            past: vec![0.0; inputs * parts * bins * 2],
            now: 0,
            fill: 0,
            line: vec![0.0; inputs * size * 2],
            kept: vec![0.0; inputs * size * 2],
            spread,
            done: usize::MAX,
            out: vec![0.0; size * 4],
            sum: vec![0.0; bins * 4],
            re,
            im,
        }
    }
    fn reset(&mut self) {
        self.past.fill(0.0);
        self.line.fill(0.0);
        self.out.fill(0.0);
        (self.now, self.fill, self.done) = (0, 0, usize::MAX);
    }
    fn next(&mut self, x: &[[f32; 32]], n: usize, y: &mut [[f32; 32]; 2]) {
        for i in 0..n {
            for (c, x) in x.iter().enumerate() {
                self.line[c * self.size * 2 + self.size + self.fill] = x[i];
            }
            y[0][i] += self.out[self.fill];
            y[1][i] += self.out[self.size + self.fill];
            self.fill += 1;
            // 進める時刻はサンプルの位置で決まり、呼び出しの長さにはよらない
            if self.spread {
                let due = self.fill * self.steps() / self.size;
                while self.done < due {
                    self.step(self.done);
                    self.done += 1;
                }
            }
            if self.fill == self.size {
                self.fill = 0;
                self.turn();
            }
        }
    }
    /// 1 区切りの計算を分けた数：入口ごとの変換、区切りごとの掛け算、逆変換
    fn steps(&self) -> usize {
        self.inputs + self.parts + 1
    }
    fn turn(&mut self) {
        if self.parts == 0 {
            return;
        }
        let size = self.size;
        if self.spread {
            // できている結果を出口に回す
            self.out.copy_within(size * 2.., 0);
        }
        self.now = (self.now + self.parts - 1) % self.parts;
        self.kept.copy_from_slice(&self.line);
        for line in self.line.chunks_exact_mut(size * 2) {
            line.copy_within(size.., 0);
        }
        self.sum.fill(0.0);
        self.done = 0;
        if !self.spread {
            (0..self.steps()).for_each(|step| self.step(step));
            self.out.copy_within(size * 2.., 0);
        }
    }
    fn step(&mut self, step: usize) {
        let (size, bins, parts) = (self.size, self.size + 1, self.parts);
        if step < self.inputs {
            let c = step;
            self.re
                .copy_from_slice(&self.kept[c * size * 2..(c + 1) * size * 2]);
            self.im.fill(0.0);
            self.fft.run(&mut self.re, &mut self.im);
            let base = (c * parts + self.now) * bins * 2;
            self.past[base..base + bins].copy_from_slice(&self.re[..bins]);
            self.past[base + bins..base + bins * 2].copy_from_slice(&self.im[..bins]);
            return;
        }
        if step < self.inputs + parts {
            let part = step - self.inputs;
            for o in 0..2 {
                let (sr, si) = self.sum[o * bins * 2..(o + 1) * bins * 2].split_at_mut(bins);
                for c in 0..self.inputs {
                    let h = &self.shape[((o * self.inputs + c) * parts + part) * bins * 2..]
                        [..bins * 2];
                    let x = &self.past[(c * parts + (self.now + part) % parts) * bins * 2..]
                        [..bins * 2];
                    let ((hr, hi), (xr, xi)) = (h.split_at(bins), x.split_at(bins));
                    for k in 0..bins {
                        sr[k] += hr[k] * xr[k] - hi[k] * xi[k];
                        si[k] += hr[k] * xi[k] + hi[k] * xr[k];
                    }
                }
            }
            return;
        }
        // 左を実部、右を虚部に入れて、1 回で戻す（共役で逆変換）
        let n = size * 2;
        let s = &self.sum;
        for k in 0..n {
            let (j, flip) = if k <= size { (k, 1.0) } else { (n - k, -1.0) };
            let (lr, li, rr, ri) = (
                s[j],
                s[bins + j] * flip,
                s[bins * 2 + j],
                s[bins * 3 + j] * flip,
            );
            self.re[k] = lr - ri;
            self.im[k] = -(li + rr);
        }
        self.fft.run(&mut self.re, &mut self.im);
        for i in 0..size {
            self.out[size * 2 + i] = self.re[size + i];
            self.out[size * 3 + i] = -self.im[size + i];
        }
    }
}

pub struct Conv {
    near: Stage,
    far: Stage,
}
impl Conv {
    pub fn new(sounds: &[Vec<Vec<f32>>; 2]) -> Conv {
        let length = sounds.iter().flatten().map(Vec::len).max().unwrap_or(0);
        let edge = 2 * LONG - HEAD; // ここから後ろは、長い区切りを 1 つ遅らせて計算しても間に合う
        Conv {
            near: Stage::new(HEAD, false, sounds, 0, edge.min(length)),
            far: Stage::new(LONG, true, sounds, edge, length),
        }
    }
    pub fn reset(&mut self) {
        self.near.reset();
        self.far.reset();
    }
    pub fn next(&mut self, x: &[[f32; 32]], n: usize, y: &mut [[f32; 32]; 2]) {
        self.near.next(x, n, y);
        self.far.next(x, n, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::chance;
    /// 1 サンプルずつ掛けた答えと比べる
    #[test]
    fn the_same_as_multiplying_one_by_one() {
        let noise = |seed: u64, n: usize| {
            (0..n)
                .map(|i| chance(seed * 100_000 + i as u64) as f32 - 0.5)
                .collect::<Vec<_>>()
        };
        let sounds = [
            vec![noise(1, 5000), noise(2, 5000)],
            vec![noise(3, 5000), noise(4, 5000)],
        ];
        let x = [noise(5, 9000), noise(6, 9000)];
        let mut conv = Conv::new(&sounds);
        let mut got = [Vec::new(), Vec::new()];
        let mut at = 0;
        while at < 9000 {
            let n = (1 + at % 32).min(9000 - at);
            let mut block = [[0.0; 32]; 2];
            (0..2).for_each(|c| block[c][..n].copy_from_slice(&x[c][at..at + n]));
            let mut y = [[0.0; 32]; 2];
            conv.next(&block, n, &mut y);
            (0..2).for_each(|o| got[o].extend_from_slice(&y[o][..n]));
            at += n;
        }
        for o in 0..2 {
            for t in (HEAD..9000).step_by(137) {
                let want: f32 = (0..2)
                    .map(|c| {
                        (0..5000.min(t - HEAD + 1))
                            .map(|j| sounds[o][c][j] * x[c][t - HEAD - j])
                            .sum::<f32>()
                    })
                    .sum();
                assert!(
                    (want - got[o][t]).abs() < 2.0e-3,
                    "{o} {t} {want} {}",
                    got[o][t]
                );
            }
        }
    }
}
