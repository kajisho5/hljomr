// 計算だけで鳴る Rototom。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Rototom",
    base: 57,
    keys: (45, 77),
    trim: -7.0,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.3,
                load: 0.15,
                air: &[],
            },
            fade: [8.0, 14.0, 5.0],
            touch: (1.3, 0.5),
            glide: 1.0,
            knock: Knock {
                gain: 0.39,
                hz: 2500.0,
                ms: 5.0,
            },
            ..SKIN
        },
        STAND,
    )
}
