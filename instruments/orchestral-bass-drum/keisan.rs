// 計算だけで鳴る Orchestral Bass Drum。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Orchestral Bass Drum",
    base: 31,
    keys: (24, 48),
    hall: 2.0,
    trim: -7.7,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.4,
                load: 1.2,
                air: &[(1.35, 0.6, 1.0)],
            },
            fade: [3.4, 18.0, 14.0],
            touch: (9.0, 5.0),
            glide: 1.0,
            knock: Knock {
                gain: 0.26,
                hz: 300.0,
                ms: 20.0,
            },
            ..SKIN
        },
        STAND,
    )
}
