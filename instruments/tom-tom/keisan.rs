// 計算だけで鳴る Tom-tom。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tom-tom",
    base: 50,
    keys: (38, 65),
    trim: -7.8,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.25,
                load: 0.6,
                air: &[(1.5, 0.4, 1.1)],
            },
            fade: [11.0, 24.0, 7.0],
            touch: (1.7, 0.7),
            glide: 1.8,
            knock: Knock {
                gain: 0.52,
                hz: 2200.0,
                ms: 5.0,
            },
            ..SKIN
        },
        STAND,
    )
}
