// 計算だけで鳴る Floor Tom。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Floor Tom",
    base: 43,
    keys: (33, 55),
    trim: -8.4,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.25,
                load: 0.7,
                air: &[(1.45, 0.5, 1.1)],
            },
            fade: [9.0, 24.0, 8.0],
            touch: (2.0, 0.9),
            glide: 1.6,
            knock: Knock {
                gain: 0.52,
                hz: 1800.0,
                ms: 6.0,
            },
            ..SKIN
        },
        STAND,
    )
}
