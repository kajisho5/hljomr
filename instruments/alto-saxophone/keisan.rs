// 計算だけで鳴る Alto Saxophone。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Alto Saxophone",
    base: 63,
    keys: (49, 80),
    trim: 2.6,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.13,
                open: 1050.0,
            },
            ..CONE
        },
        PLAIN,
    )
}
