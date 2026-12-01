"""TK-816 post-hoc diagnostics (PS-1110): price drift after the trigger and check of the engine's own fill rule. Writes tables drift, rulecheck to the DB."""
import os, sqlite3, sys
import numpy as np, pandas as pd
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import recon as R
from tape import Tape
DB = "/data/p42-tk816/tk816.sqlite"
TAUS = [4, 25, 50, 100, 200, 300, 500, 1000]
con = sqlite3.connect(DB)
od = pd.read_sql("select * from orders", con)
drift, rule = [], []
tapes = {}
for r in od.sort_values(["sym", "win", "sig_ms"]).itertuples():
    base = R.base_ms(r.win)
    tp = tapes.setdefault(r.sym, Tape(r.sym))
    trig = base + r.trig_ms
    sell = bool(r.sell)
    t, p, q, bm = tp.span(trig - 20, trig + 61_000)
    side = bm if sell else ~bm
    ts, ps = t[side], p[side].astype(float)
    a0 = r.px_A0
    row = dict(win=r.win, sym=r.sym, level=r.level, sig_ms=r.sig_ms, lot=r.lot, idx=r.idx, otype=r.otype, sell=int(sell))
    for tau in TAUS:
        k = np.searchsorted(ts, trig + tau, "left")
        px = ps[k] if k < len(ts) else np.nan
        row["d%d" % tau] = ((a0 - px) if sell else (px - a0)) / a0 * 1e4 if px == px else np.nan
    drift.append(row)
    # rule check (engine own rule): exits + e2/e1 entries
    fill_abs = base + r.fill_ms
    if r.otype in ("e1", "e2"):
        # last seller print <= T (= fill_ms) with age <= 5 ms ; price - 1 bp
        T = fill_abs
        k = np.searchsorted(ts, T, "right") - 1
        ok_t = k >= 0 and ts[k] >= T - 5
        p0 = ps[k] if ok_t else np.nan
        exp = p0 * (1 - 1e-4) if ok_t else np.nan
    else:
        due = trig + 4
        k = np.searchsorted(ts, due, "left")
        p0 = ps[k] if k < len(ts) else np.nan
        exp = p0 * (1 + 1e-4) if k < len(ts) else np.nan
    rule.append(dict(win=r.win, sym=r.sym, level=r.level, sig_ms=r.sig_ms, lot=r.lot, idx=r.idx, otype=r.otype, engine_px=a0, rule_px=exp,
                     diff_e8=(a0 - exp) if exp == exp else np.nan, ok=int(exp == exp and abs(a0 - exp) <= 2.0)))
pd.DataFrame(drift).to_sql("drift", con, index=False, if_exists="replace")
rc = pd.DataFrame(rule)
rc.to_sql("rulecheck", con, index=False, if_exists="replace")
dr = pd.DataFrame(drift)
print("## Drift after trigger: mean bps worse than engine fill (+ = worse for us), share improved, n")
for ty, g in dr.groupby("otype"):
    print(ty, len(g), " ".join("%d:%+.2f(%.0f%%)" % (tau, g["d%d" % tau].mean(), 100 * (g["d%d" % tau] < 0).mean()) for tau in TAUS))
print("## Median")
for ty, g in dr.groupby("otype"):
    print(ty, " ".join("%d:%+.2f" % (tau, g["d%d" % tau].median()) for tau in TAUS))
print("## Rule check: engine fill vs own rule (|diff| <= 2e-8)")
print(rc.groupby("otype")["ok"].agg(["size", "sum"]).assign(bad=lambda x: x["size"] - x["sum"]))
print(rc[rc.ok == 0].head(12).to_string())
