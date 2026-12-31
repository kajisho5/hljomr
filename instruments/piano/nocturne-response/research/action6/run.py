"""Run the action6 scalar laboratory into a new output directory. NumPy only."""
import sys,csv,subprocess,hashlib,shutil
from pathlib import Path
import numpy as np
META='hit_m_s width_m gap0_m max_face0_m start_s peak_N min_N active_s touches vA_m_s vB_m_s workA_J workB_J loadA_J loadB_J timeA_s timeB_s hitsA hitsB history_J compression start_x_m jack check lever letoff_x_m letoff_v_m_s arrival_x_m'.split()
ENERGY='main_J pol_J side_J panel_J case_proxy course_proxy fourth_J'.split()
NAMES=META+ENERGY+[f'f{j}' for j in range(1,15)]+['H1a','H1b','H1c']
PATHS='StageL StageR low high board Fbridge Xbridge Vbridge direct panel case hammer_x hammer_v force gapA gapB vA vB FA FB'.split()+[f'v{j}' for j in range(1,15)]+' v1b v2b third orth duplex1 duplex2 pol3 pol4'.split()+[f'P{j}' for j in range(9)]+[f'B{j}' for j in range(10)]+' x1a x1b x1c xpol3 xpol4'.split()
class Meter:
    def __init__(self,exe,out):
        self.out=out
        self.p=subprocess.Popen([exe],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
        self.handles=[]
        self.sig=hashlib.sha256()
    def table(self,name,header):
        f=(self.out/(name+'.csv')).open('x',newline='')
        self.handles.append(f)
        w=csv.writer(f)
        w.writerow(header.split() if isinstance(header,str) else header)
        return w.writerow
    def send(self,cmd):
        b=(cmd+'\n').encode()
        self.p.stdin.write(b)
        self.sig.update(b)
    def read(self,key,vel=76,n=5376,branch='base',trace=False):
        self.send(f'read {key} {vel} {n} {branch} {int(trace)}')
        self.p.stdin.flush()
        l,m=map(int,self.p.stdout.readline().split())
        assert l==len(NAMES) and m==(len(PATHS) if trace else 2)
        z=np.frombuffer(self.p.stdout.read(l*8),'<f8')
        a=np.frombuffer(self.p.stdout.read(n*m*4),'<f4').reshape(n,m)
        assert np.isfinite(z).all() and np.isfinite(a).all()
        return dict(zip(NAMES,z.tolist())),a
    def close(self):
        self.p.stdin.close()
        assert self.p.wait()==0
        for f in self.handles:f.close()
    def new(self,mask,cc):self.send(f'new {mask} {cc}')
    def on(self,k,v):self.send(f'on {k} {v}')
    def off(self,k,v):self.send(f'off {k} {v}')
    def wait(self,n):self.send(f'wait {n}')
    def prefix(self,k,gap,cc,v=76,held=120,off=64,chord=False,mask=15):
        self.new(mask,cc)
        keys=[k,k-5,k-12] if chord else [k]
        for j in keys:self.on(j,v)
        if held>0:
            self.wait(held*48)
            for j in keys:self.off(j,off)
        self.wait(gap-held*48)
        self.send('save')
def ratio(x,y):
    a,b=[np.sum(np.square(z,dtype=float)) for z in (x,y)]
    return float(10*np.log10(a/b)) if a*b else -np.inf if b else np.nan
def seq(m):
    emit=m.table('Sequences','mask group key cc64 hit interval_samples velocity delta_dB diff_dB delta_F_N prev_diff_dB'.split()+META)
    pert=m.table('Seventh','cc64 group hit interval_samples perturb_dB delta_dB peak_delta_N')
    ref={}
    original=[(68,250,0),(68,251,127),(68,250,127),(68,250,88),(57,180,0),(60,330,64),(68,330,115),(71,150,0)]
    for mask in [15,31,14,30,47,79,111]:
        m.new(mask,0)
        for j,(key,h,cc) in enumerate(original+[(68,150,0),(68,180,127),(68,330,127),(68,500,0),(68,0,127),(68,250,0),(68,250,127)],1):
            if j<=8:
                m.send(f'cc {cc}')
                if j>1:m.wait(7200)
            else:m.new(mask,cc)
            total=7200
            last=None
            for i in range(1,10 if j<=8 else 15):
                v=76 if j not in (6,7,8) else [115,38,38,38,76,115,38,38,38][i-1]
                gap=48*(h or [150,181,250,251,330,500,176,190,313,270,201,303,500,333][i-1])
                z,a=m.read(key,v,5760)
                x=a[576:5376].astype(float)
                if mask==15:ref[j,i]=z,x
                r,y=ref[j,i]
                emit([mask,j,key,cc,i,gap,v,ratio(x,y),ratio(x-y,y),z['peak_N']-r['peak_N'],ratio(x-last,x) if last is not None else '',*[z[s] for s in META]])
                m.off(key,64)
                total+=5760
                if j<=8 and i==9:
                    m.wait(3220*48-total);m.send('cc 0');m.wait(780*48)
                else:
                    m.wait(gap-5760);total+=gap-5760
                last=x
        print('mask',mask,flush=True)
    for j in range(9,16):
        key,h,cc=[(68,150,0),(68,180,127),(68,330,127),(68,500,0),(68,0,127),(68,250,0),(68,250,127)][j-9]
        m.new(15,cc)
        for i in range(1,15):
            gap=48*(h or [150,181,250,251,330,500,176,190,313,270,201,303,500,333][i-1])
            z,a=m.read(key,100 if i==7 else 76,5760)
            x=a[576:5376].astype(float)
            r,y=ref[j,i]
            pert([cc,j,i,gap,ratio(x-y,y),ratio(x,y),z['peak_N']-r['peak_N']])
            m.off(key,64);m.wait(gap-5760)
if __name__=='__main__':
    exe,out=map(Path,sys.argv[1:3])
    out.mkdir(parents=True,exist_ok=True)
    action=sys.argv[3]
    m=Meter(exe,out)
    try:
        if action=='seq':seq(m)
        else:
            from measures import perform
            perform(m,action)
    finally:m.close()
    manifest=m.table('Input-'+action,'type source command_sha256 exe_sha256')
    manifest(['S','44a55e4',m.sig.hexdigest(),hashlib.sha256(exe.read_bytes()).hexdigest()])
    m.handles[-1].close()
    print('disk free GB',shutil.disk_usage(out).free/1e9)
