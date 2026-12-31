// 計算だけで鳴る Frame Drum。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Frame Drum",
    base: 45,
    keys: (33, 60),
    trim: -7.1,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.6,
                load: 1.1,
                air: &[],
            },
            fade: [7.0, 16.0, 6.0],
            touch: (2.6, 1.1),
            glide: 0.7,
            knock: Knock {
                gain: 0.39,
                hz: 1000.0,
                ms: 8.0,
            },
            ..SKIN
        },
        STAND,
    )
}
