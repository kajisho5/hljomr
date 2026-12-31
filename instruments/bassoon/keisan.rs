// 計算だけで鳴る Bassoon。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bassoon",
    base: 50,
    keys: (34, 74),
    trim: 1.3,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.2,
                open: 480.0,
            },
            bright: (1100.0, 3200.0),
            vibrato: (5.0, 8.0, 0.5),
            attack: (55.0, 25.0),
            ..CONE
        },
        PLAIN,
    )
}
