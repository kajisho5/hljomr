// 計算だけで鳴る Conga。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Conga",
    base: 55,
    keys: (43, 67),
    trim: -7.1,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.5,
                load: 0.5,
                air: &[(0.52, 0.35, 1.6)],
            },
            fade: [12.0, 14.0, 5.0],
            touch: (1.9, 0.8),
            glide: 0.5,
            knock: Knock {
                gain: 0.52,
                hz: 1200.0,
                ms: 7.0,
            },
            ..SKIN
        },
        STAND,
    )
}
