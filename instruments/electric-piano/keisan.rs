// 計算だけで鳴る Electric Piano。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Electric Piano",
    base: 60,
    keys: (28, 100),
    trim: 35.7,
    ..strike(
        Strike {
            shape: Shape::Bars(&[(1.0, 1.0, 1.0), (7.1, 0.16, 7.0), (18.4, 0.07, 16.0)]),
            fade: [0.55, 0.9, 0.5],
            touch: (2.2, 0.8),
            split: 0.0,
            damper: 28.0,
            pickup: 0.32,
            knock: Knock {
                gain: 0.03,
                hz: 900.0,
                ms: 7.0,
            },
            ..STRIKE
        },
        Body {
            direct: 1.0,
            peaks: &[],
            crowd: (300.0, 0.0, 0.1),
            tone: &[
                (50.0, -4.0),
                (200.0, 0.0),
                (2500.0, 2.0),
                (5000.0, -3.0),
                (9000.0, -18.0),
            ],
        },
    )
}
