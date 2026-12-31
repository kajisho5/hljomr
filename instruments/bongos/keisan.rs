// 計算だけで鳴る Bongos。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bongos",
    base: 68,
    keys: (56, 80),
    trim: -8.4,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.5,
                load: 0.3,
                air: &[],
            },
            fade: [20.0, 14.0, 4.0],
            touch: (1.1, 0.4),
            glide: 0.4,
            knock: Knock {
                gain: 0.65,
                hz: 2000.0,
                ms: 5.0,
            },
            ..SKIN
        },
        STAND,
    )
}
