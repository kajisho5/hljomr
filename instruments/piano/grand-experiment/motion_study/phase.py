from run import *
from ref.restrike import dump

rows = []
for k in [67, 68]:
    for n in ["Pt", "Body", "Motion", "Full"]:
        a = read(n, k, "Solo")
        for g in [232, 233, 234, 250, 251, 252]:
            x = read(n, k, "R" + str(g))
            i = (150 + g) * 48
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
                incrementOverSolo=db(e(r) / e(y)),
                totalOverSolo=db(e(y + r) / e(y)),
            )
            rows.append(q)
        print(
            k,
            n,
            "cross",
            *np.round([q["cross_dB"] for q in rows[-6:]], 2),
            "increment",
            *np.round([q["incrementOverSolo"] for q in rows[-6:]], 1),
        )
dump(dest / "Second.csv", rows)
