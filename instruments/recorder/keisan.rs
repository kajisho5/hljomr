// 計算だけで鳴る Recorder。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Recorder",
    base: 77,
    keys: (65, 98),
    trim: 3.5,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 0.85,
                skew: 0.12,
                open: 3500.0,
            },
            noise: Noise {
                gain: 0.035,
                hz: 3500.0,
                pulse: 0.3,
                chiff: 0.3,
                ms: 18.0,
            },
            vibrato: (5.0, 3.0, 0.2),
            attack: (40.0, 22.0),
            range: 8.0,
            ..JET
        },
        PLAIN,
    )
}
