//! 鍵ごとの寸法。88 鍵を、いくつかの代表点からなめらかにつなぐ
//! 値は、公開されている弦・ハンマーの測定例の範囲に入るように置いた設計値。特定の実機の測定値ではない

/// 0〜1 の、いつも同じ乱数
pub fn chance(seed: u64) -> f64 {
    let mut x = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// 代表点の間を直線でつなぐ
pub fn along(points: &[(f64, f64)], x: f64) -> f64 {
    if x <= points[0].0 {
        return points[0].1;
    }
    for pair in points.windows(2) {
        let ((a, u), (b, v)) = (pair[0], pair[1]);
        if x <= b {
            return u + (v - u) * (x - a) / (b - a);
        }
    }
    points[points.len() - 1].1
}
/// 比でつなぐ
pub fn ratio(points: &[(f64, f64)], x: f64) -> f64 {
    let logs: Vec<_> = points.iter().map(|&(a, v)| (a, v.ln())).collect();
    along(&logs, x).exp()
}

pub const LOW: usize = 21;
pub const KEYS: usize = 88;

pub struct Key {
    pub hz: f64,    // 基音
    pub stiff: f64, // 弦の硬さ（非調和性）B
    pub strings: usize,
    pub wave: f64,    // 弦 1 本の特性インピーダンス kg/s
    pub length: f64,  // m
    pub strike: f64,  // 打弦点（弦の長さに対する比）
    pub mass: f64,    // ハンマー kg
    pub felt: f64,    // フェルトの硬さ K
    pub power: f64,   // フェルトの指数 p
    pub width: f64,   // ハンマーが当たる幅 m
    pub fall: f64,    // 響板へ逃げる速さ 1/s（弦 1 本あたり）
    pub rest: f64,    // 弦の中で失う速さ 1/s（低い周波数）
    pub place: f64,   // 駒の上の位置 0〜1
    pub damped: bool, // ダンパーがあるか
    pub tension: f64, // 弦 1 本の張り N
    pub core: f64,    // 芯線の断面の伸びにくさ EA（N）
    pub edge: f64,    // 弦の端で、曲がらずに浮く長さ m
}

impl Key {
    pub fn new(key: usize) -> Key {
        let k = key as f64;
        let octave = (k - 69.0) / 12.0;
        // 高い音ほど高め、低い音ほど低めに調律する
        let cents = if octave > 0.0 {
            1.2 * octave + 2.0 * octave * octave
        } else {
            0.6 * octave - 0.6 * octave * octave
        };
        let hz = 440.0 * (octave + cents / 1200.0).exp2();
        let strings = if key < 29 {
            1
        } else if key < 41 {
            2
        } else {
            3
        };
        let rest = ratio(
            &[
                (21.0, 0.13),
                (48.0, 0.17),
                (60.0, 0.22),
                (72.0, 0.32),
                (84.0, 0.6),
                (108.0, 2.4),
            ],
            k,
        );
        // 鳴り始めの減り方（dB/s）の目安から、響板へ逃げる速さを決める
        let first = ratio(
            &[
                (21.0, 5.0),
                (36.0, 7.5),
                (48.0, 11.0),
                (60.0, 16.0),
                (72.0, 24.0),
                (84.0, 38.0),
                (96.0, 65.0),
                (108.0, 140.0),
            ],
            k,
        ) / 8.686;
        // フェルトの硬さは、25 N で押したときのつぶれ方で決める
        let power = along(&[(21.0, 2.7), (60.0, 3.0), (108.0, 3.3)], k);
        let length = ratio(
            &[
                (21.0, 2.0),
                (36.0, 1.6),
                (53.0, 0.95),
                (60.0, 0.63),
                (73.0, 0.33),
                (91.0, 0.124),
                (108.0, 0.052),
            ],
            k,
        );
        let wave = ratio(
            &[
                (21.0, 14.0),
                (28.0, 10.0),
                (40.0, 5.2),
                (48.0, 3.2),
                (60.0, 2.1),
                (84.0, 1.8),
                (108.0, 1.55),
            ],
            k,
        );
        let tension = wave * 2.0 * length * hz;
        let thick = ratio(
            &[
                (21.0, 1.45e-3),
                (40.0, 1.0e-3),
                (60.0, 1.02e-3),
                (84.0, 0.92e-3),
                (108.0, 0.8e-3),
            ],
            k,
        );
        let area = std::f64::consts::PI / 4.0 * thick * thick;
        Key {
            tension,
            core: 2.0e11 * area,
            edge: (2.0e11 * area * thick * thick / 16.0 / tension).sqrt(),
            hz,
            stiff: (0.0926 * k - 13.64).exp().min(0.016) + (-0.0847 * k - 6.1).exp(),
            strings,
            wave: ratio(
                &[
                    (21.0, 14.0),
                    (28.0, 10.0),
                    (40.0, 5.2),
                    (48.0, 3.2),
                    (60.0, 2.1),
                    (84.0, 1.8),
                    (108.0, 1.55),
                ],
                k,
            ),
            length: ratio(
                &[
                    (21.0, 2.0),
                    (36.0, 1.6),
                    (53.0, 0.95),
                    (60.0, 0.63),
                    (73.0, 0.33),
                    (91.0, 0.124),
                    (108.0, 0.052),
                ],
                k,
            ),
            strike: along(
                &[
                    (21.0, 0.118),
                    (50.0, 0.122),
                    (66.0, 0.118),
                    (80.0, 0.095),
                    (92.0, 0.075),
                    (108.0, 0.055),
                ],
                k,
            ),
            mass: along(
                &[
                    (21.0, 0.0110),
                    (48.0, 0.0092),
                    (72.0, 0.0072),
                    (108.0, 0.0042),
                ],
                k,
            ),
            felt: 25.0
                / ratio(
                    &[
                        (21.0, 1.25e-3),
                        (36.0, 7.5e-4),
                        (53.0, 4.6e-4),
                        (60.0, 3.5e-4),
                        (73.0, 2.8e-4),
                        (91.0, 1.6e-4),
                        (108.0, 0.6e-4),
                    ],
                    k,
                )
                .powf(power)
                * 0.45,
            power,
            width: along(&[(21.0, 0.013), (60.0, 0.009), (108.0, 0.003)], k),
            fall: 1.2 * (first - rest).max(0.05) / strings as f64,
            rest,
            place: (k - 21.0) / 87.0,
            damped: key < 90,
        }
    }
    /// n 番目の部分音の高さ
    pub fn partial(&self, n: usize) -> f64 {
        let n = n as f64;
        self.hz * n * ((1.0 + self.stiff * n * n) / (1.0 + self.stiff)).sqrt()
    }
    /// 打弦点とハンマーの幅で決まる、n 番目の部分音の受け取り方
    pub fn catch(&self, n: usize) -> f64 {
        let turn = std::f64::consts::PI * n as f64;
        let half = turn * self.width / self.length / 2.0;
        // 端は曲がれないので、揺れは金具から少し離れた所で始まる
        let (x, lift) = (turn * self.strike, turn * self.edge / self.length);
        let start = (-self.strike * self.length / self.edge).exp();
        (x.sin() - lift * (x.cos() - start)) / (1.0 + lift * lift).sqrt()
            * if half < 1.0e-6 {
                1.0
            } else {
                half.sin() / half
            }
    }
}

/// 鍵ごとの大きさのむらをならす量（dB、最低音から順）。Build の既定の音を、左右の強さの和で測って決めた
pub const VOICING: [f32; KEYS] = [
    3.2, 4.1, 5.1, 6.4, 4.2, 1.7, 6.8, 4.9, 4.0, 2.1, 3.2, 2.7, -0.5, 3.7, 2.1, 2.5, 1.2, 1.6, 5.3,
    0.0, 1.3, -1.0, -2.5, 0.5, -4.9, 0.2, -1.0, -1.3, 0.2, -1.1, 1.5, -1.3, 0.3, 0.9, -0.2, 0.7,
    -0.3, 2.3, 1.2, 1.3, 5.8, 0.8, -2.2, 3.3, -2.3, -2.4, -2.2, -3.3, -2.8, 0.1, -1.5, 2.8, 2.5,
    1.3, 0.4, 2.3, -6.3, -4.3, -2.3, -2.1, 1.1, -4.3, -2.7, 1.5, -1.8, -5.0, -8.8, -6.6, -6.4,
    -10.1, -8.2, 2.0, -0.5, -2.7, -6.2, -4.3, 0.8, -5.1, -5.8, -7.0, -4.5, 3.4, -2.3, 6.6, 0.4,
    -6.1, -1.4, -1.5,
];
