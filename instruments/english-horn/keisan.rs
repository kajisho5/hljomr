// 計算だけで鳴る English Horn。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan English Horn",
    base: 65,
    keys: (52, 81),
    trim: 2.7,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.12,
                open: 950.0,
            },
            bright: (2000.0, 5000.0),
            vibrato: (5.1, 9.0, 0.7),
            range: 14.0,
            ..CONE
        },
        PLAIN,
    )
}
