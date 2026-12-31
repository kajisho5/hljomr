# Supply a separate local reference (48 kHz stereo float NPY, zero host latency)
# and the parent of the five experiment directories. No external I/O.
import sys,csv
from pathlib import Path
import numpy as np
w=Path(sys.argv[1]);o=Path(sys.argv[3]);o.mkdir(parents=True,exist_ok=True)
events=[];notes=[]
t=.15
for v in (76,38,115):
 for k in [68,71,60,62,57,55,48,65,69,70,72,73,76,84,96,33,36]:
  length=9 if v==76 and k in (68,71) else 3.5 if v==76 else .45
  notes.append((k,v,round(t*48000)))
  events.extend([(t,144,k,v),(t+length,128,k,64)])
  t+=length+(.85 if v==76 else .5)
z='\n'.join(' '.join(map(str,[round(t*48000),*e])) for t,*e in events)+f'\n{round(t*48000)+576} 0 0 0\n'
def measure(x):
 data=[]
 for k,v,t in notes:
  y=x[t:t+9600]
  for j in range(7 if v==76 else 1):
   a=t+(j*24000-4800 if j else 0)
   P=np.sum(abs(np.fft.rfft(x[a:a+9600]*np.hanning(9600)[:,None],axis=0)/4800)**2,1)
   f=440*2**((k-69)/12);hz=np.arange(len(P))*5
   for h in range(1,7):
    dist=abs(hz-h*f);mask=dist<min(.4*f,11+.075*f)
    db=10*np.log10(1e-30+P[mask].sum())
    snr=db-10*np.log10(1e-30+np.median(P[(dist>65)&(dist<145)])*mask.sum())
    data.append([k,v,j/2 if j else .1,h,db,snr,int(db>-110 and snr>18)])
 return np.array(data)
def table(m):
 r=m[(m[:,0]>=48)&(m[:,0]<=72)&(m[:,1]==76)].reshape(-1,7,6,7)
 return r[:,1:,:,4]-r[:,:1,:,4],(r[:,1:,:,6]*r[:,:1,:,6])>0
a={'Dry':measure(np.load(sys.argv[2],mmap_mode='r'))}

for key,folder,count in [('x','scan',12),('f','freq',5),('z','third',5),('u','follow',4),('m','relax',4)]:
 for i in range(count):
  a[key+str(i)]=np.loadtxt(w/folder/f'x{i}.csv',delimiter=',',skiprows=1)
t={n:table(m) for n,m in a.items()}
def write(f,h,rows):
 with open(o/f,'w',newline='') as stream:
  writer=csv.writer(stream);writer.writerow(h.split());writer.writerows(rows)
rows=[]
for n,(y,v) in t.items():
 base=t['Dry'][1]&t['x0'][1]
 ok=base&v
 for j in [None,0,1,2,3,4,5]:
  mask=ok.copy()
  if j is not None:mask[:,np.arange(6)!=j,:]=False
  for h in [0,2,3]:
   use=mask.copy()
   if h==3:use[:,:,:3]=False
   else:use[:,:,np.arange(6)!=h]=False
   e=abs(y-t['Dry'][0]);r=abs(t['x0'][0]-t['Dry'][0])
   ki,ti,hi=np.unravel_index(np.argmax(np.where(use,e,-1)),e.shape)
   rows.append([n,'all' if j is None else (j+1)/2,'H456' if h==3 else 'H'+str(h+1),use.sum(),int((base&~v)[:,:,3:].sum()),*np.round([*np.percentile(r[use],[50,90,100]),*np.percentile(e[use],[50,90,100])],3),notes[ki][0],(ti+1)/2,hi+1])
   if h==3 and j in [None,1,5] and n in ['x0','z0','u0','u1','u2','u3','m0','m1','m2','m3']:print(n,j,*rows[-1][3:11])
write('Paired.csv','variant seconds harmonics n lost456all R4median R4p90 R4max median p90 max worstKey worstT worstH',rows)

def onset(x):
 p=(abs(np.fft.rfft(x*np.hanning(7680)[:,None],axis=1))**2).sum(axis=2)
 return 10*np.log10(p[:,305:].sum(1)/p.sum(1))
ref=np.load(sys.argv[2],mmap_mode='r')
ab={'Dry':onset(np.stack([ref[t+1536:t+9216] for k,v,t in notes]))}
for name,folder in [('u','follow'),('m','relax')]:
 for i in range(4):ab[name+str(i)]=onset(np.load(w/folder/f'att{i}.npy',mmap_mode='r'))
write('AttackHF.csv','key v '+' '.join(ab),[[k,v,*[z[i] for z in ab.values()]] for i,(k,v,_) in enumerate(notes)])
for n,x in ab.items():print(n,[round(float(np.median(abs(x[i:i+11]-ab['Dry'][i:i+11]))),3) for i in (0,17,34)])
