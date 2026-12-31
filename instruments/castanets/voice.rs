// EXP-CST-001 · initial research parameters, not measured constants.
Setup {
    code: "CST",
    midi: 78,
    gain: 0.212583,
    model: Model::Strike {
        material: Material::Wood,
        decay: 0.046,
        contact_ms: 0.14,
        sweep: 0.035,
        rattle: 0.75,
        ratios: &[1.0, 1.37, 2.11, 2.91, 4.14, 6.25, 8.6],
    },
}
