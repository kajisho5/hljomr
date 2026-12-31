// EXP-TBA-001 · initial research parameters, not measured constants.
Setup {
    code: "TBA",
    midi: 57,
    gain: 0.16749,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.53,
        contact_ms: 0.44,
        sweep: 0.19,
        rattle: 0.11,
        ratios: &[1.0, 2.012, 3.04, 4.017, 5.08, 6.41, 8.38],
    },
}
