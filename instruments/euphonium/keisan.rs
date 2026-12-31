// 計算だけで鳴る Euphonium。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Euphonium",
    base: 50,
    keys: (36, 72),
    trim: 0.7,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 420.0,
                steep: 0.35,
                cup: 450.0,
            },
            bright: (900.0, 3300.0),
            attack: (85.0, 38.0),
            vibrato: (5.2, 9.0, 0.5),
            ..LIP
        },
        PLAIN,
    )
}
