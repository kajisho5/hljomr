// 計算だけで鳴る Baritone Horn。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Baritone Horn",
    base: 52,
    keys: (40, 74),
    trim: 0.5,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 520.0,
                steep: 0.5,
                cup: 520.0,
            },
            bright: (1100.0, 4200.0),
            attack: (80.0, 35.0),
            ..LIP
        },
        PLAIN,
    )
}
