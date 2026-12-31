# Short notes and repeated strikes

[All studies](../) · [Piano overview](../../../)

Performances from nine years of MIDI data help identify notes that end early or are struck again while still ringing.

## Experiment log in Japanese

### 1754〜1756　短い打鍵と再打鍵を9年分の演奏で確かめる

[年別集計](results.md) ｜ [2013年の先行実験と列の意味](../maestro1751/README.md) ｜ [試奏室の比較モデル1750（所有者限定）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1750)

## 1754　どの演奏で問題が起こるか

使用者提供の [MAESTRO v3.0.0](https://magenta.withgoogle.com/datasets/maestro) の2004・2008・2009・2011・2013・2014・2015・2017・2018年分を、同梱のJSONと照合した。2006年分は対象外。演奏時間の合計はメタデータで約173時間23分。1,161演奏の全打鍵とペダルを読み、各演奏から1区間ずつ物理演算した。公開するのは検査コードと数値集計。原曲、打鍵列、録音、生成音声は含めない。

- 全6,175,716打のうち、同じ鍵を250 ms以内に再度押す打鍵が947,824打。12 ms未満で離鍵した打鍵は903演奏の21,289打。各演奏に45種類以上のベロシティがあり、強弱を追加していない。
- 30分を超える32演奏が旧上限にかかった。最長はトラック終端まで約43分48秒。試奏室は60分まで受け付け、5 MB・35万イベントの制限は維持した。末尾の余白2.5秒のうち、最後の50 msだけをゼロへ減衰させ、余韻が残る演奏の切断を和らげた。
- 旧版と修正版に同じ区間を渡す。最密1秒の開始に一番近い短音を選び、短音がなければ最密1秒の先頭を選ぶ。250 ms前から1秒後までを切り出し、25 msを足す。直前のペダル値を反映し、過去の弦の振動は引き継がない。最初からの演算とは初期条件が異なる。
- 48 kHz、最大128フレーム、モデル1750、A4＝440 Hz、機構音0.25。マイクと出力処理の前の3成分について有限値、非無音、全消音後のゼロを確認する。試奏室の終端フェードは別に試験した。early は打弦前に離された鍵の数、lost はその離鍵で打撃の予約が消えた数。離鍵の重複を2回と数えていた検査は、鍵の保持状態で数えるよう修正した。

## 1755　同じ鍵の二つの指示が一つの打弦に重なる場合

同じ鍵の打鍵間隔が12 ms以下の例は7演奏で8件。このうち5件は先の打鍵が強い。後の入力が常に先の予約を置き換えると、先に強く打ってもほとんど聞こえないことがある。記録済みのMIDIでは、ハンマーが飛んでいる間に限り一つの打弦とみなし、強い方の速度と発音時刻を残す。同じ強さなら先を採る。実際のセンサーや奏者の意図は特定できない。手弾きや打弦後の再打鍵には適用しない。

[8件の比較](collisions.csv)は同じ鍵の二つの入力と間の離鍵だけを元の間隔で鳴らし、後の入力から150 msまでを測った。比較元は短音の取り消しを直した直後の版。番号1232は125標本（約2.60 ms）の間隔で強さ59と5が続く。区間の実効値は0.000024318から0.001770226になった。元のMIDIや全体の音量は変更していない。後が強い場合も、未到達の打撃を直前の打弦として再打鍵の損失をかけないため、結果が変わる。

## 1756　通し演算の対象

2013年の127演奏に、旧上限超過（over30）32演奏と、打鍵の重複・対応する打鍵のない離鍵・12 ms以内の再打鍵（sequence）のある11演奏を加える。重点区間で早期離鍵の取り消しが残る、旧版での取り消し数が早期離鍵数と一致しない、短音を含むのに抽出できない、無音またはピークが0.25以上の演奏も調査対象とする。0.25は調査用の目安で、出力クリップの判定値ではない。各演奏で先頭からトラック終端と余韻まで演算し、打鍵数・早期離鍵数・フレーム数を照合する。

## 再計算

instruments/piano で実行する。集計だけの再検査は Python の標準ライブラリで動く。再演算は手元の年別ZIP（名前の末尾が年）、メタデータ、試奏室の midi.js、Node.js を使う。OUT は新しい作業ディレクトリ。同じ入力と同じビルドで中断した場合に限り、同じ出力先で再開する。

```bash
m=live-wasm/study/maestro1751
c=live-wasm/study/corpus1754
python3 "$c/report.py"
RUSTFLAGS="-C target-cpu=native" cargo build --release --locked --features live --manifest-path physics/Cargo.toml --example repertoire
p=physics/target/release/examples/repertoire
for file in "${ARCHIVES[@]}"
do
  year=${file%.zip}
  year=${year: -4}
  if [ "$year" = 2013 ]
  then
    python3 "$m/survey.py" "$file" "$META" "$PARSER" --player "$p" --full --resume "$OUT/full.csv"
  else
    python3 "$m/survey.py" "$file" "$META" "$PARSER" --year "$year" --resume "$OUT/scan-$year.csv"
    python3 "$m/survey.py" "$file" "$META" "$PARSER" --year "$year" --player "$p" --resume "$OUT/focus-$year.csv"
  fi
done
python3 "$c/collisions.py" "$OUT" "$META" "$PARSER" "$p" "${ARCHIVES[@]}" > "$OUT/collisions.csv"
python3 "$c/run.py" "$OUT" "$META" "$PARSER" "$p" "${ARCHIVES[@]}"
python3 "$c/report.py" --collect "$OUT"
python3 "$c/report.py" --collect "$OUT" --full
```

2013年の全打鍵・抜粋は1751〜1753の保存値を使う。この年には重複や12 ms以内の再打鍵がなかった。他年は該当する演奏を再打鍵修正後に再計測した。演算結果はCPUとビルドの条件でわずかに変わりうる。区間の実効値や予約の件数では、実機での音切れ、演奏の自然さ、録音との近さは判定できない。
