// EXP-SNR-001 · initial research parameters, not measured constants.
Setup {
    code: "SNR",
    midi: 56,
    gain: 0.131386,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.24,
        contact_ms: 0.37,
        sweep: 0.22,
        rattle: 1.65,
        ratios: &[1.0, 1.55, 1.78, 2.31, 2.88, 4.33, 5.92, 8.19, 10.63],
    },
}
