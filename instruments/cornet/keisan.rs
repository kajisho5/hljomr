// 計算だけで鳴る Cornet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Cornet",
    base: 65,
    keys: (54, 84),
    trim: 2.7,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 950.0,
                steep: 0.65,
                cup: 900.0,
            },
            bright: (2000.0, 7000.0),
            vibrato: (5.4, 9.0, 0.5),
            ..LIP
        },
        PLAIN,
    )
}
