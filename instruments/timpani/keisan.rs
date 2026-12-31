// 計算だけで鳴る Timpani。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Timpani",
    base: 45,
    keys: (36, 60),
    hall: 3.0,
    trim: 0.3,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (1.504, 0.85, 0.7),
                (1.983, 0.6, 0.8),
                (2.44, 0.42, 0.9),
                (2.89, 0.28, 1.0),
                (3.35, 0.16, 1.2),
                (0.84, 0.35, 6.0),
                (1.71, 0.3, 5.0),
                (2.6, 0.15, 5.0),
            ]),
            fade: [1.7, 3.5, 4.0],
            touch: (6.0, 2.6),
            glide: 0.25,
            split: 3.0,
            knock: Knock {
                gain: 0.31,
                hz: 350.0,
                ms: 14.0,
            },
            ..SKIN
        },
        STAND,
    )
}
