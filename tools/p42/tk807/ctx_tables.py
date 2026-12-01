"""TK-807 v1: bucket tables (context axes x reaction + R2 trades), two halves. srv, pandas/numpy/sqlite3.
Inputs: /data/p42-tk807/feat/sig.csv + hourly.npz (sigs_feat.py), /data/p42-tk817/v2/table.csv (R2 trades, 552).
  python3 ctx_tables.py edges      -> edges.json (quantile edges from FEATURES only, written before any reaction column is read)
  python3 ctx_tables.py tables     -> /data/p42-tk807/tk807.sqlite (tables sig, edges, bucket, cell2d, spear), /data/p42-tk807/report/*.md
Buckets: signed axes - quantiles 5/15/35/65/85/95 % of all signals (7 buckets); abs / range / efficiency - same 7 quantile buckets; 2-D - 5 quantile bins 15/35/65/85 %.
Halves: H1 = signal day <= 2026-06-30, H2 = later. Trades: grp stop (kind == stop) / win (net > 0) / small (other)."""
import sys, os, json, sqlite3, datetime as dt
import numpy as np, pandas as pd

OUT = "/data/p42-tk807"
F = f"{OUT}/feat"
M0DAY = (dt.date(2025, 12, 12) - dt.date(1970, 1, 1)).days   # first day of the tick store
QE7 = [5, 15, 35, 65, 85, 95]
QE5 = [15, 35, 65, 85]
HN = ["1h", "4h", "6h", "12h", "24h", "3d", "7d", "30d"]
SIGNED = [f"mv_{h}" for h in HN]
ABSAX = ["abs_7d", "abs_3d", "rng_7d", "rng_3d", "eff_7d", "eff_3d"]
LAB_S = ["B1 очень сильное падение", "B2 сильное падение", "B3 падение", "B4 ровно", "B5 рост", "B6 сильный рост", "B7 очень сильный рост"]
LAB_A = ["B1 очень мало", "B2 мало", "B3 ниже средн.", "B4 средн.", "B5 выше средн.", "B6 много", "B7 очень много"]
LAB_5 = ["q1 сильное падение", "q2 падение", "q3 ровно", "q4 рост", "q5 сильный рост"]
LAB_5A = ["q1 очень мало", "q2 мало", "q3 средн.", "q4 много", "q5 очень много"]


def load():
    s = pd.read_csv(f"{F}/sig.csv")
    s["half"] = np.where(s.date <= "2026-06-30", "H1", "H2")
    s["abs_7d"] = s.mv_7d.abs()
    s["abs_3d"] = s.mv_3d.abs()
    # market: median alt (coins with R2 signals, no BTC/ETH) and BTC, hourly grid, last complete hour before the signal
    z = np.load(f"{F}/hourly.npz", allow_pickle=True)
    syms = list(z["syms"])
    h = z["h"].astype(np.float64)
    si = {x: i for i, x in enumerate(syms)}
    alt = [i for x, i in si.items() if x not in ("BTCUSDT", "ETHUSDT")]
    nh = h.shape[1]
    for k, nm in ((24, "24h"), (168, "7d")):
        mk = np.full(nh, np.nan)
        with np.errstate(all="ignore"):
            r = h[alt][:, k:] / h[alt][:, :-k] - 1
            mk[k:] = np.nanmedian(r, axis=0) * 100
        btc = np.full(nh, np.nan)
        btc[k:] = (h[si["BTCUSDT"]][k:] / h[si["BTCUSDT"]][:-k] - 1) * 100
        hh = (s.abs_sig // 60000 - M0DAY * 1440) // 60 - 1
        hh = hh.astype(int).values
        s[f"mkt_{nm}"] = mk[hh]
        s[f"btc_{nm}"] = btc[hh]
        cc = np.array([(h[si[a], x] / h[si[a], x - k] - 1) * 100 if x - k >= 0 else np.nan for a, x in zip(s.sym, hh)])
        s[f"ch_{nm}"] = cc
        s[f"dmk_{nm}"] = cc - s[f"mkt_{nm}"]
    return s


def edges_of(s):
    e = {}
    for c in SIGNED + ABSAX + ["dmk_24h", "dmk_7d"]:
        v = s[c].dropna().values
        e[c] = dict(q7=[float(np.percentile(v, q)) for q in QE7], n=int(len(v)))
    for c in ("mv_7d", "mv_24h", "rng_7d"):
        v = s[c].dropna().values
        e[c]["q5"] = [float(np.percentile(v, q)) for q in QE5]
    return e


def bucket(x, edges):
    b = np.digitize(x.values, edges)
    return np.where(x.isna().values, -1, b)


def join_trades(s):
    t = pd.read_csv("/data/p42-tk817/v2/table.csv")
    k = ["win", "sym", "level", "sig_ms"]
    t2 = t[k + ["net", "kind", "grp", "hold_min"]].rename(columns={"net": "net", "kind": "tkind"})
    m = s.merge(t2, on=k, how="left")
    un = t.merge(s[k], on=k, how="left", indicator=True)
    un = un[un._merge == "left_only"]
    return m, t, un


def sst(g):
    d = dict(n=len(g), ncd=int(g[["sym", "date"]].drop_duplicates().shape[0]))
    for H in (15, 60, 240):
        for nm in ("mfe", "mae"):
            for u, lab in (("", "pct"), ("n", "natr")):
                v = g[f"{nm}{H}{u}"].dropna()
                d[f"med_{nm}{H}_{lab}"] = v.median() if len(v) else np.nan
                d[f"mean_{nm}{H}_{lab}"] = v.mean() if len(v) else np.nan
    r = g.race.dropna()
    r = r[r.isin(["stop", "take", "none"])]
    d["n_race"] = len(r)
    for k in ("stop", "take", "none"):
        d[f"{k}_pct"] = (r == k).mean() * 100 if len(r) else np.nan
    for H in (60, 240):
        v = g[f"mae{H}"].dropna()
        d[f"hit4_{H}_pct"] = (v >= 4).mean() * 100 if len(v) else np.nan
    t = g[g.net.notna()]
    d["tr_n"] = len(t)
    d["tr_sum"] = t.net.sum()
    d["tr_mean"] = t.net.mean() if len(t) else np.nan
    w = t[t.grp == "win"]
    sm = t[t.grp == "small"]
    st = t[t.grp == "stop"]
    d["win_n"], d["win_avg"] = len(w), (w.net.mean() if len(w) else np.nan)
    d["small_n"], d["small_avg"] = len(sm), (sm.net.mean() if len(sm) else np.nan)
    d["small_sum"] = sm.net.sum()
    d["stop_n"], d["stop_sum"] = len(st), st.net.sum()
    loss = t[t.net < 0]
    d["loss_avg_all"] = loss.net.mean() if len(loss) else np.nan
    d["rr_all"] = w.net.mean() / abs(loss.net.mean()) if len(w) and len(loss) else np.nan
    d["rr_nostop"] = w.net.mean() / abs(sm.net.mean()) if len(w) and len(sm) else np.nan
    d["win_share"] = len(w) / len(t) * 100 if len(t) else np.nan
    return d


def run_axis(s, axis, labels, bcol, rows):
    for b, lab in enumerate(labels):
        for half in ("H1", "H2", "ALL"):
            g = s[(s[bcol] == b) & ((s.half == half) if half != "ALL" else True)]
            d = sst(g)
            d.update(axis=axis, bucket=lab, half=half)
            rows.append(d)
    # population row per half
    for half in ("H1", "H2", "ALL"):
        g = s[(s[bcol] >= 0) & ((s.half == half) if half != "ALL" else True)]
        d = sst(g)
        d.update(axis=axis, bucket="POP", half=half)
        rows.append(d)


def fmt_range(edges, b, nb, unit="%"):
    lo = "-inf" if b == 0 else f"{edges[b - 1]:+.2f}" if unit == "%" else f"{edges[b - 1]:.2f}"
    hi = "+inf" if b == nb - 1 else f"{edges[b]:+.2f}" if unit == "%" else f"{edges[b]:.2f}"
    return f"{lo}..{hi}"


if __name__ == "__main__":
    mode = sys.argv[1]
    s = load()
    e = edges_of(s)
    if mode == "edges":
        json.dump(e, open(f"{OUT}/edges.json", "w"), indent=1)
        print(json.dumps({k: [round(x, 3) for x in v["q7"]] for k, v in e.items()}, indent=0))
        sys.exit(0)
    e = json.load(open(f"{OUT}/edges.json"))
    # reaction columns (mask horizons whose path is not covered by the tape)
    for H in (15, 60, 240):
        bad = s[f"cov{H}"] != 1
        for nm in ("mae", "mfe"):
            s.loc[bad, f"{nm}{H}"] = np.nan
    nat = s.natr_e8 / 1e6   # NATR in %
    for H in (15, 60, 240):
        for nm in ("mae", "mfe"):
            s[f"{nm}{H}n"] = np.where(nat > 0, s[f"{nm}{H}"] / nat, np.nan)
    s["natr_pct"] = nat
    s, trades, unmatched = join_trades(s)
    print("signals", len(s), "R2 trades in table", len(trades), "matched", int(s.net.notna().sum()), "unmatched", len(unmatched), "unmatched sum", round(unmatched.net.sum(), 2))
    rows = []
    # 1-D signed
    for c in SIGNED:
        s["b_" + c] = bucket(s[c], e[c]["q7"])
        run_axis(s, c, LAB_S, "b_" + c, rows)
    for c in ABSAX:
        s["b_" + c] = bucket(s[c], e[c]["q7"])
        run_axis(s, c, LAB_A, "b_" + c, rows)
    for c in ("dmk_24h", "dmk_7d"):
        s["b_" + c] = bucket(s[c], e[c]["q7"])
        run_axis(s, c, LAB_S, "b_" + c, rows)
    # direction: coin vs market (median alt) and vs BTC, sign at 0
    for nm in ("24h", "7d"):
        for mk, mname in (("mkt", "alt"), ("btc", "btc")):
            c = np.where(s[f"ch_{nm}"].isna() | s[f"{mk}_{nm}"].isna(), -1, (s[f"ch_{nm}"] > 0).astype(int) * 2 + (s[f"{mk}_{nm}"] > 0).astype(int))
            s[f"b_dir_{mname}_{nm}"] = c
            run_axis(s, f"dir_{mname}_{nm}", ["coin down / market down", "coin down / market up", "coin up / market down", "coin up / market up"], f"b_dir_{mname}_{nm}", rows)
    bt = pd.DataFrame(rows)
    # 2-D
    rows2 = []
    for ax, (cx, cy, lx, ly) in {"mv7d_x_mv24h": ("mv_7d", "mv_24h", LAB_5, LAB_5), "rng7d_x_mv24h": ("rng_7d", "mv_24h", LAB_5A, LAB_5)}.items():
        bx = bucket(s[cx], e[cx]["q5"])
        by = bucket(s[cy], e[cy]["q5"])
        for i, lxi in enumerate(lx):
            for j, lyj in enumerate(ly):
                for half in ("H1", "H2", "ALL"):
                    g = s[(bx == i) & (by == j) & ((s.half == half) if half != "ALL" else True)]
                    d = sst(g)
                    d.update(axis=ax, bucket=f"{lxi} | {lyj}", half=half)
                    rows2.append(d)
    c2 = pd.DataFrame(rows2)
    # Spearman across buckets between halves (take_pct, stop_pct, med_mfe60_natr, tr mean)
    sp = []
    for ax, g in bt[bt.bucket != "POP"].groupby("axis"):
        h1 = g[g.half == "H1"].set_index("bucket")
        h2 = g[g.half == "H2"].set_index("bucket")
        for col in ("take_pct", "stop_pct", "med_mfe60_natr", "med_mae60_natr", "tr_mean"):
            a, b = h1[col], h2[col]
            ok = a.notna() & b.notna()
            sp.append(dict(axis=ax, metric=col, rho=a[ok].rank().corr(b[ok].rank()) if ok.sum() >= 4 else np.nan, nb=int(ok.sum())))
    spd = pd.DataFrame(sp)
    os.makedirs(f"{OUT}/report", exist_ok=True)
    db = f"{OUT}/tk807.sqlite"
    if os.path.exists(db):
        os.remove(db)
    c = sqlite3.connect(db)
    sig_cols = [x for x in s.columns if not x.startswith("b_")] + [x for x in s.columns if x.startswith("b_")]
    s[sig_cols].to_sql("sig", c, index=False)
    bt.to_sql("bucket", c, index=False)
    c2.to_sql("cell2d", c, index=False)
    spd.to_sql("spear", c, index=False)
    pd.DataFrame([dict(axis=k, kind=kk, edges=json.dumps(vv)) for k, v in e.items() for kk, vv in v.items() if kk in ("q7", "q5")]).to_sql("edges", c, index=False)
    c.commit()
    print("db written", db, "bucket rows", len(bt), "cell2d", len(c2))
