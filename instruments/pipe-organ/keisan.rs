// 計算だけで鳴る Pipe Organ。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Pipe Organ",
    base: 60,
    keys: (36, 96),
    flat: 0.9,
    hall: 2.5,
    trim: -8.8,
    ..cycle(
        Cycle {
            source: Source::Jet {
                push: 0.95,
                skew: 0.25,
                open: 3500.0,
            },
            noise: Noise {
                gain: 0.012,
                hz: 3000.0,
                pulse: 0.2,
                chiff: 0.12,
                ms: 25.0,
            },
            ranks: &[
                (0.0, 1.0),
                (12.02, 0.6),
                (18.99, 0.28),
                (24.03, 0.32),
                (-12.0, 0.35),
            ],
            vibrato: (5.0, 0.0, 0.0),
            drift: 0.8,
            scoop: -5.0,
            attack: (45.0, 35.0),
            release: 90.0,
            range: 6.0,
            ..JET
        },
        PLAIN,
    )
}
