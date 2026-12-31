// 計算だけで鳴る Steelpan。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Steelpan",
    base: 67,
    keys: (55, 90),
    trim: 8.9,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (2.005, 0.8, 1.2),
                (3.01, 0.4, 1.6),
                (4.05, 0.3, 2.0),
                (5.1, 0.16, 2.6),
                (6.3, 0.12, 3.0),
                (8.2, 0.08, 4.0),
            ]),
            fade: [3.2, 1.2, 0.3],
            touch: (1.6, 0.6),
            split: 5.0,
            glide: 0.15,
            knock: Knock {
                gain: 0.06,
                hz: 1800.0,
                ms: 6.0,
            },
            ..METAL
        },
        STAND,
    )
}
