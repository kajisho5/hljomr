// 計算だけで鳴る Bass Drum。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bass Drum",
    base: 33,
    keys: (24, 48),
    trim: -8.9,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.08,
                load: 0.8,
                air: &[(1.55, 0.5, 1.3)],
            },
            fade: [17.0, 45.0, 20.0],
            touch: (3.2, 1.6),
            glide: 5.0,
            knock: Knock {
                gain: 0.91,
                hz: 2600.0,
                ms: 5.0,
            },
            ..SKIN
        },
        STAND,
    )
}
