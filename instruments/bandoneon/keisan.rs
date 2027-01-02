// 計算だけで鳴る Bandoneon。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bandoneon",
    base: 62,
    keys: (38, 93),
    flat: 0.2,
    trim: -4.4,
    ..cycle(
        Cycle {
            source: Source::Tongue {
                gap: 0.16,
                box_hz: 1700.0,
            },
            ranks: &[(0.0, 0.9), (12.02, 0.6)],
            bright: (2600.0, 5200.0),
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
