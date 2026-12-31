// 計算だけで鳴る Hi-hat。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Hi-hat",
    base: 72,
    keys: (60, 84),
    trim: 1.3,
    ..strike(
        Strike {
            shape: Shape::Plate {
                from: 320.0,
                count: 560,
                to: 16000.0,
                tone: &[
                    (320.0, -20.0),
                    (1500.0, -10.0),
                    (4000.0, -2.0),
                    (8000.0, 0.0),
                    (14000.0, -3.0),
                ],
            },
            fade: [3.3, 0.7, 0.039],
            bloom: (0.5, 15.0),
            closed: 72,
            damper: 0.0,
            ..PLATE
        },
        Body {
            direct: 0.9,
            peaks: &[],
            crowd: (500.0, 0.01, 0.2),
            tone: &[(60.0, 0.0), (16000.0, 0.0)],
        },
    )
}
