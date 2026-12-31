// 計算だけで鳴る Piccolo Trumpet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Piccolo Trumpet",
    base: 77,
    keys: (62, 91),
    trim: 3.4,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 1500.0,
                steep: 0.85,
                cup: 1400.0,
            },
            bright: (3000.0, 10000.0),
            ..LIP
        },
        PLAIN,
    )
}
