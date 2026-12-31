// 計算だけで鳴る Acoustic Guitar。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Acoustic Guitar",
    base: 52,
    keys: (40, 86),
    trim: 7.7,
    ..pluck(
        STEEL,
        Body {
            direct: 0.3,
            ..GUITAR
        },
    )
}
