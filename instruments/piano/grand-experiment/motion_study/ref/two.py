from capture import *
from restrike import dump

rows = []
for k, g in [(67, 233), (67, 232), (67, 234), (68, 251)]:
    rows.append(capture(f"{k}-Two{g}", k, [150, 150 + g]))
dump(w / "two.csv", rows)
