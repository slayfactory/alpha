#!/usr/bin/env python3
"""TK-964 step 3 (prereg PS-1244): single-property skip rules picked on one year, checked on the other unchanged; K0 and K5N; plus a logistic stop model M.
  python3 rules.py <trades.csv> <diff.json> <out md>     (srv; ../tk960/lib.py)
Skip = removal from the list. Owner key metrics per year and month; removed stops / small / wins vs random removal; ΔΣ day-block 90 % on the check year."""
import csv, json, os, sys, collections
sys.path.insert(0, os.environ.get("TK960", "/data/tk960/code"))
import lib as L
import numpy as np

SRC, DJ, OUT = sys.argv[1:4]
EDGES = json.load(open(DJ))["edges"]
rng = np.random.default_rng(964)
CONT = ["nc24", "qv24", "n60", "natr30", "m3", "c7", "coin240", "sdist_rel", "dmax_bps", "dist_bps", "setup_age", "casc_w", "min_from_set", "consol",
        "close_gap", "btc7", "btc30", "btc24", "btcma", "med7", "med30", "br7", "G3", "mfund", "fneg", "cfund", "oi7"]
LAB = {"nc24": "trades 24 h", "qv24": "$ turnover 24 h", "n60": "trades 60 min", "natr30": "NATR 30", "m3": "coin 3-day move %", "c7": "coin 7-d return",
       "coin240": "coin 240 h ret", "sdist_rel": "signal dist / zone", "dmax_bps": "zone width bps", "dist_bps": "entry fill vs level bps",
       "setup_age": "setup age min", "casc_w": "cascade width %", "min_from_set": "min from level set", "consol": "consolidation %", "close_gap": "nearest close gap %",
       "btc7": "BTC 7 d", "btc30": "BTC 30 d", "btc24": "BTC 24 h", "btcma": "BTC / MA30", "med7": "alt median 7 d", "med30": "alt median 30 d",
       "br7": "share of coins up 7 d", "G3": "listings 30 d", "mfund": "median funding", "fneg": "share funding < 0,01 %", "cfund": "coin funding",
       "oi7": "majors OI 7 d", "members": "touches", "A1": "coin age d"}


def fl(x):
    try:
        return float(x)
    except ValueError:
        return float("nan")


R = []
for r in csv.DictReader(open(SRC)):
    for k in [c for c in CONT if c != "dmax_bps"] + ["pnl", "A1", "members", "p5", "sdist_bps"]:
        r[k] = fl(r[k])
    for k in ("ent", "ext", "hour"):
        r[k] = int(r[k])
    if r["btc30"] != r["btc30"]:
        r["btcma"] = float("nan")
    r["dmax_bps"] = r["sdist_bps"] / r["sdist_rel"] if r["sdist_rel"] == r["sdist_rel"] and r["sdist_rel"] else float("nan")
    r["h4"] = ((r["hour"] + 4) % 24) // 4
    r["oi"] = "down" if r["oidn"] == "True" else "up" if r["oiup"] == "True" else "flat" if r["oidn"] == "False" else "?"
    R.append(r)
B = {b: [r for r in R if r["base"] == b] for b in ("K0", "K5N")}


def f_(x):
    a = abs(x)
    return f"{x:.0f}" if a >= 100 else f"{x:.1f}" if a >= 10 else f"{x:.2f}" if a >= 0.1 else f"{x:.3g}"


RULES = []
for k in CONT:
    q1, q2, q3 = EDGES[k]
    RULES += [(f"{LAB[k]} < {f_(q1)}", lambda r, k=k, e=q1: r[k] < e), (f"{LAB[k]} < {f_(q2)}", lambda r, k=k, e=q2: r[k] < e),
              (f"{LAB[k]} ≥ {f_(q2)}", lambda r, k=k, e=q2: r[k] >= e), (f"{LAB[k]} ≥ {f_(q3)}", lambda r, k=k, e=q3: r[k] >= e)]
RULES += [("touches < 3", lambda r: r["members"] < 3), ("touches ≥ 4", lambda r: r["members"] >= 4)]
RULES += [(f"coin age < {a} d", lambda r, a=a: r["A1"] < a) for a in (30, 90, 365)] + [("coin age ≥ 365 d", lambda r: r["A1"] >= 365)]
RULES += [(f"hour GMT+4 {4 * h:02d}–{4 * h + 4:02d}", lambda r, h=h: r["h4"] == h) for h in range(6)]
RULES += [(f"premium P5 = {v}", lambda r, v=v: r["p5"] == v) for v in (0.5, 1.0, 1.5)]
RULES += [(f"coin OI {v}", lambda r, v=v: r["oi"] == v) for v in ("down", "up", "flat")]

# ---------- logistic stop model ----------
FE = CONT + ["A1", "members", "p5"]


def design(rows, ref):
    X = np.array([[r[k] for k in FE] + [float(r["h4"] == h) for h in range(6)] + [float(r["oi"] == "down"), float(r["oi"] == "up")] for r in rows])
    Xr = np.array([[r[k] for k in FE] for r in ref])
    lo, hi = np.nanpercentile(Xr, 1, axis=0), np.nanpercentile(Xr, 99, axis=0)
    med = np.nanmedian(Xr, axis=0)
    Z = X.copy()
    nf = len(FE)
    for j in range(nf):
        c = Z[:, j]
        c[~np.isfinite(c)] = med[j]
        Z[:, j] = np.clip(c, lo[j], hi[j])
    refZ = np.array([[min(max(r[k] if r[k] == r[k] else med[j], lo[j]), hi[j]) for j, k in enumerate(FE)] for r in ref])
    mu, sd = refZ.mean(axis=0), refZ.std(axis=0) + 1e-12
    Z[:, :nf] = (Z[:, :nf] - mu) / sd
    return np.hstack([np.ones((len(rows), 1)), Z])


def fit(X, y, lam=1.0):
    w = np.zeros(X.shape[1])
    for _ in range(50):
        p = 1 / (1 + np.exp(-X @ w))
        g = X.T @ (p - y) + lam * np.r_[0, w[1:]]
        H = X.T @ (X * (p * (1 - p))[:, None]) + lam * np.diag(np.r_[0, np.ones(len(w) - 1)])
        w -= np.linalg.solve(H, g)
    return w


def auc(s, y):
    o = np.argsort(s)
    rk = np.empty(len(s))
    rk[o] = np.arange(1, len(s) + 1)
    n1 = y.sum()
    n0 = len(y) - n1
    return (rk[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)


# ---------- evaluation ----------
def daily(rows, y, keep):
    lo, hi = L.YEARS[y]
    y0 = L.C.ms(lo)
    nd = (L.C.ms(hi) - y0) // L.DAYMS + 1
    d = np.zeros(nd)
    for r, k in zip(rows, keep):
        if r["y"] == y and k:
            d[min(nd - 1, (r["ext"] - y0) // L.DAYMS)] += r["pnl"]
    return d


def boot(rows, y, keep):
    a = daily(rows, y, [True] * len(rows))
    b = daily(rows, y, keep)
    n = len(a)
    blk = int(np.ceil(n ** (1 / 3)))
    nb = int(np.ceil(n / blk))
    st = rng.integers(0, n - blk + 1, (5000, nb))
    idx = (st[:, :, None] + np.arange(blk)).reshape(5000, -1)[:, :n]
    dS = (b[idx] - a[idx]).sum(axis=1)
    lo_, hi_ = np.percentile(dS, [5, 95])
    return f"{b.sum() - a.sum():+.0f} [{lo_:+.0f}; {hi_:+.0f}]"


def ev(rows, y, skip):
    """skip: per-row bool for rows; returns metrics dict with removal counts on year y."""
    keep = [not s for s in skip]
    m = L.metrics(rows, y, keep)
    yr = [(r, s) for r, s in zip(rows, skip) if r["y"] == y]
    n = len(yr)
    rem = [r for r, s in yr if s]
    c = collections.Counter(r["cl"] for r, _ in yr)
    cr = collections.Counter(r["cl"] for r in rem)
    m["rem"] = len(rem)
    m["frac"] = len(rem) / n
    m["enr"] = (cr["stop"] / c["stop"]) / (len(rem) / n) if rem and c["stop"] else float("nan")
    m["senr"] = (cr["small"] / c["small"]) / (len(rem) / n) if rem and c["small"] else float("nan")
    m["rm"] = {k: (cr[k], len(rem) * c[k] / n, sum(r["pnl"] for r in rem if r["cl"] == k)) for k in ("stop", "small", "win")}
    return m


def km(m):
    return (f"{m['gap']:.0f} · {m['wr']:.0f} · {m['sh']:.2f} · {m['ss']} · {m['ms']} · {m['mn']} · {m['sn']}·{m['st']:+.0f} · {m['smn']}·{m['sm']:+.0f} · {m['rr']:.2f}")


def rmv(m):
    q = m["rm"]
    return " · ".join(f"{q[k][0]} ({q[k][1]:.1f})" for k in ("stop", "small", "win"))


if os.environ.get("TK964_PLATEAU"):  # PS-1245: plateau of the survivors
    PL = [(f"BTC / MA30 < {t:+.1%}", lambda r, t=t: r["btcma"] < t) for t in (-0.02, -0.03, -0.04, -0.053, -0.07, -0.10)]
    PL += [(f"setup age < {a} min", lambda r, a=a: r["setup_age"] < a) for a in (60, 120, 180, 240, 300)]
    o = ["# TK-964 PS-1245 plateau (post hoc)\n\nkey metrics: max d · WR · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R; removed stops · small · wins (exp.); enr; ΔΣ [90 %]\n\n"
         "| rule | base | year | key metrics | removed (exp.) | enr | ΔΣ $ [90 %] |\n|---|---|---|---|---|---|---|\n"]
    for b, rows in B.items():
        for y in ("2025", "2026"):
            o.append(f"| base | {b} | {y} | {km(ev(rows, y, [False] * len(rows)))} | — | — | — |\n")
        for name, fn in PL:
            skip = [bool(fn(r)) for r in rows]
            for y in ("2025", "2026"):
                m = ev(rows, y, skip)
                o.append(f"| {name} | {b} | {y} | {km(m)} | {rmv(m)} | {m['enr']:.2f} | {boot(rows, y, [not s for s in skip])} |\n")
    open(OUT, "w").write("".join(o))
    sys.exit(0)

o = []
P = o.append
P("# TK-964 step 3 — rules picked on one year, checked on the other (prereg PS-1244)\n\n"
  f"{len(RULES)} single-property rules + model M, × 2 bases × 2 directions. Key metrics: max d · WR % · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R. "
  "Removed: stops (exp.) · small (exp.) · wins (exp.), expected = random removal of the same count. enr = stop enrichment (share of stops removed / share of trades removed); "
  "senr = the same for small minuses.\n\n")
AGG = []
PICKS = []
for b, rows in B.items():
    base = {y: ev(rows, y, [False] * len(rows)) for y in ("2025", "2026")}
    for S, Cy in (("2025", "2026"), ("2026", "2025")):
        P(f"## {b}: pick on {S} → check on {Cy}\n\nBase {S}: {km(base[S])}; base {Cy}: {km(base[Cy])}.\n\n")
        res = []
        for name, fn in RULES:
            skip = [bool(fn(r)) for r in rows]
            ms_, mc = ev(rows, S, skip), ev(rows, Cy, skip)
            elig = ms_["frac"] <= 0.30 and ms_["enr"] >= 1.5 and ms_["sh"] > base[S]["sh"]
            res.append((name, skip, ms_, mc, elig))
        # model M
        ys = [r for r in rows if r["y"] == S]
        Xs = design(ys, ys)
        yv = np.array([r["cl"] == "stop" for r in ys], float)
        w = fit(Xs, yv)
        sS = Xs @ w
        thr = np.percentile(sS, 90)
        Xa = design(rows, ys)
        sa = Xa @ w
        skip = [bool(s >= thr) for s in sa]
        yc = [i for i, r in enumerate(rows) if r["y"] == Cy]
        aucS = auc(sS, yv)
        aucC = auc(sa[yc], np.array([rows[i]["cl"] == "stop" for i in yc], float))
        ms_, mc = ev(rows, S, skip), ev(rows, Cy, skip)
        res.append((f"M logistic top 10 % (AUC {S} {aucS:.2f}, {Cy} {aucC:.2f})", skip, ms_, mc, True))
        el = [x for x in res if x[4]]
        bc = base[Cy]

        def cell(mc):
            if not (mc["enr"] > 1):
                return "false+"
            if mc["sh"] >= bc["sh"] and mc["gap"] <= bc["gap"] + 7:
                return "**true+**"
            return "stops true+, money false+"
        n_en = sum(1 for x in el[:-1] if x[3]["enr"] > 1)
        AGG.append((b, S, Cy, len(el) - 1, n_en))
        P(f"Eligible on {S}: {len(el) - 1} of {len(RULES)} rules; stop-enriched on {Cy}: {n_en} of {len(el) - 1}.\n\n"
          f"| rule | {S}: cut % · enr · senr · Sharpe · max d | {Cy}: cut % · enr · senr · Sharpe · max d | {Cy} removed stops · small · wins (exp.) | cell on {Cy} |\n|---|---|---|---|---|\n")
        for name, skip, ms_, mc, e in sorted(el, key=lambda x: -x[2]["sh"]):
            P(f"| {name} | {100 * ms_['frac']:.0f} · {ms_['enr']:.2f} · {ms_['senr']:.2f} · {ms_['sh']:.2f} · {ms_['gap']:.0f} | "
              f"{100 * mc['frac']:.0f} · {mc['enr']:.2f} · {mc['senr']:.2f} · {mc['sh']:.2f} · {mc['gap']:.0f} | {rmv(mc)} | {cell(mc)} |\n")
        picks = sorted(el[:-1], key=lambda x: -x[2]["sh"])[:3] + [el[-1]]
        P(f"\n### {b} picks on {S}: key metrics both years, ΔΣ day-block 90 % on {Cy}\n\n| rule | year | key metrics | removed stops · small · wins (exp.) | ΔΣ $ [90 %] |\n|---|---|---|---|---|\n")
        P(f"| base | 2025 | {km(base['2025'])} | — | — |\n| base | 2026 | {km(base['2026'])} | — | — |\n")
        for name, skip, ms_, mc, e in picks:
            for y in ("2025", "2026"):
                m = ev(rows, y, skip)
                P(f"| {name} | {y} | {km(m)} | {rmv(m)} | {boot(rows, y, [not s for s in skip])} |\n")
            PICKS.append((b, S, name, skip, cell(mc)))
        P("\n")

P("## Aggregate — do 2025-eligible rules carry their stop cut to the other year?\n\n| base | pick → check | eligible | stop-enriched on check year | share |\n|---|---|---|---|---|\n")
for b, S, Cy, ne, nn in AGG:
    P(f"| {b} | {S} → {Cy} | {ne} | {nn} | {100 * nn / max(1, ne):.0f} % |\n")

P("\n## Months of the picks (key metrics per month: n · max d · WR · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R)\n")
for b, S, name, skip, c in PICKS:
    rows = B[b]
    P(f"\n### {b} · pick on {S} · {name} · check cell {c}\n\n| month | 2025 base → rule | 2026 base → rule |\n|---|---|---|\n")
    mm = {y: (L.metrics(rows, y), L.metrics(rows, y, [not s for s in skip])) for y in ("2025", "2026")}
    for k in range(1, 13):
        cells = []
        for y in ("2025", "2026"):
            a, v = mm[y][0]["mon"].get(k), mm[y][1]["mon"].get(k)
            cells.append("—" if a is None else f"{a['n']}·{a['sn']}st·{a['smn']}sm·Sh {a['sh']:.1f} → {v['n']}·{v['sn']}st·{v['smn']}sm·Sh {v['sh']:.1f}")
        P(f"| {k:02d} | {cells[0]} | {cells[1]} |\n")
open(OUT, "w").write("".join(o))
print("written", OUT, len(RULES))
