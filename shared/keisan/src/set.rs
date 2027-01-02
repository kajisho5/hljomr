//! 楽器ごとの設定。値は、公開されている寸法や測定例の範囲に入るように置いた設計値で、特定の実機の測定値ではない

use crate::live::Recipe;

/// 1 つの楽器
#[derive(Clone, Copy, Debug)]
pub struct Instrument {
    pub name: &'static str,
    pub base: u8, // 設定値の基準にする鍵。音程のない打楽器では、本来の高さで鳴る鍵
    pub keys: (u8, u8),
    pub sound: Sound,
    pub body: Body,
    pub open: Open,
    pub flat: f64, // 鍵の強さが効かない割合。1 なら、いつも同じ強さ
    pub trim: f64, // dB
    pub hall: f32, // 部屋の響きの量。離れて聴く楽器は大きくする
}
#[derive(Clone, Copy, Debug)]
pub enum Sound {
    Pluck(Pluck),
    Strike(Strike),
    Cycle(Cycle),
    /// 箏。寸法と計算は instruments/koto/keisan-koto にある
    Koto,
    /// 寸法から組み立てる楽器。計算は shared/keisan-pluck・keisan-bow・keisan-strike にある
    Live(&'static dyn Recipe),
}

/// 弾いた弦
#[derive(Clone, Copy, Debug)]
pub struct Pluck {
    pub strings: &'static [(f64, f64)], // 1 つの鍵で鳴る弦：高さ（半音）と強さ
    pub point: f64,                     // 弾く位置（弦の長さに対する比）
    pub width: f64,                     // 指や爪の幅（同上）
    pub slip: (f64, f64),               // 弦が離れるまでの ms。弱いとき、強いとき
    pub stiff: f64,                     // 弦の硬さ B
    pub fade: [f64; 3],                 // 減り方 1/s：a + b k + c k²（k は kHz）
    pub lean: f64,                      // 1 オクターブ上がるごとに、減り方が 2 の何乗になるか
    pub uneven: f64,                    // 倍音ごとの減り方のばらつき（自然対数）
    pub side: (f64, f64),               // 響板と平行な揺れ：強さ、減り方の倍率
    pub damper: f64,                    // 離したときに増える減り方 1/s
    pub pickup: f64,                    // 磁気ピックアップの位置。0 なら胴で鳴る
    pub sawari: (f64, f64),             // 弦が駒に触れる強さと、すき間
    pub knock: Knock,
}
/// 指・爪・ばちが当たる音
#[derive(Clone, Copy, Debug)]
pub struct Knock {
    pub gain: f64,
    pub hz: f64,
    pub ms: f64,
}

/// 打った板・棒・膜
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub shape: Shape,
    pub fade: [f64; 3],
    pub lean: f64,
    pub uneven: f64,
    pub touch: (f64, f64), // ばちが触れている ms。弱いとき、強いとき
    pub hard: f64,         // 1 オクターブ上がるごとに、触れる時間が 2 の −何乗になるか
    pub split: f64,        // 対になる振動の高さの差（セント）
    pub glide: f64,        // 強く打った直後に上がる高さ（半音）
    pub damper: f64,       // 離したときに増える減り方。0 なら鳴り続ける
    pub knock: Knock,
    pub wires: (f64, f64, f64), // 響き線・鈴：強さ、Hz、残る ms
    pub bloom: (f64, f64),      // あとから育つ高い音：強さ、育つ ms
    pub pickup: f64,            // 0 でなければ、磁石の前で振れる金属棒（中心からのずれ）
    pub tremolo: (f64, f64),    // 回る羽根：Hz、深さ
    pub closed: u8,             // これより低い鍵は、閉じたシンバルとして鳴る。0 なら使わない
}
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// 高さの比、強さ、減り方の倍率
    Bars(&'static [(f64, f64, f64)]),
    /// 膜：打つ位置（半径に対する比）、空気の重さの効き方、胴の中の空気（高さの比、強さ、減り方の倍率）
    Skin {
        spot: f64,
        load: f64,
        air: &'static [(f64, f64, f64)],
    },
    /// 薄い板：いちばん低い Hz、振動の数、間隔の広がり方、強さの折れ線（Hz、dB）
    Plate {
        from: f64,
        count: usize,
        to: f64,
        tone: &'static [(f64, f64)],
    },
}

/// 鳴らし続ける音。1 周期の波を先に計算しておく
#[derive(Clone, Copy, Debug)]
pub struct Cycle {
    pub source: Source,
    pub bright: (f64, f64),       // 高い音の広がり Hz。弱いとき、強いとき
    pub range: f64,               // 弱い音と強い音の差 dB
    pub attack: (f64, f64),       // 立ち上がり ms。弱いとき、強いとき
    pub release: f64,             // ms
    pub vibrato: (f64, f64, f64), // Hz、セント、強さの揺れ（0〜1）。ふつう揺らさない楽器は 0
    pub drift: f64,               // 高さのゆらぎ（セント）
    pub scoop: f64,               // 出だしの高さのずれ（セント）
    pub noise: Noise,
    pub ranks: &'static [(f64, f64)], // 同時に鳴る列：高さ（半音）と強さ
}
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub gain: f64,  // 息や弓の雑音
    pub hz: f64,    // 中心
    pub pulse: f64, // 波に合わせて強弱がつく割合
    pub chiff: f64, // 出だしの雑音
    pub ms: f64,
}
#[derive(Clone, Copy, Debug)]
pub enum Source {
    /// 弓でこすった弦。弾く位置
    Bow { point: f64 },
    /// 円すい管のリード。切り取られた先端の長さ m と、音孔から高い音が抜ける Hz
    Cone { lost: f64, open: f64 },
    /// 円筒管のリード。12 度上に移る鍵
    Tube { open: f64, over: u8 },
    /// 唇。ベルから出やすくなる Hz、管の中で波が立つ度合い、マウスピースの Hz
    Lip { bell: f64, steep: f64, cup: f64 },
    /// 空気の流れがふちに当たる。流れの効き方、中心からのずれ、高い音が抜ける Hz
    Jet { push: f64, skew: f64, open: f64 },
    /// 枠の中で振れる金属の舌。すき間、手前の部屋の Hz
    Tongue { gap: f64, box_hz: f64 },
}

/// 胴・ベル・箱の響き
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub direct: f64,                       // じかに届く音の割合
    pub peaks: &'static [(f64, f64, f64)], // 低い共鳴：Hz、Q、dB
    pub crowd: (f64, f64, f64), // 上の共鳴の群れ：始まる Hz、1 Hz あたりの数、減り方（周波数に対する比）
    pub tone: &'static [(f64, f64)], // Hz、dB
}
/// つられて鳴る弦
#[derive(Clone, Copy, Debug)]
pub struct Open {
    pub keys: &'static [u8],
    pub gain: f64,
}

pub const NO_KNOCK: Knock = Knock {
    gain: 0.0,
    hz: 1000.0,
    ms: 5.0,
};
pub const NO_OPEN: Open = Open {
    keys: &[],
    gain: 0.0,
};
pub const PLUCK: Pluck = Pluck {
    strings: &[(0.0, 1.0)],
    point: 0.18,
    width: 0.004,
    slip: (0.28, 0.1),
    stiff: 0.00004,
    fade: [0.8, 0.6, 0.25],
    lean: 0.6,
    uneven: 0.36,
    side: (0.3, 0.4),
    damper: 45.0,
    pickup: 0.0,
    sawari: (0.0, 0.0),
    knock: NO_KNOCK,
};
pub const STRIKE: Strike = Strike {
    shape: Shape::Bars(&[(1.0, 1.0, 1.0)]),
    fade: [3.0, 1.0, 0.5],
    lean: 0.8,
    uneven: 0.1,
    touch: (1.6, 0.8),
    hard: 0.5,
    split: 1.0,
    glide: 0.0,
    damper: 0.0,
    knock: NO_KNOCK,
    wires: (0.0, 4000.0, 100.0),
    bloom: (0.0, 50.0),
    pickup: 0.0,
    tremolo: (0.0, 0.0),
    closed: 0,
};
pub const CYCLE: Cycle = Cycle {
    source: Source::Bow { point: 0.1 },
    bright: (1200.0, 4500.0),
    range: 24.0,
    attack: (90.0, 35.0),
    release: 60.0,
    vibrato: (5.4, 0.0, 0.0),
    drift: 3.0,
    scoop: 0.0,
    noise: Noise {
        gain: 0.02,
        hz: 2500.0,
        pulse: 0.5,
        chiff: 0.1,
        ms: 30.0,
    },
    ranks: &[(0.0, 1.0)],
};
/// 管の外に出た音。部屋のマイクまで、ほぼそのまま届く
pub const PLAIN: Body = Body {
    direct: 1.0,
    peaks: &[],
    crowd: (400.0, 0.02, 0.2),
    tone: &[(60.0, 0.0), (6000.0, 0.0), (12000.0, -8.0)],
};

impl Cycle {
    /// ふつうに弾くとき、音を揺らすか
    pub fn shaken(&self) -> bool {
        self.vibrato.1 != 0.0 || self.vibrato.2 != 0.0
    }
    /// Vibrato が 100 % のときの揺れ。ふつう揺らさない楽器でも、つまみを上げれば揺れる
    pub fn shake(&self) -> (f64, f64, f64) {
        if self.shaken() {
            self.vibrato
        } else {
            (self.vibrato.0, 8.0, 0.5)
        }
    }
}
impl Instrument {
    /// 余韻の長さ、またはビブラートの、標準の値
    pub fn usual(&self) -> f32 {
        match &self.sound {
            Sound::Cycle(c) if !c.shaken() => 0.0,
            Sound::Live(recipe) => recipe.shaken().unwrap_or(1.0),
            _ => 1.0,
        }
    }
    /// 弓や息のように、押さえている間だけ鳴る楽器か
    pub fn held(&self) -> bool {
        match &self.sound {
            Sound::Cycle(_) => true,
            Sound::Live(recipe) => recipe.shaken().is_some(),
            _ => false,
        }
    }
}
