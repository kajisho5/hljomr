// 計算だけで鳴る Hichiriki。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Hichiriki",
    base: 72,
    keys: (65, 81),
    trim: 3.8,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.1,
                open: 2200.0,
            },
            bright: (3000.0, 7000.0),
            vibrato: (4.4, 22.0, 0.8),
            scoop: -120.0,
            drift: 9.0,
            attack: (90.0, 50.0),
            range: 10.0,
            ..CONE
        },
        PLAIN,
    )
}
