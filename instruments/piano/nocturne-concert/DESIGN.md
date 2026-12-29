# Nocturne Concert　VST3 試作　2026年12月29日 JST
試奏室と同じ1750・1759の物理演算をDAWのMIDI楽器として鳴らす。従来のLabとは別の識別子。保存済みの試作を基に、再準備時に整音・A4を決定する。動作中は事前確保した88鍵、ペダル、ステレオの3経路合成を使用。短い打鍵も打弦後に離す。出力は試奏室の65%に相当する固定基準、過大出力は±0.95に保護。既存のVOLUNDパラメータ画面を用いる。VST3実体を検査ホストへロードし通常和音、88鍵連打、待機時を測定する。テスト機以外は動作未確認とする。

## EXP-PNO-1760　0.2.0 で試せる範囲

- VOLUND の `local.nocturne.concert` はステレオ出力の VST3 楽器。MIDI 21〜108、サステインは CC64。Soft pedal と Sostenuto はホストのパラメータで操作する。Voicing は Original（1750）と Even（1759、初期値）。A4 は 440 Hz と 442 Hz。両者とも再準備時に選ぶ。
- Felt、String wear、Mechanism は打弦・減衰・動作音に関係する。Microphone は Direct のほか、振動板の応答をローパスで近似する Condenser、Dynamic、Ribbon のいずれか1種類。Preamp は非線形性を調整する。試奏室の複数マイクの配置・ソロ・PAN、MIDIファイルの再生、3D表示はこのプラグインの機能には含まれない。
- 試作では音源側の固定遅延をホストに申告する。48 kHzで576標本、検査ホストの6音で初音は583標本。[処理時間と再現方法](../../../docs/PERFORMANCE.md#concert-1760) を参照。

### 2026年12月29日 JST のビルド

|VST3 バンドル|合計バイト数|確認範囲|
|---|---:|---|
|Windows x64|1,435,648|PE の機種、公開関数、インポート表|
|Windows ARM64|1,154,048|同上|
|macOS Universal|2,887,814|Mach-O の Intel・Apple Silicon 両方の公開関数、最小OSの記録は11.0|
|Linux x64|1,546,760|ELF と検査ホストでの発音|
|Linux ARM64|1,306,368|ELF の機種と公開関数|

macOS は実行ファイル2,887,024 Bに Info.plist と PkgInfo の790 Bを加えた値。すべてに GetPluginFactory がある。クロスビルドでは、Windows 両版で NtQueryVolumeInformationFile、ARM64 ではさらに LoadLibraryExA が VOLUND の既知一覧にないという警告を受けた。PE 上の参照先は順に ntdll.dll、kernel32.dll。各OSでのロードと動作の確認が必要。

Linux で `volund check` は5合格・2未実施、`volund temper --quick` は12合格・11未実施、各0不合格。公式バリデータ、配布用の署名・公証、実DAWとオーディオ機器の確認は未実施。成果物は検証用に限定して管理し、リポジトリにバイナリを含めない。
