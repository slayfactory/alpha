#!/usr/bin/env python3
"""TK-1125 pass 4 (seen data <= 2026-11-13, descriptive + the written reading rule, no engine): the three fixed cells on coin-days never opened before.

Spec: `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` «Reading of pass 3», P2 (pass 4, pass 4b, the control) and P3 (the pre-registration it feeds). Fill and exit code = `wick_armed.run`, unchanged (centre, d, level,
strict through-print, one fill per rung at a time, exit armed at fill + L, no stop, time-out 600 s); the extra columns X = `unpicked.extra` (continuation, lagged tags: X[:, 4] = range 60 s BEFORE the fill) + two twins.

Sets (one shared shard pool; grp in the meta):
  a   = the 7 575 in-state coin-days (>= 1 minute of trailing 60-min range >= 10 % by the bars) of 2026-06-01 .. 2026-11-13 that pass 2 (319) and pass 3 (1 000, seed 1127) never opened - ALL of them, no draw
  ctl = control: 1 000 coin-days of the same window with NO in-state minute, uniform (month-proportional), seed SEED - do levels >= 4 % get hit there at all
  b   = pass 4b, the time axis: 2 000 in-state coin-days of 2025-12-12 .. 2026-05-31 (the tick store begins 2025-12-12), uniform (month-proportional), seed SEED
  Days from 14.11.2026 are never opened (assert in `run`, `coin_days` clips at CUT).

Twins (R3 row c; buy side only, for fills with level >= 4 % from the centre or k = 8): the SAME fill replayed from a random PRINT of the same coin-day, entry = that print's price (maker), target = the fill's own distance D in bps
from the entry, the same armed exits; the random print is drawn uniformly from (1) the prints inside an in-state bin (trailing range >= 10 %) = the in-state twin, (2) the prints in bins where the fill's own rung would
put its level >= 4 % from the centre = the same-depth twin. Seed per coin-day = (SEED, day number, number of prints).

Three cells, fixed before the run (trial counter 3; everything else is description) - buy under, L 4 ms, fees maker 1.4 / taker 3.5 bps:
  D = every rung whose level is >= 4 % from the centre at the fill (D bps >= 400), any state         twin of the rule: the same-depth twin
  S = 8 d, trailing 60-min range >= 30 % 60 s BEFORE the fill's bin (the lagged tag)                 twin of the rule: the in-state twin
  W = 8 d, trailing 60-min range >= 10 % at the fill (the thesis cell of pass 3)                     twin of the rule: the in-state twin

Reading rule (the record's P2, written before the run, decided by code on set a): a cell HOLDS when all four are true - (1) net a fill > 0 with the lower end of the 90 % coin-day interval > 0; (2) line B at 500 $ > 0
in >= 4 of the 6 months; (3) the net of the last three months > 0; (4) real net a fill above the twin's net on the same fills. HOLDS -> row «rest in advance». Positive, but (3) fails or (4) fails -> row «virtual».
Net <= 0 -> «out» at this definition (the lead and its numbers stay). Any other combination (positive, (3) and (4) true, (1) or (2) false) is NOT defined by the written rule: printed as such, no label invented.
Selector of P3: D holds -> D (S second row if it holds too); else S holds -> S; else none (P4). W is the thesis cell and is not a selector.

  draw <out> [seed]                  : bars scan (8 processes) x the tick store -> <out>/draw.json
  run <out> <shard> <nshards> <deadline s>
  recon <out> <pass-3 out> [n]       : `wa.run` + `extra4` on n of pass 3's own coin-days -> E, T, X[:, :6] must equal the stored pass-3 events; the twin columns of two runs must equal each other
  agg <out>                          : -> <out>/pass4-mk<MK>-tk<TK>.md

  srv: nice -n 19 /data/tk592/venv/bin/python pass4.py draw <out> ; ... run <out> <i> <n> <s> ; ... agg <out>
"""
import glob
import json
import multiprocessing as mp
import os
import random
import sys

import numba
import numpy as np
import pandas as pd

import ceiling as ce
import unpicked as up
import wick_armed as wa
import wick_sample as ws

armed = wa.armed
CUT = "2026-11-13"
WIN_A = ("2026-06-01", CUT)
WIN_B = ("2025-12-12", "2026-05-31")
SEED = 1128
N_B, N_CTL = 2000, 1000
DMIN = 400.0                         # bps of the level's price: «level >= 4 % from the centre»
TWC = 18                             # columns of a twin block, the layout of wa.NTW
NX = 6 + 2 * TWC
XS, XD = 6, 6 + TWC                  # first column of the in-state twin / of the same-depth twin in X
P3_OUT = "/data/tk1125/out-unp"
P2_OUT = "/data/tk1125/out-armed"


# ---------------------------------------------------------------- the population and the draw
def _scan(fn):
    sym = os.path.basename(fn)[:-4]
    r = ce.coin_range(fn)
    if r is None:
        return sym, None
    d0, rng, ok = r
    nd = len(rng) // ce.D
    return sym, (d0, (rng >= 10).reshape(nd, ce.D).sum(axis=1).tolist())


def coin_days(first, last):
    """store: (sym, date) -> tick-store row for every coin-day of [first, last] (coin >= 60 days, file >= 20 000 bytes); ins: (sym, date) -> minutes with trailing 60-min range >= 10 % by the bars
    (only for the coin-days the bars cover)."""
    assert last <= CUT
    keep = (ws.FIRST_DAY, ws.LAST_DAY)
    ws.FIRST_DAY, ws.LAST_DAY = first, last
    try:
        store = {(r[0], r[1]): r for r in ws.day_rows() if r[3] >= 20_000}
    finally:
        ws.FIRST_DAY, ws.LAST_DAY = keep
    with mp.Pool(8) as pool:
        res = pool.map(_scan, sorted(glob.glob("/data/bars/m42/*.m42")), chunksize=4)
    ins = {}
    for sym, v in res:
        if v is None:
            continue
        d0, n_ins = v
        dates = (np.datetime64("1970-01-01") + np.arange(d0, d0 + len(n_ins))).astype("datetime64[D]").astype(str)
        for date, n in zip(dates, n_ins):
            date = str(date)
            if first <= date <= last and (sym, date) in store:
                ins[(sym, date)] = int(n)
    return store, ins


def draw(out, seed=SEED):
    store, ins = coin_days(WIN_B[0], WIN_A[1])
    p3 = json.load(open(os.path.join(P3_OUT, "draw.json")))
    drawn3 = {(r[0], r[1]) for r in p3["rows"]}
    opened = {(m["sym"], m["date"]) for m in wa.load_all(P2_OUT)[2]}              # the 319 coin-days pass 2 really ran (stored meta, not a re-draw: `ws.select` depends on the window)
    inA = lambda key: WIN_A[0] <= key[1] <= WIN_A[1]
    in_state_a = [key for key, v in ins.items() if inA(key) and v > 0]
    A = sorted(key for key in in_state_a if key not in opened and key not in drawn3)
    facts = dict(in_state_coin_days_window_a_in_store=len(in_state_a), opened_pass2_in_state=sum(key in opened for key in in_state_a),
                 drawn_pass3_in_state=sum(key in drawn3 for key in in_state_a), set_a=len(A))
    assert len(opened) == 319 and facts["opened_pass2_in_state"] == 139 and len(A) == 7575, f"the record says 319 opened in pass 2, 139 of them in-state, 7 575 never-opened in-state coin-days, got {facts}, opened {len(opened)}"
    C = sorted(key for key, v in ins.items() if inA(key) and v == 0 and key not in opened and key not in drawn3)
    B = sorted(key for key, v in ins.items() if WIN_B[0] <= key[1] <= WIN_B[1] and v > 0)
    rnd = random.Random(seed)
    rows, per = [], {}
    rows += [(s, d, store[(s, d)][2], store[(s, d)][3], "a") for s, d in A]
    for grp, pool, n in (("ctl", C, N_CTL), ("b", B, N_B)):
        by = {}
        for key in pool:
            by.setdefault(key[1][:7], []).append(key)
        counts = {m: len(v) for m, v in by.items()}
        got = up.alloc(counts, n)
        per[grp] = dict(population=counts, drawn=got)
        for m in sorted(by):
            rows += [(s, d, store[(s, d)][2], store[(s, d)][3], grp) for s, d in rnd.sample(by[m], got[m])]
    rnd.shuffle(rows)
    assert all(r[1] <= CUT for r in rows)
    facts.update(control_population=len(C), set_b_population=len(B), n_rows=len(rows))
    json.dump(dict(seed=seed, facts=facts, per=per, rows=rows), open(os.path.join(out, "draw.json"), "w"))
    print(json.dumps(dict(facts=facts, per=per)))


# ---------------------------------------------------------------- the twins
def _bins(d):
    q = (d["t"] - d["t0"]) // 100 - 1                       # the previous 100-ms bin, as scan_armed reads it
    nb = len(d["rng"])
    return np.clip(q, 0, nb - 1), (q >= 0) & (q < nb)


def _edge(m):
    m[0] = False
    m[-2:] = False
    return np.flatnonzero(m)


def cand_state(d, thr=10.0):
    """Indices of the prints whose bin has trailing 60-min range >= thr (NaN -> no)."""
    q, ok = _bins(d)
    return _edge(ok & (d["rng"][q] >= thr))


def cand_depth(d, side, k, dmin=DMIN):
    """Indices of the prints at which rung (side, k) would put its level >= dmin bps (of the level's price) from the centre."""
    q, ok = _bins(d)
    c, dv = d["c"][q], d["dev"][q]
    with np.errstate(invalid="ignore", divide="ignore"):
        pl = c - side * k * dv
        dist = k * dv / pl * 1e4
        m = ok & np.isfinite(c) & np.isfinite(dv) & (pl > 0) & (dist >= dmin)
    return _edge(m)


@numba.njit(cache=True)
def twin_exits(t, p, idx, side, dist, tick, lat, out):
    """The exits of a fill entered at print idx[r] (maker, that print's price): target = entry x (1 + side x dist / 1e4), the armed exits of `wa.armed`. out[r] = the layout of wa.NTW: 0 entry price, 2 + 4 l: cls, exit_p, exit_dt, taker."""
    nl = lat.shape[0]
    res = np.empty((nl, 7))
    for r in range(idx.shape[0]):
        if idx[r] < 0:
            continue
        e = p[idx[r]]
        armed(t, p, idx[r], e * (1.0 + side[r] * dist[r] / 1e4), side[r], tick, lat, res)
        out[r, 0] = e
        for l in range(nl):
            for m in range(4):
                out[r, 2 + 4 * l + m] = res[l, m]


def twin_rows(d, ev):
    """Rows of `ev` that get twins: buy side, level >= 4 % from the centre or k = 8 (the three cells), and their D in bps."""
    D = ev[:, 0] * (ev[:, 6] - ev[:, 3]) / ev[:, 3] * 1e4
    return np.flatnonzero((ev[:, 0] > 0) & ((D >= DMIN) | (ev[:, 1] == 8))), D


def extra4(d, ev):
    """Columns X of the events: 0..5 = `unpicked.extra`, XS.. = the in-state twin, XD.. = the same-depth twin (NaN where not asked / no candidate print)."""
    x = np.full((len(ev), NX), np.nan)
    if not len(ev):
        return x
    x[:, :6] = up.extra(d, ev)
    rows, D = twin_rows(d, ev)
    if not len(rows):
        return x
    rg = np.random.default_rng([SEED, int(d["t0"] // 86_400_000), len(d["t"])])
    side, k = ev[:, 0], ev[:, 1]
    idx_s = np.full(len(ev), -1, np.int64)
    cs = cand_state(d)
    if len(cs):
        idx_s[rows] = cs[rg.integers(0, len(cs), size=len(rows))]
    idx_d = np.full(len(ev), -1, np.int64)
    ncd = np.zeros(len(ev))
    for kk in wa.KS:
        rk = rows[k[rows] == kk]
        cdp = cand_depth(d, 1, kk)
        ncd[rk] = len(cdp)
        if len(rk) and len(cdp):
            idx_d[rk] = cdp[rg.integers(0, len(cdp), size=len(rk))]
    for col, idx, ncand in ((XS, idx_s, np.full(len(ev), float(len(cs)))), (XD, idx_d, ncd)):
        blk = np.full((len(ev), TWC), np.nan)
        twin_exits(d["t"], d["p"], idx, side, D, d["tick"], wa.LATS, blk)
        blk[rows, 1] = ncand[rows]
        x[:, col:col + TWC] = blk
    return x


def run(out, shard, nsh, deadline):
    dr = json.load(open(os.path.join(out, "draw.json")))
    rows = [(r[0], r[1], r[2], r[3], r[4]) for r in dr["rows"]]
    assert all(r[1] <= CUT for r in rows), "a day after 2026-11-13 would be opened"
    wa.run(out, shard, nsh, deadline, rows=rows, extra=extra4)


def recon(out, p3_out=P3_OUT, n=16):
    """Pass 4's `wa.run` + `extra4` on n of pass 3's own coin-days against the stored pass-3 events (E, T, X[:, :6]); a second run must give the same twin columns."""
    dr = json.load(open(os.path.join(p3_out, "draw.json")))
    rows = [(r[0], r[1], r[2], r[3], r[4]) for r in dr["rows"]]
    rows = rows[::max(len(rows) // n, 1)][:n]
    res = []
    for tag in ("a", "b"):
        od = os.path.join(out, tag)
        os.makedirs(od, exist_ok=True)
        wa.run(od, 0, 1, 3000, rows=rows, extra=extra4)
        res.append(up.load_set(od))
    (E, T, X, meta, _, _), (E2, T2, X2, _, _, _) = res
    Ep, Tp, Xp, metap, _, _ = up.load_set(p3_out)
    key = {(m["sym"], m["date"]): i for i, m in enumerate(metap)}
    ok, bad = 0, []
    for i, m in enumerate(meta):
        j = key[(m["sym"], m["date"])]
        sa, sb = E[:, wa.NCOL] == i, Ep[:, wa.NCOL] == j
        same = (E[sa][:, :wa.NCOL].shape == Ep[sb][:, :wa.NCOL].shape and np.array_equal(E[sa][:, :wa.NCOL], Ep[sb][:, :wa.NCOL], equal_nan=True)
                and np.array_equal(T[sa], Tp[sb], equal_nan=True) and np.array_equal(X[sa][:, :6], Xp[sb][:, :6], equal_nan=True))
        ok += int(same)
        if not same:
            bad.append((m["sym"], m["date"]))
    twin_same = np.array_equal(X[:, 6:], X2[:, 6:], equal_nan=True) and np.array_equal(E, E2, equal_nan=True)
    tw = X[:, XS + 0]
    msg = (f"reconciliation: {ok} of {len(meta)} coin-days identical to the stored pass-3 events (E, T, X columns 0..5); not identical: {bad}; "
           f"events {len(E)}, in-state twins with an entry {int((~np.isnan(X[:, XS])).sum())}, same-depth twins {int((~np.isnan(X[:, XD])).sum())}; second run identical (twins included): {twin_same}")
    open(os.path.join(out, "recon.txt"), "w").write(msg + "\n")
    print(msg)


# ---------------------------------------------------------------- the report
def boot_cl(vals, cnt, reps=4000, seed=1, chunk=400):
    """90 % percentile bootstrap of the ratio of sums over resampled clusters (all clusters, with or without fills): vals = list of (ng,) per-cluster sums, cnt = (ng,) fills per cluster.
    Returns per series (lo, hi, share of resamples > 0)."""
    ng = len(cnt)
    rnd = np.random.default_rng(seed)
    res = [[] for _ in vals]
    done = 0
    while done < reps:
        n = min(chunk, reps - done)
        idx = rnd.integers(0, ng, size=(n, ng))
        c = np.maximum(cnt[idx].sum(axis=1), 1)
        for j, v in enumerate(vals):
            res[j].append(v[idx].sum(axis=1) / c)
        done += n
    out = []
    for r in res:
        r = np.concatenate(r)
        out.append((float(np.percentile(r, 5)), float(np.percentile(r, 95)), float((r > 0).mean())))
    return out


def mlabel(key):
    return f"{key // 12}-{key % 12 + 1:02d}"


def open_counts(ti, dt, cl):
    """Positions of the same cluster `cl` (coin-day) open at the start of each position: a position is open on [ti, ti + max(dt, 1)) ms, one that ends at the instant another starts is closed. Returns the number of OTHER open positions."""
    others = np.zeros(len(ti))
    end = ti + np.maximum(dt, 1.0)
    order = np.lexsort((ti, cl))
    for grp in np.split(order, np.flatnonzero(np.diff(cl[order])) + 1):
        if len(grp) < 2:
            continue
        s_, e_ = ti[grp], end[grp]
        others[grp] = np.searchsorted(np.sort(s_), s_, "right") - np.searchsorted(np.sort(e_), s_, "right") - 1
    return others


def peak_open(ti, dt):
    """The largest number of positions open at once over all the given positions and the instant (ms) it is reached; (0, nan) for none. At an equal instant the ends come first."""
    n = len(ti)
    if not n:
        return 0, float("nan")
    tt = np.concatenate([ti, ti + np.maximum(dt, 1.0)])
    dd = np.concatenate([np.ones(n), -np.ones(n)])
    o = np.lexsort((dd, tt))
    c = np.cumsum(dd[o])
    k = int(np.argmax(c))
    return int(c[k]), float(tt[o][k])


def agg(out):
    E, T, X, meta, planned, wall = up.load_set(out)
    assert X is not None and X.shape[1] == NX and len(X) == len(E), "run the `run` step of this tool (columns X)"
    dr = json.load(open(os.path.join(out, "draw.json")))
    MK, TK = wa.MK, wa.TK
    nd = len(meta)
    cd = E[:, wa.NCOL].astype(int)
    grp_cd = np.array([m["grp"] for m in meta])
    date_cd = np.array([m["date"] for m in meta])
    mnum_cd = np.array([int(d[:4]) * 12 + int(d[5:7]) - 1 for d in date_cd])
    mnum = mnum_cd[cd]
    side, k, rng = E[:, 0], E[:, 1], E[:, 5]
    gross, net, cls, D = wa.outcome(E, 2)
    lag60 = X[:, 4]
    ntS = up.twin_net(X[:, XS:XS + TWC], side, D, 2)
    ntD = up.twin_net(X[:, XD:XD + TWC], side, D, 2)
    ntT = up.twin_net(T, side, D, 2)
    A = dict(E=E)
    LINE = {(kind, x): up.line_ab(A, float(x), kind) for kind in "AB" for x in (100, 500, 1000)}
    r10 = wa.last10(E, cd, 4)
    buy = side == 1
    CELL = {"D": buy & (D >= DMIN), "S": buy & (k == 8) & (lag60 >= 30), "W": buy & (k == 8) & (rng >= 10)}
    DESC = {"D-sell": (side == -1) & (D >= DMIN)}
    TWIN = {"D": ("same-depth", ntD, "in-state", ntS), "S": ("in-state", ntS, "same-depth", ntD), "W": ("in-state", ntS, "same-depth", ntD), "D-sell": (None, None, None, None)}
    NAME = {"D": "D · buy under, level >= 4 % from the centre, any state", "S": "S · buy under 8 d, range >= 30 % 60 s before the fill", "W": "W · buy under 8 d, range >= 10 % at the fill",
            "D-sell": "sell over, level >= 4 % from the centre (the opposite row, a description)"}
    SETS = [("a", f"set a — {int((grp_cd == 'a').sum())} never-opened in-state coin-days, 2026-06-01 … 11-13 (the one the rule reads)"),
            ("b", f"set b (pass 4b) — {int((grp_cd == 'b').sum())} in-state coin-days, 2025-12-12 … 2026-05-31 (the time axis)"),
            ("ctl", f"control — {int((grp_cd == 'ctl').sum())} coin-days with no in-state minute, 2026-06-01 … 11-13")]
    f = open(os.path.join(out, f"pass4-mk{MK:g}-tk{TK:g}.md"), "w")
    W = f.write
    cap = sum(m["capped"] > 0 for m in meta)
    W(f"# TK-1125 pass 4: three fixed cells on never-opened coin-days (measured, seen data <= {CUT}, 14.11 – 13.12.2026 unopened; fees maker {MK:g} / taker {TK:g} bps a side)\n\n"
      f"Draw: seed {dr['seed']}; facts {json.dumps(dr['facts'])}; per month {json.dumps(dr['per'])}. Done {nd} of {planned} coin-days, wall {wall:.0f} s, fills {len(E)}, coin-days at the per-call event cap {cap}. "
      f"Cells (trial counter 3, fixed before the run): D · S · W as in the header of `tools/p42/tk1125/pass4.py`; everything else is description. Money: % of the notional of one limit (0.01 % = 0.10 $ at a 1 000 $ limit), L 4 ms, "
      "line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional). Intervals: 90 % percentile bootstrap, 4 000 resamples, "
      "the unit named (coin-day = every coin-day of the set, fills or not). Twin = the same fill entered at a random print of the same coin-day (in-state twin: in an in-state bin; same-depth twin: where the fill's rung would put its level >= 4 % away).\n\n")
    R = {}
    for g, title in SETS:
        gcd = np.flatnonzero(grp_cd == g)
        ng = len(gcd)
        if not ng:
            continue
        pos = np.full(nd, -1)
        pos[gcd] = np.arange(ng)
        dts = sorted(set(date_cd[gcd]))
        dpos = np.full(nd, -1)
        dpos[gcd] = [dts.index(date_cd[c]) for c in gcd]
        inset = grp_cd[cd] == g
        months = sorted(set(mnum_cd[gcd]))
        last3 = months[-3:]
        W(f"\n## {title}\n\nmonths in the set: {', '.join(mlabel(x) for x in months)}; coin-days {ng}, calendar dates {len(dts)}\n\n")
        H1 = ("| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, calendar date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | "
              "months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |\n|" + "---|" * 12 + "\n")
        H2 = ("| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | A / B at 100 $ | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | "
              "net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |\n|" + "---|" * 11 + "\n")
        H3 = ("| cell | sum, % of one limit | best coin-day share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | "
              "twin: " + "in-state / same-depth / time-shift net per fill (on the fills with the twin) · real − twin |\n|" + "---|" * 9 + "\n")
        T1, T2, T3, names = [], [], [], []
        for cn in ("D", "S", "W", "D-sell"):
            m = (CELL.get(cn) if cn in CELL else DESC[cn]) & inset
            n = int(m.sum())
            if not n:
                for T_, nc in ((T1, 12), (T2, 11), (T3, 9)):
                    T_.append(f"| {NAME[cn]} | 0 |" + " |" * (nc - 2) + "\n")
                R[(g, cn)] = None
                continue
            cnt = np.bincount(pos[cd[m]], minlength=ng).astype(float)

            def sums(v, m_=m):
                return np.bincount(pos[cd[m_]], weights=v[m_], minlength=ng)
            ser = [net, LINE[("A", 500)], LINE[("B", 500)], LINE[("A", 1000)], LINE[("B", 1000)], LINE[("A", 100)], LINE[("B", 100)]]
            bt = boot_cl([sums(v) for v in ser], cnt, seed=11)
            (lo, hi, _), (a5l, a5h, _), (b5l, b5h, _), (a1l, a1h, _), (b1l, b1h, pb1), (a0l, a0h, _), (b0l, b0h, _) = bt
            cntd = np.bincount(dpos[cd[m]], minlength=len(dts)).astype(float)
            (dlo, dhi, _), = boot_cl([np.bincount(dpos[cd[m]], weights=net[m], minlength=len(dts))], cntd, seed=12)
            mean = net[m].mean()
            se = (hi - lo) / (2 * 1.645)
            wmask, big = m & (cls == 1), m & (cls != 1) & (net <= -D)
            sm = m & (cls != 1) & ~big

            def part(x):
                return f"{int(x.sum())} × {net[x].mean() / 100:+.2f} %" if x.any() else "0"
            msum = {x: net[m & (mnum == x)].sum() for x in months}
            mpos = sum(1 for x in months if msum[x] > 0)
            mb5 = sum(1 for x in months if LINE[("B", 500)][m & (mnum == x)].sum() > 0)
            mb1 = sum(1 for x in months if LINE[("B", 1000)][m & (mnum == x)].sum() > 0)
            lq = m & np.isin(mnum, last3)
            lcd = np.flatnonzero(np.isin(mnum_cd, last3) & (grp_cd == g))
            lpos = np.full(nd, -1)
            lpos[lcd] = np.arange(len(lcd))
            lcnt = np.bincount(lpos[cd[lq]], minlength=len(lcd)).astype(float)
            ((llo, lhi, _),) = boot_cl([np.bincount(lpos[cd[lq]], weights=net[lq], minlength=len(lcd))], lcnt, seed=13) if lq.any() else [(np.nan, np.nan, np.nan)]
            lmean = net[lq].mean() if lq.any() else float("nan")
            tot = net[m].sum()
            cs = pd.Series(net[m]).groupby(cd[m]).sum().sort_values(ascending=False)
            top5 = list(cs.head(5).index)
            top10 = np.sort(net[m])[::-1][:10].sum()
            pos_ok = tot > 0
            share = lambda x: f"{x / tot:.0%}" if pos_ok else "n/a"
            keep = m & ~np.isin(cd, top5)
            tw = TWIN[cn]
            tws = []
            for nm_, ntv in ((tw[0], tw[1]), (tw[2], tw[3]), ("time-shift", ntT)):
                if nm_ is None:
                    continue
                mt = m & ~np.isnan(ntv)
                tws.append(f"{nm_} {np.nanmean(ntv[mt]) / 100:+.3f} % ({int(mt.sum())}) · real − twin {(net[mt].mean() - np.nanmean(ntv[mt])) / 100:+.3f} %" if mt.any() else f"{nm_} n/a")
            f_l2 = wa.outcome(E, 1)[1][m].mean() / 100
            f_l230 = wa.outcome(E, 3)[1][m].mean() / 100
            g2, n2, c2, D2 = wa.outcome(E, 2, 2.0, 5.5)
            T1.append(f"| {NAME[cn]} | {n} ({len(cs)}) | {mean / 100:+.3f} % [{lo / 100:+.3f}, {hi / 100:+.3f}] | [{dlo / 100:+.3f}, {dhi / 100:+.3f}] | {mean / 10:+.2f} $ | {part(wmask)} | {part(sm)} | {part(big)} | "
                      f"{net[m].min() / 100:+.1f} % | {mpos} of {len(months)} | {lmean / 100:+.3f} % [{llo / 100:+.3f}, {lhi / 100:+.3f}] ({int(lq.sum())}) | {2.5 * se / 100:+.3f} % |\n")
            T2.append(f"| {NAME[cn]} | {LINE[('A', 500)][m].mean():+.2f} [{a5l:+.2f}, {a5h:+.2f}] $ | {LINE[('B', 500)][m].mean():+.2f} [{b5l:+.2f}, {b5h:+.2f}] $ | {LINE[('A', 1000)][m].mean():+.2f} [{a1l:+.2f}, {a1h:+.2f}] $ | "
                      f"{LINE[('B', 1000)][m].mean():+.2f} [{b1l:+.2f}, {b1h:+.2f}] $ | {LINE[('A', 100)][m].mean():+.2f} / {LINE[('B', 100)][m].mean():+.2f} $ | {LINE[('A', 500)][m].mean() * 2:+.2f} / {LINE[('B', 500)][m].mean() * 2:+.2f} $ | "
                      f"{mb5} of {len(months)} | {mb1} of {len(months)} | {f_l2:+.3f} % / {f_l230:+.3f} % | {n2[m].mean() / 100:+.3f} % |\n")
            T3.append(f"| {NAME[cn]} | {tot / 100:+.1f} | {share(cs.max())} | {share(max(msum.values()))} | {share(cs.head(5).sum())} | {share(top10)} | {(net[keep].mean() / 100 if keep.any() else float('nan')):+.3f} % | {n / ng:.3f} | "
                      + (" · ".join(tws) if tws else "n/a") + " |\n")
            names.append(up.names_block(NAME[cn], m, cd, net, (ntT), meta))
            # the written rule (set a only)
            twin_nt = tw[1]
            if twin_nt is not None:
                mt = m & ~np.isnan(twin_nt)
                above = bool(mt.any() and net[mt].mean() > np.nanmean(twin_nt[mt]))
            else:
                above = None
            R[(g, cn)] = dict(n=n, mean=mean, lo=lo, mpos=mpos, nm=len(months), mb5=mb5, last=lmean, above=above, se=se, twin_name=tw[0], msum=msum, pb1=pb1)
        W("### 1. Result and noise\n\n" + H1 + "".join(T1) + "\n### 2. Money at a size and beside (latency, fees)\n\n" + H2 + "".join(T2) + "\n### 3. Concentration and twins\n\n" + H3 + "".join(T3))
        W("\n### 4. By name: the best and the worst 5 coin-days of each cut (twin = the time-shift twin's sum on the same fills), best dates and coins\n\n" + "".join(names))
        # by month, sums in % of one limit
        W("\n### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets\n\n| cell | " + " | ".join(mlabel(x) for x in months) + " |\n|" + "---|" * (len(months) + 1) + "\n")
        for cn in ("D", "S", "W", "D-sell"):
            m = (CELL.get(cn) if cn in CELL else DESC[cn]) & inset
            W(f"| {NAME[cn]} | " + " | ".join(f"{net[m & (mnum == x)].sum() / 100:+.1f} ({int((m & (mnum == x)).sum())}; {LINE[('B', 500)][m & (mnum == x)].sum():+.0f} $)" for x in months) + " |\n")
        # the depth table: the level's distance from the centre x the range 60 s BEFORE the fill, buy under, all rungs
        W("\n### 6. Buy under, all rungs: the level's distance from the centre (% of price, known before the fill) × the range 60 s before the fill — net / fill % (fills); a description\n\n"
          "| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four | months > 0 | best coin-day share | B at 500 $ per fill |\n|" + "---|" * 9 + "\n")
        for dl, dh in ((0, 100), (100, 200), (200, 400), (400, 800), (800, 1e9), (400, 1e9)):
            mm = inset & buy & (D >= dl) & (D < dh) & ~np.isnan(lag60)
            if not mm.any():
                continue
            cells = []
            for tl, th in ((-1, 3), (3, 10), (10, 30), (30, 1e9)):
                a = mm & (lag60 >= tl) & (lag60 < th)
                cells.append(f"{net[a].mean() / 100:+.3f} ({int(a.sum())})" if a.any() else "—")
            cs_ = pd.Series(net[mm]).groupby(cd[mm]).sum()
            mp = sum(1 for x in months if net[mm & (mnum == x)].sum() > 0)
            W(f"| {dl / 100:g}–{('∞' if dh > 1e8 else f'{dh / 100:g}')} % | " + " | ".join(cells) + f" | {net[mm].mean() / 100:+.3f} ({int(mm.sum())}) | {mp} of {len(months)} | {(cs_.max() / cs_.sum() if cs_.sum() > 0 else float('nan')):.0%} | {LINE[('B', 500)][mm].mean():+.2f} $ |\n")
        W("\n### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated\n\n"
          "| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |\n|" + "---|" * 7 + "\n")
        for lab, mm in (("level 2–4 %, range >= 30 % 60 s before", (D >= 200) & (D < 400) & (lag60 >= 30)), ("level 2–4 %, last-10 key >= 0.5", (D >= 200) & (D < 400) & (r10 >= 0.5)),
                        ("level 2–4 %, ungated", (D >= 200) & (D < 400)), ("level < 2 % (skip)", D < 200)):
            mm = mm & inset & buy
            if not mm.any():
                continue
            cs_ = pd.Series(net[mm]).groupby(cd[mm]).sum()
            mp = sum(1 for x in months if net[mm & (mnum == x)].sum() > 0)
            lq = mm & np.isin(mnum, last3)
            W(f"| {lab} | {int(mm.sum())} ({len(cs_)}) | {net[mm].mean() / 100:+.3f} | {mp} of {len(months)} | {(cs_.max() / cs_.sum() if cs_.sum() > 0 else float('nan')):.0%} | {LINE[('B', 500)][mm].mean():+.2f} $ | {(net[lq].mean() / 100 if lq.any() else float('nan')):+.3f} ({int(lq.sum())}) |\n")
        # positions open at the fill and at once (turbo-critic FIX on pass 4, 17.12.2026: the stack was not printed); a description, no number of §§ 1 - 8 depends on it
        W("\n### 9. Positions open at the fill and at once (a description; a position is open from its fill to its L 4 ms exit print; $ = positions × the limit)\n\n"
          "| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |\n|" + "---|" * 9 + "\n")
        tms, dtm = E[:, 2], E[:, 12 + 6 * 2 + 2]
        for cn in ("D", "S", "W", "D-sell"):
            m = (CELL.get(cn) if cn in CELL else DESC[cn]) & inset
            if not m.any():
                continue
            oth = open_counts(tms[m], dtm[m], cd[m])
            im = int(np.argmax(oth))
            pk, tpk = peak_open(tms[m], dtm[m])
            when = str(np.datetime64(int(tpk), "ms")).replace("T", " ")[:19]
            W(f"| {NAME[cn]} | {int(m.sum())} | {(oth >= 1).mean():.1%} | {(oth >= 3).mean():.1%} | {oth.mean():.3f} | {int(oth.max()) + 1} ({meta[cd[m][im]]['sym']} {meta[cd[m][im]]['date']}) | {pk} ({when}) | {pk * 500:,} $ | {pk * 1000:,} $ |\n")
    # the rule, by code
    W("\n## 8. The written reading rule (header of `pass4.py`), decided by code on set a\n\n| cell | (1) net > 0 and 90 % lower end > 0 | (2) line B at 500 $ > 0 in >= 4 of 6 months | (3) last three months > 0 | (4) real above its twin | twin of the rule | label by the rule |\n|" + "---|" * 7 + "\n")
    holds = {}
    for cn in ("D", "S", "W"):
        r = R.get(("a", cn))
        if r is None:
            W(f"| {NAME[cn]} | no fills |||||| out |\n")
            holds[cn] = False
            continue
        c1, c2, c3, c4 = (r["mean"] > 0 and r["lo"] > 0), r["mb5"] >= 4, bool(r["last"] > 0), bool(r["above"])
        if all((c1, c2, c3, c4)):
            lab = "HOLDS -> rest in advance"
        elif r["mean"] <= 0:
            lab = "out at this definition (net <= 0)"
        elif (not c3) or (not c4):
            lab = "positive, (3) or (4) fails -> virtual"
        else:
            lab = f"positive, (3) and (4) true, but {'(1)' if not c1 else ''}{' and ' if (not c1 and not c2) else ''}{'(2)' if not c2 else ''} fails: NOT defined by the written rule"
        holds[cn] = all((c1, c2, c3, c4))
        W(f"| {NAME[cn]} | {c1} ({r['mean'] / 100:+.3f} %, lower end {r['lo'] / 100:+.3f} %) | {c2} ({r['mb5']} of {r['nm']}) | {c3} ({r['last'] / 100:+.3f} %) | {c4} | {r['twin_name']} | {lab} |\n")
    sel = "D (S as the second row)" if holds.get("D") and holds.get("S") else "D" if holds.get("D") else "S" if holds.get("S") else "none — P4 of the record (the «virtual» side of his sentence, on 2025-12 … 2026-05)"
    W(f"\n- Selector of P3: **{sel}**; W (thesis cell) holds: {holds.get('W')}.\n")
    f.close()
    print(open(os.path.join(out, f"pass4-mk{MK:g}-tk{TK:g}.md")).read()[-2500:])


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "draw":
        draw(a[2], int(a[3]) if len(a) > 3 else SEED)
    elif a[1] == "run":
        run(a[2], int(a[3]), int(a[4]), float(a[5]))
    elif a[1] == "recon":
        recon(a[2], a[3] if len(a) > 3 else P3_OUT, int(a[4]) if len(a) > 4 else 16)
    else:
        agg(a[2])
