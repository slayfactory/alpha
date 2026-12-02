"""TK-829: tables from tk829.sqlite (sig, lot2) -> tables m_cls, m_slip, m_reach, m_lot2, m_lot2slip; prints them. Day-block bootstrap (seed 829)."""
import sqlite3
import numpy as np, pandas as pd
DB = "/data/p42-tk829/tk829.sqlite"
DELAYS = [0, 1, 5, 20, 50, 200]
Q = [0.05, 0.25, 0.5, 0.75, 0.95]
rng = np.random.default_rng(829)

def boot(df, fn, n=1000):
    """fn: 'median' or 'share' over column _v; resample days with replacement."""
    g = [x._v.to_numpy(float) for _, x in df.groupby("day")]
    if len(g) < 2:
        return (np.nan, np.nan)
    v = []
    for _ in range(n):
        idx = rng.integers(0, len(g), len(g))
        a = np.concatenate([g[i] for i in idx])
        v.append(np.median(a) if fn == "median" else a.mean())
    return tuple(np.round(np.nanpercentile(v, [2.5, 97.5]), 3))

c = sqlite3.connect(DB)
S = pd.read_sql("select * from sig", c); S2 = pd.read_sql("select * from lot2", c)
S["clsg"] = S.cls.where(S.cls == "entered", "rej_" + S.cls.astype(str))
out = {}
# classes
cl = S.groupby(["per", "clsg"]).agg(n=("sig", "size"), days=("day", "nunique"), first_min=("first_min", "sum"), no_level=("L", lambda x: int(x.isna().sum()))).reset_index()
out["m_cls"] = cl
# can the stop rest before the trigger: trigger time after the minute's first trade (color rule: stop = min(Z, open - tick) is known only at that trade)
rows = []
for per, g0 in S.groupby("per"):
    for grp, g in [("all", g0)] + list(g0.groupby("clsg")):
        r = dict(per=per, grp=grp, n=len(g), open_in_zone=int((g.open_px <= g.L * 1.003).sum()))
        for lat in (4, 50, 200):
            r[f"since_open_lt{lat}"] = int((g.since_open < lat).sum())
        r["since_open_q50_ms"] = float(g.since_open.median())
        rows.append(r)
out["m_rest"] = pd.DataFrame(rows)
# slip quantiles (bp of L and of P0), all signals with L and by class group
rows = []
for per, g0 in S[S.L.notna()].groupby("per"):
    for grp, g in [("all", g0)] + list(g0.groupby("clsg")):
        for d in DELAYS:
            f = g[f"f{d}"]
            sl = ((f - g.L) / g.L * 1e4).dropna(); sp = ((f - g.P0) / g.P0 * 1e4).dropna()
            r = dict(per=per, grp=grp, delay_ms=d, n=len(sl))
            for q in Q:
                r[f"L_q{int(q*100)}"] = round(float(sl.quantile(q)), 2) if len(sl) else np.nan
                r[f"P_q{int(q*100)}"] = round(float(sp.quantile(q)), 2) if len(sp) else np.nan
            r["share_through_L"] = round(float((sl < 0).mean()), 3) if len(sl) else np.nan
            if grp == "all" and d in (5, 200):
                gg = g.assign(_s=(f - g.L) / g.L * 1e4, _p=(f - g.P0) / g.P0 * 1e4)
                r["L_q50_ci"] = str(boot(gg.dropna(subset=["_s"]).assign(_v=lambda x: x._s), "median"))
                r["P_q50_ci"] = str(boot(gg.dropna(subset=["_p"]).assign(_v=lambda x: x._p), "median"))
            rows.append(r)
out["m_slip"] = pd.DataFrame(rows)
# level not reached after trigger
rows = []
for per, g0 in S[S.reach300 >= 0].groupby("per"):
    for grp, g in [("all", g0)] + list(g0.groupby("clsg")):
        r = dict(per=per, grp=grp, n=len(g), days=g.day.nunique(), not60=int((g.reach60 == 0).sum()), not300=int((g.reach300 == 0).sum()))
        r["share_not300"] = round(r["not300"] / r["n"], 3)
        r["ci"] = str(boot(g.assign(_v=(g.reach300 == 0).astype(float)), "share")) if len(g) > 20 else ""
        rows.append(r)
out["m_reach"] = pd.DataFrame(rows)
# lot 2
S2["r2c"] = S2.r2.str.split(":").str[1].fillna("none").str.split(" ").str[0]
S2["r2c"] = S2.r2.map(lambda s: "fill_immediate" if "immediate" in s else "fill_later" if s.startswith("fill") else "cancel_level" if "reached the level" in s else "reject_beyond" if "rejected" in s else "cancel_closed" if "closed" in s else s)
l2 = S2.groupby(["per", "r2c"]).agg(n=("sig", "size"), trig=("trig", "sum"), gap_through=("gap_through", "sum"), not300=("reach300", lambda x: int((x == 0).sum()))).reset_index()
out["m_lot2"] = l2
rows = []
for per, g0 in S2[S2.trig == 1].groupby("per"):
    for grp, g in [("all_trig", g0)] + list(g0.groupby("r2c")):
        for d in (0, 5, 50, 200):
            sl = ((g[f"f{d}"] - g.L) / g.L * 1e4).dropna()
            r = dict(per=per, grp=grp, delay_ms=d, n=len(sl))
            for q in Q:
                r[f"L_q{int(q*100)}"] = round(float(sl.quantile(q)), 2) if len(sl) else np.nan
            rows.append(r)
out["m_lot2slip"] = pd.DataFrame(rows)
for k, v in out.items():
    v.to_sql(k, c, if_exists="replace", index=False)
    print("==", k); print(v.to_string(index=False))
