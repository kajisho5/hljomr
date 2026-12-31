// 計算だけで鳴る Trombone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Trombone",
    base: 55,
    keys: (40, 74),
    hall: 2.0,
    trim: 1.5,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 650.0,
                steep: 1.0,
                cup: 600.0,
            },
            bright: (1500.0, 7000.0),
            attack: (85.0, 35.0),
            ..LIP
        },
        PLAIN,
    )
}
