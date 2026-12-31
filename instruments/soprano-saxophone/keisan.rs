// 計算だけで鳴る Soprano Saxophone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Soprano Saxophone",
    base: 70,
    keys: (56, 87),
    trim: 2.9,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.095,
                open: 1500.0,
            },
            bright: (1900.0, 5600.0),
            ..CONE
        },
        PLAIN,
    )
}
