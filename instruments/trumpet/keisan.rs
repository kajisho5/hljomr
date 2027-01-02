// 計算だけで鳴る Trumpet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Trumpet",
    base: 67,
    keys: (54, 86),
    trim: 2.7,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 1100.0,
                steep: 0.95,
                cup: 1050.0,
            },
            ..LIP
        },
        PLAIN,
    )
}
