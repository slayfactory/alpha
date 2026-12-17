#!/usr/bin/env python3
"""TK-1125, the coin's own fill history as the mode switch (path 1 of the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md`, «Reading of the window», W2).

A read-only count on the STORED events of the three samples (H1 = sets i + b, 12.12.2025 - 31.05.2026; a = 01.06 - 13.11.2026; W = the window 14.11 - 13.12.2026): no tape, no new fill, no date after 13.12.2026.
Every row is a description of seen data (a lead), not a registered trial.

  build   <out-win> <out-p5> <out-p4> <cache.npz>   the merged D1 fills, the coin-day table and the refills of the three samples (events loaded once)
  report  <cache.npz> <report.md> [jobs]            the column the bot knows at a fill, the rows, the months, the opposite side (parallel over the rows, one niced process per core)

  srv: PYTHONPATH=/data/tk1125/code-coin nice -n 19 /data/tk592/venv/bin/python coin_mode.py build /data/tk1125/out-win /data/tk1125/out-p5 /data/tk1125/out-p4 /data/tk1125/coin-mode/cache.npz
"""
import sys
from datetime import date as _date

import numpy as np

import critic_window as cw
import pass4 as p4
import pass5 as p5
import unpicked as up
import wick_armed as wa
import window as win

DAY = 86_400_000.0
LAG = 8.0
LI = 2
DMIN = 400.0
STORE0 = _date(2025, 12, 12)          # the first date of the store
EPOCH0 = _date(1970, 1, 1)


def day_idx(d):
    """Day index from the first date of the store, for a 'YYYY-MM-DD' string."""
    y, m, dd = (int(x) for x in d.split("-"))
    return (_date(y, m, dd) - STORE0).days


def day_start_ms(idx):
    return float(((STORE0 - EPOCH0).days + idx) * 86_400_000)


def refills(N, meta, cd_ok, sel_sets):
    """The skipped refills of the stacked machine (`rearm = 0`) with the reaction columns: sym, ti, day, set, net %, B at 500 $, D, reaction columns (NaN where unknown)."""
    E0, R0 = N["E0"], N["R0"]
    if not len(E0):
        return None
    cd = E0[:, wa.NCOL].astype(int)
    _, net0, cls0, D0 = wa.outcome(E0, LI)
    b500 = up.line_ab(dict(E=E0), 500.0, "B")
    ok = (~np.isnan(R0[:, 0])) & (E0[:, 0] == 1) & (D0 >= DMIN) & cd_ok[cd]
    r = np.flatnonzero(ok)
    sym = np.array([meta[c]["sym"] for c in cd[r]])
    day = np.array([day_idx(meta[c]["date"]) for c in cd[r]], int)
    st = np.array([sel_sets(meta[c]) for c in cd[r]], int)
    return dict(sym=sym, day=day, set=st, ti=E0[r, 2], net=net0[r] / 100.0, B=b500[r], D=D0[r], R=R0[r, 1:])


def build(out_w, out5, out4, cache):
    N, meta, _, _ = win.load_many([out_w])
    SW = cw.mk(N["E"], meta, np.ones(len(meta), bool))
    N5, meta5, _, _ = p5.load5(out5)
    U = p5.assemble(N5, meta5, out4)[0]
    grp = np.array([m_["grp"] for m_ in U["meta"]])
    SH = cw.mk(U["E"], U["meta"], np.isin(grp, ["i", "b"]))
    SA = cw.mk(U["E"], U["meta"], grp == "a")
    # the coin-day table: every coin-day of the three samples (with or without a fill)
    cd_sym, cd_day, cd_set = [], [], []
    for st, mt, sel in ((0, U["meta"], np.isin(grp, ["i", "b"])), (1, U["meta"], grp == "a"), (2, meta, np.ones(len(meta), bool))):
        for i in np.flatnonzero(sel):
            cd_sym.append(mt[i]["sym"])
            cd_day.append(day_idx(mt[i]["date"]))
            cd_set.append(st)
    key = {(s, d): j for j, (s, d) in enumerate(zip(cd_sym, cd_day))}
    assert len(key) == len(cd_sym), "a coin-day is in two samples"
    # the D1 fills of the three samples, in time order (the samples are disjoint in time)
    cols = {k: [] for k in ("ti", "xt", "net", "cls", "D", "k", "B", "A", "capA", "capX", "adv", "sym", "day", "set", "cdid")}
    for st, S in enumerate((SH, SA, SW)):
        syms = np.array(S["syms"])[S["sym"]]
        days = np.array([day_idx(d) for d in S["dates"]], int)[S["u_dt"]]
        for k_ in ("ti", "xt", "net", "cls", "D", "k", "B", "A", "capA", "capX", "adv"):
            cols[k_].append(np.asarray(S[k_], float))
        cols["sym"].append(syms)
        cols["day"].append(days)
        cols["set"].append(np.full(len(syms), st))
        cols["cdid"].append(np.array([key[(s, d)] for s, d in zip(syms, days)], int))
    F = {k_: np.concatenate(v) for k_, v in cols.items()}
    assert (np.diff(F["ti"]) >= 0).all(), "the merged fills are not in time order"
    assert (np.floor(F["ti"] / DAY).astype(int) - (STORE0 - EPOCH0).days == F["day"]).all(), "ti is not epoch ms of the coin-day's date"
    # the refills of the stacked machine: seen sets i / sa / sb (pass 5) and the window
    gmap = {"i": 0, "sb": 0, "sa": 1}
    g5 = np.array([m_["grp"] for m_ in meta5])
    r5 = refills(N5, meta5, np.isin(g5, list(gmap)), lambda m_: gmap[m_["grp"]])
    rw = refills(N, meta, np.ones(len(meta), bool), lambda m_: 2)
    parts = [r for r in (r5, rw) if r is not None]
    RF = {k_: np.concatenate([p[k_] for p in parts]) for k_ in parts[0]}
    o = np.argsort(RF["ti"], kind="stable")
    RF = {k_: v[o] for k_, v in RF.items()}
    np.savez_compressed(cache, cd_sym=np.array(cd_sym), cd_day=np.array(cd_day, int), cd_set=np.array(cd_set, int),
                        **{"f_" + k_: v for k_, v in F.items()}, **{"r_" + k_: v for k_, v in RF.items()})
    print(f"cache {cache}: {len(F['ti'])} D1 fills ({[int((F['set'] == s).sum()) for s in range(3)]}), {len(cd_sym)} coin-days, {len(RF['ti'])} skipped refills ({[int((RF['set'] == s).sum()) for s in range(3)]})")


# ---------------------------------------------------------------- the column the bot knows at a fill
LS = (30, 60, 90)
XS = (5, 10, 20, 30, 50)              # the whole row of thresholds, no pick; the 6th row is «none»
NONE = 10 ** 9


def cover(ds, x):
    """The measure (ms) of the coin-days (sorted start times `ds`, one day each) that lies before the instants `x`."""
    m = np.searchsorted(ds + DAY, x, "right")
    k = np.searchsorted(ds, x, "right")
    part = np.where(k > m, x - ds[np.minimum(m, len(ds) - 1)], 0.0)
    return m * DAY + part


def trail(Fsym, Fti, CDsym, CDday, qsym, qti, L):
    """For every query (coin, instant t): the coin's D1 fills in [t - L days, t - 8 ms] (the uncapped list) and the exposure = the coin's coin-days of the stored samples inside [t - L days, t), in days."""
    cnt = np.zeros(len(qti))
    exp = np.zeros(len(qti))
    for s_ in np.unique(qsym):
        qi = np.flatnonzero(qsym == s_)
        tf = Fti[Fsym == s_]                                   # sorted: the merged list is in time order
        q = qti[qi]
        cnt[qi] = np.searchsorted(tf, q - LAG, "right") - np.searchsorted(tf, q - L * DAY, "left")
        ds = np.sort(np.array([day_start_ms(d) for d in CDday[CDsym == s_]]))
        exp[qi] = (cover(ds, q) - cover(ds, q - L * DAY)) / DAY
    return cnt, exp


def load(cache):
    z = np.load(cache, allow_pickle=False)
    F = {k_[2:]: z[k_] for k_ in z.files if k_.startswith("f_")}
    RF = {k_[2:]: z[k_] for k_ in z.files if k_.startswith("r_")}
    return F, RF, z["cd_sym"], z["cd_day"], z["cd_set"]


def explore(cache):
    F, RF, CDsym, CDday, CDset = load(cache)
    names = ("H1", "a", "W")
    print("exposure (coin-days of the coin in the stored samples inside the trailing L days) at a D1 fill; quantiles 10 / 25 / 50 / 75 / 90 %, share with exposure < L/10 and < 3:")
    for L in LS:
        cnt, exp = trail(F["sym"], F["ti"], CDsym, CDday, F["sym"], F["ti"], L)
        for st in range(3):
            m = F["set"] == st
            q = np.percentile(exp[m], [10, 25, 50, 75, 90])
            print(f"L {L} {names[st]}: n {int(m.sum())}, exposure {np.round(q, 1).tolist()}, < L/10: {np.mean(exp[m] < L / 10):.2f}, < 3: {np.mean(exp[m] < 3):.2f}, < 1: {np.mean(exp[m] < 1):.2f}; mean count {cnt[m].mean():.2f}")


# ---------------------------------------------------------------- the rows
import heapq
import multiprocessing as mp
from collections import deque
from datetime import timedelta

import critic_pass5 as cr

EMIN = 3.0                            # the least exposure (coin-days of the coin in the stored samples inside the span) a class is read on; fixed after the exposure table, before any money by class
WARM = 90                             # the first 90 dates of the store (12.12.2025 - 11.03.2026) have no full 90-day history
MONTHS = [(2025, 12)] + [(2026, m) for m in range(1, 13)]
G = {}


def mkey(y, m):
    return y * 12 + m - 1


MODES = ("count", "rate")


def setup(cache):
    F, RF, CDsym, CDday, CDset = load(cache)
    G.update(F=F, RF=RF, CDsym=CDsym, CDday=CDday, CDset=CDset)
    G["monk"] = np.array([mkey((STORE0 + timedelta(days=d)).year, (STORE0 + timedelta(days=d)).month) for d in range(400)])
    G["c"], G["rc"], G["full"], G["cnt"], G["exp"] = {}, {}, {}, {}, {}
    for L in LS:
        cnt, exp = trail(F["sym"], F["ti"], CDsym, CDday, F["sym"], F["ti"], L)
        G["cnt"][L], G["exp"][L] = cnt, exp
        G["c"][("count", L)] = cnt
        G["c"][("rate", L)] = np.where(exp >= EMIN, cnt * L / np.maximum(exp, 1e-9), np.nan)
        G["full"][L] = (F["ti"] - L * DAY) >= day_start_ms(0)
        cr_, er_ = trail(F["sym"], F["ti"], CDsym, CDday, RF["sym"], RF["ti"], L)
        G["rc"][("count", L)] = cr_
        G["rc"][("rate", L)] = np.where(er_ >= EMIN, cr_ * L / np.maximum(er_, 1e-9), np.nan)


SAMPLES = ("P", "seen", "H1c", "a", "W", "H1w")
SAMPLE_TEXT = {"P": "pooled P = H1c + a + W: 12.03 – 13.12.2026, 277 dates, full 90-day history", "seen": "seen = H1c + a: 12.03 – 13.11.2026 (seen months)",
               "H1c": "H1c = sets i + b, 12.03 – 31.05.2026 (81 dates, seen)", "a": "a = 01.06 – 13.11.2026 (166 dates, seen)", "W": "W = the window 14.11 – 13.12.2026 (30 dates, read as reported, L-1010)",
               "H1w": "H1w = sets i + b, 12.12.2025 – 11.03.2026 (90 dates, seen; history shorter than 90 days)"}


def smask(name, st, day):
    return {"P": day >= WARM, "seen": (st < 2) & (day >= WARM), "H1c": (st == 0) & (day >= WARM), "a": st == 1, "W": st == 2, "H1w": (st == 0) & (day < WARM)}[name]


def mkS(fm, cm):
    F = G["F"]
    idx = np.flatnonzero(fm)
    cdix = np.flatnonzero(cm)
    pos = np.full(len(G["CDday"]), -1)
    pos[cdix] = np.arange(len(cdix))
    days = np.unique(G["CDday"][cm])
    dm = np.full(int(days.max()) + 1, -1)
    dm[days] = np.arange(len(days))
    S = dict(idx=idx, n_cd=len(cdix), n_dt=len(days), months=np.unique(G["monk"][days]))
    for k_ in ("ti", "xt", "net", "B", "A", "cls", "D", "sym", "day"):
        S[k_] = F[k_][idx]
    S["u_cd"] = pos[F["cdid"][idx]]
    S["u_dt"] = dm[S["day"]]
    assert (S["u_cd"] >= 0).all() and (S["u_dt"] >= 0).all()
    S["mon"] = G["monk"][S["day"]]
    return S


def sample_S(name):
    F = G["F"]
    return mkS(smask(name, F["set"], F["day"]), smask(name, G["CDset"], G["CDday"]))


def month_S(mk):
    F = G["F"]
    k_ = mkey(*mk)
    return mkS(G["monk"][F["day"]] == k_, G["monk"][G["CDday"]] == k_)


def rowstat(S, take, allowed):
    """One row of one sample: the capped list (take) and the list before the cap (allowed), both masks over the merged fills."""
    sel = np.flatnonzero(take[S["idx"]])
    selu = np.flatnonzero(allowed[S["idx"]])
    o = dict(n=len(sel), nu=len(selu))
    if len(selu):
        o.update(uB=float(S["B"][selu].mean()), uSum=float(S["B"][selu].sum()), uPeak=int(p4.peak_open(S["ti"][selu], (S["xt"] - S["ti"])[selu])[0]))
    if not len(sel):
        return o
    net, B, A = S["net"][sel], S["B"][sel], S["A"][sel]
    ivs = {}
    for u_, sd in (("cd", 11), ("dt", 12)):
        u = S["u_" + u_][sel]
        n_ = S["n_" + u_]
        ivs[u_] = p4.boot_cl([np.bincount(u, weights=net, minlength=n_), np.bincount(u, weights=B, minlength=n_)], np.bincount(u, minlength=n_).astype(float), seed=sd)
    o.update(net=float(net.mean()), B=float(B.mean()), A=float(A.mean()), Bsum=float(B.sum()), netIv={u_: ivs[u_][0][:2] for u_ in ivs}, BIv={u_: ivs[u_][1][:2] for u_ in ivs},
             peak=int(p4.peak_open(S["ti"][sel], (S["xt"] - S["ti"])[sel])[0]))
    o["label"] = "3" if o["B"] <= 0 else ("1" if min(o["BIv"]["cd"][0], o["BIv"]["dt"][0]) > 0 else "2")
    o["mpos"] = int(sum(B[S["mon"][sel] == m_].sum() > 0 for m_ in S["months"]))
    o["mN"] = len(S["months"])
    sc = np.bincount(S["u_cd"][sel], weights=B, minlength=S["n_cd"])
    sd_ = np.bincount(S["u_dt"][sel], weights=B, minlength=S["n_dt"])
    o["bestCd"] = float(sc.max() / B.sum() * 100) if B.sum() > 0 else None
    o["bestDt"] = float(sd_.max() / B.sum() * 100) if B.sum() > 0 else None
    o["worstDt"] = float(sd_.min())
    names, inv = np.unique(S["sym"][sel], return_inverse=True)
    cs = np.bincount(inv, weights=B)
    o["worstCoin"] = (str(names[int(cs.argmin())]), float(cs.min()))
    return o


def combos():
    return [("all", 0, 0, "-")] + [("c", L, X, md) for md in MODES for L in LS for X in XS + (NONE,)]


def allowed_mask(cb):
    kind, L, X, md = cb
    n = len(G["F"]["ti"])
    if kind == "all":
        return np.ones(n, bool)
    c = G["c"][(md, L)]
    ok = ~np.isnan(c)
    return ok if X == NONE else ok & (c < X)


def often_mask(md, L, X):
    c = G["c"][(md, L)]
    return (~np.isnan(c)) & (c >= X)


def cap_fast(ti, xt, K, lag):
    """The same first-come cap as `critic_pass5.cap_admit` (a fill at t is taken when fewer than K taken positions are known open: ti_j + lag <= t < xt_j + lag), in O(n log n) with a heap; equality is tested on the real lists (`selftest`)."""
    take = np.zeros(len(ti), bool)
    pend, heap = deque(), []
    for i in range(len(ti)):
        t = ti[i]
        while pend and pend[0][0] <= t:
            heapq.heappush(heap, pend.popleft()[1])
        while heap and heap[0] <= t:
            heapq.heappop(heap)
        if len(heap) < K:
            take[i] = True
            pend.append((t + lag, xt[i] + lag))
    return take


def admit_sets(allowed, K=25, fast=True):
    F = G["F"]
    take = np.zeros(len(F["ti"]), bool)
    for st in range(3):
        r = np.flatnonzero(allowed & (F["set"] == st))
        if len(r):
            take[r[(cap_fast if fast else cr.cap_admit)(F["ti"][r], F["xt"][r], K, LAG)]] = True
    return take


def selftest(cache):
    """The fast cap against `critic_pass5.cap_admit` on every list of the rows (all fills and the 30 columns)."""
    setup(cache)
    bad = 0
    for cb in combos():
        al = allowed_mask(cb)
        t1, t2 = admit_sets(al, fast=True), admit_sets(al, fast=False)
        bad += int((t1 != t2).sum())
    print(f"selftest: {len(combos())} lists, fills differing between cap_fast and cap_admit: {bad}")
    return bad


def depth_cls(D):
    return np.where(D < 600, 0, np.where(D < 1000, 1, 2))


def refill_rows(oc_mask, sample):
    """The skipped refills of the stacked machine of the coins in the class, by the reaction known before the print."""
    RF = G["RF"]
    m = oc_mask & smask(sample, RF["set"], RF["day"])
    R = RF["R"]
    dtA, v500, v500a, peak, n1k, n1ka, wus, ret = (R[:, c_] for c_ in range(8))
    with np.errstate(invalid="ignore", divide="ignore"):
        decay = (dtA >= 500) & (v500 <= 0.25 * peak)
        flip = (n1k >= 5) & (wus >= 0.6)
        turn = ret >= 0.25
    out = []
    for nm, mm in (("all skipped refills", m), ("turn (retrace >= 25 %)", m & turn), ("no turn", m & ~turn), ("decay", m & decay), ("no decay", m & ~decay), ("flip", m & flip), ("no flip", m & ~flip)):
        out.append((nm, int(mm.sum()), float(RF["net"][mm].mean()) if mm.any() else None, float(RF["B"][mm].mean()) if mm.any() else None))
    return out


def task(cb):
    """Everything of one row (one lookback, one threshold): the samples, the months, the opposite side. Runs in a worker."""
    kind, L, X, md = cb
    F = G["F"]
    allowed = allowed_mask(cb)
    take = admit_sets(allowed)
    res = dict(cb=cb, nclass=int(allowed.sum()))
    res["S"] = {nm: rowstat(sample_S(nm), take, allowed) for nm in SAMPLES}
    wm = smask("W", F["set"], F["day"])
    d412 = day_idx("2026-12-04")
    isb = F["sym"] == "BULLAUSDT"
    res["LO"] = {}
    for tag, m in (("W as read", wm), ("without 04.12", wm & (F["day"] != d412)), ("without BULLAUSDT", wm & ~isb), ("without both", wm & (F["day"] != d412) & ~isb)):
        mm = take & m
        res["LO"][tag] = (int(mm.sum()), float(F["B"][mm].mean()) if mm.any() else None, float(F["B"][mm].sum()))
    ms = {}
    for mk in MONTHS:
        ms[mk] = rowstat(month_S(mk), take, allowed)
    res["M"] = ms
    if kind == "c" and X != NONE:
        oc = often_mask(md, L, X)
        otake = admit_sets(oc)
        res["O"] = {nm: rowstat(sample_S(nm), otake, oc) for nm in ("P", "W")}
        dc = depth_cls(F["D"])
        res["Odepth"] = {}
        for nm in ("P", "W"):
            sm = smask(nm, F["set"], F["day"])
            res["Odepth"][nm] = [(int((oc & sm & (dc == j)).sum()), float(F["B"][oc & sm & (dc == j)].mean()) if (oc & sm & (dc == j)).any() else None, float(F["net"][oc & sm & (dc == j)].mean()) if (oc & sm & (dc == j)).any() else None) for j in range(3)]
        rc = G["rc"][(md, L)]
        res["Ref"] = {nm: {"often": refill_rows((~np.isnan(rc)) & (rc >= X), nm), "rare": refill_rows((~np.isnan(rc)) & (rc < X), nm)} for nm in ("P", "W")}
    return res


# ---------------------------------------------------------------- a null for the reading rule
NPERM = 500
RNAMES = ("H1c", "a", "W")


def rule_arrays(cols, base):
    """The reading rule on the columns `cols` (per L): above[iL, jX] (line B a fill of the row X above the baseline row in H1c, a and W) and held[iL, jX]."""
    F = G["F"]
    B = F["B"]
    sm = [smask(nm, F["set"], F["day"]) for nm in RNAMES]
    up_ = np.zeros((len(LS), len(XS)), bool)
    for iL, L in enumerate(LS):
        c = cols[L]
        tb = admit_sets(base[L])
        mb = [B[tb & m].mean() if (tb & m).any() else np.nan for m in sm]
        for j, X in enumerate(XS):
            tk = admit_sets(base[L] & (c < X))
            d = [(B[tk & m].mean() if (tk & m).any() else np.nan) - mb[k] for k, m in enumerate(sm)]
            up_[iL, j] = all(x > 0 for x in d)
    held_ = np.zeros_like(up_)
    for j in range(len(XS)):
        nb = [j + s_ for s_ in (-1, 1) if 0 <= j + s_ < len(XS)]
        held_[:, j] = up_[:, j] & np.all(up_[:, nb], axis=1)
    return up_, held_


def null_task(args):
    md, seed = args
    F = G["F"]
    n = len(F["ti"])
    if seed < 0:
        cols = {L: G["c"][(md, L)] for L in LS}
    else:
        rnd = np.random.default_rng(1000 + seed)
        base_order = np.argsort(F["day"], kind="stable")
        rnd_order = np.lexsort((rnd.random(n), F["day"]))
        cols = {}
        for L in LS:
            c = np.empty(n)
            c[base_order] = G["c"][(md, L)][rnd_order]
            cols[L] = c
    base = {L: ~np.isnan(cols[L]) for L in LS}
    return rule_arrays(cols, base)


# ---------------------------------------------------------------- the report
def xl(X):
    return "none" if X == NONE else f"< {X}"


def f_iv(a, p=2):
    return f"[{a[0]:+.{p}f}, {a[1]:+.{p}f}]"


def row_md(label, o):
    if o["n"] == 0:
        return f"| {label} | 0 | – | – | – | – | – | – | – |"
    return (f"| {label} | {o['n']} | {o['net']:+.3f} % {f_iv(o['netIv']['cd'], 3)} {f_iv(o['netIv']['dt'], 3)} | {o['B']:+.2f} $ {f_iv(o['BIv']['cd'])} {f_iv(o['BIv']['dt'])} | {o['A']:+.2f} $ | "
            f"{o['Bsum']:+,.0f} $ | {o['mpos']} of {o['mN']} | {o['peak']} = {o['peak'] * 500:,} $ | {o['label']} |")


def conc_md(label, o):
    if o["n"] == 0:
        return f"| {label} | 0 | – | – | – | – | – |"
    bc = "–" if o["bestCd"] is None else f"{o['bestCd']:.0f} %"
    bd = "–" if o["bestDt"] is None else f"{o['bestDt']:.0f} %"
    return (f"| {label} | {o['n']} | {bc} | {bd} | {o['worstCoin'][0]} {o['worstCoin'][1]:+,.0f} $ | {o['worstDt']:+,.0f} $ | "
            f"{o['nu']} · {o.get('uB', float('nan')):+.2f} $ · {o.get('uSum', 0):+,.0f} $ · {o.get('uPeak', 0)} |")


HDR = "| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |\n|---|---|---|---|---|---|---|---|---|\n"
HDRC = "| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |\n|---|---|---|---|---|---|---|\n"
MODE_NAME = {"count": "count", "rate": "rate"}
ALL = ("all", 0, 0, "-")


def cbs_of(md, L):
    return [("c", L, X, md) for X in (NONE,) + XS[::-1]]


def sec_pooled(w, R, md):
    for L in LS:
        w(f"### L = {L} days\n\n" + HDR)
        w(row_md("all fills (registered row, every fill)", R[ALL]["S"]["P"]) + "\n")
        for cb in cbs_of(md, L):
            w(row_md(f"column {xl(cb[2])}" + (" (every classified fill)" if cb[2] == NONE else ""), R[cb]["S"]["P"]) + "\n")
        w("\nConcentration and the list before the cap:\n\n" + HDRC)
        w(conc_md("all fills", R[ALL]["S"]["P"]) + "\n")
        for cb in cbs_of(md, L):
            w(conc_md(f"column {xl(cb[2])}", R[cb]["S"]["P"]) + "\n")
        w("\n")


def sec_samples(w, R, md):
    for L in LS:
        w(f"### L = {L} days\n\n| row | " + " | ".join(f"{nm}: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label" for nm in ("H1c", "a", "W", "seen")) + " |\n|---|---|---|---|---|\n")
        for lab_, cb in [("all fills", ALL)] + [(f"column {xl(c_[2])}", c_) for c_ in cbs_of(md, L)]:
            cells = []
            for nm in ("H1c", "a", "W", "seen"):
                o = R[cb]["S"][nm]
                cells.append("0" if o["n"] == 0 else f"{o['n']} · {o['B']:+.2f} $ {f_iv(o['BIv']['cd'])} {f_iv(o['BIv']['dt'])} · {o['Bsum']:+,.0f} $ · {o['mpos']} of {o['mN']} · {o['label']} · no cap {o['nu']} · {o.get('uB', float('nan')):+.2f} $")
            w(f"| {lab_} | " + " | ".join(cells) + " |\n")
        w("\nThe window and the seen months by their worst coin and worst date (cap 25):\n\n| row | " + " | ".join(f"{nm}: worst coin · worst date · best coin-day share · best date share" for nm in ("H1c", "a", "W")) + " |\n|---|---|---|---|\n")
        for lab_, cb in [("all fills", ALL)] + [(f"column {xl(c_[2])}", c_) for c_ in cbs_of(md, L)]:
            cells = []
            for nm in ("H1c", "a", "W"):
                o = R[cb]["S"][nm]
                cells.append("0" if o["n"] == 0 else f"{o['worstCoin'][0]} {o['worstCoin'][1]:+,.0f} $ · {o['worstDt']:+,.0f} $ · " + ("–" if o["bestCd"] is None else f"{o['bestCd']:.0f} %") + " · " + ("–" if o["bestDt"] is None else f"{o['bestDt']:.0f} %"))
            w(f"| {lab_} | " + " | ".join(cells) + " |\n")
        w("\n")


def sec_rule(w, R, md):
    w("| L | X | Δ H1c | Δ a | Δ W | above in all three | neighbours (5 / 10 / 20 / 30 / 50) above in all three | rule |\n|---|---|---|---|---|---|---|---|\n")
    held = {}
    for L in LS:
        base = {nm: R[("c", L, NONE, md)]["S"][nm].get("B") for nm in ("H1c", "a", "W")}
        up_, dl = {}, {}
        for X in XS:
            dl[X] = [(R[("c", L, X, md)]["S"][nm].get("B") - base[nm]) if R[("c", L, X, md)]["S"][nm]["n"] and base[nm] is not None else None for nm in ("H1c", "a", "W")]
            up_[X] = all(d is not None and d > 0 for d in dl[X])
        for j, X in enumerate(XS):
            nb = [XS[j + s_] for s_ in (-1, 1) if 0 <= j + s_ < len(XS)]
            nb_ok = all(up_[y] for y in nb)
            held[(L, X)] = up_[X] and nb_ok
            fd = lambda d: "–" if d is None else f"{d:+.2f} $"
            w(f"| {L} | {X} | {fd(dl[X][0])} | {fd(dl[X][1])} | {fd(dl[X][2])} | {'yes' if up_[X] else 'no'} | {'yes' if nb_ok else 'no'} ({', '.join(str(y) for y in nb)}) | **{'held' if held[(L, X)] else 'not held'}** |\n")
    w(f"\nRows held: {sum(held.values())} of {len(held)} (every threshold and lookback printed; none picked).\n\n")
    return held


def sec_null(nu, held_obs, md):
    """The reading rule on columns shuffled among the fills of the same date (the class carries no information; the cap, the dates and the fills stay): how many of the 15 rows hold by luck."""
    chk_up, chk_held = nu[0]
    obs = np.array([[held_obs[(L, X)] for X in XS] for L in LS])
    ok = bool((chk_held == obs).all())
    sh = nu[1:]
    nh = np.array([h.sum() for _, h in sh])
    nu_ = np.array([u.sum() for u, _ in sh])
    ph = np.mean([h for _, h in sh], axis=0)
    pu = np.mean([u for u, _ in sh], axis=0)
    out = (f"**A null for the rule** (column = {MODE_NAME[md]}): {len(sh)} shuffles of the column among the fills of the same date (so the class carries no information; the dates, the fills and the cap stay); the rule is read on each. "
           f"Check: the unshuffled run reproduces the table above {'exactly' if ok else 'NOT'}. Rows held out of 15: observed {int(obs.sum())}; under the shuffle mean {nh.mean():.2f}, 95th percentile {np.percentile(nh, 95):.0f}, share of shuffles with at least the observed number {np.mean(nh >= obs.sum()) * 100:.1f} %; "
           f"rows above the baseline in all three samples: observed {int(chk_up.sum())}, shuffle mean {nu_.mean():.2f}, share with at least that {np.mean(nu_ >= chk_up.sum()) * 100:.1f} %.\n\n"
           "| L | X | observed: held | shuffled: share held | observed: above in all three | shuffled: share above in all three |\n|---|---|---|---|---|---|\n")
    for iL, L in enumerate(LS):
        for j, X in enumerate(XS):
            out += f"| {L} | {X} | {'yes' if obs[iL, j] else 'no'} | {ph[iL, j] * 100:.1f} % | {'yes' if chk_up[iL, j] else 'no'} | {pu[iL, j] * 100:.1f} % |\n"
    return out + "\n"


def sec_leaveout(w, R, md):
    w("The window W with its two tail events left out (the fall of 04.12.2026 and the coin BULLAUSDT, both named by the turbo-critic's reading; cap 25 applied before the leave-out; fills · line B a fill · B sum), column = " + MODE_NAME[md] + ":\n\n")
    w("| L | row | W as read | without 04.12 | without BULLAUSDT | without both |\n|---|---|---|---|---|---|\n")
    for L in LS:
        for lab_, cb in [("all fills", ALL)] + [(f"column {xl(c_[2])}", c_) for c_ in cbs_of(md, L)]:
            cells = []
            for tag in ("W as read", "without 04.12", "without BULLAUSDT", "without both"):
                n_, b_, s_ = R[cb]["LO"][tag]
                cells.append("0" if n_ == 0 else f"{n_} · {b_:+.2f} $ · {s_:+,.0f} $")
            w(f"| {L} | {lab_} | " + " | ".join(cells) + " |\n")
    w("\n")


def mstart(mk):
    return max(0, (_date(mk[0], mk[1], 1) - STORE0).days)


def sec_months(w, R, md, cells):
    for L in LS:
        cbl = [ALL, ("c", L, NONE, md)] + [("c", L, X, md) for X in XS]
        if cells:
            w(f"### L = {L} days\n\n| month | all fills | none | " + " | ".join(f"column {xl(X)}" for X in XS) + " |\n|---|" + "---|" * (2 + len(XS)) + "\n")
            for mk in MONTHS:
                dag = "†" if mstart(mk) < L else ""
                cs_ = []
                for cb in cbl:
                    o = R[cb]["M"][mk]
                    cs_.append("0" if o["n"] == 0 else f"{o['n']} · {o['Bsum']:+,.0f} $ · {o['B']:+.2f} $ a fill · {o['label']}")
                w(f"| {mk[0]}-{mk[1]:02d}{dag} | " + " | ".join(cs_) + " |\n")
        else:
            w(f"### L = {L} days (directions only; the cells of the months for the count are in § 4)\n\n")
        sums = {cb: [R[cb]["M"][mk]["Bsum"] if R[cb]["M"][mk]["n"] else 0.0 for mk in MONTHS] for cb in cbl}
        pf = {cb: [R[cb]["M"][mk]["B"] if R[cb]["M"][mk]["n"] else None for mk in MONTHS] for cb in cbl}
        full_m = [mk for mk in MONTHS if mstart(mk) >= L]
        w(f"\nMonths with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the {len(full_m)} months whose whole history is in the store:\n\n| | all fills | none | " + " | ".join(f"column {xl(X)}" for X in XS) + " |\n|---|---|---|" + "---|" * len(XS) + "\n")
        w("| of 13 | " + " | ".join(str(sum(v > 0 for v in sums[cb])) for cb in cbl) + " |\n")
        w(f"| of {len(full_m)} | " + " | ".join(str(sum(sums[cb][MONTHS.index(mk)] > 0 for mk in full_m)) for cb in cbl) + " |\n")
        w("\nMonths each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):\n\n"
          "| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |\n|---|---|---|---|---|---|---|\n")
        for X in XS:
            cx = ("c", L, X, md)
            parts = []
            for base in (ALL, ("c", L, NONE, md)):
                hi = sum(a > b for a, b in zip(sums[cx], sums[base]))
                lo = sum(a < b for a, b in zip(sums[cx], sums[base]))
                ph = sum(1 for a, b in zip(pf[cx], pf[base]) if a is not None and b is not None and a > b)
                pl = sum(1 for a, b in zip(pf[cx], pf[base]) if a is not None and b is not None and a < b)
                lb = [(R[cx]["M"][mk].get("label"), R[base]["M"][mk].get("label")) for mk in MONTHS]
                parts += [f"{hi} / {lo}", f"{ph} / {pl}", f"{sum(1 for a, b in lb if a and b and a < b)} / {sum(1 for a, b in lb if a and b and a > b)}"]
            w(f"| {xl(X)} | " + " | ".join(parts) + " |\n")
        w("\n")


def sec_warm(w, R, md):
    for L in LS:
        w(f"### L = {L} days\n\n" + HDR)
        w(row_md("all fills", R[ALL]["S"]["H1w"]) + "\n")
        for cb in cbs_of(md, L):
            w(row_md(f"column {xl(cb[2])}", R[cb]["S"]["H1w"]) + "\n")
        w("\n")


def sec_opp(w, R, md):
    w("Rows: the class's D1 fills before the cap (n · net % · line B a fill [coin-days] · sum), under the cap of 25 on their own fills (n · B a fill · sum), by depth of the level (4 – 6 / 6 – 10 / >= 10 %: n · B a fill) and the skipped refills of a busy rung of the stacked machine "
      "(`rearm = 0`, description columns `R0`; the refill is a fill the one-position line does not take; n · net % · line B a fill; no cap, no interval: description).\n\n")
    for L in LS:
        w(f"### L = {L} days\n\n")
        for nm in ("P", "W"):
            w(f"**{nm}**\n\n| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |\n|---|---|---|---|---|---|---|---|---|\n")
            for X in XS:
                o = R[("c", L, X, md)]["O"][nm]
                d = R[("c", L, X, md)]["Odepth"][nm]
                dd = ["0" if a[0] == 0 else f"{a[0]} · {a[1]:+.2f} $" for a in d]
                if o["nu"] == 0:
                    w(f"| {X} | 0 | – | – | – | – | " + " | ".join(dd) + " |\n")
                else:
                    ivs = o.get("BIv")
                    net_ = sum(a[0] * (a[2] or 0) for a in d) / max(sum(a[0] for a in d), 1)
                    w(f"| {X} | {o['nu']} | {net_:+.3f} % | {o['uB']:+.2f} $ | {o['uSum']:+,.0f} $ | {o['n']} · {('%+.2f $' % o['B']) if o['n'] else '–'} {f_iv(ivs['cd']) if ivs else ''} · {o.get('Bsum', 0):+,.0f} $ | " + " | ".join(dd) + " |\n")
            w("\n")
        w("Skipped refills of a busy rung by the coin's class:\n\n| sample | X | cut | often-filled (column >= X) | rarely-filled (column < X) |\n|---|---|---|---|---|\n")
        for nm in ("P", "W"):
            for X in XS:
                oft, rar = R[("c", L, X, md)]["Ref"][nm]["often"], R[("c", L, X, md)]["Ref"][nm]["rare"]
                for (cut, n1, net1, b1), (_, n2, net2, b2) in zip(oft, rar):
                    if cut not in ("all skipped refills", "turn (retrace >= 25 %)", "no turn"):
                        continue
                    f1 = "0" if n1 == 0 else f"{n1} · {net1:+.3f} % · {b1:+.2f} $"
                    f2 = "0" if n2 == 0 else f"{n2} · {net2:+.3f} % · {b2:+.2f} $"
                    w(f"| {nm} | {X} | {cut} | {f1} | {f2} |\n")
        w("\n")


def report(cache, out_md, jobs):
    import time
    t0 = time.time()
    setup(cache)
    F = G["F"]
    t1 = time.time()
    cbs = combos()
    ctx = mp.get_context("fork")
    with ctx.Pool(jobs) as pool:
        R = dict(zip(cbs, pool.map(task, cbs, chunksize=1)))
        t2 = time.time()
        NU = {md: pool.map(null_task, [(md, k_) for k_ in range(-1, NPERM)], chunksize=8) for md in MODES}
    t3 = time.time()
    W = []
    w = W.append
    nd = {st: len(np.unique(F["day"][F["set"] == st])) for st in range(3)}
    ncd = {st: int((G["CDset"] == st).sum()) for st in range(3)}
    nf = {st: int((F["set"] == st).sum()) for st in range(3)}
    w("# TK-1125, the coin's own fill history as the mode switch: a count on the stored events (17.12.2026)\n\n")
    w("Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».\n\n")
    w("Read-only arithmetic on the stored events (`/data/tk1125/out-win`, `out-p5`, `out-p4`), the cache of `coin_mode.py build`; no tape, no new fill, no date after 13.12.2026, nothing registered. Every row is a description of seen data or of the window already read (L-1010), "
      "a lead, not a trial of a registered protocol. Labels: fills and net % — измерено (stored events); $ at a 500 $ limit (lines A / B) — модель; intervals — измерено (90 % percentile bootstrap, 4 000 resamples, over [coin-days] [dates]).\n\n")
    w("## 0. What is counted, and the reading rule (written before the numbers; the rule is evaluated by code in § 3)\n\n")
    w(f"- **The fills:** the D1 fills of the registered row (buy under, level >= 4 % from the centre, one position per rung, L 4 ms, no stop, maker 1.4 / taker 3.5 inside), the uncapped list of the three samples, {sum(nf.values()):,} fills on {sum(nd.values())} dates (12.12.2025 – 13.12.2026; H1 {nf[0]:,}, a {nf[1]:,}, W {nf[2]:,}). "
      "Line B at a 500 $ limit, the first-come cap of 25 positions open at once (`critic_pass5.cap_admit`, knowledge and cancel 8 ms late), applied to the list of the row inside each of the three sets.\n")
    w("- **The column the bot knows at a fill, two definitions (the first is the headline, the second is printed beside it, § A):** "
      "**count** = the coin's own D1 fills in the L days before the fill (ending 8 ms before it; the uncapped list of the stored events), L = 30 / 60 / 90; "
      f"**rate** = the same count divided by the exposure (the coin's coin-days that the stored samples hold inside the same span, in days) × L, read where the exposure is at least {EMIN:.0f} days (a number fixed after the exposure table, before any money by class; the other fills are «unclassified» and are in no row X). "
      "Why two: the stored sets are not one frame. H1 and a hold coin-days with at least one in-state minute (trailing 60-min range >= 10 %) that passes 2 – 3 had not opened — set a all of them, set i the never-opened ones, set b a draw of 2 000 — while the window holds every coin-day. "
      "Order of work: the rate (the record's spec) was run first; its exposure table and the scale difference below led to adding the raw count; both are printed in full, none dropped. "
      f"**fills a stored coin-day {nf[0] / ncd[0]:.3f} (H1), {nf[1] / ncd[1]:.3f} (a), {nf[2] / ncd[2]:.3f} (W); fills a date {nf[0] / nd[0]:.1f} / {nf[1] / nd[1]:.1f} / {nf[2] / nd[2]:.1f}** (измерено). "
      f"So the rate column of H1 and a is on a scale {(nf[0] / ncd[0]) / (nf[2] / ncd[2]):.1f} and {(nf[1] / ncd[1]) / (nf[2] / ncd[2]):.1f} times higher than the exact count of the window (per stored coin-day), while the raw count of H1 and a leaves out the fills of the coin-days outside the frame "
      f"(the window has {(nf[2] / nd[2]) / (nf[0] / nd[0]):.1f} and {(nf[2] / nd[2]) / (nf[1] / nd[1]):.1f} times the fills a date of H1 and a, so the frame may leave out a quarter to a third of the fills of a date: догадка, not measured per coin). "
      "Neither is the bot's own number in the seen samples; the count is closer in scale, the rate is the one the record named. A lead that holds in both is less likely to be an effect of the scale.\n")
    w("- **The rows:** a resting limit is placed only where the column is under X, X = 5 / 10 / 20 / 30 / 50 (fills in L days), plus «none» = every classified fill (the baseline of the same fills; for the count it is the registered row). The coin with the column at or above X gets no resting order (virtual or skipped; the opposite side is § 6). "
      "The registered row «all fills» is beside every table.\n")
    w("- **Samples:** " + "; ".join(SAMPLE_TEXT[k_] for k_ in SAMPLES) + ". Fills before 12.03.2026 do not have the full 90-day history (the store begins 12.12.2025), so the headline samples start at 12.03.2026 and the first 90 dates are printed apart (§ 5). Months with a history shorter than L are marked † in § 4.\n")
    w("- **The reading rule (by code, § 3):** a lead (L, X) *holds* when line B a fill under the cap of the row X is above the row «none» of the same L (same classified fills, same cap) in each of H1c, a and W, and the neighbouring thresholds of the ladder 5 / 10 / 20 / 30 / 50 "
      "(one on each side where it exists) read the same sign in each of the three; otherwise *not held*. It is a rule of reading seen data, not a verdict and not a registration.\n")
    w("- **Number of rows tried (multiple comparisons):** 5 thresholds × 3 lookbacks × 2 definitions of the column = 30 candidate rows against their baselines, each read on 5 samples and 13 months; the turbo-critic's earlier class families on the same fills (5 families, 14 rows; the earlier-fills count of 50 among them) are the same family: "
      "**44 rows in all, none corrected** (the Chronicle trial counter of P-TK1125 stays 5: nothing is registered here). A plus of one cell in 44 is one that luck gives in a few of them; the cells of one row are not independent (the lower thresholds nest in the higher ones).\n\n")
    w("### Distribution of the column (count, raw: the coin's D1 fills in the L days before the fill)\n\n| L | sample | fills | median count | share under 5 / 10 / 20 / 30 / 50 | zero earlier fills |\n|---|---|---|---|---|---|\n")
    for L in LS:
        c = G["c"][("count", L)]
        for nm in ("H1c", "a", "W", "H1w"):
            m = smask(nm, F["set"], F["day"])
            w(f"| {L} | {nm} | {int(m.sum())} | {np.median(c[m]):.0f} | " + " / ".join(f"{np.mean(c[m] < X) * 100:.0f} %" for X in XS) + f" | {np.mean(c[m] == 0) * 100:.0f} % |\n")
    w("\n### Distribution of the column (rate: count ÷ exposure × L, exposure at least 3 days)\n\n| L | sample | fills | classified | median exposure, days | median column | share of classified under 5 / 10 / 20 / 30 / 50 |\n|---|---|---|---|---|---|---|\n")
    for L in LS:
        c, ex = G["c"][("rate", L)], G["exp"][L]
        for nm in ("H1c", "a", "W", "H1w"):
            m = smask(nm, F["set"], F["day"])
            cm = m & ~np.isnan(c)
            sh = " / ".join(f"{np.mean(c[cm] < X) * 100:.0f} %" for X in XS) if cm.any() else "–"
            w(f"| {L} | {nm} | {int(m.sum())} | {int(cm.sum())} ({cm.sum() / max(m.sum(), 1) * 100:.0f} %) | {np.median(ex[m]):.1f} | {np.median(c[cm]) if cm.any() else float('nan'):.1f} | {sh} |\n")
    w("\n")
    held = {}
    for md in MODES:
        top = "" if md == "count" else "A"
        tag = "" if md == "count" else " — column as a RATE (appendix; the headline is the count)"
        pre = (lambda k_: f"## {k_}. ") if md == "count" else (lambda k_: f"## A{k_}. ")
        w(pre(1) + f"The row of thresholds, pooled P (12.03 – 13.12.2026; seen months and the window), cap 25, line B at 500 $, column = {MODE_NAME[md]}{tag}\n\n")
        sec_pooled(w, R, md)
        w(pre(2) + f"The same rows by sample: seen months (H1c, a) and the window W (cap 25, line B at 500 $), column = {MODE_NAME[md]}\n\n")
        sec_samples(w, R, md)
        w(pre(3) + f"The reading rule evaluated (line B a fill under the cap: row X minus the row «none» of the same L, in H1c / a / W), column = {MODE_NAME[md]}\n\n")
        held[md] = sec_rule(w, R, md)
        w(sec_null(NU[md], held[md], md))
        if md == "count":
            sec_leaveout(w, R, md)
        w(pre(4) + f"Month by month (13 calendar months 12.2025 – 12.2026, all stored sets; cap 25; line B at 500 $; † = the history of the month is shorter than L days), column = {MODE_NAME[md]}\n\n")
        w("Cell: fills · B sum · B a fill · label of the registered rule on that month (the 90 % intervals of the month's coin-days and dates). 12.2025 = 12 – 31.12, 12.2026 = 1 – 13.12.\n\n")
        sec_months(w, R, md, cells=(md == "count"))
        if md == "count":
            w(pre(5) + "The first 90 dates of the store (12.12.2025 – 11.03.2026), printed apart: the history is shorter than L days (the count is cut by the start of the store), column = count\n\n")
            sec_warm(w, R, md)
            w(pre(6) + "The opposite side: the often-filled coins alone (column at or above X), no resting order — the material for «virtual». Pooled P and the window W, column = count\n\n")
            sec_opp(w, R, md)
    w(f"\nWall: load {t1 - t0:.0f} s, the rows {t2 - t1:.0f} s, the null of the rule {t3 - t2:.0f} s, on {jobs} processes (niced); report {time.time() - t3:.0f} s.\n")
    open(out_md, "w", encoding="utf-8").write("".join(W))
    print(f"report {out_md}: {sum(len(x) for x in W)} characters; wall load {t1 - t0:.0f} s, rows {t2 - t1:.0f} s, null {t3 - t2:.0f} s; held count {sum(held['count'].values())} of 15, rate {sum(held['rate'].values())} of 15")
    return R


if __name__ == "__main__":
    if sys.argv[1] == "build":
        build(*sys.argv[2:6])
    elif sys.argv[1] == "selftest":
        selftest(sys.argv[2])
    elif sys.argv[1] == "explore":
        explore(sys.argv[2])
    elif sys.argv[1] == "report":
        report(sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 8)
