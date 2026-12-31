// EXP-MRB-001 · initial research parameters, not measured constants.
Setup {
    code: "MRB",
    midi: 57,
    gain: 0.220388,
    model: Model::Strike {
        material: Material::Wood,
        decay: 0.79,
        contact_ms: 1.54,
        sweep: 0.0,
        rattle: 0.06,
        ratios: &[1.0, 4.0, 9.97, 15.92, 23.4],
    },
}
