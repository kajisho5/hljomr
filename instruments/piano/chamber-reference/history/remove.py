"""Second-launch tests. Same command-line arguments as sweep.py."""
import subprocess as sp
from sweep import EXE, A, np, table, ThreadPoolExecutor

SR = 96000

def run(spec):
    k, gap = spec
    start = round(gap * SR)

    def branch(mask):
        cmd = [EXE, str(k), "76", str(SR), str(gap+.25), A, str(gap), str(mask)]
        p = sp.run(cmd, capture_output=True, check=True)
        x = np.frombuffer(p.stdout, "<f4").reshape(-1,5)[start:].astype(float)
        assert np.isfinite(x).all()
        _, loss, data = p.stderr.rstrip().rsplit(b"\n", 2)
        meta = np.fromstring(data.decode(), sep=",")
        return x, float(loss), meta[3], meta[4]

    arms = [branch(m) for m in [0, 1, 2, 3, 4, 7]]
    y = arms[0][0]
    output = []
    for mask, (z, loss, defect, gain) in zip([0, 1, 2, 3, 4, 7], arms):
        def relative(a, b):
            return np.sqrt(np.mean((a-b)**2)/np.mean(b*b))
        output.append([k,gap,mask,loss,z[:,2].max(),
            relative(z[:,2], y[:,2]),relative(z[:7680,:2], y[:7680,:2]),defect,gain])
    assert abs(arms[-1][1]-arms[4][1]-arms[3][1])<1e-12
    return output

if __name__ == "__main__":
    save = table('remove','key gap mask removed_J peak_N rel_force_diff rel_audio_diff residual growth')
    with ThreadPoolExecutor(2) as pool:
        for rows in pool.map(run, [(k, gap) for k in [68,71] for gap in [.15,.25,.251,1.,5.5]]):
            for row in rows:
                save(*row)
            print(rows[0][:2],flush=True)
