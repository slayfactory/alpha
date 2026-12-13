#!/usr/bin/env python3
"""TK-1044 R2: the reading of the stored-row cells (protocol PS-1386 sections 6.2-6.5, 7, 8, 12, 16). Money = `pct` of the stored first-come rows of `x_e25_cn` (K0N + e, 615 trades, 16 months),
% of the deposit at position = deposit, no leverage; pp a month = Σ % / 16 (2025: / 5, 2026: / 11). One module: no outcome is read before `cuts.json` is committed (G2).

  python cells44.py <rows.csv> <rows_in.csv> <scores_base.csv> <scores_tape.csv> <cuts.json> <out dir> [draws=2000] [perms=1000]
writes <out>/r2_cells.md (data sheet, base metrics, quintile tables, overlap, the cell table, nulls, family null, В-299 blocks of the headline cells) and <out>/sets.json (the sets for the xk confirm rows).
Cells: A1-A8, A-T1/2, B1-B6, B-T1/2 (static score sets), C1-C3 + C5 (replayed in entry order), C4 (the stream state). BT1 / BT2 are engine cells: `read_bt44.py`.
"""
import bisect
import collections
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, ".."), os.path.join(HERE, "..", "..", "..", ".claude", "skills", "alpha-research", "scripts"), "/data/tk1044/code"]
import cuts44 as K44  # noqa: E402
import robust44 as RB  # noqa: E402
import affected as AFF  # noqa: E402


HOUR = 3_600_000
M_ALL, M25, M26 = 16.0, 5.0, 11.0
SEED = 1044
LAST = "2026-11-13"
CELLS_ORDER = ["A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A-T1", "A-T2", "B1", "B2", "B3", "B4", "B5", "B6", "B-T1", "B-T2", "C1", "C2", "C3", "C4", "C5"]
MIRROR = {"A1": "A2", "A2": "A1", "A3": "A4", "A4": "A3", "A5": "A6", "A6": "A5", "A7": "A8", "A8": "A7", "B1": "B2", "B2": "B1", "B3": "B4", "B4": "B3", "B5": "B6", "B6": "B5"}
SCORE_CELLS = ["A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "B1", "B2", "B3", "B4", "B5", "B6", "C2", "C3", "C5"]          # the 17 cells of the family null
HEADLINE = ["A1", "B1", "C2", "C4"]                                                                                    # + BT1 (engine, read_bt44.py)
USES_A = {"A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "C2", "C5"}                                                   # cells whose score is NW / LB / BV / Q (coverage rule of section 6.1)


# ───────────────────────────── data ─────────────────────────────

def load_rows(path):
    R = [r for r in csv.DictReader(open(path)) if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= LAST]
    R.sort(key=lambda r: (int(r["ent"]), r["sym"]))
    D = dict(id=np.array([f"{r['sym']}_{r['sig']}" for r in R]), sym=np.array([r["sym"] for r in R]), mo=np.array([r["day"][:7] for r in R]), yr=np.array([r["day"][:4] for r in R]),
             ent=np.array([int(r["ent"]) for r in R]), ext=np.array([int(r["ext"]) for r in R]), sig=np.array([int(r["sig"]) for r in R]), p=np.array([float(r["pct"]) for r in R]),
             stop=np.array([r["cl"] == "stop" for r in R]), pre24=np.array([float(r["pre24"]) if r["pre24"] else np.nan for r in R]))
    return D


class Data:
    def __init__(self, a):
        rows, rows_in, sb, st, cuts = a
        self.D = load_rows(rows)
        self.C = json.load(open(cuts))
        S = K44.load(rows_in, sb, st)
        assert list(S["id"]) == list(self.D["id"]), "scores not aligned with the stored rows"
        self.S = S
        D = self.D
        self.N = len(D["p"])
        self.months = sorted(set(D["mo"]))
        self.y25, self.y26 = D["yr"] == "2025", D["yr"] == "2026"
        self.idx_m = {m: np.flatnonzero(D["mo"] == m) for m in self.months}
        self.tot = float(D["p"].sum())
        self.n_stop = int(D["stop"].sum())


# ───────────────────────────── states and replays (section 6.4) ─────────────────────────────

def replay(D, med_grade, grade, kind):
    """kind 'on' (C1-C3): ON = >= 2 base STOPS of the TAKEN trades with exit in (ent - 168 h, ent); 'onl' (C5): the last 3 TAKEN trades closed before the entry all pct <= 0.
    med_grade None = every ON entry is skipped (C1); else skip only when grade[i] <= med_grade (a NaN grade is not skipped). Returns the skipped mask."""
    N = len(D["p"])
    skip = np.zeros(N, bool)
    ts = []                                    # exit times of the taken stops
    taken = []                                 # sorted list of (ext, p) of the taken trades
    for i in range(N):
        e = D["ent"][i]
        if kind == "on":
            on = sum(1 for x in ts if e - 168 * HOUR < x < e) >= 2
        else:
            k = bisect.bisect_left(taken, (e, -1e18))
            last3 = taken[max(0, k - 3):k]
            on = len(last3) == 3 and all(p <= 0 for _, p in last3)
        if on and (med_grade is None or (grade[i] == grade[i] and grade[i] <= med_grade)):
            skip[i] = True
            continue
        bisect.insort(taken, (int(D["ext"][i]), float(D["p"][i])))
        if D["stop"][i]:
            ts.append(int(D["ext"][i]))
    return skip


def static_on(D):
    """the STATIC stop state on the base path: ≥ 2 base stops (all 615 trades) with exit in (ent - 168 h, ent)."""
    se = np.sort(D["ext"][D["stop"]])
    return np.array([bisect.bisect_left(se, e) - bisect.bisect_right(se, e - 168 * HOUR) >= 2 for e in D["ent"]])


def stream_onl(D, L=3):
    """C4: the last L trades closed before the entry among ALL base trades (shadow outcomes), all pct <= 0."""
    o = np.argsort(D["ext"], kind="stable")
    ex, pp = D["ext"][o], D["p"][o]
    out = np.zeros(len(D["p"]), bool)
    for i, e in enumerate(D["ent"]):
        k = int(np.searchsorted(ex, e, "left"))
        out[i] = k >= L and bool((pp[k - L:k] <= 0).all())
    return out


def build_sets(Dt, S, C):
    """every cell's mask (the skipped set) from the score arrays S (observed or permuted) with the frozen cuts C; returns (masks, pools). `pools[c]` = the null's pool mask (None = all trades)."""
    M = K44.sets(S, C)
    medQ, medB = C["Q"]["median"], C["BURST"]["median"]
    pools = {}
    c1 = replay(Dt, None, None, "on")
    M["C1"], pools["C1"] = c1, None
    on = static_on(Dt)
    M["C2"], pools["C2"] = replay(Dt, medQ, S["Q"], "on"), on
    M["C3"], pools["C3"] = replay(Dt, medB, S["BURST"], "on"), on
    onl = stream_onl(Dt)
    M["C4"], pools["C4"] = onl, None
    M["C5"], pools["C5"] = replay(Dt, medQ, S["Q"], "onl"), onl
    for c in ("C2", "C3", "C5"):                       # the null pool = the static state entries plus the replayed set (a replayed ONL need not be a static ONL)
        pools[c] = pools[c] | M[c]
    return M, pools


# ───────────────────────────── nulls and labels ─────────────────────────────

def null_draws(X, rng, mask, pool, D):
    """D same-count month-stratified random sets from `pool` (None = every trade) at the monthly counts of `mask`: Σ %, Σ % 2025, Σ % 2026, stops (pooled, 2025, 2026)."""
    P, ST = X.D["p"], X.D["stop"]
    out = {k: np.zeros(D) for k in ("S", "S25", "S26", "T", "T25", "T26")}
    for m in X.months:
        ix = X.idx_m[m]
        cnt = int(mask[ix].sum())
        if cnt == 0:
            continue
        if pool is not None:
            ix = ix[pool[ix]]
        assert cnt <= len(ix), (m, cnt, len(ix))
        keys = rng.random((D, len(ix)))
        sel = ix[np.argpartition(keys, cnt - 1, axis=1)[:, :cnt]] if cnt < len(ix) else np.tile(ix, (D, 1))
        s, t = P[sel].sum(1), ST[sel].sum(1)
        out["S"] += s
        out["T"] += t
        if m < "2026":
            out["S25"] += s
            out["T25"] += t
        else:
            out["S26"] += s
            out["T26"] += t
    return out


def null_idx(X, rng, mask, pool, D):
    """the index sets of D same-count month-stratified random draws (D x n) — the selection of `null_draws`."""
    parts = []
    for m in X.months:
        ix = X.idx_m[m]
        cnt = int(mask[ix].sum())
        if cnt == 0:
            continue
        if pool is not None:
            ix = ix[pool[ix]]
        parts.append(ix[np.argpartition(rng.random((D, len(ix))), cnt - 1, axis=1)[:, :cnt]] if cnt < len(ix) else np.tile(ix, (D, 1)))
    return np.concatenate(parts, axis=1)


def jday(X):
    jd = np.array([RB.day_idx(e) for e in X.D["ext"]])
    return jd, (jd >= 0) & (jd < RB.NDAY)


def dseries(X, w, jd, ok):
    return np.bincount(jd[ok], weights=(X.D["p"] * w)[ok], minlength=RB.NDAY)


def ci_delta(X, mask, rng, jd, ok):
    """95 % 7-day-block CI of the skip Δ (pooled, pp a month) by exit day; and the «safe to adopt» test: lower bound >= -$2,50 a month = -0,50 pp a month (section 8)."""
    d = -dseries(X, mask.astype(float), jd, ok)
    lo, hi = AFF.boot_ci(d, rng, 7, 2000, (2.5, 97.5))
    return lo / M_ALL, hi / M_ALL


def dl(S, w, mo):
    return (w - 1.0) * S / mo


def reading(X, name, mask, pool, rng, D):
    """all numbers of one cell (skip headline, ½ and ×1.5 beside) + the null + the label (section 16 item 6). `mask` = the skipped set."""
    P, ST, y25, y26 = X.D["p"], X.D["stop"], X.y25, X.y26
    n, n25, n26 = int(mask.sum()), int((mask & y25).sum()), int((mask & y26).sum())
    S, S25, S26 = float(P[mask].sum()), float(P[mask & y25].sum()), float(P[mask & y26].sum())
    nd = null_draws(X, rng, mask, pool, D)
    r = dict(name=name, n=n, n25=n25, n26=n26, S=S, S25=S25, S26=S26, stops=int(ST[mask].sum()), stops25=int((ST & mask & y25).sum()), stops26=int((ST & mask & y26).sum()),
             wins=int(((~ST) & (P > 0) & mask).sum()), small=int(((~ST) & (P <= 0) & mask).sum()))
    for w, tag in ((0.0, "skip"), (0.5, "half"), (1.5, "x15")):
        obs = (dl(S, w, M_ALL), dl(S25, w, M25), dl(S26, w, M26))
        arr = (dl(nd["S"], w, M_ALL), dl(nd["S25"], w, M25), dl(nd["S26"], w, M26))
        r[tag] = dict(obs=obs, p5=[float(np.percentile(a, 5)) for a in arr], p50=[float(np.percentile(a, 50)) for a in arr], p95=[float(np.percentile(a, 95)) for a in arr])
        if tag == "skip":
            r["p_one"] = (1 + int((arr[0] >= obs[0] - 1e-12).sum())) / (D + 1)              # one-sided: P(random Δ >= observed), pooled
    r["null_stops"] = dict(p50=[float(np.percentile(nd[k], 50)) for k in ("T", "T25", "T26")], p95=[float(np.percentile(nd[k], 95)) for k in ("T", "T25", "T26")])
    r["enrich"] = (r["stops"] / max(X.n_stop, 1)) / (n / X.N) if n else float("nan")
    r["draws"] = D
    return r


def cand_test(obs, p50, p95):
    """«кандидат» test of section 12 on (pooled, 2025, 2026): Δ > 0 in both years, > p95 in one and > p50 in the other."""
    d25, d26 = obs[1], obs[2]
    if not (d25 > 0 and d26 > 0):
        return False
    return (d25 > p95[1] and d26 > p50[2]) or (d26 > p95[2] and d25 > p50[1])


def label(X, r, rr_by_name):
    """the pre-written label of the SKIP action; `rr_by_name` holds the other readings (the mirror set) for «reversed»."""
    nm = r["name"]
    sk = r["skip"]
    nov = X.C["no_value"]
    cover = {y: nov["Q"][y] / X.C["rows"][y] for y in ("2025", "2026")} if nm in USES_A else {"2025": 0.0, "2026": 0.0}
    bad = [y for y in ("2025", "2026") if cover[y] > 0.10]
    if bad:
        return f"данные не видят ({', '.join(f'{y}: {100 * cover[y]:.1f} % no value' for y in bad)}) — described, not labelled"
    above = sk["obs"][0] > sk["p95"][0]
    if min(r["n25"], r["n26"]) < 20:
        return f"мало сделок (2025 n={r['n25']}, 2026 n={r['n26']}; pooled above p95: {'yes' if above else 'no'}{' — partial at most' if above else ''})"
    if cand_test(sk["obs"], sk["p50"], sk["p95"]):
        return "кандидат"
    if above:
        return "partial"
    rev = cand_test(r["x15"]["obs"], r["x15"]["p50"], r["x15"]["p95"])
    mir = rr_by_name.get(MIRROR.get(nm))
    if mir is not None and cand_test(mir["skip"]["obs"], mir["skip"]["p50"], mir["skip"]["p95"]):
        rev = True
    if rev:
        return "reversed (the ×1.5 action or the mirror set meets the «кандидат» test — a lead found after the look, its own prereg)"
    x = sk["p95"][0] - sk["p50"][0]
    return f"not distinguishable (sees ≥ {x:.2f} pp a month)"


# ───────────────────────────── family null (section 7.2) ─────────────────────────────

def null_table(X, rng, D=1500):
    """pooled null p50 / p95 of the skip Δ of a random set of n trades, proportional month allocation (largest remainder), n on a grid of 20."""
    grid = list(range(20, 361, 20))
    P = X.D["p"]
    sizes = np.array([len(X.idx_m[m]) for m in X.months])
    tab = {}
    for n in grid:
        raw = n * sizes / sizes.sum()
        k = np.floor(raw).astype(int)
        k[np.argsort(-(raw - k))[:n - k.sum()]] += 1
        s = np.zeros(D)
        for m, c in zip(X.months, k):
            ix = X.idx_m[m]
            if c:
                s += P[ix[np.argpartition(rng.random((D, len(ix))), c - 1, axis=1)[:, :c]]].sum(1)
        d = -s / M_ALL
        tab[n] = (float(np.percentile(d, 50)), float(np.percentile(d, 95)))
    return tab


def tab_at(tab, n):
    g = sorted(tab)
    if n <= g[0]:
        return tab[g[0]]
    if n >= g[-1]:
        return tab[g[-1]]
    i = bisect.bisect_right(g, n) - 1
    f = (n - g[i]) / (g[i + 1] - g[i])
    return tuple(tab[g[i]][j] * (1 - f) + tab[g[i + 1]][j] * f for j in (0, 1))


def quint_sets(X):
    """the 34 descriptive sets (masks): six scores x 5 quintiles (by the pooled mid-rank over rows with a value) + Q (above / below its median) x pre24 sign (4)."""
    S = X.S
    out = {}
    for k in ("NW", "LB", "BV", "Q", "BURST", "HANG"):
        v = S[k]
        ok = np.isfinite(v)
        q = np.full(X.N, -1)
        mr = K44.midrank(v[ok])
        q[ok] = np.minimum(4, np.floor(5 * (mr - 0.5) / ok.sum()).astype(int))
        for j in range(5):
            out[f"{k} q{j + 1}"] = q == j
    medQ = X.C["Q"]["median"]
    with np.errstate(invalid="ignore"):
        pos, neg = X.D["pre24"] > 0, X.D["pre24"] <= 0
        strong, weak = S["Q"] > medQ, S["Q"] <= medQ
    for nm, a in (("Q-strong", strong), ("Q-weak", weak)):
        out[f"{nm} x pre24>0"] = a & pos
        out[f"{nm} x pre24<=0"] = a & neg
    return out


def family_null(X, tab, cuts_sets_obs, perms, rng):
    """within-month permutations of the score tuple; per permutation: cells reaching «partial» (pooled skip Δ > the table p95 at n), best Δ − p50, best excess of the 34 descriptive sets."""
    D, C, S = X.D, X.C, X.S
    keys = ["NW", "LB", "BV", "Q", "BURST", "HANG", "AR10", "RNG24"]
    P = D["p"]
    tot = P.sum()
    Q34 = quint_sets(X)
    qlab = {k: np.full(X.N, -1) for k in ("NW", "LB", "BV", "Q", "BURST", "HANG")}
    for nm, m in Q34.items():
        if " q" in nm:
            qlab[nm.split(" q")[0]][m] = int(nm.split(" q")[1]) - 1
    with np.errstate(invalid="ignore"):
        pre_pos, pre_neg = D["pre24"] > 0, D["pre24"] <= 0
    medQ = C["Q"]["median"]

    def stat(Sx, ql):
        M, _ = build_sets(D, Sx, C)
        reach, best = 0, -1e9
        for c in SCORE_CELLS:
            m = M[c]
            n = int(m.sum())
            if n == 0:
                continue
            d = -P[m].sum() / M_ALL
            p50, p95 = tab_at(tab, n)
            reach += int(d > p95)
            best = max(best, d - p50)
        bq = -1e9
        sets34 = [ql[k] == j for k in ql for j in range(5)]
        with np.errstate(invalid="ignore"):
            st, wk = Sx["Q"] > medQ, Sx["Q"] <= medQ
        sets34 += [st & pre_pos, st & pre_neg, wk & pre_pos, wk & pre_neg]
        for m in sets34:
            n = int(m.sum())
            if n:
                bq = max(bq, (n / X.N * tot - P[m].sum()) / M_ALL)
        return reach, best, bq

    obs = stat(S, qlab)
    res = np.zeros((perms, 3))
    for b in range(perms):
        perm = np.arange(X.N)
        for m in X.months:
            ix = X.idx_m[m]
            perm[ix] = rng.permutation(ix)
        Sx = dict(S)
        for k in keys:
            Sx[k] = S[k][perm]
        res[b] = stat(Sx, {k: v[perm] for k, v in qlab.items()})
    return obs, res


# ───────────────────────────── year transfer (section 7.5) ─────────────────────────────

def transfer(X, name):
    """the set re-cut on the OTHER year's marginal: (year, n, Σ skip Δ pp a month) for 2025 read with 2026 cuts and 2026 with 2025 cuts. Only the single-score sets A1-A8, B1-B4, twins; joint / state cells: None."""
    spec = {"A1": ("Q", "low"), "A2": ("Q", "high"), "A3": ("NW", "high"), "A4": ("NW", "low"), "A5": ("LB", "low"), "A6": ("LB", "high"), "A7": ("BV", "high"), "A8": ("BV", "low"),
            "B1": ("BURST", "low"), "B2": ("BURST", "high"), "B3": ("HANG", "high"), "B4": ("HANG", "low"), "A-T1": ("RNG24", "high"), "A-T2": ("RNG24", "low"), "B-T1": ("AR10", "low"), "B-T2": ("AR10", "high")}
    if name not in spec:
        return None
    k, side = spec[name]
    v, P = X.S[k], X.D["p"]
    out = []
    for y, o, mo in (("2025", "2026", M25), ("2026", "2025", M26)):
        vo = v[(X.D["yr"] == o) & np.isfinite(v)]
        c = K44.kth(vo)[side]
        m = (X.D["yr"] == y) & np.isfinite(v) & ((v <= c) if side == "low" else (v >= c))
        out.append((y, int(m.sum()), float(-P[m].sum() / mo)))
    return out


# ───────────────────────────── reports ─────────────────────────────

def f2(x):
    return f"{x:+.2f}"


def trade_tr(X, w):
    """a trade list (robust44 form) of the base with weights w (0 = skipped); p scaled by w, a skipped trade removed."""
    k = w > 0
    return dict(mo=X.D["mo"][k], ext=X.D["ext"][k], p=X.D["p"][k] * w[k], stop=X.D["stop"][k], sym=X.D["sym"][k])


def main(a, out, draws, perms):
    X = Data(a[:5])
    D, C = X.D, X.C
    rng = np.random.default_rng(SEED)
    os.makedirs(out, exist_ok=True)
    L = []
    w = L.append
    # ── data sheet
    w("# TK-1044 R2: stored-row cells (measured; seen data; entries 01.08.2025–13.11.2026; position = deposit, no leverage; money = % of the deposit, $ at $500 = % × 5; fee Bybit VIP 3 maker 1,4 / taker 3,5 bps, delay 4 ms; every label «seen only — rows read 4×, no unseen day»)\n")
    w(f"## Data sheet\n\nSource: stored rows of `x_e25_cn` (`kb/task/TK-1003/data/rows.csv`), {X.N} trades, {len(set(D['sym']))} coins, {len(X.months)} months ({int(X.y25.sum())} in 2025, {int(X.y26.sum())} in 2026); scores from `kb/task/TK-1044/data/probe/` (label-blind, `cuts.json` committed before this join); draws {draws}, permutations {perms}, seed {SEED}.\n")
    w("«no value» rows per score per year (rule: > 10 % in a year → «данные не видят» for that year of all its cells):\n\n| score | 2025 | 2026 |\n|---|---|---|")
    for k in ("NW", "LB", "BV", "Q", "BURST", "HANG", "AR10", "RNG24"):
        w(f"| {k} | {C['no_value'][k]['2025']} of {C['rows']['2025']} ({100 * C['no_value'][k]['2025'] / C['rows']['2025']:.1f} %) | {C['no_value'][k]['2026']} of {C['rows']['2026']} ({100 * C['no_value'][k]['2026'] / C['rows']['2026']:.1f} %) |")
    w("\nRealized set sizes (all / 2025 / 2026): " + "; ".join(f"{k} {v[0]} / {v[1]} / {v[2]}" for k, v in sorted(C["sets_n"].items())) + "\n")
    # ── base metrics
    ones = np.ones(X.N)
    base_tr = trade_tr(X, ones)
    sm = RB.summary(base_tr)
    w(f"## Base metric set (first number = перехай, exit-day axis)\n\nперехай **{sm['gap']} days** · DD {sm['dd']:.2f} % (${sm['dd_usd']:.1f}) · WR {sm['wr']:.1f} % · monthly Sharpe {sm['sharpe']:.2f} · max stops in a row {sm['max_stops_row']} · max minuses in a row {sm['max_minus_row']} · "
      f"NET {sm['net']:+.2f} % = {sm['pp']:+.2f} pp a month (${sm['usd_month']:.1f} a month) · stops {sm['n_stop']} · {sm['s_stop']:+.2f} %, small minuses {sm['n_small']} · {sm['s_small']:+.2f} %, wins {sm['n_win']} · {sm['s_win']:+.2f} % · "
      f"avg win {sm['avg_win']:+.3f} % (n {sm['n_win']}), avg loss {sm['avg_loss']:+.3f} % (n {sm['n_loss']}) · months ≥ 0: {sm['nonneg']} of 16, worst month {sm['worst']:+.1f} %.\n")
    # ── sets, replays
    M, pools = build_sets(D, X.S, C)
    on = static_on(D)
    c1_static = float(-D["p"][on].sum() / M_ALL)
    w(f"## Gate G0 (C1 on the STATIC state): {int(on.sum())} entries ({int((on & X.y25).sum())} / {int((on & X.y26).sum())}), stops {int(D['stop'][on].sum())}, skip Δ {c1_static:+.2f} pp a month (the protocol value −0,93: {'PASS' if abs(c1_static + 0.93) < 0.01 else 'FAIL'}); replayed C1: {int(M['C1'].sum())} entries skipped, Δ {-D['p'][M['C1']].sum() / M_ALL:+.2f}.\n")
    # ── cells
    rr = {}
    for nm in CELLS_ORDER:
        rr[nm] = reading(X, nm, M[nm], pools.get(nm), rng, draws)
    for nm in CELLS_ORDER:
        rr[nm]["label"] = label(X, rr[nm], rr)
    # Holm over the 25 cells (info): the 23 here + BT1 / BT2 added by read_bt44.py (their p enters there as an extra line)
    ps = sorted((rr[n]["p_one"], n) for n in CELLS_ORDER)
    holm, m_all, run_max = {}, 25, 0.0
    for k, (p, n) in enumerate(ps):
        run_max = max(run_max, min(1.0, p * (m_all - k)))
        holm[n] = run_max
    rr_json = {}
    w("## The cell table (skip = the headline action; Δ in pp a month at position = deposit; null = same-count month-stratified random sets, p50 / p95)\n")
    w("| cell | n (all / 2025 / 2026) | stops · small · wins in the set | Δ skip pooled (null p50 / p95) | 2025 Δ (p50 / p95) | 2026 Δ (p50 / p95) | stops cut (p50 / p95) | enrichment | ½ pooled | ×1,5 pooled, leverage (null p50 / p95; 2025 / 2026 Δ) | P(random ≥) | Holm adj. p (25-cell family, BT1 / BT2 not yet in; info) | label (seen only) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for nm in CELLS_ORDER:
        r = rr[nm]
        sk = r["skip"]
        w(f"| {nm} | {r['n']} / {r['n25']} / {r['n26']} | {r['stops']} · {r['small']} · {r['wins']} | {f2(sk['obs'][0])} ({f2(sk['p50'][0])} / {f2(sk['p95'][0])}) | {f2(sk['obs'][1])} ({f2(sk['p50'][1])} / {f2(sk['p95'][1])}) | "
          f"{f2(sk['obs'][2])} ({f2(sk['p50'][2])} / {f2(sk['p95'][2])}) | {r['stops']} ({r['null_stops']['p50'][0]:.0f} / {r['null_stops']['p95'][0]:.0f}) | {r['enrich']:.2f}× | {f2(r['half']['obs'][0])} | {f2(r['x15']['obs'][0])} ({f2(r['x15']['p50'][0])} / {f2(r['x15']['p95'][0])}; {f2(r['x15']['obs'][1])} / {f2(r['x15']['obs'][2])}) | {r['p_one']:.3f} | {holm[nm]:.2f} | {r['label']} |")
        rr_json[nm] = {k: (v if not isinstance(v, np.ndarray) else v.tolist()) for k, v in r.items()}
    jd, okj = jday(X)
    w("\n## Day-block CI of the skip Δ and the «safe to adopt» test (section 8: lower bound of the 7-day-block 95 % CI >= −$2,50 a month = −0,50 pp a month; a change that only cuts DD or cost)\n\n| cell | Δ skip pooled | 95 % CI | lower bound >= −0,50 pp |\n|---|---|---|---|")
    ci_rng = np.random.default_rng(SEED + 1)
    for nm in CELLS_ORDER:
        lo, hi = ci_delta(X, M[nm], ci_rng, jd, okj)
        rr[nm]["ci"] = (lo, hi)
        w(f"| {nm} | {rr[nm]['skip']['obs'][0]:+.2f} | {lo:+.2f} … {hi:+.2f} | {'yes' if lo >= -0.5 else 'no'} |")
    w("\n## Max DD and перехай of the headline skips against random sets of the same count (500 draws, month-stratified; exit-day axis; one realization of a DD, so the null is the honest bar)\n\n| cell | n skipped | DD % obs (random p5 / p50 / p95) | перехай obs (random p5 / p50 / p95) | P(random DD ≤ obs) |\n|---|---|---|---|---|")
    dd_rng = np.random.default_rng(SEED + 2)
    for nm in HEADLINE:
        idx = null_idx(X, dd_rng, M[nm], pools.get(nm), 500)
        dds, gps = [], []
        for row in idx:
            wv = np.ones(X.N)
            wv[row] = 0.0
            g_, d_, _, _, _ = RB.rehigh_and_dd(dseries(X, wv, jd, okj))
            dds.append(d_)
            gps.append(g_)
        g0, d0, _, _, _ = RB.rehigh_and_dd(dseries(X, np.where(M[nm], 0.0, 1.0), jd, okj))
        qd, qg = np.percentile(dds, [5, 50, 95]), np.percentile(gps, [5, 50, 95])
        w(f"| {nm} | {int(M[nm].sum())} | {d0:.1f} ({qd[0]:.1f} / {qd[1]:.1f} / {qd[2]:.1f}) | {g0} ({qg[0]:.0f} / {qg[1]:.0f} / {qg[2]:.0f}) | {float((np.array(dds) <= d0 + 1e-9).mean()):.2f} |")
    w("\nTwins (A-T1, A-T2, B-T1, B-T2) are CONTROLS on price alone, never levers; a lever cell that does not beat its twin reads «плюс, не отличим от волатильности». C1–C3 / C5 are the REPLAYED sets (a skipped trade closes nothing), C4 the stream state; C2 / C3 / C5 pools = the static ON / ONL entries.\n")
    w("Static beside replayed (skip Δ pp a month; n): " + "; ".join(
        f"{nm} static {-D['p'][s].sum() / M_ALL:+.2f} (n {int(s.sum())}) vs replayed {rr[nm]['skip']['obs'][0]:+.2f} (n {rr[nm]['n']})"
        for nm, s in (("C1", on), ("C2", on & (X.S["Q"] <= C["Q"]["median"])), ("C3", on & (X.S["BURST"] <= C["BURST"]["median"])), ("C5", pools["C5"] & (X.S["Q"] <= C["Q"]["median"])))) + "\n")
    # ── year-transfer sensitivity
    w("## Year-transfer sensitivity (section 7.5; the cut re-fitted on the OTHER year's marginal; not a trial)\n\n| cell | 2025 read with 2026's cut: n · skip Δ pp a month | 2026 read with 2025's cut: n · skip Δ | frozen (pooled-cut) 2025 / 2026 Δ |\n|---|---|---|---|")
    for nm in CELLS_ORDER:
        t = transfer(X, nm)
        if t:
            w(f"| {nm} | {t[0][1]} · {t[0][2]:+.2f} | {t[1][1]} · {t[1][2]:+.2f} | {rr[nm]['skip']['obs'][1]:+.2f} / {rr[nm]['skip']['obs'][2]:+.2f} |")
    # ── quintile tables
    Q34 = quint_sets(X)
    w("\n## Descriptive quintile tables (measurement, 34 sets counted as looks; by the pooled mid-rank; per year: n · stops · small minuses · wins · Σ %)\n\n| set | all n | stops | small | wins | Σ % | 2025 n · stops · Σ % | 2026 n · stops · Σ % |\n|---|---|---|---|---|---|---|---|")
    for nm, m in Q34.items():
        P, ST = D["p"], D["stop"]
        w(f"| {nm} | {int(m.sum())} | {int(ST[m].sum())} | {int(((~ST) & (P <= 0) & m).sum())} | {int(((~ST) & (P > 0) & m).sum())} | {P[m].sum():+.1f} | {int((m & X.y25).sum())} · {int((ST & m & X.y25).sum())} · {P[m & X.y25].sum():+.1f} | "
          f"{int((m & X.y26).sum())} · {int((ST & m & X.y26).sum())} · {P[m & X.y26].sum():+.1f} |")
    # ── overlap table (Spearman of Q with pre-entry features; no outcome)
    rin = {r["id"]: r for r in csv.DictReader(open(a[1]))}
    feat = {k: np.array([float(rin[i][k]) if rin[i][k] not in ("", "nan") else np.nan for i in D["id"]]) for k in ("vol30", "liq30", "rng24")}
    feat["pre24"] = D["pre24"]
    w("\n## Overlap table (Spearman of Q with the pre-entry features that TK-1040 also uses; no outcome)\n\n| feature | ρ with Q | n |\n|---|---|---|")
    for k, v in feat.items():
        ok = np.isfinite(v) & np.isfinite(X.S["Q"])
        w(f"| {k} | {np.corrcoef(K44.midrank(v[ok]), K44.midrank(X.S['Q'][ok]))[0, 1]:+.2f} | {int(ok.sum())} |")
    # ── family null
    tab = null_table(X, rng)
    obs, res = family_null(X, tab, M, perms, rng)
    pc = lambda a_: np.percentile(a_, [5, 50, 95])
    w(f"\n## Family null (1000 within-month permutations of the score tuple; the table of the random-set bar is built on the same draws)\n\n| statistic | observed | permutations 5 / 50 / 95 % | P(perm ≥ obs) |\n|---|---|---|---|")
    for j, nm in enumerate(("cells reaching «partial» or better (of 17 score cells)", "best Δ − p50 over the 17 score cells (pp a month)", "best excess of the 34 descriptive sets (pp a month)")):
        q = pc(res[:, j])
        w(f"| {nm} | {obs[j]:.2f} | {q[0]:.2f} / {q[1]:.2f} / {q[2]:.2f} | {(1 + int((res[:, j] >= obs[j] - 1e-12).sum())) / (perms + 1):.3f} |")
    w("\nThe observed count at or below the permutation p95 → the family is «not above the noise» (TK-1037 form). The skip-Δ table of the null by size is the approximation named in section 16 item 7 (all-615 pool, proportional months).\n")
    # ── В-299 blocks: base + headline cells
    cols = {"base": base_tr}
    for nm in HEADLINE:
        wt = np.where(M[nm], 0.0, 1.0)
        cols[f"{nm} skip"] = trade_tr(X, wt)
    txt, B = RB.md_block(cols, RB.monthly(base_tr))
    w("\n## В-299 robustness block: base and the headline cells by their skip action (entry month; exit-day axis for перехай / DD; % of the deposit)\n\n" + txt)
    for nm in ["base"] + [f"{h} skip" for h in HEADLINE]:
        w(RB.md_monthly(nm, cols[nm], None if nm == "base" else base_tr))
    # ── top-3 trimmed group result of the headline sets (group = the trade-by-trade list is written to sets.csv)
    w("## Group results of the headline sets (the sum of the set's trades and without its top 3 trades; the trade-by-trade list is in `sets_trades.csv`)\n\n| set | n | Σ % of the set | Σ % without its top 3 | stops in the set |\n|---|---|---|---|---|")
    with open(f"{out}/sets_trades.csv", "w", newline="\n") as f:
        f.write("cell,id,mo,ent,ext,pct,stop\n")
        for nm in HEADLINE:
            m = M[nm]
            v = np.sort(D["p"][m])[::-1]
            w(f"| {nm} | {int(m.sum())} | {D['p'][m].sum():+.2f} | {D['p'][m].sum() - v[:3].sum():+.2f} | {int(D['stop'][m].sum())} |")
            for i in np.flatnonzero(m):
                f.write(f"{nm},{D['id'][i]},{D['mo'][i]},{D['ent'][i]},{D['ext'][i]},{D['p'][i]:.4f},{int(D['stop'][i])}\n")
    # ── info columns: DSR
    try:
        import selection_bias as SB
        w("\n## DSR info column (trials 59; Sharpe of the cell's daily P&L by exit day, per-day units; the base for reference)\n\n| cell | daily Sharpe | se | noise bar (best of 59) | deflated | survives |\n|---|---|---|---|---|---|")
        for nm in ["base"] + CELLS_ORDER:
            tr = base_tr if nm == "base" else trade_tr(X, np.where(M[nm], 0.0, 1.0))
            d = RB.daily(tr)
            sd = d.std(ddof=1)
            sh = float(d.mean() / sd) if sd > 0 else float("nan")
            se = float(np.sqrt((1 + 0.5 * sh * sh) / (len(d) - 1)))
            s = SB.significance(sh, se, 59)
            w(f"| {nm} | {sh:.3f} | {se:.3f} | {s['noise_bar']:.3f} | {s['deflated']:+.3f} | {'yes' if s['survives'] else 'no'} |")
    except Exception as e:  # noqa: BLE001
        w(f"\nDSR column not computed: {e}")
    open(f"{out}/r2_cells.md", "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    json.dump({"sets": {k: [str(i) for i in D["id"][v]] for k, v in M.items()}, "readings": rr_json, "holm": holm,
               "family": {"obs": list(map(float, obs)), "perm": res.tolist()}}, open(f"{out}/sets.json", "w"), default=float)
    print("\n".join(L[:6]))
    print("written", f"{out}/r2_cells.md", len("\n".join(L)))


if __name__ == "__main__":
    args = sys.argv[1:]
    main(args[:5], args[5], int(args[6]) if len(args) > 6 else 2000, int(args[7]) if len(args) > 7 else 1000)
