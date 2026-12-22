#!/usr/bin/env python3
# TK-1125 pause run, gates (a) (d) (e) (g) (h) of one grid; counts only, no $ printed.
import csv, sys
p = sys.argv[1]; D = "/data/tk1125/pause"
def rd(path, cells):
    out = {c: {} for c in cells}
    with open(path) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["cell"] in out and r["coin"] != "LYNUSDT": out[r["cell"]][(r["coin"], r["sd"], r["t_in_ms"], r["p_in"])] = r
    return out
N = {l.split("\t")[0]: l.split("\t")[1] for l in open(D + "/cells-read.tsv").read().split("\n")[1:] if l}
A = rd("%s/run/p%s/fills.tsv" % (D, p), N); ID = {n: c for c, n in N.items()}
R = rd("/data/tk1125/risk-reward/run/p%s/fills.tsv" % p, ("299", "167")); X = rd("/data/tk1125/spec6/run/p%s/fills.tsv" % p, ("4",))
bad = 0
for name, ref, netok in (("none", R["299"], 0), ("a1-p0", R["167"], 1), ("q0.25", X["4"], 0)):
    a = A[ID[name]]; net = [k for k in a if a[k]["how"] == "21"]
    d = [k for k in a.keys() & ref.keys() if any(a[k][c] != ref[k][c] for c in ("t_out_ms", "p_out"))]; lab = sum(a[k]["how"] != ref[k]["how"] and k not in d for k in a.keys() & ref.keys())
    only = [k for k in a.keys() ^ ref.keys()]
    left = [k for k in d + only if not (netok and any(k[0] == n[0] and abs(int(k[2]) - int(n[2])) < 600000 for n in net))]
    bad += bool(left) or not a
    print("p%s %s: %d / %d lots, differ %d, one side %d, netted %d, label only %d, unexplained %d -> %s" % (p, name, len(a), len(ref), len(d), len(only), len(net), lab, len(left), "ok" if not left and a else "FAILED"))
    for k in left[:4]: print("   ", k, a.get(k, {}).get("t_out_ms"), ref.get(k, {}).get("t_out_ms"))
early = 0
for c, n in N.items():
    if "-p" not in n: continue
    T = float(n.split("-p")[1]) * 1000
    early += sum(r["how"] == "4" and int(r["t_out_ms"]) - int(r["t_in_ms"]) < T for r in A[c].values())
print("p%s (d) stops before the end of the pause: %d -> %s" % (p, early, "ok" if not early else "FAILED")); bad += bool(early)
none = A[ID["none"]]; diff = 0; seen = 0; two = 0
for c, n in N.items():
    if n[0] != "a": continue
    S = float(n[1:].split("-")[0])
    for k, r in A[c].items():
        z = none.get(k)
        if z is None or float(z["mae_bps"]) <= -S * 100 + 2 or r["how"] == "21" or z["how"] == "21": continue
        seen += 1; diff += (r["t_out_ms"], r["p_out"]) != (z["t_out_ms"], z["p_out"])
print("p%s (e) untouched lots %d, leaving otherwise than without a stop %d -> %s" % (p, seen, diff, "ok" if not diff else "LOOK"))
print("p%s (g) second lots in a1-p1: %d" % (p, sum(int(r["lot"]) > 1 for r in A[ID["a1-p1"]].values())))
sys.exit(bool(bad))
