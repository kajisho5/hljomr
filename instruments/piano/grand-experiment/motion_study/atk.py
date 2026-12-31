from run import *

cols = [
    "H2_0.1",
    "H3_0.1",
    "H4_0.1",
    "H5_0.1",
    "H6_0.1",
    "H7_0.1",
    "H8_0.1",
    "on",
    "edge",
    "lr",
    "mono",
    "body_hf",
]
for k in [68, 60, 57, 65, 69, 71]:
    for n in ["Pt", "Body"] + sys.argv[1:]:
        try:
            y = feat(read(n, k), k, "76")
        except FileNotFoundError:
            continue
        print(k, n, *np.round([y[q] for q in cols], 1))
