// EXP-TMP-001 · initial research parameters, not measured constants.
Setup {
    code: "TMP",
    midi: 41,
    gain: 0.114984,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 1.75,
        contact_ms: 1.67,
        sweep: 0.035,
        rattle: 0.012,
        ratios: &[1.0, 1.497, 1.994, 2.439, 2.918, 3.56, 4.2, 5.32],
    },
}
