// EXP-DJM-001 · initial research parameters, not measured constants.
Setup {
    code: "DJM",
    midi: 52,
    gain: 0.176685,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.43,
        contact_ms: 0.56,
        sweep: 0.49,
        rattle: 0.24,
        ratios: &[1.0, 1.58, 2.12, 2.94, 4.35, 6.47, 8.28],
    },
}
