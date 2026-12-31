// 計算だけで鳴る Tenor Saxophone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tenor Saxophone",
    base: 58,
    keys: (44, 75),
    trim: 1.7,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.17,
                open: 800.0,
            },
            bright: (1300.0, 4500.0),
            noise: Noise {
                gain: 0.05,
                hz: 3000.0,
                pulse: 0.7,
                chiff: 0.16,
                ms: 24.0,
            },
            ..CONE
        },
        PLAIN,
    )
}
