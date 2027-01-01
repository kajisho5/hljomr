//! 寸法は一般的な楽器に近い設計値。実物の測定値ではない
use crate::engine::{Make, Mouth, Shape};

const PLAIN: Make = Make {
    name: "",
    keys: (0, 0),
    mouth: Mouth::Reed {
        gap: (0.24, 0.526),
        hz: 2467.0,
        q: 0.736,
        blow: (0.536, 0.634),
    },
    shape: Shape::Box {
        long: (0.0, 0.0),
        wide: 1.0,
    },
    parts: &[],
    start: (45.0, 18.0),
    stop: 30.0,
    vibrato: (5.0, 0.0, 0.0),
    noise: 0.03,
    reach: 10.0,
    steep: 0.0,
    edge: 0.0,
    room: 1.0,
    many: false,
    ranks: &[(0, 0.0, 1.0)],
};

/// 筒のクラリネット。奇数番目の共鳴だけを使い、12 度上で次の音域に移る
const fn clarinet(
    name: &'static str,
    keys: (u8, u8),
    hz: f32,
    wide: f64,
    cut: f64,
    bell: (f64, f64),
    vent: f64,
    parts: &'static [(u8, usize, u8)],
) -> Make {
    Make {
        name,
        keys,
        mouth: Mouth::Reed {
            gap: (0.24, 0.526),
            hz,
            q: 0.736,
            blow: (0.536, 0.634),
        },
        shape: Shape::Holes {
            wide,
            open: 0.0,
            cut,
            bell,
            vent,
        },
        parts,
        ..PLAIN
    }
}
/// 円すいのサックス
const fn sax(
    name: &'static str,
    keys: (u8, u8),
    hz: f32,
    wide: f64,
    open: f64,
    cut: f64,
    bell: (f64, f64),
    vent: f64,
    parts: &'static [(u8, usize, u8)],
) -> Make {
    Make {
        name,
        keys,
        mouth: Mouth::Reed {
            gap: (0.202, 0.309),
            hz,
            q: 0.88,
            blow: (0.517, 0.596),
        },
        shape: Shape::Holes {
            wide,
            open,
            cut,
            bell,
            vent,
        },
        parts,
        vibrato: (5.0, 16.0, 0.05),
        ..PLAIN
    }
}
/// 2 枚のリードと細い円すい
const fn double(
    name: &'static str,
    keys: (u8, u8),
    hz: f32,
    wide: f64,
    open: f64,
    cut: f64,
    bell: (f64, f64),
    vent: f64,
    parts: &'static [(u8, usize, u8)],
) -> Make {
    Make {
        name,
        keys,
        mouth: Mouth::Reed {
            gap: (0.16, 0.25),
            hz,
            q: 0.9,
            blow: (0.5, 0.62),
        },
        shape: Shape::Holes {
            wide,
            open,
            cut,
            bell,
            vent,
        },
        parts,
        vibrato: (5.4, 9.0, 0.08),
        noise: 0.015,
        reach: 7.0,
        ..PLAIN
    }
}
/// 息の流れがふちに当たる笛
const fn flute(
    name: &'static str,
    keys: (u8, u8),
    far: f32,
    thick: f32,
    wide: f64,
    cut: f64,
    noise: f32,
    parts: &'static [(u8, usize, u8)],
) -> Make {
    Make {
        name,
        keys,
        mouth: Mouth::Jet {
            far,
            thick,
            speed: (6.25, 5.97),
            skew: 0.236,
        },
        shape: Shape::Holes {
            wide,
            open: 0.0,
            cut,
            bell: (wide, 0.0),
            vent: 1.5,
        },
        parts,
        start: (60.0, 30.0),
        stop: 40.0,
        vibrato: (5.0, 4.0, 0.12),
        noise,
        reach: 8.0,
        ..PLAIN
    }
}
/// 唇で鳴らす金管。lip は息 Pa、開き mm、幅 mm、動きやすさ
#[allow(clippy::too_many_arguments)]
/// edge は、ベルの正面で聴くトランペット・トロンボーン類では、まわり全体への出方の 2 倍にした
const fn brass(
    name: &'static str,
    keys: (u8, u8),
    base: u8,
    lip: (f32, f32, f32, f32, f32, f32),
    cup: (f64, f64),
    throat: (f64, f64),
    wide: f64,
    cone: (f64, f64),
    bell: (f64, f64, f64),
    steep: f32,
    edge: f32,
) -> Make {
    Make {
        name,
        keys,
        mouth: Mouth::Lip {
            blow: (lip.0, lip.1),
            open: (lip.2, lip.3),
            wide: lip.4,
            ease: lip.5,
            q: 7.6,
            lip: 0.984,
        },
        shape: Shape::Brass {
            cup,
            throat,
            wide,
            cone,
            bell,
            base,
        },
        start: (50.0, 22.0),
        stop: 35.0,
        vibrato: (5.0, 6.0, 0.05),
        noise: 0.02,
        reach: 12.0,
        steep,
        edge,
        ..PLAIN
    }
}
/// 枠の中で振れる金属の舌
#[allow(clippy::too_many_arguments)]
const fn tongue(
    name: &'static str,
    keys: (u8, u8),
    blow: (f32, f32),
    rest: f32,
    thick: f32,
    cell: f32,
    neck: f32,
    long: (f64, f64),
    wide: f64,
    ranks: &'static [(i8, f32, f32)],
) -> Make {
    Make {
        name,
        keys,
        mouth: Mouth::Tongue {
            blow,
            rest,
            thick,
            deep: 2.0,
            q: 120.0,
            cell,
            neck,
        },
        shape: Shape::Box { long, wide },
        start: (50.0, 20.0),
        noise: 0.01,
        many: true,
        ranks,
        ..PLAIN
    }
}

pub const ALL: [Make; 41] = [
    Make {
        mouth: Mouth::Reed {
            gap: (0.3827, 0.2607),
            hz: 3229.0,
            q: 0.6754,
            blow: (0.4773, 0.7573),
        },
        ..clarinet(
            "clarinet",
            (50, 91),
            2467.0,
            7.4,
            1233.0,
            (30.0, 0.1),
            3.0,
            &[(50, 1, 0), (69, 2, 19), (84, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2922, 0.1315),
            hz: 1508.0,
            q: 0.2272,
            blow: (1.062, 0.6904),
        },
        ..clarinet(
            "eb-clarinet",
            (55, 96),
            3200.0,
            6.6,
            1900.0,
            (26.0, 0.08),
            2.2,
            &[(55, 1, 0), (74, 2, 19), (89, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.286, 0.1406),
            hz: 582.2,
            q: 0.09005,
            blow: (0.6478, 0.6474),
        },
        ..clarinet(
            "bass-clarinet",
            (34, 77),
            1400.0,
            11.7,
            451.5,
            (70.0, 0.2),
            1.5,
            &[(34, 1, 0), (53, 2, 19), (68, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.7629, 0.5542),
            hz: 6320.0,
            q: 0.1454,
            blow: (0.8165, 0.8714),
        },
        ..clarinet(
            "contrabass-clarinet",
            (22, 60),
            900.0,
            14.5,
            271.5,
            (95.0, 0.3),
            1.5,
            &[(22, 1, 0), (41, 2, 19), (56, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2712, 0.2496),
            hz: 2895.0,
            q: 0.2663,
            blow: (0.5236, 0.6126),
        },
        ..sax(
            "soprano-saxophone",
            (56, 87),
            2700.0,
            4.7,
            31.0,
            2036.0,
            (45.0, 0.08),
            1.5,
            &[(56, 1, 0), (72, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2409, 0.2656),
            hz: 13640.0,
            q: 0.2869,
            blow: (0.5901, 0.6044),
        },
        ..sax(
            "alto-saxophone",
            (49, 80),
            2031.0,
            6.0,
            31.0,
            521.4,
            (60.0, 0.15),
            2.5,
            &[(49, 1, 0), (65, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2337, 0.5266),
            hz: 1142.0,
            q: 0.2634,
            blow: (0.5406, 0.737),
        },
        ..sax(
            "tenor-saxophone",
            (44, 75),
            1600.0,
            6.4,
            26.0,
            416.7,
            (75.0, 0.2),
            1.5,
            &[(44, 1, 0), (60, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2935, 0.4132),
            hz: 1224.0,
            q: 0.2849,
            blow: (0.4851, 0.3834),
        },
        ..sax(
            "baritone-saxophone",
            (36, 68),
            1150.0,
            8.0,
            20.0,
            603.2,
            (90.0, 0.25),
            1.5,
            &[(36, 1, 0), (53, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.3621, 0.4551),
            hz: 2899.0,
            q: 0.3869,
            blow: (0.3563, 0.4125),
        },
        ..double(
            "oboe",
            (58, 91),
            3800.0,
            2.2,
            13.5,
            1116.0,
            (19.0, 0.06),
            1.5,
            &[(58, 1, 0), (74, 2, 12), (86, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (1.034, 0.6713),
            hz: 529.5,
            q: 0.3992,
            blow: (0.3265, 0.3255),
        },
        ..double(
            "oboe-damore",
            (56, 88),
            3400.0,
            2.3,
            12.5,
            706.9,
            (20.0, 0.06),
            2.2,
            &[(56, 1, 0), (72, 2, 12), (84, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2858, 0.4898),
            hz: 1174.0,
            q: 0.4818,
            blow: (0.541, 0.4904),
        },
        ..double(
            "english-horn",
            (52, 81),
            2900.0,
            2.5,
            11.5,
            839.7,
            (20.0, 0.07),
            0.8,
            &[(52, 1, 0), (68, 2, 12), (80, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (1.392, 0.6811),
            hz: 694.1,
            q: 0.3945,
            blow: (0.9658, 0.9342),
        },
        ..double(
            "bassoon",
            (34, 74),
            1700.0,
            2.4,
            7.3,
            539.7,
            (20.0, 0.1),
            0.8,
            &[(34, 1, 0), (54, 2, 12), (66, 3, 19), (72, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (1.123, 1.05),
            hz: 819.6,
            q: 0.3945,
            blow: (0.8742, 1.025),
        },
        ..double(
            "contrabassoon",
            (22, 53),
            1000.0,
            3.0,
            6.8,
            354.4,
            (50.0, 0.3),
            0.8,
            &[(22, 1, 0), (42, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.533, 0.5293),
            hz: 1434.0,
            q: 1.149,
            blow: (0.5346, 0.5491),
        },
        vibrato: (5.0, 35.0, 0.08),
        ..double(
            "hichiriki",
            (65, 81),
            2200.0,
            5.0,
            0.0,
            1538.0,
            (5.0, 0.0),
            0.8,
            &[(65, 1, 0)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 2.271,
            thick: 1.468,
            speed: (8.71, 7.973),
            skew: 0.1524,
        },
        ..flute(
            "flute",
            (60, 98),
            7.42,
            0.739,
            9.5,
            1371.0,
            0.05,
            &[(60, 1, 0), (74, 2, 12), (86, 3, 19), (91, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 1.934,
            thick: 0.5736,
            speed: (6.353, 6.658),
            skew: 0.2813,
        },
        ..flute(
            "piccolo",
            (74, 108),
            5.6,
            0.56,
            5.4,
            1709.0,
            0.05,
            &[(74, 1, 0), (86, 2, 12), (98, 3, 19), (103, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 2.369,
            thick: 1.699,
            speed: (7.906, 8.197),
            skew: 0.1598,
        },
        ..flute(
            "alto-flute",
            (55, 91),
            8.3,
            0.83,
            13.0,
            1710.0,
            0.06,
            &[(55, 1, 0), (69, 2, 12), (81, 3, 19), (86, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 3.535,
            thick: 0.4185,
            speed: (2.783, 2.524),
            skew: 0.171,
        },
        ..flute(
            "bass-flute",
            (48, 84),
            9.5,
            0.95,
            16.0,
            492.0,
            0.07,
            &[(48, 1, 0), (62, 2, 12), (74, 3, 19), (79, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 2.693,
            thick: 0.3623,
            speed: (4.488, 4.185),
            skew: 0.3059,
        },
        ..flute(
            "recorder",
            (65, 98),
            4.2,
            0.8,
            9.0,
            1629.0,
            0.03,
            &[(65, 1, 0), (79, 2, 12), (91, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 2.801,
            thick: 2.465,
            speed: (2.844, 3.073),
            skew: 0.1162,
        },
        vibrato: (4.6, 22.0, 0.16),
        ..flute(
            "shakuhachi",
            (62, 93),
            8.0,
            0.9,
            9.5,
            1425.0,
            0.12,
            &[(62, 1, 0), (74, 2, 12), (86, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 0.9181,
            thick: 2.026,
            speed: (3.538, 3.446),
            skew: 0.3566,
        },
        ..flute(
            "shinobue",
            (69, 98),
            7.0,
            0.7,
            6.0,
            1203.0,
            0.09,
            &[(69, 1, 0), (81, 2, 12), (93, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 4.713,
            thick: 0.4499,
            speed: (2.65, 3.355),
            skew: 0.2061,
        },
        shape: Shape::Pipe {
            wide: (0.0404, 0.706),
            shut: false,
        },
        vibrato: (5.0, 0.0, 0.0),
        reach: 0.0,
        many: true,
        ranks: &[(0, 0.0, 1.0), (12, 0.0, 0.7), (24, 0.0, 0.45)],
        ..flute("pipe-organ", (36, 96), 7.0, 0.9, 9.0, 2000.0, 0.02, &[])
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3011.0, 4368.0),
            open: (0.2484, 0.1926),
            wide: 13.5,
            ease: 0.03082,
            q: 107.0,
            lip: 0.8971,
        },
        ..brass(
            "trumpet",
            (54, 86),
            46,
            (2508.0, 3952.0, 0.13, 0.383, 6.98, 0.351),
            (8.126, 11.567),
            (1.865, 107.267),
            5.85,
            (0.296, 1.116),
            (61.0, 1.128, 1.188),
            1.208,
            1205.0,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3196.0, 7176.0),
            open: (0.1543, 0.2518),
            wide: 12.73,
            ease: 0.02693,
            q: 76.98,
            lip: 0.8976,
        },
        ..brass(
            "cornet",
            (54, 84),
            46,
            (2508.0, 3952.0, 0.13, 0.383, 6.98, 0.351),
            (8.084, 16.819),
            (1.921, 68.667),
            5.9,
            (0.874, 1.111),
            (60.0, 1.087, 1.236),
            1.669,
            1044.0,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (2113.0, 4786.0),
            open: (0.1838, 0.4573),
            wide: 7.017,
            ease: 0.0663,
            q: 49.76,
            lip: 0.8989,
        },
        ..brass(
            "flugelhorn",
            (52, 82),
            46,
            (2508.0, 3952.0, 0.13, 0.383, 6.98, 0.351),
            (8.249, 11.923),
            (1.918, 64.119),
            5.3,
            (0.920, 2.998),
            (76.0, 1.119, 0.615),
            0.4672,
            730.2,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3853.0, 10680.0),
            open: (0.3942, 0.7562),
            wide: 2.706,
            ease: 0.2239,
            q: 74.98,
            lip: 1.054,
        },
        ..brass(
            "piccolo-trumpet",
            (62, 91),
            58,
            (3000.0, 4700.0, 0.1, 0.3, 6.5, 0.45),
            (7.894, 5.696),
            (1.785, 58.769),
            5.6,
            (0.920, 4.353),
            (50.0, 0.242, 0.696),
            0.7199,
            481.1,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3051.0, 9094.0),
            open: (0.267, 1.341),
            wide: 8.825,
            ease: 0.08171,
            q: 38.28,
            lip: 0.9482,
        },
        ..brass(
            "alto-trombone",
            (45, 79),
            39,
            (1900.0, 3300.0, 0.18, 0.55, 9.0, 0.27),
            (11.217, 15.913),
            (2.825, 90.100),
            6.1,
            (0.331, 2.454),
            (89.0, 1.280, 0.895),
            1.311,
            406.8,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (841.3, 6687.0),
            open: (0.3307, 3.168),
            wide: 6.368,
            ease: 0.06045,
            q: 90.76,
            lip: 0.9858,
        },
        ..brass(
            "trombone",
            (40, 74),
            34,
            (1700.0, 3000.0, 0.22, 0.7, 11.0, 0.2),
            (13.550, 19.777),
            (3.455, 107.955),
            6.9,
            (0.215, 1.983),
            (108.0, 0.985, 0.905),
            1.263,
            554.8,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (1340.0, 3950.0),
            open: (1.273, 4.232),
            wide: 3.12,
            ease: 0.05364,
            q: 134.7,
            lip: 0.9686,
        },
        ..brass(
            "bass-trombone",
            (33, 67),
            34,
            (1500.0, 2700.0, 0.25, 0.8, 12.5, 0.17),
            (14.377, 17.254),
            (3.653, 111.898),
            7.15,
            (0.909, 2.804),
            (121.0, 1.554, 0.933),
            1.876,
            391.6,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (2683.0, 7173.0),
            open: (0.1751, 7.381),
            wide: 4.426,
            ease: 0.06878,
            q: 150.6,
            lip: 1.027,
        },
        ..brass(
            "horn",
            (41, 77),
            29,
            (1700.0, 3000.0, 0.15, 0.45, 7.5, 0.25),
            (9.724, 24.457),
            (2.362, 72.454),
            5.95,
            (0.920, 3.380),
            (155.0, 2.092, 0.811),
            0.7705,
            91.3,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (1565.0, 2395.0),
            open: (0.3088, 1.981),
            wide: 3.259,
            ease: 0.09981,
            q: 100.7,
            lip: 0.932,
        },
        ..brass(
            "wagner-tuba",
            (40, 74),
            34,
            (1700.0, 3000.0, 0.15, 0.45, 7.5, 0.25),
            (8.812, 25.818),
            (2.238, 54.219),
            6.0,
            (0.919, 4.367),
            (115.0, 1.435, 0.553),
            0.9649,
            169.3,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (781.2, 2865.0),
            open: (0.4151, 2.079),
            wide: 3.99,
            ease: 0.09371,
            q: 103.7,
            lip: 0.9729,
        },
        ..brass(
            "baritone-horn",
            (40, 74),
            34,
            (1700.0, 3000.0, 0.22, 0.7, 11.0, 0.2),
            (11.560, 15.974),
            (3.117, 60.886),
            6.5,
            (0.920, 3.499),
            (118.0, 1.477, 0.751),
            0.5169,
            206.4,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3170.0, 10660.0),
            open: (0.9212, 4.938),
            wide: 17.79,
            ease: 0.2471,
            q: 87.75,
            lip: 0.9928,
        },
        ..brass(
            "euphonium",
            (36, 72),
            34,
            (1500.0, 2800.0, 0.24, 0.75, 11.5, 0.18),
            (13.599, 22.717),
            (3.330, 99.698),
            7.4,
            (0.436, 3.747),
            (145.0, 1.130, 1.376),
            0.4941,
            142.5,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (717.4, 6414.0),
            open: (1.014, 20.38),
            wide: 6.006,
            ease: 0.01533,
            q: 219.0,
            lip: 0.9919,
        },
        ..brass(
            "tuba",
            (26, 60),
            22,
            (1100.0, 2200.0, 0.35, 1.1, 15.0, 0.11),
            (15.838, 36.572),
            (4.094, 73.982),
            9.2,
            (0.920, 6.204),
            (225.0, 1.363, 0.738),
            1.049,
            215.3,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (1013.0, 6573.0),
            open: (0.4187, 8.059),
            wide: 7.966,
            ease: 0.05335,
            q: 46.87,
            lip: 0.8164,
        },
        ..brass(
            "sousaphone",
            (26, 60),
            22,
            (1100.0, 2200.0, 0.35, 1.1, 15.0, 0.11),
            (17.335, 29.193),
            (4.469, 79.412),
            9.3,
            (0.920, 8.851),
            (330.0, 0.540, 0.895),
            0.4741,
            134.9,
        )
    },
    Make {
        mouth: Mouth::Tongue {
            blow: (526.8, 443.5),
            rest: 0.08247,
            thick: 0.348,
            deep: 6.443,
            q: 76.89,
            cell: 8.213,
            neck: 41.33,
        },
        ..tongue(
            "accordion",
            (41, 93),
            (200.0, 1500.0),
            0.35,
            0.3,
            15.0,
            100.0,
            (0.04, 0.0),
            9.0,
            &[(0, -6.0, 1.0), (0, 7.0, 0.9)],
        )
    },
    Make {
        mouth: Mouth::Tongue {
            blow: (497.6, 284.2),
            rest: 0.1018,
            thick: 0.2796,
            deep: 1.818,
            q: 43.0,
            cell: 5.071,
            neck: 127.4,
        },
        ..tongue(
            "bandoneon",
            (38, 93),
            (200.0, 1500.0),
            0.35,
            0.3,
            18.0,
            100.0,
            (0.06, 0.0),
            9.0,
            &[(0, 0.0, 1.0), (12, 0.0, 0.6)],
        )
    },
    Make {
        mouth: Mouth::Tongue {
            blow: (1511.0, 1428.0),
            rest: 0.2594,
            thick: 0.6248,
            deep: 0.4474,
            q: 70.95,
            cell: 1.152,
            neck: 131.2,
        },
        ..tongue(
            "harmonica",
            (60, 96),
            (200.0, 1400.0),
            0.28,
            0.22,
            2.0,
            400.0,
            (0.01, 0.0),
            6.0,
            &[(0, 0.0, 1.0)],
        )
    },
    Make {
        mouth: Mouth::Tongue {
            blow: (338.8, 374.6),
            rest: 0.1113,
            thick: 0.1542,
            deep: 1.848,
            q: 71.28,
            cell: 5.63,
            neck: 67.76,
        },
        ..tongue(
            "melodica",
            (53, 89),
            (200.0, 1500.0),
            0.3,
            0.25,
            8.0,
            200.0,
            (0.02, 0.0),
            6.0,
            &[(0, 0.0, 1.0)],
        )
    },
    Make {
        mouth: Mouth::Tongue {
            blow: (517.3, 512.9),
            rest: 0.09033,
            thick: 0.4076,
            deep: 2.965,
            q: 75.43,
            cell: 10.53,
            neck: 65.26,
        },
        ..tongue(
            "reed-organ",
            (36, 89),
            (150.0, 800.0),
            0.35,
            0.3,
            40.0,
            100.0,
            (0.09, 0.0),
            12.0,
            &[(0, 0.0, 1.0), (12, 1.5, 0.5)],
        )
    },
    Make {
        mouth: Mouth::Tongue {
            blow: (602.4, 803.6),
            rest: 0.06461,
            thick: 0.5145,
            deep: 0.3653,
            q: 107.8,
            cell: 62.41,
            neck: 8.668,
        },
        ..tongue(
            "sho",
            (69, 90),
            (150.0, 700.0),
            0.1,
            0.15,
            60.0,
            100.0,
            (0.0, 0.225),
            3.5,
            &[(0, 0.0, 1.0)],
        )
    },
];
