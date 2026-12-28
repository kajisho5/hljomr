"""Aggregate the public numeric tables, without audio or private dependencies."""
from collections import defaultdict
from contextlib import contextmanager
from probes import rows, by_note, root, cols, LAYERS, csv, np

@contextmanager
def table(name, header):
    with (root/name).open("w") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(header)
        yield out.writerow

def chan(name, other):
    return {(int(r['key']),int(r['v'])): r for r in rows(name)
            if r["status"] == "ok" and r["side"] == ("L" if (int(r["key"]) >= 60) == other else "R")}

def value(row):
    return np.array([float(row[c]) for c in cols])

def delta(model, ref):
    assert set(ref) <= set(model)
    return {k:value(model[k])-value(ref[k]) for k in ref}

def means(d, lo=21, hi=108, v=0):
    a=np.array([x for (k,t),x in d.items() if lo<=k<=hi and (not v or t==v)])
    return [len(a),*np.round(abs(a).mean(0),4),*np.round(a.mean(0),4)]

def label(k):
    return 'C C♯ D D♯ E F F♯ G G♯ A A♯ B'.split()[k%12]+str(k//12-1)

header=['n',*['mae_'+c for c in cols],*['bias_'+c for c in cols]]
models=['mic500','first','mic800']
ref=by_note('ref.csv')
assert len(ref)==260
with table('scores.csv',['side','model','lo','hi','v',*header]) as put:
    for other in [True, False]:
        src=chan('ref.csv',other)
        assert src.keys()==ref.keys()
        data={name:chan(name+'.csv',other) for name in models}
        assert all(len(m)==264 for m in data.values())
        ds={name:delta(m,src) for name,m in data.items()}
        for name,d in ds.items():
            for lo,hi in [(21,108),(21,44),(45,59),(60,76),(77,94),(95,108)]:
                for v in [0,*LAYERS]:
                    put(['opposite' if other else 'primary',name,lo,hi,v,*means(d,lo,hi,v)])
assert src==ref

with table('registers.csv',['id','model','lo','hi','ff','mf','pp',*header]) as put:
    for start,name in [(501,'mic500'),(776,'mic800')]:
        for i in range(25):
            lo,hi=21+i*88//25,20+(i+1)*88//25
            counts=[sum(lo<=k<=hi and vel==v for k,vel in ref) for v in LAYERS]
            put([start+i,name,lo,hi,*counts,*means(ds[name],lo,hi)])

with (root/'KEYS.md').open('w') as f:
    print('''# 88鍵 × 3強度　Steinway B との距離

> A0・A♯0・B0の強打とB0・C1の弱打は[再検査](BALANCE.md)で保留。最新の[全鍵表](targets.csv)では実測と推定を分けた。

同じ鍵の強打・中打・弱打の順。数値はモデルから録音を引いた差（dB）。左が実験500、右が800。正なら録音より強く、負なら弱い。太字は差の絶対値が縮んだ箇所。倍音比はA2で基準が変わる。後半の列は20〜180 msに対する相対音量。収音や雑音の差も含む。[方法と制約](README.md) ｜ [録音の値](ref.csv) ｜ [800の値](mic800.csv)

|鍵|MIDI|打鍵|倍音比|最初20 ms|200〜360 ms|440〜600 ms|880〜1040 ms|
|---|---:|---|---:|---:|---:|---:|---:|''',file=f)
    for k in range(21,109):
        for v in LAYERS:
            cells=[label(k),str(k),LAYERS[v]]
            if (k,v) in ref:
                for a,b in zip(ds['mic500'][k,v],ds['mic800'][k,v]):
                    s=f'{a:+.2f} → {b:+.2f}'
                    cells.append('**'+s+'**' if abs(b)<abs(a) else s)
            else:
                cells+=['ffと重複' if k==102 else '欠測']+['—']*4
            print('|'+ '|'.join(cells)+'|',file=f)
for name,m in data.items():
    rev=[k for k in range(21,109) if not float(m[k,38]['rms'])<float(m[k,76]['rms'])<float(m[k,115]['rms'])]
    print(name,'reversals',rev)
for key in cols:
    j=cols.index(key)
    print(key,sum(abs(ds['mic800'][k][j])<abs(ds['mic500'][k][j]) for k in ref))
index=defaultdict(list)
for file,metric in [('registers','mae_upper'),('probes','upper_delta'),('scale','tension'),
                    ('plate','relative_error_300_1200'),('placements','attack'),
                    ('speed','mean_ms'),('perform','peak')]:
    for row in rows(file+'.csv'):
        index[int(row['id'])].append((file,metric,float(row[metric])))
assert sorted(index)==list(range(501,801))
with table('INDEX.csv',['id','source','rows','metric','minimum','mean','maximum']) as put:
    for i,g in sorted(index.items()):
        names,metrics,values=zip(*g)
        assert len(set(names))==len(set(metrics))==1
        put([i,names[0]+'.csv',len(g),metrics[0],min(values),round(np.mean(values),6),max(values)])
