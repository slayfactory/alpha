"""diag (no outcome): why apply.py sig gives «no frame» — forced episode stats for a sample of no-frame candidates."""
import csv, json, random, sys
from multiprocessing import Pool
sys.path.insert(0, "/data/tk956/code/tk956")
import numpy as np
import apply as A, pack, walls

def one(r):
    sym, sig, L = r["sym"], int(r["sig_abs"]), int(r["L_e8"]) / 1e8
    p = A.store_file("/data/tk956/setstore", sym, sig)
    meta, _ = pack.read(p, only=["rs_t"])
    c_abs = int(round(L / float(meta["tick"])))
    s, rec = walls.process(p, None, forced=[(False, c_abs, sig - A.SIG_OPEN)])
    e = rec[0] if rec else {}
    t = s["_M"][:, 1] if "_X" in s else np.zeros(0)
    near = t[(t >= sig - 30 * 60_000) & (t <= sig + 30 * 60_000)]
    last_before = int(sig - t[t <= sig].max()) if (t <= sig).any() else None
    first_after = int(t[t > sig].min() - sig) if (t > sig).any() else None
    return dict(sym=sym, month=r["month"], file=p.split("/")[-1], w0=meta.get("w0"), w1=meta.get("w1"), sig_in_win=(meta.get("w0") or 0) <= sig <= (meta.get("w1") or 9e18),
                frames=s.get("frames"), skipped_bad=s.get("skipped_bad"), skipped_far=s.get("skipped_far"), skipped_book=s.get("skipped_book"),
                dirty=e.get("dirty"), first_zone_minus_sig=None if e.get("first_zone") is None else e["first_zone"] - sig, nfr=e.get("nfr"),
                last_frame_before_sig_ms=last_before, first_frame_after_sig_ms=first_after, frames_pm30min=len(near), t_eat10=e.get("t_eat10"))

if __name__ == "__main__":
    S = {(r["sym"], r["sig_abs"]): r["status"] for r in csv.DictReader(open("/data/tk956/sig/sigscores.csv"))}
    C = [r for r in csv.DictReader(open("/data/tk956/sig/cands.csv")) if S.get((r["sym"], r["sig_abs"])) == "no frame"]
    rnd = random.Random(1)
    bym = {}
    for r in C:
        bym.setdefault(r["month"], []).append(r)
    samp = [x for m in sorted(bym) for x in rnd.sample(bym[m], min(3, len(bym[m])))]
    with Pool(4) as p:
        for o in p.imap_unordered(one, samp):
            print(json.dumps(o), flush=True)
