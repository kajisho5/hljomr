// 計算だけで鳴る Taiko。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Taiko",
    base: 38,
    keys: (26, 53),
    trim: -8.5,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.2,
                load: 0.8,
                air: &[(1.4, 0.6, 1.2)],
            },
            fade: [8.0, 26.0, 10.0],
            touch: (3.0, 1.4),
            glide: 1.8,
            knock: Knock {
                gain: 0.78,
                hz: 900.0,
                ms: 12.0,
            },
            ..SKIN
        },
        STAND,
    )
}
