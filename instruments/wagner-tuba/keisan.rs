// 計算だけで鳴る Wagner Tuba。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Wagner Tuba",
    base: 55,
    keys: (40, 74),
    trim: 0.9,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 400.0,
                steep: 0.5,
                cup: 480.0,
            },
            bright: (800.0, 3300.0),
            attack: (90.0, 40.0),
            ..LIP
        },
        Body {
            direct: 0.85,
            peaks: &[],
            crowd: (250.0, 0.02, 0.12),
            tone: &[
                (60.0, 0.0),
                (700.0, 1.0),
                (1500.0, -3.0),
                (4000.0, -16.0),
                (12000.0, -36.0),
            ],
        },
    )
}
