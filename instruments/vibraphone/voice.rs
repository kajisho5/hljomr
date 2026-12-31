// EXP-VIB-001 · initial research parameters, not measured constants.
Setup {
    code: "VIB",
    midi: 65,
    gain: 0.154124,
    model: Model::Strike {
        material: Material::Rotor,
        decay: 2.24,
        contact_ms: 0.54,
        sweep: 0.0,
        rattle: 0.0,
        ratios: &[1.0, 4.005, 10.06, 17.67, 26.0],
    },
}
