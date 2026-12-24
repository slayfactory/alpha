# Glue: TK-1125, the re-exported run against the served one: every file of the run directory and every field of its index, apart from `mfe` / `mae`.
#   python3 moves_diff.py <served run dir> <new run dir>
import json
import os
import sys

A, B = sys.argv[1], sys.argv[2]
files = lambda d: {os.path.relpath(os.path.join(r, f), d) for r, _, fs in os.walk(d) for f in fs}
a, b = files(A), files(B)
idx = os.path.join("trades", "index.json")
same = [f for f in a & b if f != idx and open(os.path.join(A, f), "rb").read() == open(os.path.join(B, f), "rb").read()]
differ = sorted(a & b - set(same) - {idx})
print(f"files: served {len(a)}, new {len(b)}, only served {len(a - b)}, only new {len(b - a)}; byte-equal apart from the index {len(same)}, differing {len(differ)} {differ[:5]}")
x, y = (json.load(open(os.path.join(d, idx), encoding="utf-8")) for d in (A, B))
moved = dict(trades=0, pairs=0)


def cut(j, count):
    out = json.loads(json.dumps(j))
    for row in out["trades"]:
        for c in ("mfe", "mae"):
            row[j["cols"].index(c)] = None
    for rows in out["pairs"]["rows"].values():
        for row in rows:
            for c in ("mfe", "mae"):
                row[j["pairs"]["cols"].index(c)] = None
    return out


mi = [x["cols"].index(c) for c in ("mfe", "mae")]
moved["trades"] = sum(any(r[i] != s[i] for i in mi) for r, s in zip(x["trades"], y["trades"]))
pi = [x["pairs"]["cols"].index(c) for c in ("mfe", "mae")]
moved["pairs"] = {k: sum(any(r[i] != s[i] for i in pi) for r, s in zip(v, y["pairs"]["rows"][k])) for k, v in x["pairs"]["rows"].items()}
p, q = cut(x, 0), cut(y, 0)
keys = sorted(k for k in set(p) | set(q) if json.dumps(p.get(k), sort_keys=True) != json.dumps(q.get(k), sort_keys=True))
print(f"index: trades {len(x['trades'])} / {len(y['trades'])}; keys differing apart from mfe / mae: {keys}; rows with another mfe or mae: {moved}")
