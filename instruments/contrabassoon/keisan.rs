// 計算だけで鳴る Contrabassoon。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Contrabassoon",
    base: 38,
    keys: (22, 53),
    trim: -0.1,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.36,
                open: 300.0,
            },
            bright: (900.0, 2400.0),
            vibrato: (4.6, 5.0, 0.3),
            attack: (80.0, 40.0),
            ..CONE
        },
        PLAIN,
    )
}
