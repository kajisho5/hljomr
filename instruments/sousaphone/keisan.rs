// 計算だけで鳴る Sousaphone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Sousaphone",
    base: 38,
    keys: (26, 60),
    trim: -0.8,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 230.0,
                steep: 0.4,
                cup: 300.0,
            },
            bright: (700.0, 2900.0),
            attack: (95.0, 42.0),
            ..LIP
        },
        PLAIN,
    )
}
