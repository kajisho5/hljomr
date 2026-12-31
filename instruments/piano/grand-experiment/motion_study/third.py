from run import *
from ref.restrike import dump

rows = []
for k, g in [(67, 233), (67, 232), (67, 234), (68, 251)]:
    for n in ["Pt", "Body", "Full"]:
        a = read(n, k, "Two" + str(g))
        x = read(n, k, "R" + str(g))
        i = (150 + g * 2) * 48
        assert np.max(abs(x[: i - 480] - a[: i - 480])) < 1e-8, (
            k,
            g,
            n,
            np.max(abs(x[: i - 480] - a[: i - 480])),
        )
        y = a[i : i + 35 * 48]
        r = x[i : i + 35 * 48] - y
        e = lambda v: np.sum(v * v)
        base = e(y) + e(r)
        c = np.sum(r * y) / np.sqrt(e(y) * e(r))
        q = dict(
            key=k,
            name=n,
            gap=g,
            correlation=c,
            cross_dB=db(e(y + r) / base),
            incrementOverPrev=db(e(r) / e(y)),
            totalOverPrev=db(e(y + r) / e(y)),
            incrementOverFirst=db(e(r) / e(x[7200 : 7200 + 35 * 48])),
            prevOverFirst=db(e(y) / e(x[7200 : 7200 + 35 * 48])),
        )
        rows.append(q)
        print(k, g, n, *np.round(list(q.values())[3:], 2))
dump(dest / "Third.csv", rows)
