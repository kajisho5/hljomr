// EXP-CRC-001 · initial research parameters, not measured constants.
Setup {
    code: "CRC",
    midi: 65,
    gain: 0.090896,
    model: Model::Strike {
        material: Material::Plate,
        decay: 1.21,
        contact_ms: 0.055,
        sweep: 0.0,
        rattle: 0.94,
        ratios: &[1.0, 1.36, 1.92, 2.46, 3.02, 3.47, 4.45, 5.06, 6.64, 7.42, 8.65, 9.64, 10.23, 13.59, 16.63, 19.24, 22.77, 25.12, 29.94, 35.26],
    },
}
