// 計算だけで鳴る Talking Drum。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Talking Drum",
    base: 53,
    keys: (41, 69),
    trim: -8.2,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.3,
                load: 0.3,
                air: &[(1.5, 0.4, 1.2)],
            },
            fade: [14.0, 16.0, 5.0],
            touch: (1.4, 0.6),
            glide: 3.5,
            knock: Knock {
                gain: 0.52,
                hz: 1500.0,
                ms: 6.0,
            },
            ..SKIN
        },
        STAND,
    )
}
