// 計算だけで鳴る Accordion。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Accordion",
    base: 65,
    keys: (41, 93),
    flat: 0.3,
    trim: -5.1,
    ..cycle(
        Cycle {
            source: Source::Tongue {
                gap: 0.18,
                box_hz: 1300.0,
            },
            ranks: &[(0.0, 0.9), (0.13, 0.8), (-12.0, 0.5)],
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
