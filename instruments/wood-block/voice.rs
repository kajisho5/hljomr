// EXP-WBL-001 · initial research parameters, not measured constants.
Setup {
    code: "WBL",
    midi: 74,
    gain: 0.212425,
    model: Model::Strike {
        material: Material::Wood,
        decay: 0.118,
        contact_ms: 0.33,
        sweep: 0.02,
        rattle: 0.22,
        ratios: &[1.0, 1.59, 2.78, 3.67, 5.42],
    },
}
