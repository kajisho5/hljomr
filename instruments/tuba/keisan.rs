// 計算だけで鳴る Tuba。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tuba",
    base: 38,
    keys: (26, 60),
    trim: -0.7,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 260.0,
                steep: 0.3,
                cup: 300.0,
            },
            bright: (600.0, 2300.0),
            attack: (100.0, 45.0),
            ..LIP
        },
        PLAIN,
    )
}
