"""step 2b test: (1) default path of the new walls.py == old on one coin-day (detect) and on 2a forced frames; (2) 2b frames on the nfdiag sample."""
import csv, json, random, subprocess, sys
import numpy as np
NEW, OLD = "/tmp/c2b", "/data/tk956/code/tk956"
mode = sys.argv[1]
sys.path.insert(0, NEW if mode in ("new", "b") else OLD)
import apply as A, walls
S = {(r["sym"], r["sig_abs"]): r for r in csv.DictReader(open("/data/tk956/sig/sigscores.csv"))}
C = list(csv.DictReader(open("/data/tk956/sig/cands.csv")))
rnd = random.Random(7)
ok = [c for c in C if S[(c["sym"], c["sig_abs"])]["status"] == "ok"]
nf = [c for c in C if S[(c["sym"], c["sig_abs"])]["status"] == "no frame"]
out = {}
if mode in ("old", "new"):
    sm = rnd.sample(ok, 6) + rnd.sample(nf, 2)
    p0 = A.store_file("/data/tk956/setstore", sm[0]["sym"], int(sm[0]["sig_abs"]))
    s, rec = walls.process(p0, None)
    out["detect"] = dict(file=p0, frames=s["frames"], X=float(np.nansum(s.get("_X", np.zeros(1)).astype(np.float64))), M=int(s["_M"].sum()) if "_M" in s else 0, rec=len(rec),
                         rech=hash(json.dumps(rec, sort_keys=True)))
    for c in sm:
        p = A.store_file("/data/tk956/setstore", c["sym"], int(c["sig_abs"]))
        r = A.sig_frame(p, int(c["sig_abs"]), int(c["L_e8"]) / 1e8)
        out[c["sym"] + c["sig_abs"]] = None if r[0] is None else [float(np.nansum(r[0].astype(np.float64))), r[1]]
    json.dump(out, open(f"/tmp/t2b_{mode}.json", "w"), default=str)
else:
    rnd2 = random.Random(1)
    bym = {}
    for c in nf:
        bym.setdefault(c["month"], []).append(c)
    sm = [x for m in sorted(bym) for x in rnd2.sample(bym[m], min(3, len(bym[m])))] + rnd.sample(ok, 6)
    for c in sm:
        sig = int(c["sig_abs"])
        p = A.store_file("/data/tk956/setstore", c["sym"], sig)
        x, t, dirty = A.sig_frame(p, sig, int(c["L_e8"]) / 1e8, fw=True)
        st = S[(c["sym"], c["sig_abs"])]
        print(json.dumps(dict(sym=c["sym"], month=c["month"], st2a=st["status"], d2a=st["dist_bps"], frame=x is not None, age=None if t is None else sig - t, dirty=dirty,
                              dist_bps=None if x is None else round(float(x[walls.FI["dist_bps"]]), 1), dist_ticks=None if x is None else float(x[walls.FI["dist_ticks"]]))), flush=True)
