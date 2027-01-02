// 計算だけで鳴る Shinobue。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Shinobue",
    base: 81,
    keys: (69, 98),
    trim: 3.3,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 1.25,
                skew: 0.3,
                open: 4500.0,
            },
            noise: Noise {
                gain: 0.13,
                hz: 4200.0,
                pulse: 0.4,
                chiff: 0.35,
                ms: 28.0,
            },
            vibrato: (5.2, 10.0, 0.8),
            scoop: -25.0,
            ..JET
        },
        PLAIN,
    )
}
