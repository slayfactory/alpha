"""TK-807 v1: agreement of the two halves per bucket, unit = coin-day (signals of one coin on one day averaged), bucket vs the rest of the population within the half.
srv, pandas/numpy. Reads /data/p42-tk807/tk807.sqlite (table sig), writes tables agree2 (per bucket x metric) and grp (aggregated groups) + report/groups.md, report/agree2.csv.
Metrics per signal: net60 = MFE60 - MAE60 (NATR), net240 = MFE240 - MAE240 (NATR), hit4 = MAE240 >= 4 %, stopfirst = race 'stop' (+4 % before -1 NATR within 240 min).
z = Mann-Whitney normal approximation (no tie correction) for net60 / net240, two-proportion z for hit4 / stopfirst. Agreement = same sign in both halves, >= 20 coin-days in the bucket in both.
R2 trades: per-bucket mean $ per trade vs population mean of the half (sign), n >= 20 trades."""
import sqlite3, json
import numpy as np, pandas as pd

OUT = "/data/p42-tk807"
c = sqlite3.connect(f"{OUT}/tk807.sqlite")
s = pd.read_sql("select * from sig", c)
s["net60"] = s.mfe60n - s.mae60n
s["net240"] = s.mfe240n - s.mae240n
s["hit4"] = np.where(s.mae240.isna(), np.nan, (s.mae240 >= 4).astype(float))
s["stopfirst"] = np.where(s.race.isin(["stop", "take", "none"]), (s.race == "stop").astype(float), np.nan)
CONT = ["net60", "net240"]
BIN = ["hit4", "stopfirst"]
MET = CONT + BIN
edges = json.load(open(f"{OUT}/edges.json"))
SIGNED = [f"mv_{h}" for h in ("1h", "4h", "6h", "12h", "24h", "3d", "7d", "30d")] + ["dmk_24h", "dmk_7d"]
ABSAX = ["abs_7d", "abs_3d", "rng_7d", "rng_3d", "eff_7d", "eff_3d"]
DIR = ["dir_alt_24h", "dir_alt_7d", "dir_btc_24h", "dir_btc_7d"]


def clus(g, m):
    return g.groupby(["sym", "date"])[m].mean().dropna()


def mwz(a, b):
    n1, n2 = len(a), len(b)
    if n1 < 3 or n2 < 3:
        return np.nan
    r = pd.concat([a, b]).rank().values
    u = r[:n1].sum() - n1 * (n1 + 1) / 2
    return (u - n1 * n2 / 2) / np.sqrt(n1 * n2 * (n1 + n2 + 1) / 12)


def zprop(a, b):
    n1, n2 = len(a), len(b)
    if n1 < 3 or n2 < 3:
        return np.nan
    p = (a.sum() + b.sum()) / (n1 + n2)
    se = np.sqrt(max(p * (1 - p), 1e-9) * (1 / n1 + 1 / n2))
    return (a.mean() - b.mean()) / se


def cmp(gb, gr, m):
    a, b = clus(gb, m), clus(gr, m)
    if len(a) < 3 or len(b) < 3:
        return np.nan, np.nan, len(a), len(b)
    d = a.mean() - b.mean()
    z = zprop(a, b) if m in BIN else mwz(a, b)
    return d, z, len(a), len(b)


def groups(axis):
    """group name -> boolean mask builder over bucket ids."""
    if axis in SIGNED:
        return {"fall B1-3": [0, 1, 2], "flat B4": [3], "rise B5-7": [4, 5, 6], "very strong fall B1-2": [0, 1], "fall B3": [2], "rise B5": [4], "very strong rise B6-7": [5, 6], "extreme fall B1": [0], "extreme rise B7": [6]}
    if axis in ABSAX:
        return {"low B1-2": [0, 1], "mid B3-5": [2, 3, 4], "high B6-7": [5, 6], "lowest B1": [0], "highest B7": [6]}
    return None


rows, grows = [], []
for axis in SIGNED + ABSAX + DIR:
    bcol = "b_" + axis
    ids = sorted(x for x in s[bcol].unique() if x >= 0)
    sets = {f"B{i + 1}": [i] for i in ids}
    gset = groups(axis)
    for kind, st in (("bucket", sets), ("group", gset or {})):
        for name, lst in st.items():
            for m in MET:
                rec = {}
                for half in ("H1", "H2"):
                    h = s[(s.half == half) & (s[bcol] >= 0)]
                    sel = h[h[bcol].isin(lst)]
                    rest = h[~h[bcol].isin(lst)]
                    d, z, n1, n2 = cmp(sel, rest, m)
                    rec[half] = (d, z, n1, n2)
                # trades: mean $ per trade vs half's population mean (sign)
                trd = {}
                for half in ("H1", "H2"):
                    h = s[(s.half == half) & (s[bcol] >= 0) & s.net.notna()]
                    sel = h[h[bcol].isin(lst)]
                    trd[half] = (len(sel), sel.net.sum(), (sel.net.mean() - h.net.mean()) if len(sel) else np.nan)
                r = dict(axis=axis, kind=kind, grp=name, metric=m, d_h1=rec["H1"][0], d_h2=rec["H2"][0], z1=rec["H1"][1], z2=rec["H2"][1], c1=rec["H1"][2], c2=rec["H2"][2],
                         tr_n1=trd["H1"][0], tr_n2=trd["H2"][0], tr_sum1=trd["H1"][1], tr_sum2=trd["H2"][1], tr_dmean1=trd["H1"][2], tr_dmean2=trd["H2"][2])
                r["agree"] = int(np.sign(r["d_h1"]) == np.sign(r["d_h2"]) and r["c1"] >= 20 and r["c2"] >= 20 and not np.isnan(r["d_h1"]) and not np.isnan(r["d_h2"]))
                r["strong"] = int(r["agree"] == 1 and abs(r["z1"]) >= 1.5 and abs(r["z2"]) >= 1.5)
                (rows if kind == "bucket" else grows).append(r)
ag = pd.DataFrame(rows)
gr = pd.DataFrame(grows)
ag.to_sql("agree2", c, if_exists="replace", index=False)
gr.to_sql("grp", c, if_exists="replace", index=False)
c.commit()
ag.to_csv(f"{OUT}/report/agree2.csv", index=False)
print("bucket x metric rows", len(ag), "agree share %.3f" % ag.agree.mean(), "strong", int(ag.strong.sum()), "expected strong by chance ~ %.1f" % (ag.shape[0] * 0.134 ** 2 * 0.5))
print(ag.groupby("metric")[["agree", "strong"]].agg(["mean", "sum"]).round(3).to_string())
x = ag[ag.strong == 1].sort_values(["metric", "axis"])
print(x[["axis", "grp", "metric", "d_h1", "d_h2", "z1", "z2", "c1", "c2", "tr_sum1", "tr_sum2"]].round(2).to_string(index=False))
