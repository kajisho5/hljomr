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
    one_vent: false,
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
            gap: (0.4421, 0.3033),
            hz: 2374.0,
            q: 0.5713,
            blow: (0.5263, 0.642),
        },
        ..clarinet(
            "clarinet",
            (50, 91),
            2467.0,
            7.4,
            1010.0,
            (30.0, 0.1),
            3.0,
            &[(50, 1, 0), (69, 2, 19), (84, 3, 28), (91, 4, 34)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.147, 0.1546),
            hz: 3061.0,
            q: 0.4002,
            blow: (0.8249, 0.7553),
        },
        ..clarinet(
            "eb-clarinet",
            (55, 96),
            3200.0,
            6.6,
            2045.0,
            (26.0, 0.08),
            2.2,
            &[(55, 1, 0), (74, 2, 19), (89, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.1037, 0.2984),
            hz: 1010.0,
            q: 0.1831,
            blow: (0.5812, 0.4987),
        },
        ..clarinet(
            "bass-clarinet",
            (34, 77),
            1400.0,
            11.7,
            553.2,
            (70.0, 0.2),
            1.5,
            &[(34, 1, 0), (53, 2, 19), (68, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.8363, 0.5115),
            hz: 10100.0,
            q: 0.1324,
            blow: (0.8497, 0.9648),
        },
        ..clarinet(
            "contrabass-clarinet",
            (22, 60),
            900.0,
            14.5,
            293.2,
            (95.0, 0.3),
            1.5,
            &[(22, 1, 0), (41, 2, 19), (56, 3, 28)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2976, 0.4462),
            hz: 6009.0,
            q: 0.4496,
            blow: (0.6699, 0.5187),
        },
        ..sax(
            "soprano-saxophone",
            (56, 87),
            2700.0,
            4.7,
            31.0,
            1480.0,
            (45.0, 0.08),
            1.818,
            &[(56, 1, 0), (68, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.1467, 0.2407),
            hz: 14120.0,
            q: 0.2902,
            blow: (0.6978, 0.5974),
        },
        ..sax(
            "alto-saxophone",
            (49, 80),
            2031.0,
            6.0,
            31.0,
            657.4,
            (60.0, 0.15),
            2.29,
            &[(49, 1, 0), (62, 2, 12), (80, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.1339, 0.2406),
            hz: 1380.0,
            q: 0.3018,
            blow: (0.7074, 0.5215),
        },
        ..sax(
            "tenor-saxophone",
            (44, 75),
            1600.0,
            6.4,
            26.0,
            429.3,
            (75.0, 0.2),
            2.5,
            &[(44, 1, 0), (60, 2, 12)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.2935, 0.4132),
            hz: 1338.0,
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
            &[(36, 1, 0), (51, 2, 12)],
        )
    },
    Make {
        one_vent: true,
        mouth: Mouth::Reed {
            gap: (0.4273, 0.4248),
            hz: 1889.0,
            q: 0.3201,
            blow: (0.4201, 0.4539),
        },
        ..double(
            "oboe",
            (58, 91),
            3800.0,
            2.2,
            13.5,
            1012.0,
            (19.0, 0.06),
            2.2,
            &[(58, 1, 0), (74, 2, 12), (86, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.4458, 0.5845),
            hz: 1160.0,
            q: 0.4928,
            blow: (0.4101, 0.4504),
        },
        ..double(
            "oboe-damore",
            (56, 88),
            3400.0,
            2.3,
            12.5,
            766.7,
            (20.0, 0.06),
            2.457,
            &[(56, 1, 0), (72, 2, 12), (84, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.3045, 0.4632),
            hz: 1576.0,
            q: 0.4355,
            blow: (0.5589, 0.5841),
        },
        ..double(
            "english-horn",
            (52, 81),
            2900.0,
            2.5,
            11.5,
            939.7,
            (20.0, 0.07),
            0.8,
            &[(52, 1, 0), (68, 2, 12), (80, 3, 19)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (0.8407, 0.5199),
            hz: 879.0,
            q: 0.5429,
            blow: (0.441, 0.4832),
        },
        ..double(
            "bassoon",
            (34, 74),
            1700.0,
            2.4,
            7.3,
            429.3,
            (20.0, 0.1),
            0.8,
            &[(34, 1, 0), (54, 2, 12), (66, 3, 19), (72, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Reed {
            gap: (1.448, 1.941),
            hz: 900.4,
            q: 0.3493,
            blow: (1.126, 0.9817),
        },
        ..double(
            "contrabassoon",
            (22, 53),
            1000.0,
            3.0,
            6.8,
            375.9,
            (50.0, 0.3),
            0.8,
            &[(22, 1, 0), (47, 2, 12)],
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
            far: 2.105,
            thick: 1.967,
            speed: (8.169, 7.724),
            skew: 0.1694,
        },
        ..flute(
            "flute",
            (60, 98),
            7.42,
            0.739,
            9.5,
            1664.0,
            0.05,
            &[(60, 1, 0), (74, 2, 12), (86, 3, 19), (91, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 2.329,
            thick: 0.7238,
            speed: (7.215, 6.411),
            skew: 0.3378,
        },
        ..flute(
            "piccolo",
            (74, 108),
            5.6,
            0.56,
            5.4,
            943.9,
            0.05,
            &[(74, 1, 0), (86, 2, 12), (98, 3, 19), (103, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 1.78,
            thick: 1.816,
            speed: (10.38, 9.527),
            skew: 0.1743,
        },
        ..flute(
            "alto-flute",
            (55, 91),
            8.3,
            0.83,
            13.0,
            1677.0,
            0.06,
            &[(55, 1, 0), (69, 2, 12), (81, 3, 19), (86, 4, 24)],
        )
    },
    Make {
        mouth: Mouth::Jet {
            far: 1.776,
            thick: 3.209,
            speed: (9.502, 10.39),
            skew: 0.1936,
        },
        ..flute(
            "bass-flute",
            (48, 84),
            9.5,
            0.95,
            16.0,
            1263.0,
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
        start: (20.0, 20.0), // 弁が開くまで（10 % から 90 %）
        ..flute("pipe-organ", (36, 96), 7.0, 0.9, 9.0, 2000.0, 0.02, &[])
    },
    Make {
        mouth: Mouth::Lip {
            blow: (2386.0, 3556.0),
            open: (0.2514, 0.2071),
            wide: 15.86,
            ease: 0.02866,
            q: 136.2,
            lip: 0.9039,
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
            1.062,
            1021.0,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (2734.0, 7030.0),
            open: (0.1452, 0.2886),
            wide: 19.88,
            ease: 0.01738,
            q: 126.4,
            lip: 0.9044,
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
            1.572,
            1132.0,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (1565.0, 4689.0),
            open: (0.1676, 0.3656),
            wide: 10.53,
            ease: 0.0473,
            q: 85.01,
            lip: 0.9099,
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
            0.4108,
            796.9,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3351.0, 10130.0),
            open: (0.4738, 0.6928),
            wide: 2.645,
            ease: 0.1494,
            q: 90.13,
            lip: 1.037,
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
            0.7572,
            542.4,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (2763.0, 9681.0),
            open: (0.4551, 1.508),
            wide: 8.908,
            ease: 0.1191,
            q: 38.96,
            lip: 0.9827,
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
            2.275,
            764.4,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (889.3, 7627.0),
            open: (0.8518, 3.682),
            wide: 9.108,
            ease: 0.06045,
            q: 114.2,
            lip: 0.9757,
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
            2.259,
            1221.0,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (1377.0, 3642.0),
            open: (4.507, 7.551),
            wide: 4.183,
            ease: 0.05736,
            q: 128.5,
            lip: 1.049,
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
            4.229,
            845.9,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (2354.0, 9607.0),
            open: (0.4091, 11.17),
            wide: 2.814,
            ease: 0.08192,
            q: 161.6,
            lip: 1.04,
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
            0.721,
            155.4,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (883.4, 3324.0),
            open: (0.5404, 2.781),
            wide: 4.243,
            ease: 0.08065,
            q: 84.34,
            lip: 0.9854,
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
            2.455,
            251.3,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (985.4, 5517.0),
            open: (0.8001, 5.04),
            wide: 4.54,
            ease: 0.125,
            q: 79.55,
            lip: 1.119,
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
            1.139,
            680.6,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (3730.0, 9342.0),
            open: (0.9891, 11.81),
            wide: 4.396,
            ease: 0.09207,
            q: 107.5,
            lip: 1.057,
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
            0.5356,
            516.3,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (610.1, 8036.0),
            open: (2.085, 22.11),
            wide: 7.581,
            ease: 0.02643,
            q: 328.9,
            lip: 1.067,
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
            1.598,
            433.1,
        )
    },
    Make {
        mouth: Mouth::Lip {
            blow: (1179.0, 7027.0),
            open: (1.768, 9.175),
            wide: 7.313,
            ease: 0.0615,
            q: 56.28,
            lip: 1.025,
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
            1.023,
            219.3,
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
            blow: (626.2, 909.1),
            rest: 0.1035,
            thick: 0.6193,
            deep: 4.394,
            q: 146.3,
            cell: 11.97,
            neck: 43.94,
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
            blow: (1477.0, 1719.0),
            rest: 0.1393,
            thick: 0.5548,
            deep: 0.3825,
            q: 80.45,
            cell: 1.317,
            neck: 169.7,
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
            blow: (376.6, 414.4),
            rest: 0.146,
            thick: 0.2967,
            deep: 2.888,
            q: 123.5,
            cell: 10.1,
            neck: 45.76,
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
            blow: (984.6, 648.8),
            rest: 0.08314,
            thick: 1.193,
            deep: 2.045,
            q: 87.63,
            cell: 8.64,
            neck: 89.31,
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
