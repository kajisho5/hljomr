"""Report descriptive tails, common baselines and exact replay checks. Run after all batches."""
import sys,csv
from pathlib import Path
import numpy as np

def verify(d):
    def read(name):
        with (d/(name+'.csv')).open() as f:
            return list(csv.DictReader(f))
    def vals(rows,key):
        return np.array([float(x[key]) for x in rows])
    replay=read('Replay')
    assert len(replay)==12 and not vals(replay,'max_repeat').any()
    assert all(x['max_plugin_diff']=='NA' or float(x['max_plugin_diff'])==0 for x in replay)
    r=read('Residual')
    assert len(r)>3600 and max(vals(r,'clamps'))==0
    a=[x for x in r if x['limit']=='0']
    b=[x for x in r if x['limit']=='1']
    assert np.array_equal(vals(a,'resid_dB'),vals(b,'resid_dB'))
    for cc in [0,64,88,115,127]:
        for j in [0,1,2,3,4,7,8,11]:
            s=[x for x in a if x['case']==f'{cc}-{j}' and x['begin_ms']=='0' and x['end_ms']=='100']
            q={x['branch']:x for x in s}
            if cc in (0,127) or j==1:
                print(cc,j,*[round(float(q['base'][k]),3) for k in ['pre_dB','resid_dB']],*[round(float(q[x]['effect_dB']),3) for x in ('strings','felt','panel')])
    print('peak silence',max(vals(a,'silence_peak')))
    timing=read('Timing')
    assert len(timing)==130
    for cc in ('0','127'):
        s=[x for x in timing if x['cc64']==cc]
        print('timing',cc,[(x['gap_samples'],x['F_N'],x['residual_dB']) for x in s if x['gap_samples'] in ('12000','12048')],max(abs(vals(s[1:],'force_diff_N'))))
    seventh=read('Seventh')
    assert all(x['perturb_dB']=='-inf' for x in seventh if int(x['hit'])<7)
    print('7th',[(x['cc64'],x['hit'],x['perturb_dB']) for x in seventh if x['group'] in ('14','15') and x['hit'] in ('8','14')])
    with (d/'Summary.csv').open('w',newline='') as file:
        summary=csv.writer(file)
        summary.writerow('table mask rows median_abs_dB p90_abs_dB worst_abs_dB worst_key worst_hit worst_group penetration missed tension earlier_than_latency more_contacts force_gt20pct'.split())
        for name in ['Sequences','Action','Revised','RevisedSequence']:
            rows=read(name)
            if name=='Revised':rows+= [x for x in read('Action') if x['mask']=='15']
            reference=[x for x in rows if x['mask']=='15']
            for mask in sorted({x['mask'] for x in rows},key=int):
                q=[x for x in rows if x['mask']==mask]
                assert len(q)==len(reference)
                assert all(y.get(k)==x.get(k) for x,y in zip(q,reference) for k in ('cc64','scenario','group','key','hit','gap_ms','velocity'))
                if name=='Revised' and mask=='15':continue
                db=abs(vals(q,'delta_dB'))
                location=q[db.argmax()]
                record=[name,mask,len(q),*np.percentile(db,[50,90,100]),location.get('key',68),location.get('hit',2),location.get('group',location.get('scenario',location.get('cc64'))),sum(vals(q,'gap0_m')>0),sum(vals(q,'peak_N')<=0),sum(vals(q,'min_N')<0),sum(vals(q,'start_s')<0),sum(vals(q,'touches')>vals(reference,'touches')),sum(abs(vals(q,'peak_N')/vals(reference,'peak_N')-1)>.2)]
                summary.writerow(record)
                print(*record)
                if name=='Sequences' and mask in ('30','31'):
                    diff=np.median(vals([x for x in q if x['group']=='2' and x['hit']!='1'],'diff_dB'))
                    assert abs(diff-{'30':-38.01,'31':-20.08}[mask])<.005
    print('All replays, control order and residual checks passed. Failures of design gates remain in Summary.csv.')
if __name__=='__main__':verify(Path(sys.argv[1]))
