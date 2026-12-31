// EXP-OBD-001 · initial research parameters, not measured constants.
Setup {
    code: "OBD",
    midi: 29,
    gain: 0.112229,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 1.78,
        contact_ms: 3.2,
        sweep: 0.115,
        rattle: 0.024,
        ratios: &[1.0, 1.59, 2.139, 2.296, 2.65, 3.156, 3.61, 4.45, 6.77],
    },
}
