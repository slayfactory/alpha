# Glue: TK-1125 PS-1494 gates 1 and 2: the distinct entries of the site book (hilook.pkl, a list of dicts) as a table `coin sd t m1 h1`; computes nothing.
import pickle
import sys

rows = pickle.load(open(sys.argv[1], "rb"))
seen = {}
for r in rows:
    if r["coin"] != "LYNUSDT":
        seen.setdefault((r["coin"], r["sd"], r["t"]), (r["run1m"], r["run1h"]))
with open(sys.argv[2], "w") as f:
    f.write("coin\tsd\tt\tm1\th1\n")
    for (coin, sd, t), (m1, h1) in sorted(seen.items()):
        f.write(f"{coin}\t{sd}\t{t}\t{m1}\t{h1}\n")
print(len(seen))
