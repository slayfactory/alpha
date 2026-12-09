import sys, glob, os, datetime as dt
import numpy as np
sys.path.insert(0, "/data/tk-975/crit3/code")
import crit_bars as C
# 1) k24 vs m42 on the overlap 12-31.12.2024
for s in ("BTCUSDT", "SOLUSDT", "1000PEPEUSDT", "AVAXUSDT"):
    m0a, oa, ha, la, ca, qa, oka = C.load_m42(s)
    m0b, ob, hb, lb, cb, qb, okb = C.load_k24(s)
    lo = max(m0a, m0b); hi = min(m0a + len(oa), m0b + len(ob))
    A = slice(lo - m0a, hi - m0a); B = slice(lo - m0b, hi - m0b)
    print(s, "overlap min", hi - lo, "max |dh| e8", np.abs(ha[A] - hb[B]).max(), "max |dl|", np.abs(la[A] - lb[B]).max(), "max |dc|", np.abs(ca[A] - cb[B]).max(),
          "qv ratio", round(float(qa[A].sum() / qb[B].sum()), 4))
# 2) my point-in-time rank for 2025-01 from k24 vs rankpit 2025-01
z = np.load("/data/tk-975/crit3/out24/k24-dayvol.npz", allow_pickle=True) if os.path.exists("/data/tk-975/crit3/out24/k24-dayvol.npz") else None
if z is None:
    os.makedirs("/data/tk-975/crit3/out24", exist_ok=True); C.ranks_k24("/data/tk-975/crit3/out24"); z = np.load("/data/tk-975/crit3/out24/k24-dayvol.npz", allow_pickle=True)
syms, dv, a0 = list(z["syms"]), z["dv"], int(z["a0"])
a1 = C.aday(dt.date(2025, 1, 1)) - a0
tot = dv[:, a1 - 90:a1].sum(1); order = np.argsort(-tot)
mine = [syms[i] for i in order[:100]]
rp = C.ranks_rankpit()
theirs = [s for s, r in rp.items() if r.get("2025-01", 999) <= 100]
print("2025-01 top-100: mine (all Binance symbols incl. delisted)", len(mine), "rankpit", len(theirs), "common", len(set(mine) & set(theirs)))
print("in mine, not in rankpit:", sorted(set(mine) - set(theirs)))
print("of those, absent from m42 at all:", sorted(s for s in set(mine) - set(theirs) if not os.path.exists(f"/data/bars/m42/{s}.m42")))
allk = set(syms); m42 = set(os.path.basename(f)[:-4] for f in glob.glob("/data/bars/m42/*.m42"))
dec = [s for i, s in enumerate(syms) if dv[i, a1 - 20:a1].sum() > 0]
print("symbols trading in Dec 2024:", len(dec), "absent from m42:", len([s for s in dec if s not in m42]), sorted(s for s in dec if s not in m42)[:60])
