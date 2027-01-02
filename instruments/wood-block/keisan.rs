// 計算だけで鳴る Wood Block。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Wood Block",
    base: 79,
    keys: (67, 91),
    trim: 1.5,
    ..strike(
        Strike {
            shape: Shape::Bars(&[
                (1.0, 1.0, 1.0),
                (1.52, 0.5, 1.3),
                (2.61, 0.45, 1.5),
                (3.7, 0.25, 2.0),
                (5.4, 0.2, 2.4),
            ]),
            fade: [32.0, 8.0, 2.0],
            touch: (0.6, 0.25),
            knock: Knock {
                gain: 0.25,
                hz: 2200.0,
                ms: 4.0,
            },
            ..STRIKE
        },
        STAND,
    )
}
