// EXP-FRD-001 · initial research parameters, not measured constants.
Setup {
    code: "FRD",
    midi: 50,
    gain: 0.138609,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.68,
        contact_ms: 0.73,
        sweep: 0.072,
        rattle: 0.13,
        ratios: &[1.0, 1.57, 1.605, 2.132, 2.27, 2.67, 3.155],
    },
}
