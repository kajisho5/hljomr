# 打弦・撥弦・擦弦の実時間音響合成のための接触モデル：定式化とパラメータ感度

Shogo Kajiyama  
SEVENTHWELL  
HLJOMR 研究記録 I-088、2027年1月1日。査読は受けていない。

[PDF](paper.ja.pdf) · [English](README.md) · [英語PDF](paper.en.pdf) · [データとプログラム](../I-087/) · [グラフのプログラム](figures.py) · [照合表](../I-088.sha256)

## 要旨

弦楽器の物理モデリングでは、励振の表現が音色と演奏応答を大きく左右する。本稿では、ピアノのハンマー、指または撥、および弓と弦との接触を、演奏中に逐次計算する3種類のモデルを示す。ハンマーモデルは、速度依存の損失をもつべき乗則のフェルト、シャンクの曲げモード1個、および弦の残留振動を含み、384 kHzで陰的に解く。撥弦モデルは、有限のリリース時間をもつ力、モードで表した弦、平均モビリティで記述した胴、および任意に付加できる片側接触からなる。擦弦モデルは、約192 kHzのディジタルウェーブガイド、ねじり波、および熱的な状態変数に支配される摩擦則からなる。これらをグランドピアノ1種、撥弦楽器14種、擦弦楽器6種に実装し、2,218条件のシミュレーションでパラメータ感度を調べた。C4、打弦速度2 m/sにおいて、シャンクのコンプライアンスを0倍から基準値の4倍まで変えると、最大接触力は24.0 Nから16.3 Nまで変化した。一方、フェルト剛性を16倍の範囲で変えたときの変化は19.7 Nから22.9 Nであった。擦弦では、弓圧が公称上限の0.3〜0.5倍、弓速が0.06〜0.24 m/sの63条件のうち、57条件で規則的な単一滑りが生じた。これらの結果はモデルの性質を示すものであり、実測した楽器との比較および聴取実験による検証は行っていない。

**キーワード：** 物理モデリング、楽音合成、ピアノハンマー、撥弦、擦弦、摩擦、モード合成、ディジタルウェーブガイド

## 1. 緒言

弦楽器では、弦がハンマー、指、弓などと接触している間に、初期スペクトルと強弱に対する応答の多くが決まる。いずれの接触も非線形である。接触力は弦の運動に依存し、弦もまた接触の継続中にその力に応答する。したがって、励振をあらかじめ与える合成法では、たとえば既に振動している弦をハンマーが打つ現象を表現できない。

これらの機構については多くの研究がある。ハンマーと弦の相互作用は時間領域で計算され [1, 2]、ハンマーフェルトのヒステリシスもモデル化されている [3]。シャンクの柔軟性がピアノの音に与える影響も調べられており [4]、ピアノ全体のモデルも報告されている [5]。撥弦については、胴の実測特性に基づく合成 [6, 7]、モードによる定式化 [8]、分布した接触のモデル [9] がある。擦弦については、Schellengが使用可能な弓圧を弓速および弓の位置と関係づけた [10]。また、松脂の熱的な挙動から、滑り速度だけに依存しない摩擦則が提案されている [11–13]。

本稿は、これらの接触について新しい物理法則を提案するものではない。目的は次の2点である。(i) 3種類の接触を、共通の構造のもとで演奏中に計算できる形に定式化する。(ii) 各モデルの接触が主要なパラメータにどの程度依存するかを定量化する。個々の楽器についてパラメータの多くは未知であり、設計値として与えざるを得ない。このため、(ii)は実用上重要である。

## 2. モデル

### 2.1 共通の構造

図1に3種類の信号経路を示す。各弦は励振体との間で力と速度を交換し、駒に生じる力が胴を駆動する。ピアノと撥弦楽器の弦はモードで、擦弦楽器の弦はディジタルウェーブガイド [14] で表す。主な記号を表1に示す。

**(a)**

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/model-hammer.ja.dark.svg"><img src="figures/model-hammer.ja.light.svg" width="400" alt="ハンマーと弦。フェルト、曲げモード1個のシャンク、ローラー、弦端の境界層。"></picture>

**(b)**

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/model-pluck.ja.dark.svg"><img src="figures/model-pluck.ja.light.svg" width="400" alt="撥弦。指または撥、面との接触、胴、共鳴弦。"></picture>

**(c)**

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/model-bow.ja.dark.svg"><img src="figures/model-bow.ja.light.svg" width="400" alt="擦弦。熱摩擦をもつ弓、横波とねじり波、帰還を行う奏者モデル。"></picture>

**図1.** 接触モデル。(a) ピアノのハンマー、(b) 撥弦、(c) 擦弦。

**表1.** 主な記号。

| 記号 | 量 | 単位 |
| --- | --- | --- |
| $`f_n,\ \omega_n,\ \sigma_n`$ | 弦の第$`n`$モードの周波数、角周波数、減衰率 | Hz, rad/s, 1/s |
| $`L,\ T,\ \mu`$ | 弦の長さ、張力、線密度 | m, N, kg/m |
| $`E,\ A,\ I`$ | ヤング率、芯線の断面積、断面二次モーメント | Pa, m², m⁴ |
| $`B`$ | 非調和度係数 | – |
| $`Z=\sqrt{T\mu}`$ | 弦の特性インピーダンス | kg/s |
| $`\delta,\ K,\ p,\ \tau_f`$ | フェルトの圧縮量、剛性、指数、損失時間 | m, N/mᵖ, –, s |
| $`m,\ M_s,\ \omega_s`$ | ハンマー質量、シャンクのモードの等価質量と角周波数 | kg, kg, rad/s |
| $`Y,\ \bar Y`$ | 駒における駆動点モビリティとその平均値 | s/kg |
| $`v_b,\ N,\ \beta`$ | 弓速、弓圧、弓と駒の相対距離 | m/s, N, – |
| $`\Delta t`$ | 時間刻み | s |

### 2.2 ピアノハンマー

剛性をもつ弦の部分音は、Fletcherの関係式 [15] を、実際に鳴る基音で正規化した次式に従う。

```math
f_n = n f_1\sqrt{\frac{1+Bn^2}{1+B}} \qquad \text{(1)}
```

曲げ剛性により、弦の両端には長さ$`\varepsilon=\sqrt{EI/T}`$の境界層が生じる。$`\lambda_n=n\pi\varepsilon/L`$とし、相対打弦位置を$`\alpha`$、ハンマーの幅を$`w`$とすると、ハンマー力に対するモードの重みは次式となる。

```math
g_n = \frac{\sin n\pi\alpha-\lambda_n\left(\cos n\pi\alpha-e^{-\alpha L/\varepsilon}\right)}{\sqrt{1+\lambda_n^2}}\;\frac{\sin(n\pi w/2L)}{n\pi w/2L} \qquad \text{(2)}
```

フェルトは、弾性力の時間変化率に比例する損失項を加えたべき乗則で表す。

```math
F_i=\max\left(0,\;K\left[\delta_i^{\,p}+\frac{\tau_f}{\Delta t}\left(\delta_i^{\,p}-\delta_{i-1}^{\,p}\right)\right]\right) \qquad \text{(3)}
```

ここで$`\tau_f=40`$ µsである。時間刻み$`\Delta t=1/384\,000`$ sごとに、まず接触力がないものとしてハンマー、シャンク、弦を進め、圧縮量の予測値$`\delta_\mathrm{free}`$を得る。実際の圧縮量は次式を満たす。

```math
\delta_i+C\,F_i(\delta_i)=\delta_\mathrm{free},\qquad C=\Delta t^2\left(\frac1m+\frac1{M_s}+\frac{4f_1}{N_sZ}\sum_n g_n^2\right) \qquad \text{(4)}
```

$`N_s`$は1音あたりの弦の本数である。式(4)は4回のニュートン反復で解く。$`\delta_\mathrm{free}`$は弦の現在の変位を含むため、接触はそれ以前の音による残留振動に依存する。

シャンクは、430〜534 Hz、減衰率70 s⁻¹の曲げモード1個で表す。脱進前のハンマーの加速度から求めた初期たわみを与えるため、接触の瞬間にもシャンクのたわみが残る。

さらに3つの効果を加えた。弦の傾きの二乗平均は張力と周波数を上昇させる [16]。上昇の上限は0.4%とした。低音域では、同じ量が縦振動モード4個を駆動する [17]。同一音の複数の弦は、駒を介して結合する [18]。

### 2.3 撥弦と胴

各モードは、指数減衰を伴う厳密な回転として進める。撥弦は、6〜12 msで$`F_0`$まで増加した後、リリース時間$`t_r`$で解放される力として表す。

```math
F(t)=\frac{F_0}{2}\left(1+\cos\frac{\pi t}{t_r}\right),\qquad 0\le t<t_r \qquad \text{(5)}
```

各部分音の減衰率は、空気、弦の材料、胴の寄与の和である。胴の寄与は次式で与える。

```math
\sigma_{n,\mathrm{body}}=\frac TL\,\mathrm{Re}\,Y(x,\omega_n) \qquad \text{(6)}
```

$`x`$は駒の上での弦の位置である。胴は、低次モードの一覧と、それより高い周波数の統計的なモード列で記述する。モード列の振幅は、Skudrzykの平均値法 [19] に従い、平均モビリティから定める。

```math
\mathrm{Re}\,Y(x,\omega)=\sum_m\phi_m^2(x)\frac{2\sigma_m\omega^2}{(\omega_m^2-\omega^2)^2+(2\sigma_m\omega)^2},\qquad \phi_m(x)=\sqrt{4\,\Delta f\,\bar Y}\,\sqrt2\cos(\kappa_mx+\theta_m) \qquad \text{(7)}
```

$`\Delta f`$は平均モード間隔、$`\kappa_m`$と$`\theta_m`$は乱数である。したがって、木製の胴と、バンジョーのような膜の胴 [20, 21] との違いを、1つの値$`\bar Y`$で表せる。

シタール、琵琶、三味線などでは、位置$`x_b`$で弦から距離$`g`$だけ下に面を置く。この面は次の片側接触力を及ぼす。

```math
F_b=k\max\left(0,\,-g-\sum_nq_n\sin\frac{n\pi x_b}{L}\right) \qquad \text{(8)}
```

$`q_n`$は第$`n`$モードの変位である。剛性$`k`$には、単位力が1サンプルの間に生じさせる変位から定まる上限を設けた。

### 2.4 擦弦

横波$`a`$、$`c`$とねじり波$`w_1`$、$`w_2`$が擦弦点に到達する。摩擦力は、弦を弓に固着させるために必要な力を、摩擦係数$`\mu_f`$で制限した値である。

```math
F=\mathrm{clip}\left(\frac{v_b-(a+c)-(w_1+w_2)}{Y_s},\,-\mu_fN,\,\mu_fN\right),\qquad Y_s=\frac1{2Z}+\frac{0.16}{Z} \qquad \text{(9)}
```

摩擦係数は、松脂の温度を速度の次元で表した状態変数$`u`$に依存する。

```math
\mu_f(u)=0.35+0.45\,e^{-u/0.1}+0.40\,e^{-u/0.01},\qquad \dot u=2\pi f_c\max\left(1,\frac f{f_p}\right)\left(|v|-u\right) \qquad \text{(10)}
```

$`v`$は滑り速度、$`f`$は基本周波数、$`f_p`$は楽器ごとに200〜480 Hzとした基準値である。$`f_c`$は加熱時に2600 Hz、冷却時に1100 Hzとした。これらの係数は設計値であり、松脂の測定値に当てはめたものではない。

弓圧は、Schelleng [10] が論じた形の公称上限に対する比で指定する。

```math
N=\ell N_\mathrm{max},\qquad N_\mathrm{max}=\frac{2Zv_b}{0.8\,\beta} \qquad \text{(11)}
```

運弓の開始時には$`\ell`$を最大35%増加させ、この増分を時定数50 msで減衰させる。

### 2.5 奏者モデル

擦弦には2つの帰還則を加えた。第1の規則は、弦が弓に捕捉される時間間隔から実際の音高を推定し、目標の音高に達するまで弦の有効長を補正する。第2の規則は、捕捉が目標周期より7%を超えて遅れる状態が繰り返されたとき、弓圧を下げる。いずれも奏者の動作を想定した規則であり、奏者の観察から導いたものではない。

## 3. 評価方法

本研究は記述的かつ探索的な研究であり、仮説や合格基準の事前登録は行っていない。シミュレーションには、合成器のソースコードを変更せずに用いた。

**打弦。** フェルト剛性、フェルト損失、シャンクのコンプライアンス、ハンマー質量を、それぞれ5段階の倍率で1つずつ変えた。鍵はC2、C4、C6の3つ、打弦速度は0.8、2、5 m/sの3段階とし、計180条件を計算した。基準条件は各パラメータで重複して計算した。弦は初期状態で静止している。接触時間は、力が最大値の2%を超える時間と定義した。

**撥弦。** クラシックギターのG開放弦を、剛な駒の上で2 Nの力で弾いた。リリース時間は0.02〜2 msの11段階、撥弦位置は5か所とした（55条件）。評価量は、全パワーに対する2 kHz超のパワーの比である。式(8)の安定性は、サンプリング周波数16〜192 kHz、すき間4 µm〜0.3 mm、力0.5〜10 Nの63条件で別に調べた。

**擦弦。** 開放弦（バイオリンD4、E5、チェロC2）を、剛な駒の上で一定の弓速と弓圧で擦った。奏者モデルは用いていない。弦ごとに、$`\beta=0.12`$での弓圧と弓速の組、および$`v_b=0.15`$ m/sでの弓圧と弓の位置の組について、それぞれ16×20条件、計1,920条件を計算した。1.0 sの整定後、0.5 sの間の滑りを数えた。周期の5%より短い解放は除外した。1周期あたりの平均滑り回数が1の±10%以内で、かつ滑りの間隔の90%以上が周期の±10%以内にある条件を「単一滑り」と分類した。

**楽器全体。** 撥弦・擦弦楽器20種の全鍵を2段階の強さで合成し、平均律からの音高の偏差を測定した。また、24の短い楽曲を、本モデルと、同じ楽器の従来のモデルで合成し、学習済みの音響分類器Audio Spectrogram Transformer [22] で採点した。この得点はパラメータ値の選定時にも参照したため、品質を示す独立した証拠ではない。

## 4. 結果

### 4.1 ハンマーと弦の接触

図2にC4での接触力を示す。打弦速度を0.8 m/sから5 m/sに上げると、最大接触力は7.7 Nから59.0 Nに増加し、接触時間は2.48 msから2.04 msに短縮した。

<img src="figures/hammer.ja.svg" width="860" alt="C4の3つの図。0.8、2、5 m/sでの接触力の時間変化と、フェルト剛性、フェルト損失、シャンクのコンプライアンス、ハンマー質量の倍率に対する最大接触力と接触時間。ハンマー質量の変化が最も急である。">

**図2.** C4におけるハンマーと弦の接触。(a) 3段階の打弦速度での接触力。(b) 最大接触力と (c) 接触時間（打弦速度2 m/sでパラメータを1つずつ変えた場合）。白抜きの記号は倍率0を表す。

表2に、2 m/sでの相対変化を示す。最大接触力への影響は、3つの鍵のいずれでもハンマー質量が最も大きかった。シャンクのコンプライアンスの影響は、C4とC6ではフェルト剛性より大きく、C2では同程度であった。C6では、シャンクのコンプライアンスとフェルト損失をそれぞれ最大にしたとき、接触時間が2倍を超えた。180条件のすべてでハンマーは弦から離れ、接触時間は0.46〜5.12 msであった。

**表2.** 打弦速度2 m/sにおける、基準条件に対する最大接触力と接触時間の変化。各パラメータの最小倍率と最大倍率の値を示す。

| パラメータ | 倍率 | C2 力 | C2 時間 | C4 力 | C4 時間 | C6 力 | C6 時間 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| フェルト剛性 | 0.25 | −16% | +15% | −7% | +9% | −10% | +45% |
|  | 4 | +17% | −11% | +8% | −6% | +8% | −15% |
| フェルト損失 | 0 | +9% | 0% | +8% | 0% | +7% | −1% |
|  | 4 | −14% | −2% | −5% | −3% | −6% | +107% |
| シャンクのコンプライアンス | 0 | +12% | +10% | +13% | −12% | +21% | −1% |
|  | 4 | −24% | −2% | −23% | +14% | −33% | +139% |
| ハンマー質量 | 0.5 | −29% | −18% | −36% | −16% | −37% | −26% |
|  | 2 | +31% | +47% | +55% | +25% | +56% | +53% |

基準値は、C2で22.1 N・3.09 ms、C4で21.3 N・2.20 ms、C6で39.1 N・0.79 msである。

### 4.2 リリース時間と胴のモビリティ

2 kHz超の相対パワーは、リリース時間が0.2 ms未満ではほぼ一定であった（図3a）。撥弦位置0.154では、0.02 msで−37.4 dB、0.2 msで−39.4 dB、0.5 msで−50.6 dB、2 msで−79.1 dBであった。面との接触を含む63条件では、0.9 s後の駒の力の実効値は、0.1 s後の値の14%以下に減衰した。振動の増大は認められなかった。

<img src="figures/body.ja.svg" width="860" alt="左：5つの撥弦位置でのリリース時間と2 kHz超のパワー。0.2 msまで平らで、その後低下する。右：バンジョーとクラシックギターのモビリティ。200 Hz〜3 kHzではバンジョーが平均して高い。">

**図3.** (a) 全パワーに対する2 kHz超のパワーとリリース時間の関係。(b) バンジョーとクラシックギターについて計算した駆動点モビリティの実部。

200 Hz〜3 kHzにおける$`\mathrm{Re}\,Y`$の幾何平均は、バンジョーで0.0146 s/kg、ギターで0.0055 s/kgであり、その比は2.6であった（図3b）。200 Hz未満では大小関係が逆転した。式(6)によれば、200 Hz〜3 kHzでは、同じ弦でもバンジョーのほうが胴へ速くエネルギーを失う。

### 4.3 擦弦の振動状態

図4に、バイオリンD4弦で相対弓圧を変えた2例を示す。$`\ell=0.4`$では、3.4 msの周期ごとに1回の滑りが生じた。$`\ell=0.12`$では、主な滑りの間に小さな滑りが加わった。

<img src="figures/motion.ja.svg" width="860" alt="滑り速度の時間変化。相対弓圧0.4では1周期に1回、0.12では主な滑りの間に小さな滑りが加わる。">

**図4.** バイオリンD4弦の擦弦点における滑り速度。相対弓圧$`\ell`$が異なる2条件。

単一滑りの領域は、弓が駒に近づくほど狭くなった。また、本シミュレーションでは弓速が上がるほど狭くなった（図5）。その広さは弦によって異なる。0.06〜0.24 m/sの7段階の弓速では、相対弓圧が0.3〜0.5のときに単一滑りが最も多く、63条件中57条件で生じた（表3）。

<img src="figures/map.ja.svg" width="860" alt="バイオリンD4、E5、チェロC2について、弓速および弓の位置と相対弓圧の関係を示す6つの図。青い四角は単一滑りで、主に上限の0.3〜0.5倍にある。">

**図5.** 擦弦の振動状態。(a–c) $`\beta=0.12`$での弓速と弓圧。(d–f) $`v_b=0.15`$ m/sでの弓の位置と弓圧。灰色の帯は$`0.3\le\ell\le0.5`$を示す。緑の線は、合成器で用いた弱奏から強奏までの設定値であり、運弓開始時の増分は含まない。

**表3.** 0.06〜0.24 m/sの7段階の弓速（$`\beta=0.12`$）において単一滑りとなった条件の数。

| 相対弓圧 $`\ell`$ | バイオリンD4 | バイオリンE5 | チェロC2 |
| --- | --- | --- | --- |
| 0.05–0.15 | 10/35 | 16/35 | 0/35 |
| 0.15–0.3 | 12/21 | 21/21 | 2/21 |
| 0.3–0.5 | 17/21 | 21/21 | 19/21 |
| 0.5–0.8 | 1/14 | 2/14 | 6/14 |
| > 0.8 | 0/42 | 0/42 | 1/42 |

合成器で用いたバイオリンの弓圧は$`\ell=0.53`$〜0.78であり、単一滑りが最も多い範囲を上回る。チェロでは0.36〜0.55で、この範囲内またはその近傍にある。

### 4.4 楽器全体

弱奏では、平均律から10セントを超えて外れた鍵は、各楽器で1鍵以下であった。強奏では、シタールで39鍵中最大11鍵、コントラバスで40鍵中最大2鍵が外れた。この偏差の一部は張力変調によると考えられるが、両者は分離していない。計算負荷は、1プロセッサコアに対してピアノで7〜12%、撥弦楽器で4〜18%、擦弦楽器で4〜10%であった。プロセッサの型番は記録していない。

分類器の平均得点は、ピアノ曲で0.52から0.55、撥弦楽器で0.11から0.29、擦弦楽器で0.37から0.45に変化した。24曲のうち7曲（ピアノ曲2曲、ウード、三味線、ツィター、バイオリン、ビオラ）では得点が低下した。

## 5. 考察

調べた範囲では、C4とC6において、シャンクの柔軟性はフェルト剛性よりも最大接触力に強く影響した。このことは、シャンクを剛体とみなしたモデルで目標の最大接触力に合わせてフェルト剛性を調整すると、省略した力学的自由度をフェルト剛性で補償してしまう可能性を示唆する。ただし、実際のピアノでこれが生じるかどうかは、本シミュレーションからは判断できない。また、倍率の範囲はパラメータごとに異なる。したがって、この比較は示した倍率に限って成り立ち、重要度の一般的な順位を示すものではない。

リリース時間の影響は、式(5)のスペクトルと整合する。対象とする部分音の周期に比べて十分短いリリースは、瞬時の解放とみなせる。本モデルでは、2 kHz超の音色に関する限り、約0.2 ms未満のリリース時間の差はほとんど意味をもたない。

駒の近くで単一滑りの領域が狭くなる傾向は、Schelleng [10] が示した限界と定性的に一致する。一方、弓速の上昇に伴って領域が狭くなる傾向は、本稿の摩擦則と係数のもとで得られたものであり、一般化すべきではない。バイオリンの設定値は、単一滑りが最も多い範囲を上回る。これが発音時の雑音の一因である可能性があるが、楽器全体での検証は行っていない。楽器全体では、駒の可動性と奏者モデルにより限界が移動する。

### 本研究の限界

第1に、実際の楽器の測定値との比較も聴取実験も行っていない。したがって、実楽器との一致の程度と、知覚される品質は不明である。第2に、寸法、共鳴、摩擦係数の大半は設計値である。例外は、バンジョーの弦と胴の特性 [23]、三味線の3つの共鳴 [24]、クラシックギターの弦の張力である。第3に、パラメータを1つずつ変えたため、交互作用は調べていない。第4に、擦弦の結果は剛な駒と開放弦に限られる。領域の境界付近では、プロセッサによる浮動小数点演算の丸めの違いで分類が変わりうる。第5に、分類器の得点はパラメータの選定から独立していない。

## 6. 結言

打弦・撥弦・擦弦の3種類の接触モデルを、演奏中に計算できる形に定式化し、21種の楽器に実装した。シミュレーションでは、中高音域において、シャンクのコンプライアンスがフェルト剛性よりも最大接触力に大きく影響した。0.2 ms未満のリリース時間は、2 kHz超のスペクトルにほとんど影響しなかった。擦弦の単一滑りは、公称上限の0.3〜0.5倍の弓圧で最も多く生じた。写実性について結論を得るには、実測した楽器との比較と、統制された聴取実験が必要である。

## データおよびコードの公開

ソースコード、シミュレーションプログラム、数値データは、HLJOMRリポジトリ（https://github.com/kajisho5/hljomr）の記録I-086およびI-087として、Apache License 2.0で公開している。計算にはLinux（x86-64）とRust 1.100.1を用いた。合成に録音は用いていない。

## 人工知能の利用

ソフトウェアの作成、シミュレーションの実行、および本稿の起草に、AIコーディングアシスタント（Claude Code、Anthropic）を用いた。引用と報告の指針として、Scientific Agent Skills [25] を参照した。

## 文献の確認範囲

書誌情報はCrossrefおよびOpenAlexで確認した。物理モデルに関して引用した学術誌と会議の論文は、要旨または題名のみを確認しており、その内訳は記録I-087に示した。これらに関する記述は、その範囲に限られる。

## 参考文献

1. A. Chaigne and A. Askenfelt, “Numerical simulations of piano strings. I. A physical model for a struck string using finite difference methods,” *J. Acoust. Soc. Am.* **95**(2), 1112–1118 (1994). https://doi.org/10.1121/1.408459
2. A. Chaigne and A. Askenfelt, “Numerical simulations of piano strings. II. Comparisons with measurements and systematic exploration of some hammer-string parameters,” *J. Acoust. Soc. Am.* **95**(3), 1631–1640 (1994). https://doi.org/10.1121/1.408549
3. A. Stulov, “Hysteretic model of the grand piano hammer felt,” *J. Acoust. Soc. Am.* **97**(4), 2577–2585 (1995). https://doi.org/10.1121/1.411912
4. J. Chabassier and M. Duruflé, “Energy based simulation of a Timoshenko beam in non-forced rotation. Influence of the piano hammer shank flexibility on the sound,” *J. Sound Vib.* **333**(26), 7198–7215 (2014). https://doi.org/10.1016/j.jsv.2014.08.017
5. J. Chabassier, A. Chaigne, and P. Joly, “Modeling and simulation of a grand piano,” *J. Acoust. Soc. Am.* **134**(1), 648–665 (2013). https://doi.org/10.1121/1.4809649
6. J. Woodhouse, “On the synthesis of guitar plucks,” *Acta Acust. united Acust.* **90**, 928–944 (2004).
7. J. Woodhouse, “Plucked guitar transients: Comparison of measurements and synthesis,” *Acta Acust. united Acust.* **90**, 945–965 (2004). An erratum was published in 2005.
8. V. Debut and J. Antunes, “Physical synthesis of six-string guitar plucks using the Udwadia-Kalaba modal formulation,” *J. Acoust. Soc. Am.* **148**(2), 575–587 (2020). https://doi.org/10.1121/10.0001635
9. M. van Walstijn and J. Bridges, “Simulation of distributed contact in string instruments: A modal expansion approach,” in *Proc. 24th European Signal Processing Conference (EUSIPCO)*, 1023–1027 (2016). https://doi.org/10.1109/EUSIPCO.2016.7760403
10. J. C. Schelleng, “The bowed string and the player,” *J. Acoust. Soc. Am.* **53**(1), 26–41 (1973). https://doi.org/10.1121/1.1913322
11. J. H. Smith and J. Woodhouse, “The tribology of rosin,” *J. Mech. Phys. Solids* **48**(8), 1633–1681 (2000). https://doi.org/10.1016/S0022-5096(99)00067-8
12. P. M. Galluzzo, J. Woodhouse, and H. Mansour, “Assessing friction laws for simulating bowed-string motion,” *Acta Acust. united Acust.* **103**(6), 1080–1099 (2017). https://doi.org/10.3813/AAA.919136
13. M. van Walstijn, V. Chatziioannou, A. Lampis, and E. Matusiak, “A thermal elasto-plastic friction model for bowed-string simulation,” *Acta Acust.* **10**, 47 (2026). https://doi.org/10.1051/aacus/2026042
14. J. O. Smith, “Physical modeling using digital waveguides,” *Comput. Music J.* **16**(4), 74 (1992). https://doi.org/10.2307/3680470
15. H. Fletcher, “Normal vibration frequencies of a stiff piano string,” *J. Acoust. Soc. Am.* **36**(1), 203–209 (1964). https://doi.org/10.1121/1.1918933
16. T. Tolonen, V. Välimäki, and M. Karjalainen, “Modeling of tension modulation nonlinearity in plucked strings,” *IEEE Trans. Speech Audio Process.* **8**(3), 300–310 (2000). https://doi.org/10.1109/89.841212
17. B. Bank and L. Sujbert, “Generation of longitudinal vibrations in piano strings: From physics to sound synthesis,” *J. Acoust. Soc. Am.* **117**(4), 2268–2278 (2005). https://doi.org/10.1121/1.1868212
18. G. Weinreich, “Coupled piano strings,” *J. Acoust. Soc. Am.* **62**(6), 1474–1484 (1977). https://doi.org/10.1121/1.381677
19. E. Skudrzyk, “The mean-value method of predicting the dynamic response of complex vibrators,” *J. Acoust. Soc. Am.* **67**(4), 1105–1135 (1980). https://doi.org/10.1121/1.384169
20. J. Woodhouse, D. Politzer, and H. Mansour, “Acoustics of the banjo: measurements and sound synthesis,” *Acta Acust.* **5**, 15 (2021). https://doi.org/10.1051/aacus/2021009
21. J. Woodhouse, D. Politzer, and H. Mansour, “Acoustics of the banjo: theoretical and numerical modelling,” *Acta Acust.* **5**, 16 (2021). https://doi.org/10.1051/aacus/2021008
22. Y. Gong, Y.-A. Chung, and J. Glass, “AST: Audio Spectrogram Transformer,” in *Proc. Interspeech 2021*, 571–575 (2021). https://doi.org/10.21437/Interspeech.2021-698
23. Euphonics, Section 5.5, “An extreme case: the banjo.” https://euphonics.org/5-4-an-extreme-case-the-banjo/ (accessed 1 January 2027).
24. D. Kuniyoshi, “Shamisen no shindō to onkyō” [Vibration and acoustics of the shamisen], Master’s thesis, Hosei University (2012), in Japanese. https://hosei.ecats-library.jp/da/repository/00008389/
25. T. Kassis, V. Agarwal, Y. He, D. Patel, and A. M. Brueckner, “Scientific Agent Skills: A library of procedural knowledge for research agents,” arXiv:2609.00065 (2026). https://doi.org/10.48550/arXiv.2609.00065

## この記録について

本稿は、[I-086](../I-086/)と[I-087](../I-087/README.ja.md)の内容を論文の形にまとめ直したものです。新しいシミュレーションは行っていません。表2の3つの鍵の比較は、公開済みの[ハンマーのデータ](../I-087/hammer_sweep.csv)から計算しました。音は変えていません。

PDFの本文はこのページと同じで、この節だけを省いています。グラフは `python3 docs/disclosure/I-088/figures.py 出力先` で描き直せます。ページを組むプログラムと、図1を描くプログラムは含みません。

新しさ、特許性、他者の権利を侵害しないことは主張しません。ライセンスは[Apache License 2.0](../../../LICENSE)です。
