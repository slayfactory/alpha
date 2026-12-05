#!/usr/bin/env python3
"""TK-875 part A: join the frozen band-depth features (feat.csv, built without P&L) with the engine P&L of the 436 base trades; coverage + buckets A1 / A2 / F + static cell.
  python3 -I tk875_wall.py   → /data/tk875/out/{trade_table.csv,coverage.md,buckets.md,tests.csv}
Money = lev 5 page money (engine net × 5); A1 = entry 01.01–30.06, A2 = 01.07–24.11, F = 25.11+ (observation). Class: win usd > 0, loss usd <= 0 non-stop, stop.
"""
import csv, datetime as dt, os, sys
import numpy as np, pandas as pd
R = "/data/tk875"; O = R + "/out"; os.makedirs(O, exist_ok=True)
t = pd.read_csv(R + "/in/trades.csv"); f = pd.read_csv(R + "/feat.csv")
d = t.merge(f[["i", "dL_pct", "dL_natr", "age_s", "n24", "W", "R_W", "B1", "R_B1", "B2", "A1", "dW5", "imb1", "z02", "wall", "status"]], on="i")
d["usd"] = d["usd5"]; d["cls"] = np.where(d["kind"] == "stop", "stop", np.where(d["usd"] > 0, "win", "loss"))
ent = pd.to_datetime(d["ent_ms"], unit="ms", utc=True)
d["day"] = ent.dt.strftime("%Y-%m-%d"); d["month"] = ent.dt.strftime("%Y-%m")
d["half"] = np.where(ent < pd.Timestamp("2026-07-01", tz="UTC"), "A1", np.where(ent < pd.Timestamp("2026-11-25", tz="UTC"), "A2", "F"))
d.to_csv(O + "/trade_table.csv", index=False)
out = []
P = out.append
# ---- coverage
P("## Coverage (436 base trades; public Binance `bookDepth` daily zips, 30 s snapshots, 12 cumulative bands ±0.2/1/2/3/4/5 %)\n")
P("| slice | trades | snapshot ≤ 600 s before the signal | R_W defined (≥ 1 h of the coin's own snapshots) | wall-size W in $ median [p10; p90] |\n|---|---|---|---|---|")
for nm, m in [("ALL", d.index == d.index), ("A1", d.half == "A1"), ("A2", d.half == "A2"), ("F", d.half == "F")] + [("m " + k, d.month == k) for k in sorted(d.month.unique())]:
    s = d[m]; w = s["W"].dropna()
    P("| %s | %d | %d | %d | %s |" % (nm, len(s), (s.status == "ok").sum(), s.R_W.notna().sum(), ("%.0f [%.0f; %.0f]" % (w.median(), w.quantile(.1), w.quantile(.9))) if len(w) else "—"))
miss = d[d.R_W.isna()][["i", "sym", "day", "status", "n24"]]
P("\nTrades without R_W (%d): %s\n" % (len(miss), "; ".join("%s %s (%s, %d snaps)" % (r.sym, r.day, r.status, r.n24) for r in miss.itertuples())))
P("Share of snapshots with the ±0.2 %% band row absent (treated as 0): trades with z02 > 0,5 → %d of %d; median z02 %.3f.\n" % ((d.z02 > .5).sum(), d.z02.notna().sum(), d.z02.median()))
P("dL (distance mid → level) %%: median %.3f [p10 %.3f; p90 %.3f]; in NATR30: median %.3f. The 0.2–1 %% band (B1, measured) contains the level in %d of %d trades (dL ≥ 0.2 %%): the level sits mostly INSIDE the first band for dL < 0.2 %% (%d trades).\n" % (
    d.dL_pct.median(), d.dL_pct.quantile(.1), d.dL_pct.quantile(.9), d.dL_natr.median(), (d.dL_pct >= .2).sum(), len(d), (d.dL_pct < .2).sum()))
# ---- buckets
def agg(s):
    n = len(s)
    if n == 0: return "0 | | | | |"
    return "%d | %d / %d / %d | %+.1f | %+.2f | %.0f %%" % (n, (s.cls == "win").sum(), (s.cls == "loss").sum(), (s.cls == "stop").sum(), s.usd.sum(), s.usd.mean(), 100 * (s.cls == "stop").mean())
def bucket_table(col, cuts, labels, title):
    P("\n### %s\n\n| bucket | half | n | win / loss / stop | Σ $ | $ / trade | stop rate |\n|---|---|---|---|---|---|---|" % title)
    v = d[col]
    idx = np.digitize(v.values, cuts)
    for k, lab in enumerate(labels):
        for h in ("A1", "A2", "F", "ALL"):
            m = (idx == k) & v.notna().values & ((d.half == h) | (h == "ALL")).values
            P("| %s | %s | %s |" % (lab, h, agg(d[m])))
bucket_table("R_W", [.5, 1, 2], ["R_W < 0,5 (thin)", "0,5–1", "1–2", "≥ 2 (wall)"], "R_W = bid notional in the 1 % below the level / the coin's own 24 h median (MODEL band interpolation)")
bucket_table("R_B1", [.5, 1, 2], ["R_B1 < 0,5", "0,5–1", "1–2", "≥ 2"], "R_B1 = bid notional 0.2…1 % below the mid / own 24 h median (MEASURED band)")
bucket_table("dW5", [-.3, .3], ["dW5 ≤ −0,3 (wall eaten / pulled in 5 min)", "−0,3…+0,3", "≥ +0,3 (wall built)"], "dW5 = W now / W 5 min earlier − 1")
bucket_table("imb1", [-.2, .2], ["imb1 < −0,2 (ask-heavy)", "−0,2…+0,2", "> +0,2 (bid-heavy)"], "imb1 = (bid − ask) in 0.2…1 % bands")
# ---- tests: AUC (stop vs rest, win vs rest) and Spearman with usd, per half; block bootstrap by entry day for AUC
rng = np.random.default_rng(875)
def auc(x, y):  # P(x_pos > x_neg)
    x = np.asarray(x); y = np.asarray(y)
    if y.sum() == 0 or y.sum() == len(y): return np.nan
    r = pd.Series(x).rank().values
    n1 = y.sum(); n0 = len(y) - n1
    return (r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)
def boot_auc(s, col, lab, B=1000):
    x = s[col].values; y = (s.cls == lab).astype(int).values
    g = {k: np.where(s.day.values == k)[0] for k in s.day.unique()}; days = list(g)
    res = []
    for _ in range(B):
        ix = np.concatenate([g[k] for k in rng.choice(days, len(days))])
        res.append(auc(x[ix], y[ix]))
    res = [v for v in res if np.isfinite(v)]
    return np.percentile(res, [2.5, 97.5])
def rho_of(x, y):
    return float(np.corrcoef(pd.Series(x).rank().values, pd.Series(y).rank().values)[0, 1])
rows = []
P("\n### Rank tests (feature vs outcome; direction expected by the hypothesis: higher R_W / R_B1 / imb1 -> worse, wall eaten (dW5 < 0) -> better)\n\n| feature | half | n | AUC stop vs not-stop [95 % day-bootstrap] | AUC win vs not-win [95 %] | Spearman with $ | perm p (5 000 shuffles, trades unclustered) |\n|---|---|---|---|---|---|---|")
for col in ["R_W", "R_B1", "dW5", "imb1", "dL_natr"]:
    for h in ("A1", "A2", "ALL"):
        s = d[d[col].notna() & (d.half != "F") & ((d.half == h) | (h == "ALL"))].reset_index(drop=True)
        a1 = auc(s[col].values, (s.cls == "stop").astype(int).values); a2 = auc(s[col].values, (s.cls == "win").astype(int).values)
        c1 = boot_auc(s, col, "stop"); c2 = boot_auc(s, col, "win")
        x = s[col].values; yv = s.usd.values
        rho = rho_of(x, yv)
        rx = pd.Series(x).rank().values
        perm = [float(np.corrcoef(rx, pd.Series(rng.permutation(yv)).rank().values)[0, 1]) for _ in range(5000)]
        p = (np.sum(np.abs(perm) >= abs(rho)) + 1) / (len(perm) + 1)
        P("| %s | %s | %d | %.2f [%.2f; %.2f] | %.2f [%.2f; %.2f] | %+.3f | %.3f |" % (col, h, len(s), a1, c1[0], c1[1], a2, c2[0], c2[1], rho, p))
        rows.append(dict(feat=col, half=h, n=len(s), auc_stop=a1, auc_win=a2, rho=rho, p=p))
pd.DataFrame(rows).to_csv(O + "/tests.csv", index=False)
# ---- static cell: skip walls (R_W >= 2)
P("\n### Static cell «skip trades with a wall» (R_W ≥ 2; found by the fixed definition, no search) — Δ $ = − Σ $ of the removed trades; freed slots / re-entries NOT modelled\n\n| half | removed n | removed Σ $ | stops removed | removed wins | Δ $ | Δ without best removed trade | Δ without stops |\n|---|---|---|---|---|---|---|---|")
for h in ("A1", "A2", "F", "ALL"):
    s = d[(d.R_W >= 2) & ((d.half == h) | (h == "ALL"))]
    if len(s) == 0: P("| %s | 0 | | | | | | |" % h); continue
    P("| %s | %d | %+.1f | %d | %d | %+.1f | %+.1f | %+.1f |" % (h, len(s), s.usd.sum(), (s.cls == "stop").sum(), (s.cls == "win").sum(), -s.usd.sum(), -s.usd.sum() + s.usd.max(), -(s[s.cls != "stop"].usd.sum())))
P("\n### Mirror cell «skip trades WITHOUT a wall» (R_W < 0,5) for symmetry\n\n| half | removed n | removed Σ $ | stops removed | Δ $ |\n|---|---|---|---|---|")
for h in ("A1", "A2", "F", "ALL"):
    s = d[(d.R_W < .5) & ((d.half == h) | (h == "ALL"))]
    P("| %s | %d | %+.1f | %d | %+.1f |" % (h, len(s), s.usd.sum(), (s.cls == "stop").sum(), -s.usd.sum()))
open(O + "/wall.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
print("\n".join(out))
