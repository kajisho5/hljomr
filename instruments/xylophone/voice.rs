// EXP-XYL-001 · initial research parameters, not measured constants.
Setup {
    code: "XYL",
    midi: 72,
    gain: 0.269198,
    model: Model::Strike {
        material: Material::Wood,
        decay: 0.228,
        contact_ms: 0.28,
        sweep: 0.0,
        rattle: 0.13,
        ratios: &[1.0, 3.01, 6.32, 9.2, 13.5],
    },
}
