// 計算だけで鳴る Melodica。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Melodica",
    base: 67,
    keys: (53, 89),
    trim: -1.7,
    ..cycle(
        Cycle {
            source: Source::Tongue {
                gap: 0.15,
                box_hz: 1500.0,
            },
            vibrato: (5.0, 3.0, 0.5),
            noise: Noise {
                gain: 0.025,
                hz: 2500.0,
                pulse: 0.3,
                chiff: 0.08,
                ms: 18.0,
            },
            ..TONGUE
        },
        PLAIN,
    )
}
