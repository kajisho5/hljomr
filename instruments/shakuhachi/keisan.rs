// 計算だけで鳴る Shakuhachi。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Shakuhachi",
    base: 69,
    keys: (62, 93),
    trim: 1.9,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 1.15,
                skew: 0.5,
                open: 2600.0,
            },
            noise: Noise {
                gain: 0.2,
                hz: 2600.0,
                pulse: 0.5,
                chiff: 0.45,
                ms: 60.0,
            },
            vibrato: (4.6, 16.0, 1.4),
            scoop: -55.0,
            drift: 8.0,
            attack: (110.0, 45.0),
            ..JET
        },
        PLAIN,
    )
}
