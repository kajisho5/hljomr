// EXP-TTM-001 · initial research parameters, not measured constants.
Setup {
    code: "TTM",
    midi: 40,
    gain: 0.106954,
    model: Model::Strike {
        material: Material::Plate,
        decay: 2.85,
        contact_ms: 0.21,
        sweep: 0.0,
        rattle: 0.63,
        ratios: &[1.0, 1.13, 1.47, 1.88, 2.75, 3.63, 4.31, 5.59, 6.29, 9.2, 12.8, 17.6, 23.19, 32.71, 44.2, 63.5],
    },
}
