// 計算だけで鳴る Tam-tam。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Tam-tam",
    base: 48,
    keys: (36, 60),
    trim: 17.5,
    hall: 1.67,
    ..live(&strikes::TAM_TAM)
}
