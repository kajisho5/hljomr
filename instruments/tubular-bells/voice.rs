// EXP-TBL-001 · initial research parameters, not measured constants.
Setup {
    code: "TBL",
    midi: 60,
    gain: 0.104531,
    model: Model::Strike {
        material: Material::Metal,
        decay: 1.94,
        contact_ms: 0.182,
        sweep: 0.0,
        rattle: 0.0,
        ratios: &[1.0, 1.518, 2.013, 2.492, 3.49, 4.55, 5.92, 7.31, 10.69],
    },
}
