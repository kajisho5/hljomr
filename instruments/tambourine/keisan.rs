// 計算だけで鳴る Tambourine。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tambourine",
    base: 62,
    keys: (50, 74),
    trim: -10.2,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.6,
                load: 0.6,
                air: &[],
            },
            fade: [28.0, 20.0, 5.0],
            touch: (1.2, 0.5),
            wires: (1.6, 7000.0, 130.0),
            knock: Knock {
                gain: 0.52,
                hz: 2500.0,
                ms: 5.0,
            },
            ..SKIN
        },
        STAND,
    )
}
