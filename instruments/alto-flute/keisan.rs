// 計算だけで鳴る Alto Flute。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Alto Flute",
    base: 67,
    keys: (55, 91),
    trim: 2.2,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 1.1,
                skew: 0.4,
                open: 2100.0,
            },
            noise: Noise {
                gain: 0.12,
                hz: 2300.0,
                pulse: 0.3,
                chiff: 0.25,
                ms: 45.0,
            },
            ..JET
        },
        PLAIN,
    )
}
