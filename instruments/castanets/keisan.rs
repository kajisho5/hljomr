// 計算だけで鳴る Castanets。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Castanets",
    base: 86,
    keys: (74, 98),
    trim: -1.7,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (1.31, 0.7, 1.0),
                (1.92, 0.6, 1.3),
                (2.7, 0.5, 1.4),
                (3.9, 0.35, 1.8),
            ]),
            fade: [70.0, 12.0, 3.0],
            touch: (0.3, 0.12),
            knock: Knock {
                gain: 0.5,
                hz: 3500.0,
                ms: 4.0,
            },
            ..STRIKE
        },
        STAND,
    )
}
