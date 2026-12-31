// 計算だけで鳴る Piccolo。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Piccolo",
    base: 86,
    keys: (74, 108),
    trim: 3.8,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 0.9,
                skew: 0.3,
                open: 6000.0,
            },
            noise: Noise {
                gain: 0.07,
                hz: 5000.0,
                pulse: 0.3,
                chiff: 0.18,
                ms: 22.0,
            },
            ..JET
        },
        PLAIN,
    )
}
