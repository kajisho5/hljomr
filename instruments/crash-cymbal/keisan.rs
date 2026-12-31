// 計算だけで鳴る Crash Cymbal。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Crash Cymbal",
    base: 60,
    keys: (48, 72),
    trim: 5.2,
    ..strike(
        PLATE,
        Body {
            direct: 0.9,
            peaks: &[],
            crowd: (500.0, 0.01, 0.2),
            tone: &[(60.0, 0.0), (16000.0, 0.0)],
        },
    )
}
