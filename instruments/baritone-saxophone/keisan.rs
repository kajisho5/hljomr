// 計算だけで鳴る Baritone Saxophone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Baritone Saxophone",
    base: 50,
    keys: (36, 68),
    trim: 1.0,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.24,
                open: 560.0,
            },
            bright: (1100.0, 3900.0),
            noise: Noise {
                gain: 0.045,
                hz: 2600.0,
                pulse: 0.7,
                chiff: 0.14,
                ms: 26.0,
            },
            ..CONE
        },
        PLAIN,
    )
}
