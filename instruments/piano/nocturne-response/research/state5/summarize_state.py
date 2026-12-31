"""Read temporary stereo tracks. Keep a small set of 24-bit isolated examples."""
import csv
from pathlib import Path
import wave
import numpy as np

def power(x):
    return float(np.mean(np.square(x)))

def ratio(x,ref):
    a,b=power(x),power(ref)
    return 10*np.log10(a/b) if a>0 and b>0 else None

def peakdelta(a,b):
    return float(np.max(np.abs(a-b)))

def analyze(tmp,out):
    cases={}
    with (out/'branches.csv').open() as table:
        for r in csv.DictReader(table):
            cases.setdefault(r['case'],{})[r['branch']]=r
    mix=[]
    win=slice(576,576+4800)
    tail=slice(576+4800,None)
    with (out/'separation.csv').open('w',newline='') as f:
        writer=csv.writer(f)
        writer.writerow(['case','branch','pre_db','linear_residual_db','postclamp_residual_db',
                         'diff_from_both_db','diff_from_both_tail_db','max_abs_diff','delta_peak_N','delta_time_us','delta_work_J',
                         'effect_matched_db','lift_only_db','after_lift_db'])
        for case,rows in cases.items():
            a={key:np.fromfile(tmp/f'{case}_{key}.raw',dtype='<f4').reshape(-1,2).astype(float)
               for key in rows}
            assert all(x.shape==(10176,2) and np.isfinite(x).all() for x in a.values())
            both,prior,only,silent=[a[t] for t in ['both','first','only','silent']]
            added=(prior+only-silent)
            c=lambda z: np.clip(z,-.95,.95)
            actual=both-prior-only+silent
            residual=c(both)-c(prior)-c(only)+c(silent)
            toref=lambda y:ratio(y[win],only[win])
            if case in ['usual','open','long']:
                mix.extend([np.concatenate((z,np.zeros((4608,2)))) for z in (prior,only,added,both,actual)])
            lift=a['lift']-prior-a['freeLift']+silent
            for k,x in a.items():
                ctl=tmp/f'{case}_{k}_omit.raw'
                matched=None
                if k not in {'first','only','silent','freeLift','both','lift'}:
                    omission=np.fromfile(ctl,dtype='<f4').reshape(-1,2).astype(float)
                    assert np.isfinite(omission).all()
                    matched=toref(x-omission-both+prior)

                def diff(fld):return float(rows[k][fld])-float(rows['both'][fld])
                row=lambda v: '' if v is None else f'{v:.12g}'
                writer.writerow([case,k,*map(row,[toref(prior),toref(actual),toref(residual),toref(x-both),
                              ratio((x-both)[tail],only[tail]),peakdelta(x,both)]),
                              *([diff(col) for col in ['peak_N','contact_us','work_J']] if k not in ['silent','first','lift','freeLift'] else ['','','']),
                              *map(row,[matched,toref(lift),toref(actual-lift)])])
    y=np.concatenate(mix)
    assert abs(y).max()<0.999
    with wave.open(str(out/'Separation.wav'),'wb') as h:
        h.setparams((2,3,48000,0,'NONE',''))
        pcm=np.rint(y*(1<<23)).astype('<i4').view('u1').reshape(-1,4)[:,:3]
        h.writeframes(pcm.tobytes())

if __name__=='__main__':
    import sys
    analyze(*map(Path,sys.argv[1:]))
