// 計算だけで鳴る Flugelhorn。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Flugelhorn",
    base: 62,
    keys: (52, 82),
    trim: 1.9,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 750.0,
                steep: 0.35,
                cup: 700.0,
            },
            bright: (1300.0, 4200.0),
            ..LIP
        },
        PLAIN,
    )
}
