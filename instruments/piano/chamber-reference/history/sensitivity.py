"""Same command-line arguments as sweep.py. Isolate the orientation of B differences."""
from sweep import np, table, take, ThreadPoolExecutor

def run(spec):
    k, value = spec
    model = "splay=" + str(value)
    _, meta, a, _ = take((k, 76, 96000, model))
    rows = []
    for i in range(6):
        m = a[:, i]
        early = (m[:, 0] >= .1) & (m[:, 0] <= .7)
        late = (m[:, 0] >= 1.4) & (m[:, 0] <= 3.)
        slopes = [np.polyfit(m[sel, 0], m[sel, 2], 1)[0] for sel in [early, late]]
        t = m[m[:, 0] == 3.][0]
        rows.append([k, value, i+1, *slopes, t[2], t[3], t[5], meta[3], meta[4]])
    return rows

if __name__ == '__main__':
    save = table('sensitivity', 'key dB_fraction H early_dB_s late_dB_s dP3_dB dE3_dB coherence3 residual growth')
    with ThreadPoolExecutor(2) as pool:
        for rows in pool.map(run, [(k, b) for k in [60, 62, 68, 71] for b in [-.06, -.03, -.015, -.0075, 0., .0075, .015, .03, .06]]):
            for row in rows:
                save(*row)
