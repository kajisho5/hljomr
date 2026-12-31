"""Render the diagnostics as a local SVG with no external resources."""
from pathlib import Path
import csv, math, sys
if __name__=='__main__':
    root=Path(sys.argv[1])
    rows=list(csv.DictReader((root/'decay.csv').open(encoding='utf8')))
    svg=['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 710" width="1080" height="710">',
         '<rect width="1080" height="710" fill="#faf9f5"/>',
         '<g font-family="Yu Gothic, sans-serif" fill="#162936">']
    def label(x,y,text,size=16,color='#162936'):
        svg.append(f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}">{text}</text>')
    def path(points,color,width):
        coords=' '.join(f'{x:.2f},{y:.2f}' for x,y in points)
        svg.append(f'<polyline points="{coords}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linejoin="round"/>')
    label(45,48,'板の出力が回復しても、弦の蓄積量は減り続ける',26)
    label(46,84,'板の左右出力（200 ms）',17,'#9b3b26')
    label(280,84,'弦の蓄積量（瞬時）',17,'#146974')
    label(505,84,'三弦・二偏振　v76　0.1 s 基準　単位 dB',17)
    for i,(k,h) in enumerate([(68,4),(71,4),(68,6),(71,6)]):
        data=[r for r in rows if r['run_id']==f'{k}-two-96000' and int(r['h'])==h and float(r['sec'])<=3]
        x0=78+(i%2)*515
        y0=158+(i//2)*265
        x=lambda t:x0+t*145
        y=lambda db:y0-db*2.9
        label(x0,y0-22,('G♯4' if k==68 else 'B4')+f'    H{h}',19)
        for db in (0,-20,-40,-60):
            path([(x(0),y(db)),(x(3),y(db))],'#cdd5d5',1)
            label(x0-38,y(db)+5,str(db),14)
        for t in (0,1,2,3):
            label(x(t)-5,y(-60)+22,f'{t} s',14)
        path([(x(float(r['sec'])),y(10*math.log10(float(r['energy_J'])/float(data[0]['energy_J'])))) for r in data],'#146974',2.6)
        pts=[]
        for r in data:
            if int(r['valid']):
                pts.append((x(float(r['sec'])),y(float(r['rel_dB']))))
            elif pts:
                path(pts,'#9b3b26',2.6)
                pts=[]
        if pts:path(pts,'#9b3b26',2.6)
    label(45,678,'EXP-PNO-1808　独立モデルの計算値。測定床を下回る出力は非表示。B4のH6は3秒を判定から除外。',15)
    svg.append('</g></svg>')
    (root/'Decay.svg').write_text('\n'.join(svg),encoding='utf8')
