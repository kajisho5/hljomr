// 計算だけで鳴る Marimba。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Marimba",
    base: 57,
    keys: (36, 96),
    hall: 3.0,
    trim: 0.3,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (3.93, 0.3, 2.4),
                (9.24, 0.14, 5.0),
                (16.3, 0.06, 9.0),
            ]),
            fade: [3.6, 2.0, 1.0],
            touch: (2.8, 1.1),
            knock: Knock {
                gain: 0.12,
                hz: 900.0,
                ms: 9.0,
            },
            ..STRIKE
        },
        STAND,
    )
}
