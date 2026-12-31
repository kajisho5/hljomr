// 計算だけで鳴る Tubular Bells。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tubular Bells",
    base: 65,
    keys: (60, 77),
    hall: 2.5,
    trim: 8.4,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (0.224, 0.06, 1.0),
                (0.617, 0.2, 1.0),
                (1.21, 0.35, 1.0),
                (2.0, 1.0, 1.0),
                (2.99, 0.9, 1.2),
                (4.17, 0.65, 1.4),
                (5.55, 0.42, 1.7),
                (7.13, 0.28, 2.0),
                (8.9, 0.18, 2.5),
            ]),
            fade: [0.35, 0.18, 0.05],
            touch: (0.5, 0.2),
            split: 1.5,
            damper: 3.0,
            knock: Knock {
                gain: 0.1,
                hz: 2500.0,
                ms: 5.0,
            },
            ..METAL
        },
        STAND,
    )
}
