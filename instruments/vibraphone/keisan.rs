// 計算だけで鳴る Vibraphone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Vibraphone",
    base: 65,
    keys: (53, 89),
    hall: 3.0,
    trim: 1.2,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (3.98, 0.35, 3.0),
                (10.7, 0.14, 8.0),
                (20.0, 0.05, 14.0),
            ]),
            fade: [0.6, 0.25, 0.1],
            touch: (1.6, 0.7),
            damper: 14.0,
            tremolo: (5.2, 0.35),
            knock: Knock {
                gain: 0.05,
                hz: 1500.0,
                ms: 6.0,
            },
            ..STRIKE
        },
        STAND,
    )
}
