// 計算だけで鳴る Handpan。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Handpan",
    base: 57,
    keys: (45, 81),
    trim: 5.9,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (2.003, 0.65, 1.1),
                (3.0, 0.4, 1.3),
                (4.1, 0.12, 2.5),
                (5.3, 0.08, 3.0),
                (7.1, 0.05, 4.0),
            ]),
            fade: [1.5, 0.9, 0.4],
            touch: (2.6, 1.2),
            split: 1.2,
            knock: Knock {
                gain: 0.07,
                hz: 500.0,
                ms: 9.0,
            },
            ..METAL
        },
        STAND,
    )
}
