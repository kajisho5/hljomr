// 計算だけで鳴る Harmonica。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Harmonica",
    base: 72,
    keys: (60, 96),
    trim: -1.6,
    ..cycle(
        Cycle {
            source: Source::Tongue {
                gap: 0.12,
                box_hz: 2000.0,
            },
            vibrato: (5.2, 7.0, 1.2),
            scoop: -30.0,
            noise: Noise {
                gain: 0.05,
                hz: 3000.0,
                pulse: 0.4,
                chiff: 0.12,
                ms: 20.0,
            },
            bright: (2800.0, 5600.0),
            ..TONGUE
        },
        PLAIN,
    )
}
