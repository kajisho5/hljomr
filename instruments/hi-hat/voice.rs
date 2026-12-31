// EXP-HHT-001 · initial research parameters, not measured constants.
Setup {
    code: "HHT",
    midi: 76,
    gain: 0.101072,
    model: Model::Strike {
        material: Material::Plate,
        decay: 0.225,
        contact_ms: 0.057,
        sweep: 0.0,
        rattle: 1.43,
        ratios: &[1.0, 1.47, 2.13, 2.84, 3.48, 4.27, 5.18, 7.24, 8.49, 9.42, 12.11, 14.31, 16.48, 18.28],
    },
}
