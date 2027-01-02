//! 似た楽器どうしで使い回す設定
use crate::live::Recipe;
use crate::set::*;
pub use keisan_bow::makes as bows;
pub use keisan_pluck::makes as plucks;
pub use keisan_strike::makes as strikes;

const fn of(sound: Sound, body: Body) -> Instrument {
    Instrument {
        name: "",
        base: 60,
        keys: (36, 96),
        sound,
        body,
        open: NO_OPEN,
        flat: 0.0,
        trim: 0.0,
        hall: 1.0,
    }
}
pub const fn cycle(cycle: Cycle, body: Body) -> Instrument {
    of(Sound::Cycle(cycle), body)
}
pub const fn pluck(pluck: Pluck, body: Body) -> Instrument {
    of(Sound::Pluck(pluck), body)
}
pub const fn strike(strike: Strike, body: Body) -> Instrument {
    of(Sound::Strike(strike), body)
}
/// 専用の計算で鳴る箏。胴も含むので、body は使わない
pub const fn koto() -> Instrument {
    of(Sound::Koto, PLAIN)
}
/// 寸法から組み立てて鳴らす楽器。胴も含むので、body は使わない
pub const fn live(recipe: &'static dyn Recipe) -> Instrument {
    of(Sound::Live(recipe), PLAIN)
}
const fn knock(gain: f64, hz: f64, ms: f64) -> Knock {
    Knock { gain, hz, ms }
}

/// 弓でこする弦
pub const BOW: Cycle = Cycle {
    source: Source::Bow { point: 0.11 },
    bright: (1800.0, 6500.0),
    range: 22.0,
    attack: (130.0, 50.0),
    release: 110.0,
    vibrato: (5.7, 20.0, 0.5),
    drift: 4.0,
    scoop: -8.0,
    noise: Noise {
        gain: 0.05,
        hz: 3200.0,
        pulse: 0.8,
        chiff: 0.28,
        ms: 45.0,
    },
    ..CYCLE
};
/// 空気の流れで鳴る管
pub const JET: Cycle = Cycle {
    source: Source::Jet {
        push: 1.0,
        skew: 0.35,
        open: 3000.0,
    },
    bright: (1500.0, 5000.0),
    range: 16.0,
    attack: (70.0, 35.0),
    release: 70.0,
    vibrato: (5.0, 9.0, 0.9),
    drift: 4.0,
    scoop: -10.0,
    noise: Noise {
        gain: 0.09,
        hz: 3000.0,
        pulse: 0.3,
        chiff: 0.22,
        ms: 35.0,
    },
    ..CYCLE
};
/// 円すい管のリード
pub const CONE: Cycle = Cycle {
    source: Source::Cone {
        lost: 0.13,
        open: 1000.0,
    },
    bright: (1600.0, 5000.0),
    range: 20.0,
    attack: (60.0, 25.0),
    release: 55.0,
    vibrato: (5.0, 12.0, 0.7),
    drift: 4.0,
    scoop: -12.0,
    noise: Noise {
        gain: 0.03,
        hz: 3500.0,
        pulse: 0.7,
        chiff: 0.12,
        ms: 20.0,
    },
    ..CYCLE
};
/// 円筒管のリード
pub const TUBE: Cycle = Cycle {
    source: Source::Tube {
        open: 1500.0,
        over: 69,
    },
    vibrato: (5.0, 0.0, 0.0),
    ..CONE
};
/// 唇で鳴らす管
pub const LIP: Cycle = Cycle {
    source: Source::Lip {
        bell: 1100.0,
        steep: 0.9,
        cup: 1000.0,
    },
    bright: (2500.0, 9000.0),
    range: 22.0,
    attack: (75.0, 28.0),
    release: 60.0,
    vibrato: (5.0, 5.0, 0.35),
    drift: 4.0,
    scoop: -18.0,
    noise: Noise {
        gain: 0.012,
        hz: 2500.0,
        pulse: 0.5,
        chiff: 0.08,
        ms: 18.0,
    },
    ..CYCLE
};
/// 金属の舌
pub const TONGUE: Cycle = Cycle {
    source: Source::Tongue {
        gap: 0.18,
        box_hz: 1200.0,
    },
    bright: (2500.0, 4500.0),
    range: 14.0,
    attack: (70.0, 35.0),
    release: 45.0,
    vibrato: (5.0, 0.0, 0.0),
    drift: 1.0,
    scoop: -6.0,
    noise: Noise {
        gain: 0.012,
        hz: 2500.0,
        pulse: 0.3,
        chiff: 0.05,
        ms: 15.0,
    },
    ..CYCLE
};
/// ナイロンやガットの弦を指で弾く
pub const NYLON: Pluck = Pluck {
    point: 0.2,
    width: 0.0072,
    slip: (0.18, 0.064),
    stiff: 0.00003,
    fade: [1.7, 2.4, 1.2],
    side: (0.25, 0.45),
    knock: knock(0.25, 500.0, 9.0),
    ..PLUCK
};
/// 鋼の弦をピックで弾く
pub const STEEL: Pluck = Pluck {
    point: 0.15,
    width: 0.002,
    slip: (0.064, 0.02),
    stiff: 0.00006,
    fade: [1.1, 0.9, 0.2],
    side: (0.25, 0.45),
    knock: knock(0.2, 2500.0, 6.0),
    ..PLUCK
};
/// 金属の棒
pub const METAL: Strike = Strike {
    shape: Shape::Bars(&[
        (1.0, 1.0, 1.0),
        (2.756, 0.5, 1.5),
        (5.404, 0.35, 2.5),
        (8.933, 0.2, 4.0),
        (13.34, 0.1, 6.0),
    ]),
    fade: [1.0, 0.1, 0.03],
    touch: (0.3, 0.12),
    split: 0.8,
    knock: knock(0.05, 5000.0, 3.0),
    ..STRIKE
};
/// 膜
pub const SKIN: Strike = Strike {
    shape: Shape::Skin {
        spot: 0.35,
        load: 0.6,
        air: &[],
    },
    fade: [12.0, 22.0, 6.0],
    lean: 0.5,
    uneven: 0.35,
    touch: (2.2, 0.9),
    split: 6.0,
    glide: 0.8,
    knock: knock(0.6, 2500.0, 7.0),
    ..STRIKE
};
/// シンバル
pub const PLATE: Strike = Strike {
    shape: Shape::Plate {
        from: 90.0,
        count: 720,
        to: 15_500.0,
        tone: &[
            (100.0, -24.0),
            (400.0, -12.0),
            (1500.0, -4.0),
            (5000.0, 0.0),
            (12_000.0, -5.0),
        ],
    },
    fade: [1.1, 0.35, 0.03],
    lean: 0.0,
    uneven: 0.9,
    touch: (0.35, 0.1),
    split: 0.0,
    bloom: (1.0, 45.0),
    knock: knock(0.1, 6000.0, 3.0),
    ..STRIKE
};

pub const GUITAR: Body = Body {
    direct: 0.12,
    peaks: &[
        (102.0, 16.0, -2.0),
        (201.0, 24.0, 2.0),
        (238.0, 28.0, -3.0),
        (392.0, 28.0, 1.0),
    ],
    crowd: (470.0, 0.022, 0.03),
    tone: &[
        (80.0, -11.7),
        (300.0, 1.0),
        (1000.0, -0.1),
        (3000.0, 0.8),
        (6000.0, -0.4),
        (12000.0, -4.7),
    ],
};
/// ばちや爪がよく聞こえる、皮を張った胴
pub const DRUMHEAD: Body = Body {
    direct: 0.25,
    peaks: &[(280.0, 7.0, 0.0), (460.0, 8.0, 3.0), (720.0, 9.0, 4.0)],
    crowd: (900.0, 0.012, 0.045),
    tone: &[
        (120.0, -16.0),
        (400.0, -2.0),
        (1200.0, 3.0),
        (3000.0, 1.0),
        (6000.0, -5.0),
        (12_000.0, -16.0),
    ],
};
/// 台や共鳴管の付いた打楽器
pub const STAND: Body = Body {
    direct: 0.85,
    peaks: &[],
    crowd: (300.0, 0.015, 0.06),
    tone: &[(60.0, 0.0), (5000.0, 0.0), (12_000.0, -6.0)],
};
/// ケーブルとアンプ
pub const AMP: Body = Body {
    direct: 1.0,
    peaks: &[],
    crowd: (300.0, 0.0, 0.1),
    tone: &[
        (50.0, -8.0),
        (120.0, 0.0),
        (900.0, -1.0),
        (2600.0, 5.0),
        (4200.0, 0.0),
        (6500.0, -16.0),
        (12_000.0, -40.0),
    ],
};
