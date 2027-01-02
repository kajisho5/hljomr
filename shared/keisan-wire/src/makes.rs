//! 寸法は一般的な楽器に近い設計値。実物の測定値ではない
use crate::body::Wood;
use crate::engine::{Amp, Hear, Make, Play, Wire};

const NONE: Amp = Amp {
    drive: 0.0,
    low: 20.0,
    cone: 100.0,
    bright: (3000.0, 0.0),
    top: 10_000.0,
};
pub const ALL: [Make; 4] = [
    Make {
        name: "electric-guitar",
        keys: (40, 88),
        // 0.010〜0.046 インチの組。巻いた弦は芯だけが曲げに抗う
        wires: &[
            Wire(40.0, 0.648, 6.75e-3, 0.43e-3),
            Wire(45.0, 0.648, 4.25e-3, 0.38e-3),
            Wire(50.0, 0.648, 2.24e-3, 0.33e-3),
            Wire(55.0, 0.648, 1.16e-3, 0.43e-3),
            Wire(59.0, 0.648, 0.68e-3, 0.33e-3),
            Wire(64.0, 0.648, 0.40e-3, 0.254e-3),
        ],
        frets: 24.0,
        pair: 0.0,
        play: Play::Pluck {
            at: 0.09,
            force: (0.4, 1.8),
            slip: (0.35, 0.12),
        },
        hear: Hear::Coil {
            at: &[(0.16, 1.0)],
            gap: 0.008,
            side: 0.0008,
            hz: 3800.0,
            q: 2.2,
        },
        loss: (0.45, 0.35, 0.10),
        off: 45.0,
        amp: Amp {
            drive: 0.25,
            low: 90.0,
            cone: 110.0,
            bright: (2600.0, 5.0),
            top: 4800.0,
        },
        room: 0.8,
    },
    Make {
        name: "electric-bass",
        keys: (28, 67),
        // 0.045〜0.105 インチの組
        wires: &[
            Wire(28.0, 0.864, 33.0e-3, 0.55e-3),
            Wire(33.0, 0.864, 20.0e-3, 0.50e-3),
            Wire(38.0, 0.864, 12.2e-3, 0.48e-3),
            Wire(43.0, 0.864, 6.0e-3, 0.45e-3),
        ],
        frets: 24.0,
        pair: 0.0,
        play: Play::Pluck {
            at: 0.17,
            force: (1.5, 7.0),
            slip: (1.3, 0.5),
        },
        hear: Hear::Coil {
            at: &[(0.19, 1.0)],
            gap: 0.006,
            side: 0.001,
            hz: 3000.0,
            q: 1.4,
        },
        loss: (0.35, 0.8, 0.45),
        off: 40.0,
        amp: Amp {
            drive: 0.35,
            low: 35.0,
            cone: 70.0,
            bright: (1200.0, 2.0),
            top: 3500.0,
        },
        room: 0.5,
    },
    Make {
        name: "clavinet",
        keys: (29, 89),
        wires: &[
            Wire(29.0, 0.75, 9.0e-3, 0.45e-3),
            Wire(53.0, 0.50, 1.9e-3, 0.5e-3),
            Wire(89.0, 0.10, 0.45e-3, 0.27e-3),
        ],
        frets: 0.0,
        pair: 0.0,
        play: Play::Push {
            speed: (0.35, 2.4),
            stop: (1.1, 0.45),
        },
        hear: Hear::Coil {
            at: &[(0.15, 1.0)],
            gap: 0.008,
            side: 0.0008,
            hz: 5200.0,
            q: 1.1,
        },
        loss: (2.2, 1.4, 0.3),
        off: 110.0,
        amp: Amp {
            drive: 0.1,
            low: 130.0,
            cone: 120.0,
            bright: (2400.0, 4.0),
            top: 6000.0,
        },
        room: 0.6,
    },
    Make {
        name: "clavichord",
        keys: (36, 89),
        // 真ちゅうと鉄の細い弦
        wires: &[
            Wire(36.0, 1.05, 2.1e-3, 0.56e-3),
            Wire(60.0, 0.58, 0.75e-3, 0.34e-3),
            Wire(89.0, 0.13, 0.36e-3, 0.24e-3),
        ],
        frets: 0.0,
        pair: 2.0,
        play: Play::Push {
            speed: (0.15, 1.0),
            stop: (1.4, 0.6),
        },
        hear: Hear::Board(Wood {
            low: &[
                (170.0, 18.0, 1.2, 0.7),
                (265.0, 22.0, 0.9, 0.9),
                (390.0, 25.0, 0.9, 0.8),
            ],
            from: 480.0,
            gap: 38.0,
            soft: 0.006,
            loss: (0.02, 0.0015),
            clear: 1400.0,
            lift: 0.9,
            foot: 0.003,
            place: 23,
        }),
        loss: (1.3, 0.55, 0.06),
        off: 160.0,
        amp: NONE,
        room: 1.0,
    },
];
