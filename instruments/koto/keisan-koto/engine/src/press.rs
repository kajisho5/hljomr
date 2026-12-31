//! 押し手。柱の左側を押した深さから、左右の張力と、指にかかる力を求める。
//! 寸法と弦の値は、西口・安藤・古知「箏の押し手の物理モデルに関する検討」（日本音響学会誌 77 巻 10 号、2021）による

pub const TENSION: f64 = 150.0; // N。472 mm で 394 Hz になる張力
pub const DENSITY: f64 = 1.084e-3; // kg/m。直径 1 mm、1380 kg/m³
pub const WHOLE: f64 = 1.499; // m。竜角から雲角まで。七の糸の 472 mm + 1027 mm
pub const STRETCH: f64 = 8639.0; // N。のび剛性 EA。化学繊維の測定値に合うとされた 11 GPa
pub const FINGER: f64 = 0.16; // m。柱から指まで

/// 弦を伝わる波の速さ m/s
pub fn speed(tension: f64) -> f64 {
    (tension / DENSITY).sqrt()
}
/// 高さ hz で鳴る長さ m
pub fn length(hz: f64) -> f64 {
    speed(TENSION) / (2.0 * hz)
}

/// 押している弦。grip は、柱での摩擦（摩擦係数 × 曲がる角度）
#[derive(Clone, Copy, Debug)]
pub struct Press {
    right: f64,
    left: f64,
    grip: f64,
    rest: f64,       // 押す前の張力 N
    stretch: f64,    // のび剛性 N
    slack: [f64; 2], // 張っていないときの長さ。右、左
    pub slip: f64,   // 柱の上を動いた長さの合計 m
    pub tension: [f64; 2],
}
impl Press {
    pub fn new(right: f64, grip: f64) -> Press {
        Press::with(right, grip, TENSION, STRETCH)
    }
    pub fn with(right: f64, grip: f64, rest: f64, stretch: f64) -> Press {
        let left = WHOLE - right;
        let long = 1.0 + rest / stretch;
        Press {
            right,
            left,
            grip,
            rest,
            stretch,
            slack: [right / long, left / long],
            slip: 0.0,
            tension: [rest; 2],
        }
    }
    fn finger(&self) -> f64 {
        FINGER.min(self.left / 2.0)
    }
    /// 深さ depth m まで動かす
    pub fn to(&mut self, depth: f64) {
        let near = self.finger();
        let path = near.hypot(depth) + (self.left - near).hypot(depth);
        let pull = |moved: f64| {
            [
                self.stretch * (self.right / (self.slack[0] - moved) - 1.0),
                self.stretch * (path / (self.slack[1] + moved) - 1.0),
            ]
        };
        let [r, l] = pull(0.0);
        // 摩擦で止まっていられる比を超えた分だけ、張っている側へ動く
        let want = if l > r * self.grip.exp() {
            Some(self.grip.exp())
        } else if r > l * self.grip.exp() {
            Some((-self.grip).exp())
        } else {
            None
        };
        if let Some(ratio) = want {
            let (mut a, mut b) = (-0.02, 0.02);
            for _ in 0..60 {
                let m = (a + b) / 2.0;
                let [r, l] = pull(m);
                // moved が増えると、右が張り、左がゆるむ
                if l > r * ratio { a = m } else { b = m }
            }
            let moved = (a + b) / 2.0;
            self.tension = pull(moved);
            self.slack[0] -= moved;
            self.slack[1] += moved;
            self.slip += moved.abs();
        } else {
            self.tension = [r, l];
        }
    }
    /// 指にかかる力 N
    pub fn force(&self, depth: f64) -> f64 {
        let near = self.finger();
        self.tension[1] * (depth / near.hypot(depth) + depth / (self.left - near).hypot(depth))
    }
    /// 鳴る側の高さの変化（セント）
    pub fn cents(&self) -> f64 {
        600.0 * (self.tension[0] / self.rest).log2()
    }
}
/// cents だけ上げるのに要る深さ m と、力 N
pub fn depth(press: Press, cents: f64) -> (f64, f64) {
    let (mut a, mut b) = (0.0, 0.12);
    for _ in 0..50 {
        let m = (a + b) / 2.0;
        let mut p = press;
        p.to(m);
        if p.cents() < cents { a = m } else { b = m }
    }
    let mut p = press;
    p.to(a);
    (a, p.force(a))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 摩擦がなければ、戻すと元の高さになり、左右の張力はいつも同じ
    #[test]
    fn returns_without_friction() {
        let mut press = Press::new(0.472, 0.0);
        for i in 0..=80 {
            let depth = 0.03 * (1.0 - (f64::from(i) - 40.0).abs() / 40.0);
            press.to(depth);
            assert!((press.tension[0] - press.tension[1]).abs() < 1.0e-6);
        }
        assert!(press.cents().abs() < 1.0e-6);
    }
    /// 押さなければ、張力も位置も変わらない
    #[test]
    fn stays_when_untouched() {
        let mut press = Press::new(0.472, 0.12);
        press.to(0.0);
        assert_eq!(press.slip, 0.0);
        assert!((press.tension[0] - TENSION).abs() < 1.0e-9);
    }
    const HALF: f64 = 90.22; // セント。ピタゴラス音律の半音と全音
    const FULL: f64 = 203.91;
    fn near(got: f64, want: f64, part: f64) {
        assert!((got / want - 1.0).abs() < part, "{got} {want}");
    }
    /// 指の位置を動かさない、論文のモデル 3 の計算値と同じになる。絹、13.06 GPa、1567 kg/m³、442 Hz 基準
    #[test]
    fn repeats_the_published_model() {
        let area = std::f64::consts::PI / 4.0 * 1.0e-6;
        let silk = Press::with(0.472, 0.0, 215.7e6 * area, 13.06e9 * area);
        near(depth(silk, HALF).1, 37.5, 0.02);
        near(depth(silk, FULL).1, 65.8, 0.02);
        // ポリエステル、13 GPa のときの、全音の深さ
        let plain = Press::with(0.472, 0.0, 215.7e6 * area * 1.38 / 1.567, 13.0e9 * area);
        near(depth(plain, FULL).0, 0.0397, 0.02);
    }
    /// 化学繊維の弦を押す力の測定値 31.9 N と 58.3 N
    #[test]
    fn agrees_with_the_measured_force() {
        near(depth(Press::new(0.472, 0.0), HALF).1, 31.9, 0.08);
        near(depth(Press::new(0.472, 0.0), FULL).1, 58.3, 0.08);
    }
}
