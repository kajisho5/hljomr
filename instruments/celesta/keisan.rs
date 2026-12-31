// 計算だけで鳴る Celesta。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Celesta",
    base: 72,
    keys: (60, 108),
    hall: 2.0,
    trim: 4.5,
    ..strike(
        Strike {
            touch: (0.9, 0.4),
            fade: [1.8, 0.5, 0.1],
            damper: 22.0,
            knock: Knock {
                gain: 0.04,
                hz: 1500.0,
                ms: 8.0,
            },
            ..METAL
        },
        STAND,
    )
}
