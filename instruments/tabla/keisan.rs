// 計算だけで鳴る Tabla。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tabla",
    base: 62,
    keys: (45, 74),
    trim: 5.7,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 0.8, 1.0),
                (2.0, 1.0, 1.0),
                (3.01, 0.75, 1.1),
                (4.02, 0.5, 1.3),
                (5.05, 0.3, 1.6),
                (6.2, 0.12, 2.0),
            ]),
            fade: [7.0, 3.0, 0.8],
            touch: (0.8, 0.3),
            glide: 0.3,
            split: 2.0,
            knock: Knock {
                gain: 0.78,
                hz: 1600.0,
                ms: 6.0,
            },
            ..SKIN
        },
        STAND,
    )
}
