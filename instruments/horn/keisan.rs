// 計算だけで鳴る French Horn。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan French Horn",
    base: 58,
    keys: (41, 77),
    hall: 2.0,
    trim: 1.0,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 480.0,
                steep: 0.8,
                cup: 520.0,
            },
            bright: (700.0, 3200.0),
            attack: (90.0, 40.0),
            scoop: -28.0,
            ..LIP
        },
        Body {
            direct: 0.8,
            peaks: &[],
            crowd: (250.0, 0.02, 0.12),
            tone: &[
                (60.0, 0.0),
                (600.0, 1.0),
                (1200.0, -1.0),
                (2500.0, -9.0),
                (6000.0, -22.0),
                (12000.0, -38.0),
            ],
        },
    )
}
