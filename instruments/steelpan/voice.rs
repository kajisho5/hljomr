// EXP-STP-001 · initial research parameters, not measured constants.
Setup {
    code: "STP",
    midi: 64,
    gain: 0.164579,
    model: Model::Strike {
        material: Material::Metal,
        decay: 0.67,
        contact_ms: 0.48,
        sweep: 0.012,
        rattle: 0.0,
        ratios: &[1.0, 2.012, 3.01, 4.13, 5.678, 7.928, 11.45],
    },
}
