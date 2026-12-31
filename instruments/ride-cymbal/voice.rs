// EXP-RDC-001 · initial research parameters, not measured constants.
Setup {
    code: "RDC",
    midi: 63,
    gain: 0.143037,
    model: Model::Strike {
        material: Material::Plate,
        decay: 2.04,
        contact_ms: 0.081,
        sweep: 0.0,
        rattle: 0.39,
        ratios: &[1.0, 1.26, 1.73, 2.14, 2.98, 4.12, 5.83, 7.02, 9.52, 10.78, 12.63, 15.62, 19.08, 25.2, 28.6, 31.73],
    },
}
