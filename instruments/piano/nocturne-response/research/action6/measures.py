"""Isolated controls, scalar state replays, and simultaneous path measurements."""
import sys
import numpy as np
from run import META,ENERGY,PATHS,ratio

def cuts(m):
    res=m.table('Residual','case key cc64 pre target gap_samples held_ms off chord branch begin_ms end_ms limit pre_dB resid_dB effect_dB target_rms_dBFS peak clamps silence_peak')
    event=m.table('Contacts','case key mask branch'.split()+META+ENERGY)
    sweep=m.table('Timing','cc64 gap_samples velocity residual_dB F_N start_s contact_s force_diff_N residual_step_dB')
    def measure(label,k,cc,v,w,gap,h,off,chord,ablate):
        m.new(15,cc);m.wait(gap);m.send('save')
        def play(branch,v):
            m.send('clone')
            z,a=m.read(k,v,branch=branch)
            return z,a[576:].astype(float)
        _,blank=play('base',0);_,single=play('base',w);_,free=play('lift',0)
        assert np.isfinite(blank).all()
        m.prefix(k,gap,cc,v,h,off,chord)
        for branch in ('base strings side transverse fourth course panel case felt lever micro damper lift'.split() if ablate else ['base']):
            _,before=play('base' if branch=='lift' else branch,0)
            z,both=play(branch,0 if branch=='lift' else w)
            if branch!='lift':event([label,k,15,branch,*[z[q] for q in META+ENERGY]])
            for limit in [0,1]:
                a,b,c,d=[np.clip(x,-.95,.95) if limit else x for x in (both,before,single,blank)]
                residual=(a-b)-(c-d) if branch!='lift' else (a-b)-((np.clip(free,-.95,.95) if limit else free)-d)
                if branch=='base':
                    if not limit:r0=residual
                    else:r1=residual
                for l,r in [(0,35),(35,100),(0,100)]:
                    sl=slice(l*48,r*48)
                    rms=c[sl]-d[sl]
                    z0=residual[sl]
                    samples=np.stack([x[sl] for x in (both,before,single,blank)])
                    res([label,k,cc,v,w,gap,h,off,int(chord),branch,l,r,limit,ratio(b[sl],rms),ratio(z0,rms),ratio(z0-(r1 if limit else r0)[sl],rms),ratio(rms,np.ones_like(rms)),abs(samples).max(),(abs(samples)>.95).sum(),abs(blank[sl]).max()])
        return r0,single
    for cc in (0,64,88,115,127):
        for j,(v,w,h,g,o,c) in enumerate([(76,76,120,250,64,0),(76,76,120,251,64,0),(115,38,120,251,64,0),(38,115,120,251,64,0),(76,76,120,251,64,1),(76,76,120,251,1,0),(76,76,120,251,127,0),(76,76,0,60,64,0),(76,76,15,30,64,0),(76,76,30,60,64,0),(76,76,45,90,64,0),(76,76,3500,5500,64,0)]):
            measure(f'{cc}-{j}',68,cc,v,w,g*48,h,o,c,j<5 or cc in (0,127))
        print('done',cc,flush=True)
    for k in [55,57,60,62,71]:
        for cc in [0,127]:measure(f'key{k}-{cc}',k,cc,76,76,251*48,120,64,0,True)
    # One fixed state 8 samples before 250 ms. Clone, advance, then branch the target.
    for cc in [0,127]:
        m.new(15,cc);m.wait(12000-8);m.send('save')
        ctl=[]
        for j in range(65):
            m.send('clone');m.wait(j)
            _,blank=m.read(68,0)
            m.send('clone');m.wait(j)
            _,alone=m.read(68)
            ctl.append(alone.astype(float)-blank)
        m.prefix(68,12000-8,cc)
        for j in range(65):
            m.send('clone');m.wait(j)
            _,pre=m.read(68,0)
            m.send('clone');m.wait(j)
            z,both=m.read(68)
            r=(both.astype(float)-pre-ctl[j])[576:]
            f=z['peak_N']
            sweep([cc,12000-8+j,76,ratio(r,ctl[j][576:]),f,z['start_s'],z['active_s'],f-last_f if j else '',ratio(r-last,ctl[j][576:]) if j else ''])
            last_f=f;last=r

def touch(m):
    options=m.table('Action','scenario key cc64 gap_samples held_ms pre target off mask delta_dB diff_dB F_pct'.split()+META)
    snapshots=m.table('Approach','scenario key mask sample'.split()+PATHS[11:20])
    for k in [55,57,60,62,68,71]:
        for cc in (0,127):
            for j,(v,w,h,g) in enumerate([(0,76,0,0),(76,76,120,250),(76,76,120,251),(115,38,120,251),(38,115,120,251),(76,76,15,30),(76,76,30,60),(76,76,45,90),(76,76,0,60),(115,8,120,150),(115,38,115,120),(0,1,0,0),(0,127,0,0)]):
                for mask in [15,47,79,111]:
                    if v:m.prefix(k,g*48,cc,v,h,64,False,mask)
                    else:m.new(mask,cc)
                    detail=k in (60,68) and cc==127 and j in (0,2,3,5,9)
                    z,a=m.read(k,w,trace=detail)
                    if detail:
                        for n in range(576,920):snapshots([j,k,mask,n,*a[n,11:20]])
                    x=a[576:,:2].astype(float)
                    if mask==15:y=x;f=z['peak_N']
                    options([j,k,cc,g*48,h,v,w,64,mask,ratio(x,y),ratio(x-y,y),100*(z['peak_N']/f-1) if f else 'NA',*[z[q] for q in META]])
        print('touch',k,flush=True)
def perform(m,action):
    {'cuts':cuts,'touch':touch,'paths':paths,'revisit':revisit,'retire':retire}[action](m)



def paths(m):
    raw=m.table('Snapshots',['key','strike','sample']+PATHS)
    band=m.table('Spectra','key strike branch begin_ms end_ms path H1 H2 H3 H4 H5 H6 H456_H1_dB')
    fit=m.table('Dispersion','key f_equal f_star B f1_model f1_fit stretch_cent H1a H1b H1c spread_cent error_max_cent count')
    verify=m.table('Replay','key strike max_repeat max_player_mono_diff max_plugin_diff')
    for k in (68,71,57,60,62,55):
        for hit in [1,2]:
            if hit==1:m.new(15,0);m.send('save')
            else:m.prefix(k,251*48,127)
            for branch in ['base','drag80','drag120','load80','load120'] if hit==1 else ['base']:
                m.send('clone')
                z,x=m.read(k,n=144576,branch=branch,trace=True)
                if branch=='base':
                    for j in list(range(0,575,24))+list(range(575,1152))+[1536,2976,5376,10175,48575,144575]:
                        raw([k,hit,j,*x[j]])
                    m.send('clone')
                    _,replay=m.read(k,n=144576)
                    assert np.array_equal(x[:,:2],replay)
                f0=440*2**((k-69)/12)
                if hit==1 and branch=='base':
                    # Isolate the unsplit string in modal coordinates, before bridge loading.
                    fr=np.array([z[f'f{i}'] for i in range(1,15)])
                    n=np.arange(1,len(fr)+1)[fr>0];fr=fr[fr>0]
                    d,c=np.polyfit(n*n,(fr/n)**2,1)
                    fs=c**.5
                    model=n*np.sqrt(c+d*n*n)
                    abc=[z[f'H1{j}'] for j in 'abc']
                    fit([k,f0,fs,d/c,fr[0],model[0],1200*np.log2(fr[0]/f0),*abc,1200*np.log2(max(abc)/min(abc)),abs(1200*np.log2(fr/model)).max(),len(fr)])
                y=x[:,2:5]
                mid=x[:,:2].mean(axis=1)
                mono=(y[:,0]+.68*y[:,1]+.86*y[:,2]+(.68*y[:,0]+y[:,1]+.86*y[:,2]))*.5
                a,b,c,d=[np.pad(mono[:-i],(i,0)) for i in (82,149,322,446)]
                side=(.30*(a-b)+.15*(c-d)+.36*(y[:,0]-y[:,1]))*7.15
                player=x[:,:2]+np.column_stack([side,-side])
                if branch=='base':
                    dp='NA'
                    if hit==1 and k in (68,71) and len(sys.argv)==5:
                        from pathlib import Path
                        plugin=np.load(Path(sys.argv[4])/f'Live-{k}.npy',mmap_mode='r')
                        dp=abs(plugin[7200:7200+144000]-x[576:,:2]).max()
                    verify([k,hit,np.max(abs(x[:,:2]-replay)),np.max(abs(player.mean(axis=1)-mid)),dp])
                # Orthogonal readouts and coherent sums of identical trajectories.
                banks={'Stage':x[:,:2],'Player':player,'mono':mid[:,None],
                       'sum_modal':x[:,20:26],'sum_pair':x[:,[20,34,36]],'sum_P':x[:,42:51],'sum_case':x[:,51:61]}
                for name in ['low','high','board','Fbridge','Vbridge','direct','panel','case','force','v1','v1b','third','v2','v2b','pol3','pol4','orth','v3','v4','v5','v6']:
                    j=PATHS.index(name)
                    banks[name]=x[:,j:j+1]
                for l,r in [(0,35),(35,180),(180,650),(750,1000),(2800,3000)]:
                    length=(r-l)*48
                    f=np.fft.rfftfreq(length,1/48000)
                    half=min(.4*f0,11+.075*f0)
                    slices=[abs(f-i*f0)<=half for i in range(1,7)]
                    sl=slice(576+48*l,576+48*r)
                    window=np.hanning(length)[:,None]
                    for name,data in banks.items():
                        u=data[sl].astype(float)
                        power=(np.abs(np.fft.rfft(u*window,axis=0))**2).sum(axis=1)*2/(length*(window**2).sum())
                        bins=[power[s].sum() for s in slices]
                        db=[float(10*np.log10(a)) if a>0 else 'NA' for a in bins]
                        ratio_db=float(10*np.log10(sum(bins[3:])/bins[0])) if bins[0] and sum(bins[3:]) else 'NA'
                        band([k,hit,branch,l,r,name,*db,ratio_db])
        print('paths',k,flush=True)



def revisit(m):
    import csv
    priors=list(csv.DictReader((m.out/'Action.csv').open()))
    controls=[r for r in priors if r['mask']=='15']
    emit=m.table('Revised',list(controls[0]))
    for q in controls:
        k,cc,g,h,v,w=(int(q[f]) for f in ['key','cc64','gap_samples','held_ms','pre','target'])
        for mask in [15,175,207]:
            if v:m.prefix(k,g,cc,v,h,64,False,mask)
            else:m.new(mask,cc)
            z,a=m.read(k,w)
            x=a[576:].astype(float)
            if mask==15:
                y=x;f=z['peak_N'];assert f==float(q['peak_N'])
                continue
            emit([q['scenario'],k,cc,g,h,v,w,64,mask,ratio(x,y),ratio(x-y,y),100*(z['peak_N']/f-1) if f else 'NA',*[z[f] for f in META]])
    seq=m.table('RevisedSequence','mask cc64 gap_ms hit velocity delta_dB diff_dB F_pct'.split()+META)
    for gap,cc,acc in [(250,0,False),(251,127,False),(250,127,False),(250,88,False),(330,115,True)]:
        ref={}
        for mask in [15,175,207]:
            m.new(mask,cc)
            for j in range(9):
                v=[115,38,38,38,76,115,38,38,38][j] if acc else 76
                z,a=m.read(68,v,5760)
                x=a[576:5376].astype(float)
                if mask==15:ref[j]=(z['peak_N'],x)
                f,y=ref[j]
                seq([mask,cc,gap,j+1,v,ratio(x,y),ratio(x-y,y),100*(z['peak_N']/f-1),*[z[q] for q in META]])
                m.off(68,64);m.wait(48*gap-5760)

def retire(m):
    import csv
    with (m.out/'Revised.csv').open() as f:
        prior=[r for r in csv.DictReader(f) if r['mask']=='207' and r['scenario'] in ('3','9','11')]
    emit=m.table('Retirement','key cc64 scenario before_dB after_dB before_s after_s before_N after_N gap0_m')
    for row in prior:
        k,cc,v,w,g,h=(int(row[q]) for q in ('key','cc64','pre','target','gap_samples','held_ms'))
        for mask in (15,207):
            if v:m.prefix(k,g,cc,v,h,64,False,mask)
            else:m.new(mask,cc)
            z,a=m.read(k,w)
            if mask==15:y=a[576:]
        emit([k,cc,row['scenario'],row['delta_dB'],ratio(a[576:],y),row['active_s'],z['active_s'],row['peak_N'],z['peak_N'],z['gap0_m']])
