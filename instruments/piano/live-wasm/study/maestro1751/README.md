# Finding missing short notes

[All studies](../) · [Piano overview](../../../)

MIDI performances reveal when closely spaced events can cause a note to disappear.

## Experiment log in Japanese

### 1751〜1753　実演奏で見つかった短い音の脱落

[演奏別の結果](results.md) ｜ [試奏室（所有者限定）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1750)

[MAESTRO v3.0.0](https://magenta.withgoogle.com/datasets/maestro) の2013年分、127演奏を検査。使用者が用意したMIDIとJSONをローカルで読み、時系列の音符データ、音声、実行ファイルは公開物に含めていない。番号は公式JSONの行番号。既存の楽曲一覧に127曲を追加する変更はない。

## 1751　長い曲と短い音

- 最長の演奏はメタデータで約22分16秒。以前はMIDI読込時に20分を超えた時点で拒否していた。試奏室は通常イベントとトラック末尾の無音の両方を30分まで受け付ける。5 MBと35万イベントの制限は維持。発音時刻はテンポマップから計算し、末尾をファイル通りに扱う。メタデータの長さで打ち切らない。
- 全546,061打に対し、12 msより早く離鍵した打鍵が111演奏に4,946打（0.91 %）。最大は番号211の380打。同じ鍵の打鍵が12 ms以内に重なるケースはなかった。再打鍵がハンマーを上書きする場合は別の調査が必要。全演奏が64種類以上のベロシティを含むため、強弱の付け足しはしていない。
- 集計の treble はC6以上、repeats は前回の同じ鍵から250 ms以内、pedal はCC64イベント数、peak_second は各打鍵から1秒未満での最多打鍵数。delta_s はトラック終端時刻とJSONの演奏時間の差。frames には最後にペダルと鍵を戻すまで0.5秒、その後の余韻2秒を含む。

## 1752　離鍵の時刻と打弦の扱い

Rust側で手弾きとMIDIファイルの離鍵を区別する。従来は物理鍵盤を押し切らずに指を戻した場合と同じ扱いで、弦に届くまでの約12 msに離鍵するとハンマーを取り消していた。

録音済みMIDIは正のベロシティのノートオンでハンマーが既に放たれたと仮定する。離鍵が早い場合も指は元の時刻に上げ、進行中の打撃を残す。ノート長を強制的に伸ばすとペダルや次の音との時間関係が変わるので見送った。元データ、打鍵の強さ、手弾きの取り消し、全消音、弦の係数は維持。音源モデルの初期値は1531、比較用は1750。演奏者の意図やセンサーの誤検出はMIDIだけでは区別できない。

## 1753　曲ごとに同じ区間で新旧を比較

各演奏で最も打鍵の多い1秒の先頭に一番近い短音を選び、短音がなければその1秒を選ぶ。250 ms前から1秒後までと末尾25 msを演算。開始前のペダル値を復元し、弦や響板の状態はゼロから始める。127区間、計3,533打。旧処理で207件あった早期離鍵による取り消しが、修正後は0件になった。該当打鍵のない16演奏ではピークと実効値が記録精度内で一致した。検出数は打撃の予約を消した件数で、聴感上の欠落数とは限らない。

試験はRustの1750を48 kHz、最大128標本、初期設定の温湿度、A4＝440 Hz、機構音0.25で駆動。マイク・リミッター前の3出力について有限値と非無音、CC120後のゼロを検査。peak は全出力の最大絶対値、rms は3出力合算の二乗平均平方根、end_rms は最後の100 ms、max_step は隣接標本間の最大差。start は抜粋開始位置、peak_frame は演算開始からの標本番号。楽曲の良し悪しや音質の達成率を示す指標ではない。

## 再計算

instruments/piano から実行。表の照合には標準ライブラリだけを使う。再演算にはローカルの2013年分ZIP、メタデータ、試奏室の dist/midi.js、Node.jsが必要。出力先は新しい作業ディレクトリを指定する。同じ条件で中断した場合に限り同じCSVに追記して再開できる。実行時の数値差はCPUやビルド構成にも依存する。

```sh
m=live-wasm/study/maestro1751
python3 "$m/report.py"
RUSTFLAGS="-C target-cpu=native" cargo build --release --locked --features live --manifest-path physics/Cargo.toml --example repertoire
p=physics/target/release/examples/repertoire
python3 "$m/survey.py" "$ZIP" "$META" "$PARSER" > "$OUT/scan.csv"
python3 "$m/survey.py" "$ZIP" "$META" "$PARSER" --player "$p" --resume "$OUT/focus.csv"
python3 "$m/survey.py" "$ZIP" "$META" "$PARSER" --player "$p" --full --resume "$OUT/full.csv"
```
