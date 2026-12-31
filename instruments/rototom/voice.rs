// EXP-RTM-001 · initial research parameters, not measured constants.
Setup {
    code: "RTM",
    midi: 55,
    gain: 0.152925,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.38,
        contact_ms: 0.52,
        sweep: 0.36,
        rattle: 0.057,
        ratios: &[1.0, 1.59, 2.14, 2.295, 2.654, 3.155, 3.5],
    },
}
