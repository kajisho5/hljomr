// 計算だけで鳴る Tsuzumi。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tsuzumi",
    base: 63,
    keys: (53, 74),
    trim: -4.9,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.15,
                load: 0.3,
                air: &[(2.05, 0.5, 1.2)],
            },
            fade: [14.0, 12.0, 4.0],
            touch: (1.2, 0.5),
            glide: -2.5,
            knock: Knock {
                gain: 0.91,
                hz: 1500.0,
                ms: 7.0,
            },
            ..SKIN
        },
        STAND,
    )
}
