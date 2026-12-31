// EXP-TZM-001 · initial research parameters, not measured constants.
Setup {
    code: "TZM",
    midi: 63,
    gain: 0.197868,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.28,
        contact_ms: 0.65,
        sweep: -0.27,
        rattle: 0.08,
        ratios: &[1.0, 1.57, 2.03, 2.63, 3.29, 4.03],
    },
}
