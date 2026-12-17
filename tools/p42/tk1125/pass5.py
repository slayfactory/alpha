#!/usr/bin/env python3
"""TK-1125 pass 5 (seen data <= 2026-11-13, descriptive + the written reading rule, no engine): ONE POSITION PER RUNG at the latency of the line.

Spec: `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` «Reading of pass 4», Q0 item 5, Q2 («The next count - pass 5») and Q4. Fill and exit code = `wick_armed.scan_armed` with `rearm = 2`: a rung (side, k) re-arms
L = 4 ms AFTER the exit print of its L 4 ms position, not at the first-passage (L 0) outcome (pass 4's L 4 ms line stacked fills on one rung: D on set a 698 of 4 368 fills, up to 146 positions at once on one coin-day).
Everything else is unchanged (centre = EMA half-life 30 s, d = 1.4826 x MAD over 300 s, level = centre -/+ k d, k = 4 / 8 / 16, strict through-print, exit armed at fill + 4 ms, no stop, time-out 600 s, fees maker 1.4 /
taker 3.5 bps, the extra columns X = `pass4.extra4`: continuation, the range 60 s BEFORE the fill, the in-state and the same-depth twins). The same tape read also runs the old (stacked, `rearm = 0`) machine: its events are
stored (E0) beside the one-position events (E): the count of fills the stacked list did not hold, the reconciliation with the stored pass-4 events, and for every refill that fell on a busy rung (a «skipped refill») the
reactions known BEFORE its print as description columns (R0: repeating volume, tape speed, decay inside the wick, with-us share, retrace - the definitions of `wick_sample.py`, anchored at the earlier position's fill).

Coin-days (one shard pool; grp in the meta):
  i   = every in-state coin-day (>= 1 minute of trailing 60-min range >= 10 % by the bars) of 2025-12-12 .. 2026-05-31 that no pass has opened: population 8 580 - the 2 000 of pass 4's set b = 6 580, no draw
  sa, sb = the coin-days of pass 4's sets a (7 575) and b (2 000) with >= 1 stacked fill (any rung, either side; the critic's `busy` rule of `critic_pass4.py`: a fill while the earlier same-rung position's L 4 ms outcome is
           not yet known to the bot): 3 772 + 825 = 4 597. A coin-day with no stacked fill gives the stored list unchanged (proved on the rule, checked on `ua` / `ub`)
  ua, ub = 24 + 24 coin-days of a and b with fills and no stacked fill, seeded: the identity check (E = E0 = the stored events, columns X equal) - not read as results
  14.11 - 13.12.2026 is never opened (assert in `run5`, `pass4.coin_days` clips at CUT).
  The corrected sets a and b = the stored events of their unstacked coin-days + the new events of `sa` / `sb`.

Cell, fixed before the run (trial counter 1 new; D, S, W of pass 4 stay 3): D1 = buy under, every rung whose level is >= 4 % from the centre at the fill (D >= 400 bps), any state, one position per rung at L 4 ms, fees 1.4 / 3.5.
Described rows, not cells: the first D1 fill per coin-day per rung (first touch) and per coin-day; range 60 s before < 10 % / >= 10 %; the skipped refills with their reaction columns; the sell mirror; S and W of pass 4 under the same machine.
Reading rule (the record's Q2, unchanged from P2 of pass 4): D1 HOLDS on a set when all four are true - (1) net a fill > 0 with the lower end of the 90 % coin-day interval > 0; (2) line B at 500 $ > 0 in >= 4 of the 6 months; (3) the
net of the last three months > 0; (4) real net a fill above the same-depth twin's net on the same fills. D1 holds on set (i) AND on the corrected set a -> the deciding cell of P3, row «rest in advance». Positive with (3) or (4)
false -> «virtual». Net <= 0 -> out at this definition. Any other combination is not defined by the written rule: printed as such. What the bar sees on (i) (модель): 2.5 standard errors of this reading.

  draw <out> [p4 out]            : the coin-days (bars scan on 8 processes) -> <out>/draw.json
  run <out> <shard> <nshards> <deadline s>
  agg <out> [p4 out]             : -> <out>/pass5-mk<MK>-tk<TK>.md   (FEE_MK / FEE_TK in the environment)

  srv: nice -n 19 /data/tk592/venv/bin/python pass5.py draw <out> ; ... run <out> <i> <n> <s> ; ... agg <out>
"""
import glob
import json
import os
import random
import sys
import time

import numba
import numpy as np
import pandas as pd

import pass4 as p4
import unpicked as up
import wick_armed as wa
import wick_sample as ws

CUT = p4.CUT
P4_OUT = "/data/tk1125/out-p4"
SEED = 1129
N_ID = 24
REARM = 2                       # index of L 4 ms in wa.LATS
LIDX, LMS = 2, 4.0
DMIN = p4.DMIN
XS, XD, TWC, NX = p4.XS, p4.XD, p4.TWC, p4.NX
NR = 8                          # reaction columns (R0[:, 1:])
DAY = 86_400_000.0
RCOL = ("dt from the earlier fill (ms)", "notional of the last 500 ms", "notional of the 500 ms at the earlier fill", "peak 500 ms notional since the earlier fill", "prints in the last 1 s",
        "prints in the 1 s at the earlier fill", "with-us share of the last 1 s", "retrace since the earlier fill")


# ---------------------------------------------------------------- stack flags and reactions
@numba.njit(cache=True)
def _anchor(key, ti, end):
    """Rows sorted by (key, ti): index of the earliest earlier fill of the same rung whose outcome is not yet known at this fill (end >= ti), -1 when the rung is free."""
    n = key.shape[0]
    anc = np.full(n, -1, np.int64)
    ptr = 0
    for j in range(n):
        if j == 0 or key[j] != key[j - 1]:
            ptr = j
        while ptr < j and end[ptr] < ti[j]:
            ptr += 1
        if ptr < j:
            anc[j] = ptr
    return anc


def stack_anchor_ti(E, cd):
    """Per fill: the fill time (ms) of the earliest earlier fill of the same rung (coin-day, side, k) that is still open at L 4 ms (`end` = fill + exit dt + 4 ms, open at the day end = never; the critic's rule of
    `critic_pass4.py`), NaN where the rung is free."""
    side, k, ti = E[:, 0], E[:, 1], E[:, 2]
    cls, dt = E[:, 12 + 6 * LIDX], E[:, 12 + 6 * LIDX + 2]
    end = ti + np.where((cls == 1) | (cls == 3), np.nan_to_num(dt, nan=wa.TIMEOUT), DAY) + LMS
    key = cd.astype(np.int64) * 10 + (k == 8) * 1 + (k == 16) * 2 + (side < 0) * 5
    order = np.lexsort((ti, key))
    anc = _anchor(key[order], ti[order], end[order])
    out = np.full(len(E), np.nan)
    sel = anc >= 0
    out[order[sel]] = ti[order][anc[sel]]
    return out


@numba.njit(cache=True)
def react(t, p, nv, tb, ta, tf, side, target, out):
    """The reactions known BEFORE a refill at ms tf[r] (prints strictly earlier), anchored at the earlier open position's fill ta[r] (the prints of the ms ta and the 500 ms / 1 s before it).
    out[r]: 0 tf - ta; 1 notional of the prints in (tf - 500, tf); 2 notional in (ta - 500, ta]; 3 the peak of the 500-ms notional (window ending at each print) from the anchor to the refill;
    4 prints in (tf - 1000, tf); 5 prints in (ta - 1000, ta]; 6 with-us taker share of the notional of the prints in (tf - 1000, tf) (NaN: none); 7 retrace = (last - extreme) / (target - extreme) since the anchor (NaN: undefined)."""
    n = t.shape[0]
    for r in range(ta.shape[0]):
        a = np.int64(ta[r])
        f = np.int64(tf[r])
        s = side[r]
        ie = np.searchsorted(t, f, side="left")
        ia1 = np.searchsorted(t, a, side="right")
        ia0 = np.searchsorted(t, a - 500, side="right")
        ib = np.searchsorted(t, f - 500, side="right")
        v500a = 0.0
        for x in range(ia0, ia1):
            v500a += nv[x]
        v500 = 0.0
        for x in range(ib, ie):
            v500 += nv[x]
        cur = v500a
        peak = v500a
        sp = ia0
        for j in range(ia1, ie):
            cur += nv[j]
            while sp < j and t[sp] <= t[j] - 500:
                cur -= nv[sp]
                sp += 1
            if cur > peak:
                peak = cur
        i1 = np.searchsorted(t, f - 1000, side="right")
        ja = np.searchsorted(t, a - 1000, side="right")
        tot = 0.0
        wu = 0.0
        for x in range(i1, ie):
            tot += nv[x]
            if (tb[x] and s > 0) or ((not tb[x]) and s < 0):
                wu += nv[x]
        ext = np.nan
        for x in range(max(ia1 - 1, 0), ie):
            if ext != ext or s * (p[x] - ext) < 0:
                ext = p[x]
        ret = np.nan
        if ie > 0 and ext == ext and s * (target[r] - ext) > 0:
            ret = s * (p[ie - 1] - ext) / (s * (target[r] - ext))
        out[r, 0] = f - a
        out[r, 1] = v500
        out[r, 2] = v500a
        out[r, 3] = peak
        out[r, 4] = ie - i1
        out[r, 5] = ia1 - ja
        out[r, 6] = wu / tot if tot > 0 else np.nan
        out[r, 7] = ret


def reactions(d, ev0):
    """R0 of one coin-day: column 0 = the anchor fill time of a skipped refill (NaN: the rung was free), 1.. = the reaction columns."""
    r = np.full((len(ev0), NR + 1), np.nan)
    if not len(ev0):
        return r
    anc = stack_anchor_ti(ev0, np.zeros(len(ev0), np.int64))
    r[:, 0] = anc
    sel = np.flatnonzero(~np.isnan(anc))
    if len(sel):
        out = np.full((len(sel), NR), np.nan)
        react(d["t"], d["p"], d["nv"], d["tb"], np.ascontiguousarray(anc[sel]), np.ascontiguousarray(ev0[sel, 2]), np.ascontiguousarray(ev0[sel, 0]), np.ascontiguousarray(ev0[sel, 6]), out)
        r[sel, 1:] = out
    return r


# ---------------------------------------------------------------- the draw
def draw(out, p4_out=P4_OUT, seed=SEED):
    E, T, X, meta, _, _ = up.load_set(p4_out)
    cd = E[:, wa.NCOL].astype(int)
    anc = stack_anchor_ti(E, cd)
    stk = set(np.unique(cd[~np.isnan(anc)]).tolist())
    grp = [m["grp"] for m in meta]
    has = np.bincount(cd, minlength=len(meta)) > 0
    st_a = [c for c in sorted(stk) if grp[c] == "a"]
    st_b = [c for c in sorted(stk) if grp[c] == "b"]
    facts = dict(stacked_coin_days_a=len(st_a), stacked_coin_days_b=len(st_b), stacked_fills_a=int(np.sum(~np.isnan(anc) & (np.array(grp)[cd] == "a"))), stacked_fills_b=int(np.sum(~np.isnan(anc) & (np.array(grp)[cd] == "b"))))
    assert (len(st_a), len(st_b)) == (3772, 825), f"the critic counts 3 772 + 825 stacked coin-days, got {facts}"
    rnd = random.Random(seed)
    free = {g: [c for c in range(len(meta)) if grp[c] == g and has[c] and c not in stk] for g in ("a", "b")}
    facts.update(unstacked_with_fills_a=len(free["a"]), unstacked_with_fills_b=len(free["b"]), unstacked_a_all=sum(1 for c in range(len(meta)) if grp[c] == "a") - len(st_a))
    ids = {g: sorted(rnd.sample(free[g], N_ID)) for g in ("a", "b")}
    rows = []
    for tag, cs in (("sa", st_a), ("sb", st_b), ("ua", ids["a"]), ("ub", ids["b"])):
        rows += [(meta[c]["sym"], meta[c]["date"], meta[c]["ratio"], 0, tag) for c in cs]
    dr4 = json.load(open(os.path.join(p4_out, "draw.json")))
    b_keys = {(r[0], r[1]) for r in dr4["rows"] if r[4] == "b"}
    store, ins = p4.coin_days(*p4.WIN_B)
    pop = sorted(k for k, v in ins.items() if p4.WIN_B[0] <= k[1] <= p4.WIN_B[1] and v > 0)
    I = [k for k in pop if k not in b_keys]
    facts.update(in_state_population_b_window=len(pop), set_b_rows=len(b_keys), set_i=len(I))
    assert len(pop) == 8580 and len(b_keys) == 2000 and len(I) == 6580, f"the record says 8 580 - 2 000 = 6 580, got {facts}"
    rows += [(s, d_, store[(s, d_)][2], store[(s, d_)][3], "i") for s, d_ in I]
    keys = [(r[0], r[1]) for r in rows]
    assert len(set(keys)) == len(keys), "a coin-day twice in the draw"
    assert all(r[1] <= CUT for r in rows)
    rnd.shuffle(rows)
    facts["n_rows"] = len(rows)
    json.dump(dict(seed=seed, facts=facts, rows=rows), open(os.path.join(out, "draw.json"), "w"))
    print(json.dumps(facts))


# ---------------------------------------------------------------- the run
def scan_day(d, rearm, buf, tbuf):
    parts, tparts, capped = [], [], 0
    for k in wa.KS:
        for side in (1, -1):
            ne = wa.scan_armed(d["t"], d["p"], d["nv"], d["c"], d["dev"], d["rng"], d["t0"], d["tick"], side, k, wa.LATS, buf, tbuf, rearm)
            if ne >= wa.MAXEV:
                capped += 1
            if ne:
                parts.append(buf[:ne].copy())
                tparts.append(tbuf[:ne].copy())
    ev = np.concatenate(parts) if parts else np.empty((0, wa.NCOL))
    tw = np.concatenate(tparts) if tparts else np.empty((0, wa.NTW))
    return ev, tw, capped


def run(out, shard, nsh, deadline):
    t_start = time.time()
    dr = json.load(open(os.path.join(out, "draw.json")))
    rows = [(r[0], r[1], r[2], r[3], r[4]) for r in dr["rows"]]
    assert all(r[1] <= CUT for r in rows), "a day after 2026-11-13 would be opened"
    order = rows[shard::nsh]
    buf = np.empty((wa.MAXEV, wa.NCOL))
    tbuf = np.empty((wa.MAXEV, wa.NTW))
    Es, E0s, Ts, Xs, Rs, meta = [], [], [], [], [], []
    log = open(os.path.join(out, f"run-{shard}.log"), "w")
    for n, (sym, date, ratio, size, grp) in enumerate(order):
        if time.time() - t_start > deadline:
            break
        t1 = time.time()
        d = ws.prep_day(sym, date)
        if d is None:
            log.write(f"{sym} {date} {grp} skipped\n")
            continue
        ev0, _, c0 = scan_day(d, 0, buf, tbuf)
        ev1, tw1, c1 = scan_day(d, REARM, buf, tbuf)
        R0 = reactions(d, ev0)
        X1 = wa.x_block(p4.extra4(d, ev1), len(ev1))
        hrs = {f"h{x}": round(float(np.nansum(d["rng"] >= x)) / 36000.0, 3) for x in (3, 10, 30)}
        meta.append(dict(sym=sym, date=date, grp=grp, ratio=round(ratio, 2), ticks=len(d["t"]), tick=d["tick"], capped=c0 + c1, events=len(ev1), events0=len(ev0),
                         day_rng=round(float((np.nanmax(d["last"]) / np.nanmin(d["last"]) - 1) * 100), 1), **hrs))
        ci = np.full((len(ev1), 1), len(meta) - 1, np.float64)
        Es.append(np.hstack([ev1, ci]))
        E0s.append(np.hstack([ev0, np.full((len(ev0), 1), len(meta) - 1, np.float64)]))
        Ts.append(tw1)
        Xs.append(X1)
        Rs.append(R0)
        log.write(f"{n} {sym} {date} {grp} ticks {len(d['t'])} events {len(ev1)} stacked-line events {len(ev0)} capped {c0 + c1} {time.time() - t1:.1f} s\n")
        log.flush()
    cat = lambda xs, w: np.concatenate(xs) if xs else np.empty((0, w))
    np.savez_compressed(os.path.join(out, f"events-{shard}.npz"), E=cat(Es, wa.NCOL + 1), T=cat(Ts, wa.NTW), X=cat(Xs, NX), E0=cat(E0s, wa.NCOL + 1), R0=cat(Rs, NR + 1))
    json.dump(dict(meta=meta, planned=len(order), wall=round(time.time() - t_start, 1)), open(os.path.join(out, f"meta-{shard}.json"), "w"))
    log.write(f"done {len(meta)} of {len(order)} coin-days, wall {time.time() - t_start:.0f} s\n")
    log.close()


# ---------------------------------------------------------------- loading and assembling
def load5(out):
    keys = {"E": wa.NCOL + 1, "T": wa.NTW, "X": NX, "E0": wa.NCOL + 1, "R0": NR + 1}
    acc = {k: [] for k in keys}
    meta, planned, wall = [], 0, 0.0
    for f in sorted(glob.glob(os.path.join(out, "events-*.npz"))):
        z = np.load(f)
        m = json.load(open(f.replace("events-", "meta-").replace(".npz", ".json")))
        for k_ in keys:
            a = z[k_].copy()
            if k_ in ("E", "E0") and len(a):
                a[:, wa.NCOL] += len(meta)
            if len(a):
                acc[k_].append(a)
        meta += m["meta"]
        planned += m["planned"]
        wall = max(wall, m["wall"])
    N = {k_: (np.concatenate(v) if v else np.empty((0, keys[k_]))) for k_, v in acc.items()}
    return N, meta, planned, wall


def assemble(N, meta5, p4_out):
    """The corrected sets: set i (new), set a / b = the stored events of the unstacked coin-days + the new events of `sa` / `sb`. Returns U = dict(E, T, X, meta (grp a / b / i, src))."""
    E4, T4, X4, meta4, _, _ = up.load_set(p4_out)
    cd4 = E4[:, wa.NCOL].astype(int)
    key4 = {(m["sym"], m["date"]): i for i, m in enumerate(meta4)}
    repl = {key4[(m["sym"], m["date"])] for m in meta5 if m["grp"] in ("sa", "sb")}
    keep = [i for i, m in enumerate(meta4) if m["grp"] in ("a", "b") and i not in repl]
    umeta, Es, Ts, Xs = [], [], [], []
    nid = np.full(len(meta4), -1)
    nid[keep] = np.arange(len(keep))
    msk = nid[cd4] >= 0
    e = E4[msk].copy()
    e[:, wa.NCOL] = nid[cd4[msk]]
    Es.append(e)
    Ts.append(T4[msk])
    Xs.append(X4[msk])
    umeta += [dict(meta4[i], src="stored") for i in keep]
    gmap = {"i": "i", "sa": "a", "sb": "b"}
    cd5 = N["E"][:, wa.NCOL].astype(int)
    use = [i for i, m in enumerate(meta5) if m["grp"] in gmap]
    nid5 = np.full(len(meta5), -1)
    nid5[use] = np.arange(len(use)) + len(umeta)
    msk5 = nid5[cd5] >= 0
    e = N["E"][msk5].copy()
    e[:, wa.NCOL] = nid5[cd5[msk5]]
    Es.append(e)
    Ts.append(N["T"][msk5])
    Xs.append(N["X"][msk5])
    umeta += [dict(meta5[i], grp=gmap[meta5[i]["grp"]], src="new") for i in use]
    return dict(E=np.concatenate(Es), T=np.concatenate(Ts), X=np.concatenate(Xs), meta=umeta), (E4, T4, X4, meta4)


def fkey(cdi, side, k, ti):
    """int64 key of a fill: (coin-day, side, k, ms)."""
    kk = np.where(k == 8, 1, np.where(k == 16, 2, 0))
    return ((cdi.astype(np.int64) * 2 + (side > 0)) * 3 + kk) * (1 << 41) + ti.astype(np.int64)


def first_of(idx, key, ti):
    """Subset of idx (row numbers) holding the first fill (by time) of each key group."""
    if not len(idx):
        return idx
    o = idx[np.lexsort((ti[idx], key[idx]))]
    ks = key[o]
    return o[np.r_[True, ks[1:] != ks[:-1]]]


# ---------------------------------------------------------------- the report
def agg(out, p4_out=P4_OUT):
    N, meta5, planned, wall = load5(out)
    dr = json.load(open(os.path.join(out, "draw.json")))
    U, (E4, T4, X4, meta4) = assemble(N, meta5, p4_out)
    E, T, X, meta = U["E"], U["T"], U["X"], U["meta"]
    MK, TK = wa.MK, wa.TK
    nd = len(meta)
    cd = E[:, wa.NCOL].astype(int)
    grp_cd = np.array([m["grp"] for m in meta])
    date_cd = np.array([m["date"] for m in meta])
    mnum_cd = np.array([int(x[:4]) * 12 + int(x[5:7]) - 1 for x in date_cd])
    mnum = mnum_cd[cd]
    side, k, ti, rng = E[:, 0], E[:, 1], E[:, 2], E[:, 5]
    gross, net, cls, D = wa.outcome(E, LIDX)
    lag60 = X[:, 4]
    ntD = up.twin_net(X[:, XD:XD + TWC], side, D, LIDX)
    ntS = up.twin_net(X[:, XS:XS + TWC], side, D, LIDX)
    ntT = up.twin_net(T, side, D, LIDX)
    A = dict(E=E)
    LINE = {(kind, x): up.line_ab(A, float(x), kind) for kind in "AB" for x in (100, 500, 1000)}
    buy = side == 1
    rungkey = cd.astype(np.int64) * 10 + (k == 8) * 1 + (k == 16) * 2 + (side < 0) * 5
    D1 = buy & (D >= DMIN)
    idx_D1 = np.flatnonzero(D1)
    CELL = {"D1": D1,
            "D1 first touch (the first fill per coin-day per rung)": np.isin(np.arange(len(E)), first_of(idx_D1, rungkey, ti)),
            "D1 first fill of the coin-day": np.isin(np.arange(len(E)), first_of(idx_D1, cd, ti)),
            "D1, range 60 s before < 10 %": D1 & (lag60 < 10),
            "D1, range 60 s before >= 10 %": D1 & (lag60 >= 10),
            "S 8 d, range >= 30 % 60 s before": buy & (k == 8) & (lag60 >= 30),
            "W 8 d, range >= 10 % at the fill": buy & (k == 8) & (rng >= 10),
            "sell over, level >= 4 % (the mirror, one position per rung)": (side == -1) & (D >= DMIN)}
    FIRST = tuple(CELL)
    SETS = [("i", f"set i — {int((grp_cd == 'i').sum())} never-opened in-state coin-days, 2025-12-12 … 2026-05-31 (the deciding set)"),
            ("a", f"corrected set a — {int((grp_cd == 'a').sum())} in-state coin-days, 2026-06-01 … 11-13 (the stored events of the unstacked coin-days + the new events of the {int(((grp_cd == 'a') & (np.array([m['src'] for m in meta]) == 'new')).sum())} stacked ones)"),
            ("b", f"corrected set b — {int((grp_cd == 'b').sum())} in-state coin-days, 2025-12-12 … 2026-05-31 (the same, {int(((grp_cd == 'b') & (np.array([m['src'] for m in meta]) == 'new')).sum())} stacked ones new)")]
    f = open(os.path.join(out, f"pass5-mk{MK:g}-tk{TK:g}.md"), "w")
    W = f.write
    W(f"# TK-1125 pass 5: one position per rung at L 4 ms (measured, seen data <= {CUT}, 14.11 – 13.12.2026 unopened; fees maker {MK:g} / taker {TK:g} bps a side)\n\n"
      f"Draw: seed {dr['seed']}, facts {json.dumps(dr['facts'])}. Done {len(meta5)} of {planned} coin-days, wall {wall:.0f} s, fills of the one-position line in the new run {len(N['E'])}, of the stacked line {len(N['E0'])}, "
      f"coin-days at the per-call event cap {sum(m['capped'] > 0 for m in meta5)}. Machine, cell D1 and the reading rule: header of `tools/p42/tk1125/pass5.py` (written before the run). Money: % of the notional of one limit "
      "(0.01 % = 0.10 $ at a 1 000 $ limit), L 4 ms, line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional). "
      "Intervals: 90 % percentile bootstrap, 4 000 resamples, the unit named (coin-day = every coin-day of the set, fills or not). Twin = the same fill entered at a random print of the same coin-day (same-depth twin: where the fill's rung "
      "would put its level >= 4 % away). The stacked-line and the one-position numbers of the same coin-days sit side by side where named.\n\n")

    # ---- 0. the reconciliation
    W("## 0. Reconciliation and the property of the machine\n\n")
    cdN0 = N["E0"][:, wa.NCOL].astype(int)
    cdN1 = N["E"][:, wa.NCOL].astype(int)
    key4 = {(m["sym"], m["date"]): i for i, m in enumerate(meta4)}
    cd4 = E4[:, wa.NCOL].astype(int)
    o4 = np.argsort(cd4, kind="stable")
    cut4 = np.searchsorted(cd4[o4], np.arange(len(meta4) + 1))
    o0 = np.argsort(cdN0, kind="stable")
    cut0 = np.searchsorted(cdN0[o0], np.arange(len(meta5) + 1))
    o1 = np.argsort(cdN1, kind="stable")
    cut1 = np.searchsorted(cdN1[o1], np.arange(len(meta5) + 1))
    res = {"s": [0, 0, []], "u": [0, 0, []], "x": [0, 0, []]}
    for i, m in enumerate(meta5):
        j = key4.get((m["sym"], m["date"]))
        if j is None:
            continue
        old = E4[o4[cut4[j]:cut4[j + 1]]][:, :wa.NCOL]
        e0 = N["E0"][o0[cut0[i]:cut0[i + 1]]][:, :wa.NCOL]
        e1 = N["E"][o1[cut1[i]:cut1[i + 1]]][:, :wa.NCOL]
        if m["grp"] in ("sa", "sb"):
            r = res["s"]
            same = old.shape == e0.shape and np.array_equal(old, e0, equal_nan=True)
        elif m["grp"] in ("ua", "ub"):
            r = res["u"]
            same = old.shape == e0.shape == e1.shape and np.array_equal(old, e0, equal_nan=True) and np.array_equal(old, e1, equal_nan=True)
            xo = X4[o4[cut4[j]:cut4[j + 1]]]
            x1 = N["X"][o1[cut1[i]:cut1[i + 1]]]
            same = same and xo.shape == x1.shape and np.array_equal(xo, x1, equal_nan=True)
        else:
            continue
        r[0] += int(same)
        r[1] += 1
        if not same:
            r[2].append((m["sym"], m["date"]))
    W(f"- The stacked line (`rearm = 0`) of this run equals the stored pass-4 events (all {wa.NCOL} event columns) on {res['s'][0]} of {res['s'][1]} stacked coin-days; not equal: {res['s'][2][:5]}.\n")
    W(f"- Identity check on {res['u'][1]} coin-days with fills and no stacked fill: one-position events = stacked events = stored pass-4 events, and the columns X (continuation, lagged tags, both twins) equal the stored ones, on {res['u'][0]} of {res['u'][1]}; not equal: {res['u'][2][:5]}.\n")
    cd1 = N["E"][:, wa.NCOL].astype(int)
    anc1 = stack_anchor_ti(N["E"], cd1)
    W(f"- Property: stacked fills (the same rung's earlier position still open at L 4 ms, the critic's rule) among the {len(N['E'])} one-position fills: {int((~np.isnan(anc1)).sum())}; among the {len(N['E0'])} stacked-line fills of the same coin-days: "
      f"{int((~np.isnan(N['R0'][:, 0])).sum())}.\n")
    k0 = fkey(cdN0, N["E0"][:, 0], N["E0"][:, 1], N["E0"][:, 2])
    k1 = fkey(cdN1, N["E"][:, 0], N["E"][:, 1], N["E"][:, 2])
    in0 = np.isin(k1, k0)
    sidn, kn = N["E"][:, 0], N["E"][:, 1]
    _, _, _, Dn = wa.outcome(N["E"], LIDX)
    dmask = (sidn == 1) & (Dn >= DMIN)
    grp5 = np.array([m["grp"] for m in meta5])[cd1]
    W(f"- Fills of the one-position line that the stacked (L 0) list did not hold: {int((~in0).sum())} of {len(in0)} (D1 fills: {int((~in0 & dmask).sum())} of {int(dmask.sum())}); on the coin-days with no stacked fill {int((~in0 & np.isin(grp5, ['ua', 'ub'])).sum())}.\n")
    W(f"- Coin-days of the corrected sets: a {int((grp_cd == 'a').sum())}, b {int((grp_cd == 'b').sum())}, i {int((grp_cd == 'i').sum())}; the last date opened {max(date_cd.tolist())}.\n\n")

    # ---- the cells per set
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
        W(f"\n## {title}\n\nmonths in the set: {', '.join(p4.mlabel(x) for x in months)}; coin-days {ng}, calendar dates {len(dts)}\n\n")
        H1 = ("| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | "
              "months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |\n|" + "---|" * 12 + "\n")
        H2 = ("| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | "
              "net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |\n|" + "---|" * 10 + "\n")
        H3 = ("| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | "
              "twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |\n|" + "---|" * 10 + "\n")
        T1, T2, T3, names = [], [], [], []
        for cn in FIRST:
            m = CELL[cn] & inset
            n = int(m.sum())
            if not n:
                for T_, nc in ((T1, 12), (T2, 10), (T3, 10)):
                    T_.append(f"| {cn} | 0 |" + " |" * (nc - 2) + "\n")
                R[(g, cn)] = None
                continue
            cnt = np.bincount(pos[cd[m]], minlength=ng).astype(float)

            def sums(v, m_=m):
                return np.bincount(pos[cd[m_]], weights=v[m_], minlength=ng)
            ser = [net, LINE[("A", 500)], LINE[("B", 500)], LINE[("A", 1000)], LINE[("B", 1000)]]
            bt = p4.boot_cl([sums(v) for v in ser], cnt, seed=11)
            (lo, hi, _), (a5l, a5h, _), (b5l, b5h, _), (a1l, a1h, _), (b1l, b1h, _) = bt
            cntd = np.bincount(dpos[cd[m]], minlength=len(dts)).astype(float)
            (dlo, dhi, _), = p4.boot_cl([np.bincount(dpos[cd[m]], weights=net[m], minlength=len(dts))], cntd, seed=12)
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
            ((llo, lhi, _),) = p4.boot_cl([np.bincount(lpos[cd[lq]], weights=net[lq], minlength=len(lcd))], lcnt, seed=13) if lq.any() else [(np.nan, np.nan, np.nan)]
            lmean = net[lq].mean() if lq.any() else float("nan")
            tot = net[m].sum()
            cs = pd.Series(net[m]).groupby(cd[m]).sum().sort_values(ascending=False)
            ds = pd.Series(net[m]).groupby(date_cd[cd[m]]).sum().sort_values(ascending=False)
            top10 = np.sort(net[m])[::-1][:10].sum()
            share = (lambda x: f"{x / tot:.0%}") if tot > 0 else (lambda x: "n/a")
            keep = m & ~np.isin(cd, list(cs.head(5).index))
            tws = []
            for nm_, ntv in (("same-depth", ntD), ("in-state", ntS), ("time-shift", ntT)):
                mt = m & ~np.isnan(ntv)
                tws.append(f"{nm_} {np.nanmean(ntv[mt]) / 100:+.3f} % ({int(mt.sum())})" if mt.any() else f"{nm_} n/a")
            mt = m & ~np.isnan(ntD)
            rmt = f" · real − twin {(net[mt].mean() - np.nanmean(ntD[mt])) / 100:+.3f} %" if mt.any() else ""
            ntR = ntS if cn[0] in "SW" and cn[1] == " " else ntD                  # the twin of the written rule: S, W in-state, D1 same-depth
            mr = m & ~np.isnan(ntR)
            above = bool(mr.any() and net[mr].mean() > np.nanmean(ntR[mr]))
            f_l2 = wa.outcome(E, 1)[1][m].mean() / 100
            f_l230 = wa.outcome(E, 3)[1][m].mean() / 100
            n2 = wa.outcome(E, LIDX, 2.0, 5.5)[1]
            T1.append(f"| {cn} | {n} ({len(cs)}) | {mean / 100:+.3f} % [{lo / 100:+.3f}, {hi / 100:+.3f}] | [{dlo / 100:+.3f}, {dhi / 100:+.3f}] | {mean / 10:+.2f} $ | {part(wmask)} | {part(sm)} | {part(big)} | "
                      f"{net[m].min() / 100:+.1f} % | {mpos} of {len(months)} | {lmean / 100:+.3f} % [{llo / 100:+.3f}, {lhi / 100:+.3f}] ({int(lq.sum())}) | {2.5 * se / 100:+.3f} % |\n")
            T2.append(f"| {cn} | {LINE[('A', 500)][m].mean():+.2f} [{a5l:+.2f}, {a5h:+.2f}] $ | {LINE[('B', 500)][m].mean():+.2f} [{b5l:+.2f}, {b5h:+.2f}] $ | {LINE[('A', 1000)][m].mean():+.2f} [{a1l:+.2f}, {a1h:+.2f}] $ | "
                      f"{LINE[('B', 1000)][m].mean():+.2f} [{b1l:+.2f}, {b1h:+.2f}] $ | {LINE[('A', 500)][m].mean() * 2:+.2f} / {LINE[('B', 500)][m].mean() * 2:+.2f} $ | {mb5} of {len(months)} | {mb1} of {len(months)} | "
                      f"{f_l2:+.3f} % / {f_l230:+.3f} % | {n2[m].mean() / 100:+.3f} % |\n")
            T3.append(f"| {cn} | {tot / 100:+.1f} | {share(cs.max())} | {share(ds.max())} | {share(max(msum.values()))} | {share(cs.head(5).sum())} | {share(top10)} | "
                      f"{(net[keep].mean() / 100 if keep.any() else float('nan')):+.3f} % | {n / ng:.3f} | " + " · ".join(tws) + rmt + " |\n")
            if cn.startswith("D1") and cn in ("D1", FIRST[1]):
                names.append(up.names_block(cn, m, cd, net, ntT, meta))
            R[(g, cn)] = dict(n=n, mean=mean, lo=lo, mpos=mpos, nm=len(months), mb5=mb5, last=lmean, above=above, se=se, msum=msum, twin="in-state" if ntR is ntS else "same-depth")
        W("### 1. Result and noise\n\n" + H1 + "".join(T1) + "\n### 2. Money at a size and beside (latency, fees)\n\n" + H2 + "".join(T2) + "\n### 3. Concentration and twins\n\n" + H3 + "".join(T3))
        W("\n### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins\n\n" + "".join(names))
        W("\n### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets\n\n| cell | " + " | ".join(p4.mlabel(x) for x in months) + " |\n|" + "---|" * (len(months) + 1) + "\n")
        for cn in FIRST:
            m = CELL[cn] & inset
            W(f"| {cn} | " + " | ".join(f"{net[m & (mnum == x)].sum() / 100:+.1f} ({int((m & (mnum == x)).sum())}; {LINE[('B', 500)][m & (mnum == x)].sum():+.0f} $)" for x in months) + " |\n")
        W("\n### 6. Positions open at the fill and at once (a position is open from its fill to its L 4 ms exit print; $ = positions × the limit; a description)\n\n"
          "| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |\n|" + "---|" * 9 + "\n")
        dtm = E[:, 12 + 6 * LIDX + 2]
        for cn in ("D1", "D1 first touch (the first fill per coin-day per rung)", "sell over, level >= 4 % (the mirror, one position per rung)"):
            m = CELL[cn] & inset
            if not m.any():
                continue
            oth = p4.open_counts(ti[m], dtm[m], cd[m])
            im = int(np.argmax(oth))
            pk, tpk = p4.peak_open(ti[m], dtm[m])
            when = str(np.datetime64(int(tpk), "ms")).replace("T", " ")[:19]
            W(f"| {cn} | {int(m.sum())} | {(oth >= 1).mean():.1%} | {(oth >= 3).mean():.1%} | {oth.mean():.3f} | {int(oth.max()) + 1} ({meta[cd[m][im]]['sym']} {meta[cd[m][im]]['date']}) | {pk} ({when}) | {pk * 500:,} $ | {pk * 1000:,} $ |\n")

    # ---- the rule by code
    W("\n## 7. The written reading rule (header of `pass5.py`), decided by code: D1 on every set, S and W of pass 4 under the same machine (the rule of pass 4 again, on the corrected set a)\n\n| cell · set | (1) net > 0 and 90 % lower end > 0 | (2) line B at 500 $ > 0 in >= 4 of 6 months | (3) last three months > 0 | (4) real above its twin (D1: same-depth, S and W: in-state) | label on this set |\n|" + "---|" * 6 + "\n")
    holds, conds = {}, {}
    for g, cn in [(g_, "D1") for g_ in ("i", "a", "b")] + [(g_, c_) for g_ in ("a", "i", "b") for c_ in ("S 8 d, range >= 30 % 60 s before", "W 8 d, range >= 10 % at the fill")]:
        r = R.get((g, cn))
        if r is None:
            continue
        c1, c2, c3, c4 = (r["mean"] > 0 and r["lo"] > 0), r["mb5"] >= 4, bool(r["last"] > 0), bool(r["above"])
        if all((c1, c2, c3, c4)):
            lab = "HOLDS"
        elif r["mean"] <= 0:
            lab = "out at this definition (net <= 0)"
        elif (not c3) or (not c4):
            lab = "positive, (3) or (4) fails -> virtual"
        else:
            lab = f"positive, (3) and (4) true, but {'(1)' if not c1 else ''}{' and ' if (not c1 and not c2) else ''}{'(2)' if not c2 else ''} fails: NOT defined by the written rule"
        if cn == "D1":
            holds[g] = all((c1, c2, c3, c4))
            conds[g] = (c1, c2, c3, c4, r["mean"], lab)
        W(f"| {cn[:2].strip()} · {g} | {c1} ({r['mean'] / 100:+.3f} %, lower end {r['lo'] / 100:+.3f} %) | {c2} ({r['mb5']} of {r['nm']}) | {c3} ({r['last'] / 100:+.3f} %) | {c4} | {lab} |\n")
    ci, ca = conds.get("i"), conds.get("a")
    if ci and ca and holds["i"] and holds["a"]:
        lab = "D1 HOLDS on set i AND on the corrected set a -> the deciding cell of P3, row «rest in advance»"
    elif ci and ci[4] <= 0:
        lab = "net <= 0 on set i -> out at this definition"
    elif ci and ci[4] > 0 and ((not ci[2]) or (not ci[3])):
        lab = "positive on set i with (3) or (4) false -> «virtual» by the written rule"
    else:
        lab = "a combination the written rule does not define (positive on set i with (3) and (4) true but not holding, or holding on set i and not on the corrected set a): printed, no label invented"
    W(f"\n- Label of D1 by the written rule: **{lab}**. Set i: {conds['i'][5] if ci else 'n/a'}; corrected set a: {conds['a'][5] if ca else 'n/a'}.\n")

    # ---- the stacked line beside, the rung-free approximation, the reactions at the skipped refills
    W("\n## 8. Beside: the stacked line (his «сколько угодно много»), the critic's rung-free approximation, the skipped refills\n\n")
    E0 = N["E0"]
    cd0 = E0[:, wa.NCOL].astype(int)
    _, net0, cls0, D0 = wa.outcome(E0, LIDX)
    g0 = np.array([m["grp"] for m in meta5])[cd0]
    stk0 = ~np.isnan(N["R0"][:, 0])
    buy0 = E0[:, 0] == 1
    d0 = buy0 & (D0 >= DMIN)
    W("| coin-days | line | D fills | net / fill | sum, % of one limit | stacked fills (rung busy) | net / fill of the stacked fills | net / fill of the free-rung fills |\n|---|---|---|---|---|---|---|---|\n")
    for lab_, gs in (("set i (6 580)", ("i",)), ("stacked coin-days of a", ("sa",)), ("stacked coin-days of b", ("sb",))):
        m = d0 & np.isin(g0, gs)
        m1 = (dmask) & np.isin(grp5, gs)
        if not m.any():
            continue
        W(f"| {lab_} | stacked (L 0 re-arm) | {int(m.sum())} | {net0[m].mean() / 100:+.3f} % | {net0[m].sum() / 100:+.1f} | {int((m & stk0).sum())} | {(net0[m & stk0].mean() / 100 if (m & stk0).any() else float('nan')):+.3f} % | {net0[m & ~stk0].mean() / 100:+.3f} % |\n")
        _, net1, _, _ = wa.outcome(N["E"], LIDX)
        W(f"| {lab_} | one position per rung | {int(m1.sum())} | {net1[m1].mean() / 100:+.3f} % | {net1[m1].sum() / 100:+.1f} | 0 | n/a | {net1[m1].mean() / 100:+.3f} % |\n")
    W("\nThe critic's approximation (the stacked fills of the stored list removed, the rest left as it was) against the exact machine, D buy under level >= 4 %, whole sets:\n\n| set | stored list, all D fills | approximation: free-rung fills of the stored list | exact one-position fills (corrected set) | exact − approximation |\n|---|---|---|---|---|\n")
    cdS = E4[:, wa.NCOL].astype(int)
    ancS = stack_anchor_ti(E4, cdS)
    _, netS, _, DS = wa.outcome(E4, LIDX)
    grpS = np.array([m["grp"] for m in meta4])[cdS]
    for g in ("a", "b"):
        mS = (E4[:, 0] == 1) & (DS >= DMIN) & (grpS == g)
        mF = mS & np.isnan(ancS)
        mX = CELL["D1"] & (grp_cd[cd] == g)
        W(f"| {g} | {int(mS.sum())} fills, {netS[mS].mean() / 100:+.3f} % | {int(mF.sum())} fills, {netS[mF].mean() / 100:+.3f} % | {int(mX.sum())} fills, {net[mX].mean() / 100:+.3f} % | {(net[mX].mean() - netS[mF].mean()) / 100:+.3f} points |\n")
    W("\nSkipped refills of the stacked line (cell D, buy under, level >= 4 %, the rung's earlier position still open at L 4 ms), by the reactions known before the print (description columns `R0`; the stacked line's own L 4 ms outcome; **not** a trial, **not** a gate):\n\n"
      "| reaction | skipped refills | net / fill | sum, % of one limit | B at 500 $ per fill |\n|---|---|---|---|---|\n")
    R0 = N["R0"]
    dtA, v500, v500a, peak, n1k, n1ka, wus, ret = (R0[:, 1 + c] for c in range(8))
    sk = d0 & stk0
    b500_0 = up.line_ab(dict(E=E0), 500.0, "B")
    with np.errstate(invalid="ignore", divide="ignore"):
        rv = v500 / v500a
        sp = n1k / n1ka
        decay = (dtA >= 500) & (v500 <= 0.25 * peak)
        flip = (n1k >= 5) & (wus >= 0.6)
        turn = ret >= 0.25
    rows_r = [("all skipped refills", sk), ("decay (last 500 ms <= 25 % of its peak since the earlier fill)", sk & decay), ("no decay", sk & ~decay),
              ("flip (>= 5 prints and with-us share >= 60 % in the last 1 s)", sk & flip), ("no flip", sk & ~flip), ("turn (retrace >= 25 % of the way to the centre)", sk & turn), ("no turn", sk & ~turn),
              ("repeating volume: last 500 ms / the earlier fill's 500 ms < 0.25", sk & (rv < 0.25)), ("... 0.25 – 1", sk & (rv >= 0.25) & (rv < 1)), ("... >= 1", sk & (rv >= 1)),
              ("tape speed: prints in the last 1 s / at the earlier fill < 0.5", sk & (sp < 0.5)), ("... 0.5 – 1", sk & (sp >= 0.5) & (sp < 1)), ("... >= 1", sk & (sp >= 1))]
    for gl, gs in (("set i", ("i",)), ("sets a + b (stacked coin-days)", ("sa", "sb"))):
        W(f"| **{gl}** |||||\n")
        for lab_, mm in rows_r:
            mm = mm & np.isin(g0, gs)
            if mm.any():
                W(f"| {lab_} | {int(mm.sum())} | {net0[mm].mean() / 100:+.3f} % | {net0[mm].sum() / 100:+.1f} | {b500_0[mm].mean():+.2f} $ |\n")
    f.close()
    print(open(os.path.join(out, f"pass5-mk{MK:g}-tk{TK:g}.md")).read()[-3000:])


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "draw":
        draw(a[2], a[3] if len(a) > 3 else P4_OUT)
    elif a[1] == "run":
        run(a[2], int(a[3]), int(a[4]), float(a[5]))
    else:
        agg(a[2], a[3] if len(a) > 3 else P4_OUT)
