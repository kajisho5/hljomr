// 計算だけで鳴る Sho。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Sho",
    base: 76,
    keys: (69, 90),
    trim: 0.6,
    ..cycle(
        Cycle {
            source: Source::Tongue {
                gap: 0.08,
                box_hz: 2400.0,
            },
            bright: (3200.0, 6000.0),
            attack: (420.0, 220.0),
            release: 260.0,
            vibrato: (5.0, 0.0, 0.0),
            range: 10.0,
            ..TONGUE
        },
        PLAIN,
    )
}
