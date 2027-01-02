//! 寸法と材料は一般的な楽器に近い設計値。実物の測定値ではない
use crate::build::{Bar, Cymbal, Drum, Kind};
use crate::engine::{Hit, Make};
use crate::modes::{Plate, Skin};

const STICK: Hit = Hit {
    mass: 0.02,
    hard: 5.0e8,
    power: 1.5,
    loss: 0.15,
    speed: (0.5, 7.0),
    size: 0.004,
};
const FELT: Hit = Hit {
    mass: 0.03,
    hard: 3.0e6,
    power: 2.0,
    loss: 0.25,
    speed: (0.4, 4.5),
    size: 0.016,
};
/// 指や手のひら
const HAND: Hit = Hit {
    mass: 0.04,
    hard: 8.0e6,
    power: 1.6,
    loss: 0.5,
    speed: (0.4, 4.0),
    size: 0.01,
};
const PLAIN: Make = Make {
    name: "",
    keys: (0, 0),
    kind: Kind::Triangle { thick: 0.01 },
    hit: STICK,
    stop: 0.0,
    tremolo: (0.0, 0.0),
    room: 1.0,
    twice: true,
    lean: 1.0,
    most: 255,
};
const SKIN: Skin = Skin {
    wide: 0.18,
    heavy: 0.27,
    paste: (0.3, 1.0),
    edge: (0.9, 1.0),
    stiff: 2.0e-4,
};
const DRUM: Drum = Drum {
    skin: SKIN,
    main: 0,
    spot: 0.3,
    grow: 0.72,
    under: 0.0,
    tune: 1.0,
    deep: 0.0,
    leak: 20.0,
    sides: 2.0,
    shine: 0.5,
    loss: (1.5, 0.02),
    glide: 1.3e6,
    finger: 0.0,
    mic: (0.3, 0.12),
    below: 0.7,
    wires: false,
    jingles: false,
};
const fn drum(name: &'static str, keys: (u8, u8), hit: Hit, drum: Drum) -> Make {
    Make {
        name,
        keys,
        hit,
        kind: Kind::Drum(drum),
        lean: 1.8,
        most: 4,
        ..PLAIN
    }
}
const fn skin(wide: f64, heavy: f64) -> Skin {
    Skin {
        wide,
        heavy,
        ..SKIN
    }
}
/// 紫檀
const WOOD: Bar = Bar {
    goal: 3.94,
    long: (0.36, 0.72),
    wide: 0.055,
    base: 57,
    speed: 4800.0,
    heavy: 900.0,
    loss: (1.6, 0.006),
    spot: 0.1,
    tube: 1.0,
    twist: 0.25,
};
/// アルミ合金
const ALLOY: Bar = Bar {
    goal: 3.98,
    long: (0.30, 0.74),
    wide: 0.045,
    base: 65,
    speed: 5050.0,
    heavy: 2750.0,
    loss: (0.2, 1.5e-4),
    spot: 0.11,
    tube: 1.0,
    twist: 0.15,
};
const STEEL: Bar = Bar {
    goal: 0.0,
    long: (0.15, 0.72),
    wide: 0.03,
    base: 84,
    speed: 5050.0,
    heavy: 7850.0,
    loss: (0.55, 1.5e-4),
    spot: 0.06,
    tube: 0.0,
    twist: 0.2,
};
const fn bar(name: &'static str, keys: (u8, u8), hit: Hit, bar: Bar) -> Make {
    Make {
        name,
        keys,
        hit,
        kind: Kind::Bar(bar),
        lean: 3.0,
        ..PLAIN
    }
}
/// 銅と錫の合金
const BRONZE: Plate = Plate {
    wide: 0.2,
    thick: 0.0009,
    dome: 1.1,
    speed: 3450.0,
    heavy: 8600.0,
};
const CYMBAL: Cymbal = Cymbal {
    plate: BRONZE,
    spot: 0.9,
    grow: 0.72,
    base: 60,
    loss: (0.35, 2.6e-4),
    hold: 2.0,
    warp: 2.4,
    pair: 0.0,
    cup: 0.0,
    count: 280,
};
const fn cymbal(name: &'static str, keys: (u8, u8), hit: Hit, cymbal: Cymbal) -> Make {
    Make {
        name,
        keys,
        hit,
        kind: Kind::Cymbal(cymbal),
        twice: false,
        most: 3,
        ..PLAIN
    }
}

pub const ALL: [Make; 33] = [
    drum(
        "bass-drum",
        (24, 48),
        Hit {
            mass: 0.11,
            hard: 5.0e7,
            power: 1.5,
            loss: 0.3,
            speed: (0.8, 6.0),
            size: 0.012,
        },
        Drum {
            skin: skin(0.28, 0.36),
            spot: 0.12,
            under: 0.27,
            tune: 0.9,
            deep: 0.45,
            leak: 60.0,
            loss: (40.0, 0.07),
            shine: 0.7,
            mic: (0.15, 0.1),
            ..DRUM
        },
    ),
    drum(
        "orchestral-bass-drum",
        (24, 48),
        Hit {
            mass: 0.28,
            hard: 1.2e5,
            power: 1.8,
            loss: 0.4,
            speed: (0.5, 4.5),
            size: 0.05,
        },
        Drum {
            skin: skin(0.45, 0.42),
            spot: 0.3,
            under: 0.42,
            tune: 0.95,
            deep: 0.5,
            leak: 15.0,
            loss: (0.9, 0.03),
            shine: 0.7,
            ..DRUM
        },
    ),
    drum(
        "floor-tom",
        (33, 55),
        STICK,
        Drum {
            skin: skin(0.2, 0.36),
            spot: 0.15,
            under: 0.27,
            tune: 1.05,
            deep: 0.4,
            loss: (4.5, 0.03),
            mic: (0.15, 0.12),
            ..DRUM
        },
    ),
    drum(
        "tom-tom",
        (38, 65),
        STICK,
        Drum {
            skin: skin(0.15, 0.36),
            spot: 0.15,
            under: 0.27,
            tune: 1.08,
            deep: 0.22,
            loss: (5.5, 0.03),
            mic: (0.15, 0.1),
            ..DRUM
        },
    ),
    drum(
        "rototom",
        (45, 77),
        STICK,
        Drum {
            skin: skin(0.15, 0.27),
            spot: 0.25,
            shine: 0.25,
            loss: (2.0, 0.012),
            mic: (0.15, 0.1),
            ..DRUM
        },
    ),
    drum(
        "snare-drum",
        (43, 67),
        STICK,
        Drum {
            skin: skin(0.178, 0.36),
            spot: 0.15,
            under: 0.11,
            tune: 1.6,
            deep: 0.14,
            leak: 40.0,
            loss: (22.0, 0.06),
            below: 4.0,
            wires: true,
            mic: (0.15, 0.1),
            ..DRUM
        },
    ),
    drum(
        "taiko",
        (26, 53),
        Hit {
            mass: 0.16,
            hard: 1.0e8,
            power: 1.5,
            loss: 0.3,
            speed: (0.5, 7.0),
            size: 0.005,
        },
        Drum {
            skin: skin(0.24, 2.2),
            spot: 0.2,
            under: 2.2,
            tune: 1.0,
            deep: 0.6,
            leak: 4.0,
            loss: (2.0, 0.03),
            glide: 4.0e6,
            shine: 1.0,
            ..DRUM
        },
    ),
    drum(
        "timpani",
        (36, 60),
        FELT,
        Drum {
            skin: skin(0.32, 0.262),
            main: 1,
            spot: 0.74,
            grow: 0.75,
            deep: 0.45,
            leak: 25.0,
            shine: 1.0,
            sides: 2.0,
            mic: (0.6, 0.3),
            loss: (0.35, 0.004),
            ..DRUM
        },
    ),
    drum(
        "bongos",
        (56, 80),
        HAND,
        Drum {
            skin: skin(0.095, 0.9),
            spot: 0.55,
            shine: 0.5,
            loss: (6.0, 0.012),
            glide: 2.0e6,
            mic: (0.12, 0.07),
            ..DRUM
        },
    ),
    drum(
        "conga",
        (43, 67),
        HAND,
        Drum {
            skin: skin(0.14, 1.6),
            spot: 0.6,
            shine: 0.5,
            loss: (4.5, 0.015),
            glide: 3.0e6,
            mic: (0.15, 0.1),
            ..DRUM
        },
    ),
    drum(
        "djembe",
        (40, 67),
        HAND,
        Drum {
            skin: skin(0.16, 0.8),
            spot: 0.6,
            shine: 0.5,
            loss: (6.0, 0.018),
            glide: 2.0e6,
            mic: (0.15, 0.1),
            ..DRUM
        },
    ),
    drum(
        "frame-drum",
        (33, 60),
        HAND,
        Drum {
            skin: skin(0.2, 0.5),
            spot: 0.5,
            shine: 0.3,
            loss: (4.5, 0.03),
            glide: 1.5e6,
            ..DRUM
        },
    ),
    drum(
        "tabla",
        (45, 74),
        Hit {
            mass: 0.012,
            hard: 3.0e7,
            power: 1.6,
            loss: 0.35,
            speed: (0.5, 5.0),
            size: 0.004,
        },
        Drum {
            skin: Skin {
                wide: 0.068,
                heavy: 0.38,
                paste: (0.42, 9.5),
                edge: (0.85, 1.6),
                stiff: 1.5e-4,
            },
            spot: 0.72,
            grow: 0.8,
            deep: 0.25,
            leak: 30.0,
            shine: 0.6,
            loss: (1.8, 0.01),
            glide: 1.5e6,
            finger: 16.0,
            mic: (0.1, 0.05),
            ..DRUM
        },
    ),
    drum(
        "talking-drum",
        (41, 69),
        Hit {
            mass: 0.03,
            hard: 6.0e6,
            power: 1.5,
            loss: 0.3,
            speed: (0.5, 5.0),
            size: 0.008,
        },
        Drum {
            skin: skin(0.085, 0.5),
            spot: 0.2,
            under: 0.5,
            tune: 1.0,
            deep: 0.35,
            leak: 10.0,
            loss: (6.0, 0.03),
            glide: 1.5e6,
            mic: (0.15, 0.06),
            ..DRUM
        },
    ),
    drum(
        "tsuzumi",
        (53, 74),
        HAND,
        Drum {
            skin: Skin {
                wide: 0.1,
                heavy: 0.5,
                edge: (0.55, 1.6),
                ..SKIN
            },
            spot: 0.1,
            under: 0.5,
            tune: 1.0,
            deep: 0.25,
            leak: 30.0,
            loss: (7.0, 0.02),
            glide: 1.5e6,
            mic: (0.2, 0.1),
            ..DRUM
        },
    ),
    drum(
        "tambourine",
        (50, 74),
        HAND,
        Drum {
            skin: skin(0.125, 0.45),
            spot: 0.5,
            shine: 0.25,
            loss: (11.0, 0.04),
            jingles: true,
            mic: (0.2, 0.1),
            ..DRUM
        },
    ),
    bar(
        "marimba",
        (36, 96),
        Hit {
            mass: 0.03,
            hard: 2.2e7,
            power: 1.9,
            loss: 0.3,
            speed: (0.5, 4.5),
            size: 0.008,
        },
        WOOD,
    ),
    bar(
        "xylophone",
        (65, 108),
        Hit {
            mass: 0.022,
            hard: 1.2e8,
            power: 1.6,
            loss: 0.2,
            speed: (0.5, 5.0),
            size: 0.005,
        },
        Bar {
            goal: 3.0,
            long: (0.255, 0.74),
            wide: 0.038,
            base: 77,
            loss: (4.0, 0.008),
            spot: 0.13,
            tube: 0.2,
            ..WOOD
        },
    ),
    Make {
        stop: 90.0,
        tremolo: (4.5, 0.35),
        ..bar(
            "vibraphone",
            (53, 89),
            Hit {
                mass: 0.03,
                hard: 1.5e8,
                power: 1.8,
                loss: 0.3,
                speed: (0.4, 4.0),
                size: 0.006,
            },
            Bar {
                tube: 0.25,
                ..ALLOY
            },
        )
    },
    bar(
        "glockenspiel",
        (79, 108),
        Hit {
            mass: 0.018,
            hard: 9.0e8,
            power: 1.5,
            loss: 0.08,
            speed: (0.4, 4.0),
            size: 0.003,
        },
        STEEL,
    ),
    Make {
        stop: 120.0,
        ..bar(
            "celesta",
            (60, 108),
            Hit {
                mass: 0.012,
                hard: 2.0e8,
                power: 1.9,
                loss: 0.4,
                speed: (0.4, 3.0),
                size: 0.007,
            },
            Bar {
                long: (0.235, 0.74),
                wide: 0.03,
                base: 72,
                loss: (0.9, 2.5e-4),
                tube: 0.5,
                ..STEEL
            },
        )
    },
    Make {
        stop: 200.0,
        ..make(
            "tubular-bells",
            (60, 77),
            Hit {
                mass: 0.17,
                hard: 2.0e8,
                power: 1.6,
                loss: 0.15,
                speed: (0.5, 4.0),
                size: 0.006,
            },
            Kind::Bell {
                wide: 0.038,
                thick: 0.0015,
                speed: 3500.0,
                heavy: 8500.0,
                loss: (0.22, 1.6e-4),
            },
        )
    },
    make(
        "triangle",
        (76, 100),
        Hit {
            mass: 0.03,
            hard: 3.0e9,
            power: 1.5,
            loss: 0.05,
            speed: (0.2, 2.5),
            size: 0.0015,
        },
        Kind::Triangle { thick: 0.0095 },
    ),
    cymbal("crash-cymbal", (48, 72), STICK, CYMBAL),
    cymbal(
        "ride-cymbal",
        (48, 72),
        Hit {
            mass: 0.012,
            hard: 8.0e8,
            size: 0.002,
            speed: (0.4, 4.0),
            ..STICK
        },
        Cymbal {
            plate: Plate {
                wide: 0.255,
                thick: 0.0014,
                dome: 1.3,
                ..BRONZE
            },
            spot: 0.55,
            cup: 0.35,
            loss: (0.3, 2.2e-4),
            hold: 3.0,
            warp: 1.0,
            ..CYMBAL
        },
    ),
    cymbal(
        "hi-hat",
        (60, 84),
        STICK,
        Cymbal {
            plate: Plate {
                wide: 0.178,
                thick: 0.0011,
                dome: 1.0,
                ..BRONZE
            },
            base: 72,
            pair: -2.0e-6,
            loss: (3.0, 1.0e-3),
            hold: 120.0,
            count: 260,
            ..CYMBAL
        },
    ),
    cymbal(
        "cymbals",
        (48, 72),
        Hit {
            mass: 0.12,
            hard: 4.0e8,
            power: 1.5,
            loss: 0.3,
            speed: (0.5, 5.0),
            size: 0.006,
        },
        Cymbal {
            plate: Plate {
                wide: 0.225,
                thick: 0.001,
                ..BRONZE
            },
            spot: 0.97,
            hold: 3.0,
            warp: 1.8,
            ..CYMBAL
        },
    ),
    cymbal(
        "tam-tam",
        (36, 60),
        Hit {
            mass: 0.45,
            hard: 3.0e7,
            power: 1.8,
            loss: 0.4,
            speed: (0.4, 4.0),
            size: 0.006,
        },
        Cymbal {
            plate: Plate {
                wide: 0.45,
                thick: 0.0016,
                dome: 5.0,
                ..BRONZE
            },
            base: 48,
            spot: 0.3,
            loss: (0.12, 2.4e-4),
            hold: 0.0,
            warp: 16.0,
            count: 320,
            ..CYMBAL
        },
    ),
    make(
        "steelpan",
        (55, 90),
        Hit {
            mass: 0.02,
            hard: 1.5e6,
            power: 1.8,
            loss: 0.3,
            speed: (0.5, 4.5),
            size: 0.01,
        },
        Kind::Notes {
            list: &[
                (1.0, 0.03, 4.5, 0.9),
                (2.0, 0.03, 5.0, 0.55),
                (3.01, 0.03, 7.0, 0.45),
                (4.02, 0.03, 9.0, 0.35),
                (5.3, 0.04, 14.0, 0.3),
                (6.6, 0.04, 20.0, 0.25),
                (8.1, 0.05, 28.0, 0.2),
            ],
            port: 0.0,
            wide: 0.09,
            near: 0.12,
            twin: 2.0e5,
        },
    ),
    make(
        "handpan",
        (45, 81),
        Hit {
            mass: 0.02,
            hard: 1.2e5,
            power: 1.6,
            loss: 0.5,
            speed: (0.4, 3.0),
            size: 0.01,
        },
        Kind::Notes {
            list: &[
                (1.0, 0.045, 1.7, 0.9),
                (2.0, 0.045, 1.9, 0.6),
                (3.0, 0.045, 2.6, 0.5),
                (4.6, 0.05, 9.0, 0.3),
                (5.9, 0.06, 15.0, 0.25),
            ],
            port: 85.0,
            wide: 0.1,
            near: 0.15,
            twin: 4.0e4,
        },
    ),
    make(
        "wood-block",
        (67, 91),
        Hit {
            mass: 0.022,
            hard: 2.0e8,
            power: 1.5,
            loss: 0.15,
            speed: (0.5, 5.0),
            size: 0.004,
        },
        Kind::Block {
            list: &[
                (1.0, 42.0, 1.0),
                (1.47, 55.0, 0.7),
                (2.21, 75.0, 0.6),
                (2.95, 95.0, 0.5),
                (4.1, 130.0, 0.4),
                (5.3, 170.0, 0.3),
            ],
            mass: 0.16,
            hole: 0.97,
            wide: 0.07,
            clap: false,
        },
    ),
    make(
        "castanets",
        (74, 98),
        Hit {
            mass: 0.03,
            hard: 3.0e8,
            power: 1.5,
            loss: 0.15,
            speed: (0.4, 4.0),
            size: 0.003,
        },
        Kind::Block {
            list: &[
                (1.0, 75.0, 0.8),
                (1.63, 90.0, 0.8),
                (2.36, 120.0, 0.7),
                (3.3, 150.0, 0.5),
                (4.4, 200.0, 0.4),
            ],
            mass: 0.022,
            hole: 1.05,
            wide: 0.032,
            clap: true,
        },
    ),
    Make {
        stop: 70.0,
        ..make(
            "electric-piano",
            (28, 100),
            Hit {
                mass: 0.011,
                hard: 5.0e6,
                power: 1.9,
                loss: 0.5,
                speed: (0.5, 4.5),
                size: 0.004,
            },
            Kind::Tine {
                thick: 0.0019,
                gap: 0.0022,
                off: 0.0009,
            },
        )
    },
];
const fn make(name: &'static str, keys: (u8, u8), hit: Hit, kind: Kind) -> Make {
    Make {
        name,
        keys,
        hit,
        kind,
        lean: 2.5,
        ..PLAIN
    }
}

/// 名前から選ぶ
const fn pick(name: &str) -> Make {
    let mut i = 0;
    while i < ALL.len() {
        let (a, b) = (ALL[i].name.as_bytes(), name.as_bytes());
        let mut k = 0;
        while k < a.len() && k < b.len() && a[k] == b[k] {
            k += 1;
        }
        if k == a.len() && k == b.len() {
            return ALL[i];
        }
        i += 1;
    }
    panic!("その楽器はありません")
}
pub const HANDPAN: Make = pick("handpan");
pub const ELECTRIC_PIANO: Make = pick("electric-piano");
pub const BASS_DRUM: Make = pick("bass-drum");
pub const SNARE_DRUM: Make = pick("snare-drum");
pub const FLOOR_TOM: Make = pick("floor-tom");
pub const TOM_TOM: Make = pick("tom-tom");
pub const TAIKO: Make = pick("taiko");
pub const CRASH_CYMBAL: Make = pick("crash-cymbal");
pub const RIDE_CYMBAL: Make = pick("ride-cymbal");
pub const TAM_TAM: Make = Make {
    most: 2,
    ..pick("tam-tam")
};
