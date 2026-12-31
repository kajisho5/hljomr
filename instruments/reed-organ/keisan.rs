// 計算だけで鳴る Reed Organ。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Reed Organ",
    base: 60,
    keys: (36, 89),
    flat: 0.8,
    trim: -4.5,
    ..cycle(
        Cycle {
            source: Source::Tongue {
                gap: 0.2,
                box_hz: 900.0,
            },
            ranks: &[(0.0, 0.9), (12.03, 0.35)],
            bright: (1800.0, 3200.0),
            attack: (90.0, 60.0),
            release: 80.0,
            ..TONGUE
        },
        Body {
            direct: 0.5,
            peaks: &[(260.0, 5.0, -4.0), (520.0, 6.0, -2.0)],
            crowd: (700.0, 0.015, 0.07),
            tone: &[
                (80.0, -4.0),
                (400.0, 0.0),
                (2500.0, 1.0),
                (5000.0, -6.0),
                (12000.0, -24.0),
            ],
        },
    )
}
