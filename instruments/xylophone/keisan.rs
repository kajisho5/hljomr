// 計算だけで鳴る Xylophone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Xylophone",
    base: 77,
    keys: (65, 108),
    hall: 3.0,
    trim: 9.5,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (3.0, 0.6, 1.6),
                (6.1, 0.35, 2.5),
                (10.2, 0.2, 4.0),
            ]),
            fade: [7.0, 3.0, 1.0],
            touch: (0.8, 0.3),
            knock: Knock {
                gain: 0.25,
                hz: 2500.0,
                ms: 5.0,
            },
            ..STRIKE
        },
        STAND,
    )
}
