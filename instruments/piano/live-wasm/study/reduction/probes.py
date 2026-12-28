"""Summarize the Rust sweep from transient, per-study raw buffers."""
from measure import *

def rows(name):
    with (root/name).open() as f:
        return list(csv.DictReader(f))

def by_note(name):
    return {(int(x['key']),int(x['v'])):x for x in rows(name)
        if x['side'] in ('S','R' if int(x['key'])>=60 else 'L') and x['status']=='ok'}

def probes(path):
    base=by_note('sum500.csv')
    out=csv.writer(sys.stdout,lineterminator='\n')
    out.writerow('id x y key v ms contact_ms bridge taps upper attack rms upper_delta attack_delta rms_delta late'.split())
    for g in [526,576,601,626,676]:
        m=list(csv.reader((path/f'{g}.log').open()))
        data=np.fromfile(path/f'{g}.dat','<f4').reshape(len(m),-1)
        assert len(set(row[0] for row in m))==25
        for line,a in zip(m,data,strict=True):
            k,v=map(int,line[3:5])
            ref=base[k,v]
            # Pad only after the analysis interval. Late is measured on the long sweep alone.
            t=inspect(np.pad(a.astype(float),(0,57600-len(a))),48000,k)
            assert t[9]+(600 if g==676 else 180)<=len(a)/48
            vals=[t[0],t[1],t[5]]
            delta=[round(x-float(ref[key]),3) for x,key in zip(vals,['upper','attack','rms'])]
            out.writerow([*line,*vals,*delta,t[3] if g==676 else ''])

if __name__=='__main__':probes(Path(sys.argv[1]))
