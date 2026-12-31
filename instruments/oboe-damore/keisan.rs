// 計算だけで鳴る Oboe d'Amore。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Oboe d'Amore",
    base: 69,
    keys: (56, 88),
    trim: 3.0,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.1,
                open: 1100.0,
            },
            bright: (2300.0, 5600.0),
            vibrato: (5.2, 9.0, 0.7),
            range: 14.0,
            ..CONE
        },
        PLAIN,
    )
}
