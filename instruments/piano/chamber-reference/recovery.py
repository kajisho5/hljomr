"""Render phase recovery using the output of trace.py."""
import csv
from pathlib import Path
import sys

root = Path(sys.argv[1])
rows = list(csv.DictReader((root/"decay.csv").open()))
s = ['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="900" viewBox="0 0 1080 900">',
    '<rect width="1080" height="900" fill="#fbf9f2"/><g font-family="Yu Gothic UI, sans-serif" font-size="16" fill="#11283c">']

def label(x, y, t, n=16, c="#11283c"):
    s.append(f'<text x="{x}" y="{y}" font-size="{n}" fill="{c}">{t}</text>')

label(55,52,"弦が弱まる途中で、板の響きが戻る",30)
label(55,86,"EXP-PNO-1782   /   独立モデル   ・   v76   ・   96 kHz   ・   0.1秒基準   ・   200 ms Hann",17)
cols = ["#08726d", "#c35122", "#7a7897"]
for i, text in enumerate(["弦の蓄積エネルギー", "板の帯域出力", "調律差ゼロの板出力"]):
    label(110+310*i, 130,"━━  "+text,18,cols[i])

for i,(k,h,name,t0,t1) in enumerate([(68,2,"G♯4   /   H2",2,2.75),(71,3,"B4   /   H3",2.9,3.35)]):
    y=202+i*342
    label(55,y-25,name,21)
    label(365,y-25,f"{t0:.2f}〜{t1:.2f}秒    板 +{[19.38,19.54][i]:.2f} dB    弦 −{[5.25,4.36][i]:.2f} dB",18)
    s.append(f'<rect x="{90+230*t0}" y="{y}" width="{230*(t1-t0)}" height="230" fill="#f5e4cf"/>')
    for j in range(7):
        cy=y+38*j
        s.append(f'<path d="M90 {cy}H1010" stroke="#dbd9d6"/>')
        label(42,cy+6,-10*j)
    for j in range(5):
        label(84+230*j, y+258, f"{j}s")
    for j,(m,col) in enumerate([("full","dE_dB"),("full","dOut_dB"),("locked","dOut_dB")]):
        data = [(float(r["s"]),float(r[col])) for r in rows if int(r["key"])==k and int(r["H"])==h and r["model"]==m and int(r["sr"])==96000 and float(r["s"])<=4]
        pts=" ".join(f"{90+230*t:.1f},{y-3.8*v:.1f}" for t,v in data)
        s.append(f'<polyline points="{pts}" fill="none" stroke="{cols[j]}" stroke-width="3"/>')
label(54,872,"色帯は干渉による谷からの回復例。板出力は左右の速度投影で、実測音圧ではない。")
s.append('</g></svg>')
(root/"Recovery.svg").write_text("\n".join(s),encoding="utf8")
