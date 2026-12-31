// 計算だけで鳴る Snare Drum。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Snare Drum",
    base: 55,
    keys: (43, 67),
    trim: -10.7,
    ..strike(
        Strike {
            shape: Shape::Skin {
                spot: 0.3,
                load: 0.4,
                air: &[(1.62, 0.5, 1.2)],
            },
            fade: [26.0, 24.0, 5.0],
            touch: (0.9, 0.35),
            glide: 1.0,
            wires: (0.9, 3000.0, 95.0),
            knock: Knock {
                gain: 0.91,
                hz: 3000.0,
                ms: 5.0,
            },
            ..SKIN
        },
        STAND,
    )
}
