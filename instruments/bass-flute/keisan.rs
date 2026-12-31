// 計算だけで鳴る Bass Flute。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bass Flute",
    base: 60,
    keys: (48, 84),
    trim: 0.3,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 1.2,
                skew: 0.45,
                open: 1500.0,
            },
            noise: Noise {
                gain: 0.16,
                hz: 1800.0,
                pulse: 0.3,
                chiff: 0.3,
                ms: 55.0,
            },
            attack: (100.0, 50.0),
            ..JET
        },
        PLAIN,
    )
}
