// EXP-CEL-001 · initial research parameters, not measured constants.
Setup {
    code: "CEL",
    midi: 72,
    gain: 0.171738,
    model: Model::Strike {
        material: Material::Metal,
        decay: 1.06,
        contact_ms: 0.38,
        sweep: 0.0,
        rattle: 0.0,
        ratios: &[1.0, 2.96, 5.82, 10.24, 16.3],
    },
}
