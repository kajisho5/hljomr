// 計算だけで鳴る Alto Trombone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Alto Trombone",
    base: 60,
    keys: (45, 79),
    trim: 2.1,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 780.0,
                steep: 0.95,
                cup: 720.0,
            },
            bright: (1800.0, 7600.0),
            ..LIP
        },
        PLAIN,
    )
}
