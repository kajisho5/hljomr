"""EXP-PNO-1795. python report.py DIRECTORY_WITH_CSV"""
import csv
from html import escape
from pathlib import Path
import sys

import numpy as np

root=Path(sys.argv[1])
def load(name):
    with (root/(name+'.csv')).open() as f:
        return list(csv.DictReader(f))

curves=load('curves')
stress=load('sensitivity')
strike=load('strike')
rem=load('remove')
audit=load('audit')
assert [len(audit),len(stress),len(strike),len(rem)]==[103,216,32,60]
for case in (audit,stress,strike,rem):
    assert all(all(np.isfinite(float(v)) for k,v in r.items() if k!='model') for r in case)
    print("residual and positive drift",*[max(float(r[k]) for r in case) for k in ('residual','growth')])
for key in (68,71):
    def levels(rate):
        return np.array([float(r['dB_stretched']) for r in curves if int(r['key'])==key and int(r['sr'])==rate and float(r['t'])<=3 and r['model']=='rigid+slope+tilt' and r['v']=='76' and int(r['H'])<=3])
    print(key,"time steps vs 384k",*[np.max(abs(levels(rate)-levels(384000))) for rate in [48000,96000,192000]])

ink='#203345'
teal='#007569'
rust='#b04625'
lines=['<svg xmlns="http://www.w3.org/2000/svg" width="1140" height="845" viewBox="0 0 1140 845">',
       '<rect width="1140" height="845" fill="#faf9f4"/><g font-family="Segoe UI,Yu Gothic UI,sans-serif">']
def text(x,y,t,size=16,c=ink,anchor='start',weight=400):
    lines.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{c}" text-anchor="{anchor}">{escape(t)}</text>')
def path(xy,c,w):
    coords=' '.join(f'{x:.2f},{y:.2f}' for x,y in xy)
    lines.append(f'<polyline fill="none" stroke-linecap="round" stroke-linejoin="round" stroke="{c}" stroke-width="{w}" points="{coords}"/>')
def legend(x,y,t,c):
    path([(x,y-6),(x+25,y-6)],c,3)
    text(x+34,y,t,16,c,weight=600)
def axis(left,top,width,height,xlim,ylim,xt,yt):
    x=lambda a:left+width*(a-xlim[0])/(xlim[1]-xlim[0])
    y=lambda a:top+height*(ylim[1]-a)/(ylim[1]-ylim[0])
    for t in xt:
        path([(x(t),top),(x(t),top+height)],'#d9dfe0',1)
        text(x(t),top+height+21,str(t),14,anchor='middle')
    for t in yt:
        path([(left,y(t)),(left+width,y(t))],'#c7cfd1',1)
        text(left-12,y(t)+4,str(t),14,anchor='end')
    return x,y

text(52,46,'NOCTURNE    /    EXP-PNO-1795    /    96 kHz',15,teal,weight=700)
text(52,94,'弦に残るエネルギーと、板から聞こえる余韻',33,weight=700)
text(52,134,'G♯4 の第3部分音　　弦間の剛性差を与えた条件　　打鍵後 0.1 秒基準の変化量（dB）',19)
legend(72,177,'同次の弦・偏振の蓄積量',teal)
legend(356,177,'板速度の帯域パワー',rust)
text(1068,177,'2.95 → 3.50 秒で板出力が 19.16 dB 回復',17,ink,'end',600)
x,y=axis(88,205,964,226,[0,4],[-55,0],[0,.5,1,1.5,2,2.5,3,3.5,4],[0,-10,-20,-30,-40,-50])
for fac,c in [('dB_energy',teal),('dB_stretched',rust)]:
    path([(x(float(r['t'])),y(float(r[fac]))) for r in curves if r['key']=='68' and r['sr']=='96000' and r['model']=='rigid' and r['H']=='3' and r['v']=='76' and float(r['t'])<=4],c,3)
text(1080,452,'秒',14)
text(52,512,'外側の弦の剛性差と、3秒後の第3部分音',20,weight=600)
text(605,512,'再打弦で接触力に効くのはどの状態か',20,weight=600)
legend(80,553,'G♯4',teal)
legend(205,553,'B4',rust)
text(488,553,'出力の変化量（dB）',15,ink,'end')
x,y=axis(89,574,390,158,[-6,6],[-60,-20],[-6,-3,0,3,6],[-60,-50,-40,-30,-20])
for key,c in [('68',teal),('71',rust)]:
    pts=[(x(float(r['dB_fraction'])*100),y(float(r['dP3_dB']))) for r in stress if r['key']==key and r['H']=='3']
    path(pts,c,2)
    for i,j in pts:
        lines.append(f'<circle cx="{i}" cy="{j}" r="4" fill="{c}"/>')
text(82,786,'弦ごとに固定した B の相対差（%）　線は補助線',15)
text(604,551,'G♯4、250 ms 間隔、2打目のピーク（N）',16)
for j,(mask,t) in enumerate([(0,'維持'),(1,'垂直を消去'),(2,'水平を消去'),(4,'板を消去'),(7,'全消去')]):
    val=next(float(r['peak_N']) for r in rem if r['key']=='68' and float(r['gap'])==.25 and int(r['mask'])==mask)
    cy=590+34*j
    text(605,cy,t)
    path([(730,cy-6),(730+5.7*val,cy-6)],teal if j!=1 else rust,11)
    text(1060,cy,f'{val:.3f}',16,ink,'end')
text(604,786,'ダンパー開放の数値実験。係数と力は実機の測定値ではない。',15)
lines.append('</g></svg>')
(root/'State.svg').write_text(''.join(lines),encoding='utf8')
