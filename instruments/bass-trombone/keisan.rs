// 計算だけで鳴る Bass Trombone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bass Trombone",
    base: 46,
    keys: (33, 67),
    trim: 0.6,
    ..cycle(
        Cycle {
            source: Source::Lip {
                bell: 520.0,
                steep: 0.95,
                cup: 480.0,
            },
            bright: (1300.0, 6000.0),
            attack: (95.0, 40.0),
            ..LIP
        },
        PLAIN,
    )
}
