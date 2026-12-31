// EXP-CYM-001 · initial research parameters, not measured constants.
Setup {
    code: "CYM",
    midi: 62,
    gain: 0.067500,
    model: Model::Strike {
        material: Material::Plate,
        decay: 1.49,
        contact_ms: 0.062,
        sweep: 0.0,
        rattle: 0.89,
        ratios: &[1.0, 1.412, 1.93, 2.48, 2.79, 3.48, 4.29, 5.1, 5.65, 6.7, 8.0, 9.67, 12.32, 15.3, 18.82, 22.28, 28.4, 33.9, 39.8],
    },
}
