// 計算だけで鳴る Djembe。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Djembe",
    base: 52,
    keys: (40, 67),
    trim: -10.2,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.55,
                load: 0.4,
                air: &[(0.45, 0.7, 1.2)],
            },
            fade: [16.0, 14.0, 4.0],
            touch: (1.5, 0.5),
            glide: 0.6,
            knock: Knock {
                gain: 0.91,
                hz: 1800.0,
                ms: 6.0,
            },
            ..SKIN
        },
        STAND,
    )
}
