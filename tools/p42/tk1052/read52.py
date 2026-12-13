#!/usr/bin/env python3
"""TK-1052 (PS-1388) R3: the reader of the engine passes. Money = % of the deposit at position = deposit, no leverage (engine net x 5 / 25), $ at $500 = % x 5, pp a month = sum / 16 (2025 / 5, 2026 / 11).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1024/code:/data/tk1052/code /data/tk592/venv/bin/python read52.py a    <run root A> <r1 dir> <out dir>
       ... read52.py full <run root A> <run root B> <r1 dir> <out dir> [draws=2000] [dd_draws=1000] [perms=1000]
  env WINS = a window subset (smoke slice), the 16-month divisors then mean nothing.
`a` = the realized-price table of P0 / P0b (the first number; no flag, no cell). `full` = the 18 cells of PS-1388 section 7 with the nulls of section 8, the labels of section 12 as written in section 17.8.
Reuses `rows45.light_rows` (engine rows + first-come), `robust44` (В-299 block), `selection_bias.significance` (DSR info column); the set / null arithmetic is the one of `read_bt44.null_bt`.
"""
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for _p in (os.path.join(HERE, "..", "tk1044"), os.path.join(HERE, "..", "tk1045"), os.path.join(HERE, ".."), HERE):
    if os.path.isdir(_p):
        sys.path.insert(0, _p)
import robust44 as RB  # noqa: E402
import rows45 as W  # noqa: E402
import rows52 as R52  # noqa: E402

SEED = 1052
MM = {"all": 16.0, "2025": 5.0, "2026": 11.0}
NS, QS = R52.NS, R52.QS
WINS = os.environ.get("WINS")


def yr(mo):
    return "2025" if mo < "2026" else "2026"


def pool_rows(root, cell):
    R = W.light_rows(f"{root}/run", cell, fc_only=False)
    if WINS:
        R = [r for r in R if r["w"] in WINS.split()]
    return {(r["sym"], r["sig"]): r for r in R}


def p_of(r):
    return r["pnl"] / 25.0


def tl(rows):
    return dict(mo=np.array([r["mo"] for r in rows]), ext=np.array([r["ext"] for r in rows]), p=np.array([p_of(r) for r in rows]),
                stop=np.array([r["kind"] == "stop" for r in rows]), sym=np.array([r["sym"] for r in rows]))


def fc_list(P):
    return sorted((r for r in P.values() if r["fc"]), key=lambda r: (r["ent"], r["sym"]))


def pp(x, per="all"):
    return x / MM[per]


def f2(x):
    return f"{x:+.2f}"


def vessel(rows):
    """stops n · %, small minuses n · %, wins n · % (stops = kind stop; small minuses = the other exits with P&L <= 0), NET %."""
    st = [p_of(r) for r in rows if r["kind"] == "stop"]
    sm = [p_of(r) for r in rows if r["kind"] != "stop" and p_of(r) <= 0]
    wn = [p_of(r) for r in rows if r["kind"] != "stop" and p_of(r) > 0]
    return dict(n_stop=len(st), s_stop=sum(st), n_small=len(sm), s_small=sum(sm), n_win=len(wn), s_win=sum(wn), net=sum(st) + sum(sm) + sum(wn))


def vline(v):
    return f"stops {v['n_stop']} · {v['s_stop']:+.2f} | small minuses {v['n_small']} · {v['s_small']:+.2f} | wins {v['n_win']} · {v['s_win']:+.2f} | NET {v['net']:+.2f}"


def load_flags(r1):
    F = {}
    for r in csv.DictReader(open(f"{r1}/flags52.csv")):
        F[(r["sym"], int(r["sig"]))] = r
    return F


def null_draw(rng, pool_by_mo, count_by_mo, d, draws):
    """same-count month-stratified random sets: sums of d over the draws, columns pooled / 2025 / 2026."""
    out = np.zeros((draws, 3))
    for m, c in sorted(count_by_mo.items()):
        ix = pool_by_mo.get(m)
        if c == 0 or ix is None or len(ix) == 0:
            continue
        c = min(c, len(ix))
        sel = ix[np.argpartition(rng.random((draws, len(ix))), c - 1, axis=1)[:, :c]] if c < len(ix) else np.tile(ix, (draws, 1))
        s = d[sel].sum(1)
        out[:, 0] += s
        out[:, 1 if m < "2026" else 2] += s
    return out


def pct(a, q):
    return float(np.percentile(a, q))


class Base:
    """the 615 first-come base trades (arrays aligned), the pool, flags, the P0 / P0b tables."""

    def __init__(self, A, F):
        self.P = pool_rows(A, "x_e25_cn")
        self.rows = fc_list(self.P)
        self.key = [(r["sym"], r["sig"]) for r in self.rows]
        n = len(self.rows)
        self.n = n
        self.mo = np.array([r["mo"] for r in self.rows])
        self.sig = np.array([r["sig"] for r in self.rows])
        self.ent = np.array([r["ent"] for r in self.rows])
        self.ext = np.array([r["ext"] for r in self.rows])
        self.p = np.array([p_of(r) for r in self.rows])
        self.stop = np.array([r["kind"] == "stop" for r in self.rows])
        self.F = [F[k] for k in self.key]
        self.high = np.array([int(f["high_D"]) for f in self.F])
        self.open = {N: (self.ent <= self.sig + 1000 * N) & (self.ext > self.sig + 1000 * N) for N in NS}
        self.pool_by_mo = {N: {m: np.flatnonzero(self.open[N] & (self.mo == m)) for m in sorted(set(self.mo))} for N in NS}
        self.d = {}      # Δ_i tables: ("xx"|"xbe", N) -> array over the base trades
        self.e0 = {}     # exit moment of the P0 / P0b row
        self.kind = {}

    def attach(self, root, key):
        for N in NS:
            P = pool_rows(root, f"p0_n{N}" if key == "xx" else f"p0b_n{N}")
            self.d[(key, N)] = np.array([p_of(P[k]) for k in self.key]) - self.p
            self.e0[(key, N)] = np.array([P[k]["ext"] for k in self.key])
            self.kind[(key, N)] = np.array([P[k]["kind"] for k in self.key])

    def flag(self, fam, N, q):
        c = {"PM": f"nb_q{q}_n{N}", "PB": f"nb_q{q}_n{N}", "PMpost": f"nbp_n{N}", "TW": f"tw_n{N}"}[fam]
        return np.array([int(f[c]) for f in self.F])

    def in_profit(self, N):     # the state price at D + N below the entry fill (TW flag 0 with a readable state)
        return np.array([int(f[f"tw_n{N}"]) == 0 and f[f"px_n{N}"] != "" for f in self.F])


def cmd_a(A, r1, out):
    F = load_flags(r1)
    B = Base(A, F)
    B.attach(A, "xx")
    B.attach(A, "xbe")
    os.makedirs(out, exist_ok=True)
    L = ["# TK-1052 R2 batch A: the realized price at D + N of all open trades (P0 = market exit `xx`, P0b = break-even stop `xbe`; no flag, no cell)\n",
         f"Base `x_e25_cn`: {B.n} first-come trades, NET {B.p.sum():+.2f} % = {pp(B.p.sum()):+.2f} pp a month; stops {int(B.stop.sum())} · {B.p[B.stop].sum():+.2f}. Money: % of the deposit, position = deposit, no leverage; $ = % × 5 on $500; seen only.\n",
         "| form | N s | open at D + N | base Σ of the open | the same trades exited at D + N | Δ (all open exited) % | Δ pp a month | 2025 pp | 2026 pp | base stops open n · base % → at D + N % | base small minuses open n · % → at D + N | base wins open n · % → at D + N |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for key, nm in (("xx", "P0 `xx`"), ("xbe", "P0b `xbe`")):
        for N in NS:
            o, d = B.open[N], B.d[(key, N)]
            y25, y26 = o & (B.mo < "2026"), o & (B.mo >= "2026")
            cl = lambda m: (int(m.sum()), B.p[m].sum(), (B.p + d)[m].sum())  # noqa: E731
            s, sm, wn = cl(o & B.stop), cl(o & ~B.stop & (B.p <= 0)), cl(o & ~B.stop & (B.p > 0))
            L.append(f"| {nm} | {N} | {int(o.sum())} | {B.p[o].sum():+.2f} | {(B.p + d)[o].sum():+.2f} | {d[o].sum():+.2f} | {pp(d[o].sum()):+.2f} | {pp(d[y25].sum(), '2025'):+.2f} | {pp(d[y26].sum(), '2026'):+.2f} | "
                     f"{s[0]} · {s[1]:+.2f} → {s[2]:+.2f} | {sm[0]} · {sm[1]:+.2f} → {sm[2]:+.2f} | {wn[0]} · {wn[1]:+.2f} → {wn[2]:+.2f} |")
    L.append("")
    for N in NS:
        k = B.kind[("xx", N)][B.open[N]]
        L.append(f"- P0 N = {N}: exit kinds of the open trades: " + ", ".join(f"{u} {int((k == u).sum())}" for u in sorted(set(k))))
    L.append(f"- Base money by the exit moment (check of the draft's «the money is made within 120 s»): trades closed within 120 s of the signal {int((B.ext <= B.sig + 120_000).sum())} · {B.p[B.ext <= B.sig + 120_000].sum():+.2f} %, "
             f"open at D + 120 s {int(B.open[120].sum())} · {B.p[B.open[120]].sum():+.2f} %.")
    open(f"{out}/p0_table.md", "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    print("\n".join(L))


def hold_tests(B, name, fam, N, q, key, rng, D, DD):
    """one cell: affected set, post-hoc Δ, nulls (Δ, DD / перехай / max stops in a row), mechanism lines."""
    fl = B.flag(fam, N, q)
    aff = B.open[N] & (fl == 1)
    d = B.d[(key, N)]
    cnt = {m: int((aff & (B.mo == m)).sum()) for m in B.pool_by_mo[N]}
    nul = null_draw(rng, B.pool_by_mo[N], cnt, d, D)
    r = dict(name=name, fam=fam, N=N, q=q, key=key, n_aff=int(aff.sum()), n25=int((aff & (B.mo < "2026")).sum()), n26=int((aff & (B.mo >= "2026")).sum()), aff=aff, cnt=cnt)
    ob = np.array([d[aff].sum(), d[aff & (B.mo < "2026")].sum(), d[aff & (B.mo >= "2026")].sum()])
    r["post"] = {k: float(ob[i] / MM[k]) for i, k in enumerate(("all", "2025", "2026"))}
    r["null"] = {k: dict(p5=pct(nul[:, i], 5) / MM[k], p50=pct(nul[:, i], 50) / MM[k], p95=pct(nul[:, i], 95) / MM[k]) for i, k in enumerate(("all", "2025", "2026"))}
    r["excess"] = r["post"]["all"] - r["null"]["all"]["p50"]
    r["P_post"] = float((nul[:, 0] >= ob[0]).mean())
    r["stops_aff"] = int(B.stop[aff].sum())
    r["vessel_aff"] = dict(stops=(int((aff & B.stop).sum()), float(B.p[aff & B.stop].sum())), small=(int((aff & ~B.stop & (B.p <= 0)).sum()), float(B.p[aff & ~B.stop & (B.p <= 0)].sum())),
                           wins=(int((aff & ~B.stop & (B.p > 0)).sum()), float(B.p[aff & ~B.stop & (B.p > 0)].sum())))
    r["vessel_after"] = dict(stops=float((B.p + d)[aff & B.stop].sum()), small=float((B.p + d)[aff & ~B.stop & (B.p <= 0)].sum()), wins=float((B.p + d)[aff & ~B.stop & (B.p > 0)].sum()))
    # the DD / перехай / max-stops-in-a-row null (FIX 5): post-hoc paths on the 615 base trades
    e0 = B.e0[(key, N)]

    def path(sel):
        p = np.where(sel, B.p + d, B.p)
        ex = np.where(sel, e0, B.ext)
        st = np.where(sel, False, B.stop)
        t = dict(mo=B.mo, ext=ex, p=p, stop=st, sym=np.array(["x"] * B.n))
        gap, dd, _, _, _ = RB.rehigh_and_dd(RB.daily(t))
        bs, _ = RB.runs(t)
        return gap, dd, bs

    r["path"] = path(aff)
    pools = B.pool_by_mo[N]
    res = np.zeros((DD, 3))
    for i in range(DD):
        sel = np.zeros(B.n, bool)
        for m, c in cnt.items():
            ix = pools[m]
            if c and len(ix):
                sel[rng.choice(ix, min(c, len(ix)), replace=False)] = True
        res[i] = path(sel)
    r["dd_null"] = {n: dict(p5=pct(res[:, j], 5), p50=pct(res[:, j], 50), p95=pct(res[:, j], 95)) for j, n in enumerate(("gap", "dd", "stops_row"))}
    return r


def inside_null(B, fam, N, q, key, rng, D):
    """the «tape inside price» null (section 8.3b): the cell's affected set within the open trades NOT in profit at D + N vs same-count draws from those trades."""
    fl = B.flag(fam, N, q)
    nip = B.open[N] & ~B.in_profit(N)
    aff = nip & (fl == 1)
    d = B.d[(key, N)]
    cnt = {m: int((aff & (B.mo == m)).sum()) for m in B.pool_by_mo[N]}
    pool = {m: np.flatnonzero(nip & (B.mo == m)) for m in B.pool_by_mo[N]}
    nul = null_draw(rng, pool, cnt, d, D)
    return dict(n=int(aff.sum()), obs=float(d[aff].sum() / 16), p50=pct(nul[:, 0], 50) / 16, p95=pct(nul[:, 0], 95) / 16, stops=int((aff & B.stop).sum()))


def engine_line(B, rows):
    """cell first-come list vs the base: pp a month pooled / per year (by entry month), refills = cell first-come trades that are not first-come in the base."""
    base_fc = {(r["sym"], r["sig"]) for r in B.rows}
    tot = {"all": 0.0, "2025": 0.0, "2026": 0.0}
    for r in rows:
        tot["all"] += p_of(r)
        tot[yr(r["mo"])] += p_of(r)
    b = {"all": B.p.sum(), "2025": B.p[B.mo < "2026"].sum(), "2026": B.p[B.mo >= "2026"].sum()}
    ref = [r for r in rows if (r["sym"], r["sig"]) not in base_fc]
    return {k: (tot[k] - b[k]) / MM[k] for k in tot}, ref


def g3(B, Pc, aff_pool_flag):
    """engine counters vs the probe: pool rows whose exit changed vs the base, against the predicted affected set (flag ∧ open) over the whole pool; rows outside the base pool."""
    differ, pred = set(), set()
    for k, r in B.P.items():
        c = Pc.get(k)
        if c is None:
            continue
        if (c["ext"], c["pnl"], c["kind"]) != (r["ext"], r["pnl"], r["kind"]):
            differ.add(k)
    new = [k for k in Pc if k not in B.P]
    return differ, new


def label(r, tw, inside, engine_pp, fam):
    y25, y26 = r["post"]["2025"], r["post"]["2026"]
    n = r["null"]
    both = y25 > 0 and y26 > 0
    one = (y25 > n["2025"]["p95"] and y26 > n["2026"]["p50"]) or (y26 > n["2026"]["p95"] and y25 > n["2025"]["p50"])
    twin_ok = True if fam == "TW" else (tw is not None and r["excess"] > tw["excess"])
    lo = min(r["post"]["all"], engine_pp["all"])
    cand = both and one and twin_ok and lo > 0
    pooled_above = r["post"]["all"] > 0 and r["post"]["all"] > n["all"]["p95"]
    inside_ok = True if inside is None else inside["obs"] > inside["p95"]
    plus = pooled_above and (not twin_ok or not inside_ok)
    X = n["all"]["p95"] - n["all"]["p50"]
    if cand:
        lab = "кандидат (seen only)"
    elif plus:
        lab = "плюс, не отличим от волатильности (seen only)"
    elif r["post"]["all"] > n["all"]["p95"]:
        lab = "partial (seen only)"
    else:
        lab = f"not distinguishable (sees ≥ {X:.2f}) (seen only)"
    few = " · мало сделок (a year < 20 affected)" if min(r["n25"], r["n26"]) < 20 else ""
    cond = (f"Δ>0 both years {both}; >p95 in one year and >p50 in the other {one}; excess over own p50 {r['excess']:+.2f} vs twin {('—' if tw is None else format(tw['excess'], '+.2f'))} ({'ok' if twin_ok else 'fail'}); "
            f"engine interval lower end {lo:+.2f} ({'ok' if lo > 0 else 'fail'}); tape inside price {('—' if inside is None else ('above p95' if inside_ok else 'not above p95'))}")
    return lab + few, cond


def boot_p(dser, rng, block=7, draws=2000):
    n = len(dser)
    k = -(-n // block)
    st = rng.integers(0, n - block + 1, (draws, k))
    idx = (st[:, :, None] + np.arange(block)[None, None, :]).reshape(draws, -1)[:, :n]
    s = dser[idx].sum(1)
    return float((s <= 0).mean()), float(np.percentile(s, 2.5)) / 16, float(np.percentile(s, 97.5)) / 16


def daily_entry(rows):
    a = np.zeros(RB.NDAY)
    for r in rows:
        j = RB.day_idx(r["ent"])
        if 0 <= j < RB.NDAY:
            a[j] += p_of(r)
    return a


def cmd_full(A, Bd, r1, out, D=2000, DD=1000, PERM=1000):
    import selection_bias as SB
    rng = np.random.default_rng(SEED)
    F = load_flags(r1)
    B = Base(A, F)
    B.attach(A, "xx")
    B.attach(A, "xbe")
    os.makedirs(out, exist_ok=True)
    T = [t for t in R52.cell_table() if t[3] not in ("P0", "P0b")]
    base_tr = tl(B.rows)
    base_mon = RB.monthly(base_tr)
    base_sum = RB.summary(base_tr)
    # G0 / G3 / G4 per cell
    R, lines = {}, []
    P = {t[0]: pool_rows(Bd, t[0]) for t in T}
    for name, key, cid, fam, N, q in T:
        r = hold_tests(B, name, fam, N, q, key, rng, D, DD)
        R[name] = r
    for name, key, cid, fam, N, q in T:
        r = R[name]
        rows = fc_list(P[name])
        r["eng"], r["refills"] = engine_line(B, rows)
        r["tr"] = tl(rows)
        r["rows"] = rows
        differ, new = g3(B, P[name], None)
        flag_pool = np.array([int(f[{"PM": f"nb_q{q}_n{N}", "PB": f"nb_q{q}_n{N}", "PMpost": f"nbp_n{N}", "TW": f"tw_n{N}"}[fam]]) if fam in ("PM", "PB", "PMpost", "TW") else 1 for f in [F[k] for k in B.P]])
        pk = list(B.P)
        pred = {pk[i] for i in range(len(pk)) if flag_pool[i] and B.P[pk[i]]["ent"] <= pk[i][1] + 1000 * N < B.P[pk[i]]["ext"]}
        r["g3"] = dict(differ=len(differ), pred=len(pred), differ_not_pred=len(differ - pred), pred_not_differ=len(pred - differ), new=len(new))
        r["inside"] = inside_null(B, fam, N, q, key, rng, D) if fam in ("PM", "PMpost", "PB") else None
    for name, key, cid, fam, N, q in T:
        r = R[name]
        tw = R[f"tw_n{N}"]
        r["label"], r["cond"] = label(r, tw, r["inside"], r["eng"], fam)
        ds = daily_entry(r["rows"]) - daily_entry(B.rows)
        r["boot_p"], r["ci_lo"], r["ci_hi"] = boot_p(ds, rng)
        r["summary"] = RB.summary(r["tr"])
        tr = r["tr"]
        d = RB.daily(tr)
        sd = d.std(ddof=1)
        sh = float(d.mean() / sd) if sd > 0 else float("nan")
        se = float(np.sqrt((1 + 0.5 * sh * sh) / (len(d) - 1)))
        r["dsr"] = SB.significance(sh, se, 88)
        r["dsr_sh"] = sh
    ps = sorted((R[t[0]]["boot_p"], t[0]) for t in T)
    run_max = 0.0
    for k, (p, nm) in enumerate(ps):
        run_max = max(run_max, min(1.0, p * (len(ps) - k)))
        R[nm]["holm"] = run_max
    # family null (section 17.7)
    fam_cells = [t for t in T if t[3] in ("PM", "PMpost")]
    mo_ix = {m: np.flatnonzero(B.mo == m) for m in sorted(set(B.mo))}
    M = np.array([[int(B.F[i][f"nb_q{q}_n{N}"] if fa == "PM" else B.F[i][f"nbp_n{N}"]) for (_, _, _, fa, N, q) in fam_cells] for i in range(B.n)], int)
    ex_mean = {N: {m: (float(B.d[("xx", N)][B.open[N] & (B.mo == m)].mean()) if (B.open[N] & (B.mo == m)).any() else 0.0) for m in mo_ix} for N in NS}

    def excess_vec(Mx):
        out_ = []
        for j, (name, key, cid, fa, N, q) in enumerate(fam_cells):
            a = B.open[N] & (Mx[:, j] == 1)
            e = B.d[("xx", N)][a].sum() - sum(int((a & (B.mo == m)).sum()) * ex_mean[N][m] for m in mo_ix)
            out_.append(e / 16)
        return np.array(out_)

    obs_ex = excess_vec(M)
    perm = np.zeros((PERM, len(fam_cells)))
    for i in range(PERM):
        Mp = M.copy()
        for m, ix in mo_ix.items():
            Mp[ix] = M[rng.permutation(ix)]
        perm[i] = excess_vec(Mp)
    thr = np.array([R[c[0]]["null"]["all"]["p95"] - R[c[0]]["null"]["all"]["p50"] for c in fam_cells])
    fam_res = dict(names=[c[0] for c in fam_cells], obs_excess=obs_ex.tolist(), best_obs=float(obs_ex.max()), perm_best_p50=pct(perm.max(1), 50), perm_best_p95=pct(perm.max(1), 95),
                   P_best=float((perm.max(1) >= obs_ex.max()).mean()), group_obs=int((obs_ex >= thr).sum()), group_perm_p5=pct((perm >= thr).sum(1), 5), group_perm_p50=pct((perm >= thr).sum(1), 50),
                   group_perm_p95=pct((perm >= thr).sum(1), 95))
    # mechanism lines (stop enrichment), the 2 x 2 table, the opposite set of H1, the xp = 2 pair
    mech, two = [], []
    for N in NS:
        o = B.open[N]
        fl = B.flag("PM", N, 30) == 1
        low = B.high == 0
        cs = lambda m: (int((m & B.stop).sum()), int(m.sum()))  # noqa: E731
        a_nb, a_fi, a_all = cs(o & fl), cs(o & ~fl), cs(o)
        l_nb, l_fi, hi = cs(o & fl & low), cs(o & ~fl & low), cs(o & ~fl & ~low)
        rate = lambda t: (t[0] / t[1] * 100 if t[1] else float("nan"))  # noqa: E731
        mech.append(dict(N=N, open=a_all, nb=a_nb, fired=a_fi, low_nb=l_nb, low_fired=l_fi, high_fired=hi, vs_all=rate(a_nb) / rate(a_all), vs_fired=rate(a_nb) / rate(a_fi),
                         low_ratio=rate(l_nb) / rate(l_fi), base_rate=rate(a_all)))
        ip, nb = B.in_profit(N), B.flag("PM", N, 30) == 1
        d = B.d[("xx", N)]
        for lab_ip, mip in (("in profit", ip), ("not in profit", ~ip)):
            for lab_nb, mnb in (("no burst", nb), ("burst", ~nb)):
                m = o & mip & mnb
                two.append((N, lab_ip, lab_nb, int(m.sum()), int((m & B.stop).sum()), float(d[m].sum())))
    h1 = R["pm_q30_n60"]
    opp = B.open[60] & (B.flag("PM", 60, 30) == 0)
    d60 = B.d[("xx", 60)]
    cnt = {m: int((opp & (B.mo == m)).sum()) for m in B.pool_by_mo[60]}
    nul = null_draw(rng, B.pool_by_mo[60], cnt, d60, D)
    opp_r = dict(n=int(opp.sum()), post=[float(d60[opp].sum() / 16), float(d60[opp & (B.mo < "2026")].sum() / 5), float(d60[opp & (B.mo >= "2026")].sum() / 11)],
                 p50=[pct(nul[:, i], 50) / MM[k] for i, k in enumerate(("all", "2025", "2026"))], p95=[pct(nul[:, i], 95) / MM[k] for i, k in enumerate(("all", "2025", "2026"))], stops=int((opp & B.stop).sum()))
    opp_r["reversed"] = opp_r["post"][1] > 0 and opp_r["post"][2] > 0 and ((opp_r["post"][1] > opp_r["p95"][1] and opp_r["post"][2] > opp_r["p50"][2]) or (opp_r["post"][2] > opp_r["p95"][2] and opp_r["post"][1] > opp_r["p50"][1]))
    Pxp_b, Pxp_h = pool_rows(Bd, "base_xp2"), pool_rows(Bd, "pm_q30_n60_xp2")
    bx, hx = fc_list(Pxp_b), fc_list(Pxp_h)
    xp = dict(base=sum(p_of(r) for r in bx) / 16, h1=sum(p_of(r) for r in hx) / 16)
    xp["delta"] = xp["h1"] - xp["base"]
    xp["delta_std"] = h1["eng"]["all"]
    # write the tables
    L = ["# TK-1052 R3 (PS-1388): the 18 cells, labels by the ladder of section 12 as fixed in section 17.8; every label is «seen only — rows read ≥ 6×, no unseen day»; days 11.12 / 12.12.2026 never opened\n",
         f"Money: % of the deposit, position = deposit, no leverage; pp a month = Σ / 16 (2025 / 5, 2026 / 11); $ = % × 5 on $500; VIP 3 fee, delay 4 ms; base `x_e25_cn` {base_sum['net']:+.2f} % = {base_sum['pp']:+.2f} pp a month, "
         f"перехай {base_sum['gap']} d, DD {base_sum['dd']:.2f} %, stops {base_sum['n_stop']} · {base_sum['s_stop']:+.2f}, small minuses {base_sum['n_small']} · {base_sum['s_small']:+.2f}, wins {base_sum['n_win']} · {base_sum['s_win']:+.2f}, max stops in a row {base_sum['max_stops_row']}.\n",
         "Trials: 70 on entering, 88 after the run; Holm over 18 and DSR (88) are information columns. Δ post-hoc = Σ P0 / P0b Δ_i over the affected set (flag ∧ open at D + N); engine = the cell's first-come list vs the base.\n",
         "| cell | N | affected n (2025 / 2026) | stops · small minuses · wins in the set (base %) | Δ post-hoc pp (2025 / 2026) | null p5 / p50 / p95 pooled | excess over own p50 | engine pp (2025 / 2026) | interval lower end | stops n · % (cell) | перехай d | DD % | max stops row | label |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for name, key, cid, fam, N, q in T:
        r = R[name]
        s = r["summary"]
        va = r["vessel_aff"]
        L.append(f"| {name} | {N} | {r['n_aff']} ({r['n25']} / {r['n26']}) | {va['stops'][0]} · {va['stops'][1]:+.2f} / {va['small'][0]} · {va['small'][1]:+.2f} / {va['wins'][0]} · {va['wins'][1]:+.2f} | "
                 f"{r['post']['all']:+.2f} ({r['post']['2025']:+.2f} / {r['post']['2026']:+.2f}) | {r['null']['all']['p5']:+.2f} / {r['null']['all']['p50']:+.2f} / {r['null']['all']['p95']:+.2f} | {r['excess']:+.2f} | "
                 f"{r['eng']['all']:+.2f} ({r['eng']['2025']:+.2f} / {r['eng']['2026']:+.2f}) | {min(r['post']['all'], r['eng']['all']):+.2f} | {s['n_stop']} · {s['s_stop']:+.2f} | {s['gap']} | {s['dd']:.2f} | {s['max_stops_row']} | {r['label']} |")
    L += ["", "## Conditions behind each label (printed, not hidden)\n"] + [f"- **{n}**: {R[n]['cond']}" for n, *_ in T]
    L += ["", "## Information columns (Holm over 18 on the day-block bootstrap p of the engine Δ; DSR trials 88; 7-day-block 95 % CI of the engine Δ pp a month by entry day)\n", "| cell | boot p (Δ ≤ 0) | Holm | CI lo / hi pp | daily Sharpe | noise bar | deflated | survives |", "|---|---|---|---|---|---|---|---|"]
    for name, *_ in T:
        r = R[name]
        L.append(f"| {name} | {r['boot_p']:.3f} | {r['holm']:.3f} | {r['ci_lo']:+.2f} / {r['ci_hi']:+.2f} | {r['dsr_sh']:.3f} | {r['dsr']['noise_bar']:.3f} | {r['dsr']['deflated']:+.3f} | {'yes' if r['dsr']['survives'] else 'no'} |")
    L += ["", "## DD / перехай / max-stops-in-a-row against the same-count random-exit draws (FIX 5; post-hoc paths; 1000 draws)\n", "| cell | перехай d: cell (null p5 / p50 / p95) | DD %: cell (null p5 / p50 / p95) | max stops in a row: cell (null p5 / p50 / p95) | base |", "|---|---|---|---|---|"]
    for name, *_ in T:
        r = R[name]
        g, dd_, bs = r["path"]
        z = r["dd_null"]
        L.append(f"| {name} | {g} ({z['gap']['p5']:.0f} / {z['gap']['p50']:.0f} / {z['gap']['p95']:.0f}) | {dd_:.2f} ({z['dd']['p5']:.2f} / {z['dd']['p50']:.2f} / {z['dd']['p95']:.2f}) | {bs} ({z['stops_row']['p5']:.0f} / {z['stops_row']['p50']:.0f} / {z['stops_row']['p95']:.0f}) | {base_sum['gap']} / {base_sum['dd']:.2f} / {base_sum['max_stops_row']} |")
    L += ["", "## The affected set by base class: base % → % after the exit at D + N (the exit's price on stops, small minuses, wins; post-hoc, before refills)\n", "| cell | stops n · base → after | small minuses n · base → after | wins n · base → after | set total base → after |", "|---|---|---|---|---|"]
    for name, *_ in T:
        r = R[name]
        va, vb = r["vessel_aff"], r["vessel_after"]
        L.append(f"| {name} | {va['stops'][0]} · {va['stops'][1]:+.2f} → {vb['stops']:+.2f} | {va['small'][0]} · {va['small'][1]:+.2f} → {vb['small']:+.2f} | {va['wins'][0]} · {va['wins'][1]:+.2f} → {vb['wins']:+.2f} | "
                 f"{va['stops'][1] + va['small'][1] + va['wins'][1]:+.2f} → {vb['stops'] + vb['small'] + vb['wins']:+.2f} |")
    L += ["", "## Gates G3 / G4 per cell (engine vs the probe prediction over the 626-row pool; rows outside the base pool = refills without a row)\n", "| cell | engine rows that changed | predicted (flag ∧ open) | changed, not predicted | predicted, not changed | rows outside the base pool | refills n · % · stops (first-come in the cell, not in the base) |", "|---|---|---|---|---|---|---|"]
    for name, *_ in T:
        r = R[name]
        g = r["g3"]
        rf = r["refills"]
        L.append(f"| {name} | {g['differ']} | {g['pred']} | {g['differ_not_pred']} | {g['pred_not_differ']} | {g['new']} | {len(rf)} · {sum(p_of(x) for x in rf):+.2f} · {sum(1 for x in rf if x['kind'] == 'stop')} |")
    L += ["", "## Mechanism lines: the stop share of the open set at D + N (base stops among the open base trades; BT1 definition at q30)\n", "| N | open n · stops · rate | no burst n · stops · rate | fired-open n · stops · rate | no burst vs all open (the action) | no burst vs fired | low-BURST(D): no burst vs fired-after-D (the tape) | high-BURST(D) fired-open |", "|---|---|---|---|---|---|---|---|"]
    for m in mech:
        t = lambda x: f"{x[1]} · {x[0]} · {x[0] / x[1] * 100 if x[1] else float('nan'):.1f} %"  # noqa: E731
        L.append(f"| {m['N']} | {t(m['open'])} | {t(m['nb'])} | {t(m['fired'])} | {m['vs_all']:.2f}× | {m['vs_fired']:.2f}× | {t(m['low_nb'])} vs {t(m['low_fired'])} = {m['low_ratio']:.2f}× | {t(m['high_fired'])} |")
    L += ["", "## 2 × 2 table at each N (open at D + N: in profit at D + N or not × burst by D + N (q30) or not): n · stops · ΣΔ_i of the exit at D + N (P0), %\n", "| N | state | tape | n | stops | ΣΔ_i % |", "|---|---|---|---|---|---|"]
    L += [f"| {a} | {b} | {c} | {n} | {s} | {d:+.2f} |" for a, b, c, n, s, d in two]
    L += ["", "## Family null, group count, the opposite set, the xp = 2 pair\n",
          f"- Family null (1000 within-month permutations of the flag rows; the 12 cells PM + PMpost; excess = Σ Δ_i − the same-count expectation, pp a month): observed best {fam_res['best_obs']:+.2f} ({fam_res['names'][int(np.argmax(fam_res['obs_excess']))]}), permutation best p50 / p95 {fam_res['perm_best_p50']:+.2f} / {fam_res['perm_best_p95']:+.2f}, P(best ≥ observed) {fam_res['P_best']:.3f}.",
          f"- Group: cells with excess ≥ their own (p95 − p50): observed {fam_res['group_obs']} of 12; permutation p5 / p50 / p95 {fam_res['group_perm_p5']:.0f} / {fam_res['group_perm_p50']:.0f} / {fam_res['group_perm_p95']:.0f} ({'above the permutation p95' if fam_res['group_obs'] > fam_res['group_perm_p95'] else 'not above the noise'}).",
          f"- Opposite set of H1 (open at D + 60 s with a burst, n {opp_r['n']}, stops {opp_r['stops']}): exiting it at D + 60 s Δ post-hoc {opp_r['post'][0]:+.2f} pp (2025 {opp_r['post'][1]:+.2f}, 2026 {opp_r['post'][2]:+.2f}), null p50 / p95 pooled {opp_r['p50'][0]:+.2f} / {opp_r['p95'][0]:+.2f}: {'«reversed (post-hoc)» — a lead for its own prereg' if opp_r['reversed'] else 'does not meet the year conditions (no label of «reversed»)'}.",
          f"- `xp=2` (worse-of exit fill): base {xp['base']:+.2f} pp a month, H1 {xp['h1']:+.2f}, Δ {xp['delta']:+.2f} pp (standard fills Δ {xp['delta_std']:+.2f}); H1 label at xp=2: sign of Δ {'same' if (xp['delta'] > 0) == (xp['delta_std'] > 0) else 'FLIPPED → fill-sensitive'}."]
    open(f"{out}/cells_summary.md", "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    # В-299 form: monthly tables and the robustness block
    heads = ["pm_q30_n60"] + [t[0] for t in T if t[0] != "pm_q30_n60" and (R[t[0]]["label"].startswith(("кандидат", "partial", "плюс")) and t[3] in ("PM", "PB"))] + [f"tw_n{N}" for N in NS]
    cols = {"base": base_tr, **{n: R[n]["tr"] for n in heads}}
    md_b, Bk = RB.md_block(cols, base_mon)
    M2 = ["# TK-1052 В-299 form (seen only): robustness block and monthly tables of the base, H1, every PM / PB cell with a label ≥ partial, the TW twins\n", md_b, ""]
    for n in ["base"] + heads:
        M2.append(RB.md_monthly(n, cols[n], None if n == "base" else base_tr))
        M2.append("")
    # vessel lines by month of the entry (stops n · %, small minuses n · %, wins n · %, NET): base + the cells in heads
    M2.append("## Vessel lines by month of the entry (stops n · %, small minuses n · %, wins n · %; $ = % × 5)\n")
    for n in ["base"] + heads:
        rows = B.rows if n == "base" else R[n]["rows"]
        M2.append(f"**{n}**\n\n| month | stops n · % | small minuses n · % | wins n · % | NET % |\n|---|---|---|---|---|")
        for m in RB.MONTHS:
            v = vessel([x for x in rows if x["mo"] == m])
            M2.append(f"| {m} | {v['n_stop']} · {v['s_stop']:+.2f} | {v['n_small']} · {v['s_small']:+.2f} | {v['n_win']} · {v['s_win']:+.2f} | {v['net']:+.2f} |")
        M2.append("")
    open(f"{out}/robust_monthly.md", "w", encoding="utf-8", newline="\n").write("\n".join(M2) + "\n")
    js = {n: {k: v for k, v in R[n].items() if k not in ("aff", "tr", "rows", "cnt", "refills")} for n in R}
    json.dump(dict(cells=js, family=fam_res, mech=mech, two=two, opp=opp_r, xp=xp, base=base_sum), open(f"{out}/cells.json", "w"), default=float, indent=1)
    print("\n".join(L[:30]))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "a":
        cmd_a(a[1], a[2], a[3])
    else:
        cmd_full(a[1], a[2], a[3], a[4], *(int(x) for x in a[5:8]))
