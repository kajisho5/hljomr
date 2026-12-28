"""EXP701–725. Identical placements and duet for both engines."""
from measure import *
def place(host,frames):
    buf=subprocess.check_output(['node',host,'duet','matrix'],input=np.repeat(frames,25,axis=0).tobytes())
    audio=np.frombuffer(buf,'<f4').reshape(len(frames),25,57600,2)
    assert np.isfinite(audio).all()
    return audio

def main():
    writer=csv.writer(sys.stdout,lineterminator='\n')
    writer.writerow(['id','dx','height','source','key','side',*cols,'rms'])
    for arg in sys.argv[2:]:
        name,path=arg.split('=',1)
        data=np.memmap(path,dtype='<f4',mode='r',shape=(264,57600,3))
        for k in [32,60,86,108]:
            x=place(sys.argv[1],data[k-21:k-20])[0]
            for i,a in enumerate(x):
                for s,y in enumerate(a.T):
                    writer.writerow([701+i,(i%5-2)*12,[-30,-15,12,20.32,36][i//5],name,k,'LR'[s],
                        *inspect(y.astype(float),48000,k)[:6]])
if __name__=='__main__':main()
