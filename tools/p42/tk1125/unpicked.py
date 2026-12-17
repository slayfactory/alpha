#!/usr/bin/env python3
"""TK-1125 pass 3 (seen data <= 2026-11-13, descriptive, NOT a trial, no engine): the pass-2 fills on coin-days NOT picked by their own day total.

The count the turbo-critic named (`docs/research/reviews/tk1125-turbo-critic-2026-12-17.md`, «Reading of pass 2», R3): the state split of pass 2 (trailing 60-min range >= 10 % at the fill) came from coin-days picked by
their own day total; here ~1 000 coin-days are drawn UNIFORMLY from the population of coin-days with >= 1 in-state minute (`/data/bars/m42`, trailing 60-min range >= 10 %, 2026-06-01 .. 2026-11-13), the 319 coin-days of
pass 2 excluded. Days from 14.11.2026 are never opened.

  draw <out dir> [n] [seed]            : population from the 1-min bars x the tick store (the pass-2 filters: coin has >= 60 days in the store, file >= 20 000 bytes), month-proportional allocation (= uniform: every
                                         coin-day has the same chance n / N), `random.Random(seed).sample` per month -> <out>/draw.json
  run <out dir> <shard> <nshards> <deadline s> : `wick_armed.run` on the drawn list: the SAME fill / armed-exit code (L 0 / 2 / 4 / 230 ms, no stop, time-out 600 s), plus per fill (columns X):
                                         0..3 the continuation (reverse) taker trade: class, entry price, exit price, exit dt; 4, 5 the trailing 60-min range 60 s / 600 s BEFORE the fill's bin (the tag known in advance)
  agg <out dir> <pass-2 out dir>       : -> <out>/unpicked-mk<MK>-tk<TK>.md (the pass-2 day-picked set beside, for the same cuts)
  recon <out dir> <pass-2 out dir> [shard] [nshards] : the modified `wick_armed.run` on pass 2's own list (every nshards-th coin-day) against the stored pass-2 events: identical or not

Continuation (reverse), the same fills: enter WITH the move as a taker at the first print later than fill + 4 ms (a limit buy under a fall = a sell there); exit as a taker at the first print through the centre
(price of that print) or at the first print later than 600 s after the fill; no trade when the print at the entry is already through the centre; taker fee both ways; open at the day end marked to the last print.

  srv: nice -n 19 /data/tk592/venv/bin/python unpicked.py draw <out> ; ... run <out> <i> <n> <s> ; ... agg <out> /data/tk1125/out-armed
"""
import glob
import json
import os
import random
import sys

import numba
import numpy as np
import pandas as pd

import ceiling as ce
import wick_armed as wa
import wick_sample as ws

LAGS_TAG = (600, 6000)         # 100-ms bins: 60 s, 600 s
REV_L = 4
TIMEOUT = 600_000


def alloc(counts, n):
    """Largest-remainder allocation of n draws over the months, proportional to the month's population (every coin-day then has the same chance n / N)."""
    tot = sum(counts.values())
    raw = {m: n * c / tot for m, c in counts.items()}
    got = {m: int(v) for m, v in raw.items()}
    left = n - sum(got.values())
    for m in sorted(raw, key=lambda m: (-(raw[m] - got[m]), m))[:left]:
        got[m] += 1
    return got


def population():
    """(sym, date) -> in-state bars minutes (range >= 10 %), the pass-2 filters on the tape side, the 319 opened coin-days out; plus the counts of each step."""
    opened = {(r[0], r[1]) for r in sum(wa.select_new(), [])}
    store = {(r[0], r[1]): r for r in ws.day_rows() if r[3] >= 20_000}
    bars, no_tape, in_opened, pop = 0, 0, 0, {}
    for fn in sorted(glob.glob("/data/bars/m42/*.m42")):
        sym = os.path.basename(fn)[:-4]
        r = ce.coin_range(fn)
        if r is None:
            continue
        d0, rng, ok = r
        nd = len(rng) // ce.D
        ins = (rng >= 10).reshape(nd, ce.D).sum(axis=1)
        dates = (np.datetime64("1970-01-01") + np.arange(d0, d0 + nd)).astype("datetime64[D]").astype(str)
        for j in np.flatnonzero(ins):
            date = str(dates[j])
            if not (ws.FIRST_DAY <= date <= ws.LAST_DAY):
                continue
            bars += 1
            if (sym, date) not in store:
                no_tape += 1
            elif (sym, date) in opened:
                in_opened += 1
            else:
                pop[(sym, date)] = (int(ins[j]), store[(sym, date)])
    return pop, dict(bars_in_state_coin_days=bars, not_in_store_or_small=no_tape, opened_in_pass_2=in_opened, population=len(pop))


def draw(out, n=1000, seed=1127):
    pop, facts = population()
    by = {}
    for (sym, date), v in sorted(pop.items()):
        by.setdefault(date[:7], []).append((sym, date, v))
    counts = {m: len(v) for m, v in by.items()}
    per = alloc(counts, n)
    rnd = random.Random(seed)
    rows = []
    for m in sorted(by):
        rows += [(s, d, v[1][2], v[1][3], "unp", v[0]) for s, d, v in rnd.sample(by[m], per[m])]
    rnd.shuffle(rows)
    json.dump(dict(seed=seed, n=len(rows), facts=facts, population_by_month=counts, drawn_by_month=per, rows=rows), open(os.path.join(out, "draw.json"), "w"))
    print(json.dumps(dict(facts=facts, by_month=counts, drawn=per)))


@numba.njit(cache=True)
def rev_all(t, p, ti, side, target, tick, L, timeout, out):
    """Continuation (reverse) per fill: out[r] = cls (1 centre print, 3 time-out, 4 open at the day end, 0 no data, -1 already through the centre at the entry print), entry price, exit price, exit dt."""
    n = t.shape[0]
    for r in range(ti.shape[0]):
        out[r, 0] = 0.0
        out[r, 1] = np.nan
        out[r, 2] = np.nan
        out[r, 3] = 0.0
        t0 = ti[r]
        s = side[r]
        e = np.searchsorted(t, t0 + L, side="right")
        if e >= n:
            continue
        pe = p[e]
        out[r, 1] = pe
        if s * (pe - target[r]) > 0.5 * tick:
            out[r, 0] = -1.0
            continue
        cls = 4.0
        px = p[n - 1]
        dtx = float(t[n - 1] - t0)
        j = e + 1
        while j < n:
            pj = p[j]
            if s * (pj - target[r]) > 0.5 * tick:
                cls = 1.0
                px = pj
                dtx = float(t[j] - t0)
                break
            if t[j] - t0 > timeout:
                cls = 3.0
                px = pj
                dtx = float(t[j] - t0)
                break
            j += 1
        out[r, 0] = cls
        out[r, 2] = px
        out[r, 3] = dtx


def extra(d, ev):
    """Columns X of the events: the continuation trade (4) and the trailing range 60 s / 600 s before the fill's bin (2)."""
    x = np.full((len(ev), 6), np.nan)
    if not len(ev):
        return x
    out = np.zeros((len(ev), 4))
    rev_all(d["t"], d["p"], ev[:, 2].astype(np.int64), np.ascontiguousarray(ev[:, 0]), np.ascontiguousarray(ev[:, 6]), d["tick"], REV_L, TIMEOUT, out)
    x[:, :4] = out
    q = ((ev[:, 2].astype(np.int64) - d["t0"]) // 100 - 1).astype(np.int64)
    for c, lag in enumerate(LAGS_TAG):
        qq = q - lag
        x[:, 4 + c] = np.where(qq >= 0, d["rng"][np.maximum(qq, 0)], np.nan)
    return x


def run(out, shard, nsh, deadline):
    dr = json.load(open(os.path.join(out, "draw.json")))
    rows = [(r[0], r[1], r[2], r[3], r[4]) for r in dr["rows"]]
    wa.run(out, shard, nsh, deadline, rows=rows, extra=extra)


def load_set(out):
    """Events of one run dir: E, T, X (None when the run has none), meta, planned, wall — in the order of wa.load_all."""
    E, T, meta, planned, wall = wa.load_all(out)
    Xs = []
    for f in sorted(glob.glob(os.path.join(out, "events-*.npz"))):
        z = np.load(f)
        if "X" in z.files:
            Xs.append(z["X"])
    X = np.concatenate([x for x in Xs if len(x)]) if Xs else None
    return E, T, X, meta, planned, wall


def boot(A, m, val, nd, reps=2000, seed=1):
    """90 % interval of sum(val[m]) / count(m) over resamples of the nd drawn coin-days."""
    s = np.bincount(A["cd"][m], weights=val[m], minlength=nd)
    c = np.bincount(A["cd"][m], minlength=nd)
    idx = np.random.default_rng(seed).integers(0, nd, size=(reps, nd))
    r = s[idx].sum(axis=1) / np.maximum(c[idx].sum(axis=1), 1)
    return tuple(np.percentile(r, [5, 95]))


def recon(out, picked_out, shard=3, nsh=40):
    """The modified wa.run (rows=None, extra) on pass 2's list, every nsh-th coin-day from `shard`, against the stored pass-2 events of the same coin-days."""
    wa.run(out, shard, nsh, 3000, rows=None, extra=extra)
    E, T, X, meta, _, _ = load_set(out)
    Ep, Tp, _, metap, _, _ = load_set(picked_out)
    key = {(m["sym"], m["date"]): i for i, m in enumerate(metap)}
    ok, bad = 0, []
    for i, m in enumerate(meta):
        j = key[(m["sym"], m["date"])]
        a, b = E[E[:, wa.NCOL] == i][:, :wa.NCOL], Ep[Ep[:, wa.NCOL] == j][:, :wa.NCOL]
        ta, tb = T[E[:, wa.NCOL] == i], Tp[Ep[:, wa.NCOL] == j]
        same = a.shape == b.shape and np.array_equal(a, b, equal_nan=True) and np.array_equal(ta, tb, equal_nan=True)
        ok += int(same)
        if not same:
            bad.append((m["sym"], m["date"], a.shape, b.shape))
    msg = f"reconciliation: {ok} of {len(meta)} coin-days identical to the stored pass-2 events (all columns, the twin included); events {len(E)}; not identical: {bad}"
    open(os.path.join(out, "recon.txt"), "w").write(msg + "\n")
    print(msg)


def twin_net(Tt, side, D, l=2):
    """Net bps of a twin trade at latency index l (NaN where the twin has no entry): the target hit pays D, else the marked exit; fees as a fill's. Tt = columns of `T` (time-shift twin) or a twin block of `X`."""
    tc, txp, ttk, ent = Tt[:, 2 + 4 * l], Tt[:, 3 + 4 * l], Tt[:, 5 + 4 * l], Tt[:, 0]
    with np.errstate(invalid="ignore", divide="ignore"):
        gt = np.where(tc == 1, D, side * (txp - ent) / ent * 1e4)
        nt = gt - np.where(tc == 1, wa.MK + np.where(ttk == 1, wa.TK, wa.MK), wa.MK + wa.TK)
    return np.where(np.isnan(ent), np.nan, nt)


def names_block(label, m, cd, net, nt, meta, k=5):
    """Markdown bullets for one cut (turbo-critic FIX, `unpicked.py` § 4): the best and the worst k coin-days BY NAME with fills, sum in % of one limit, share of the cut's sum,
    the time-shift twin's sum on the same fills and the coin-day's in-state hours; the best k calendar dates and coins."""
    if not m.any():
        return f"- {label}: no fills\n"
    syms = np.array([x["sym"] for x in meta])
    dates = np.array([x["date"] for x in meta])
    tot = net[m].sum()
    cs = pd.Series(net[m]).groupby(cd[m]).sum().sort_values(ascending=False)

    def one(c_):
        mm = m & (cd == c_)
        share = f"{net[mm].sum() / tot:.0%}" if tot > 0 else "n/a"
        return f"{syms[c_]} {dates[c_]} ({int(mm.sum())} fills, {net[mm].sum() / 100:+.1f} %, share {share}, twin {np.nansum(nt[mm]) / 100:+.1f} %, in-state h {meta[c_]['h10']:.1f})"
    ds = pd.Series(net[m]).groupby(dates[cd[m]]).sum().sort_values(ascending=False)
    ss = pd.Series(net[m]).groupby(syms[cd[m]]).sum().sort_values(ascending=False)

    def sh(x):
        return f"{x.head(k).sum() / tot:.0%}" if tot > 0 else "n/a"
    return (f"- {label}: {int(m.sum())} fills, sum {tot / 100:+.1f} % of one limit, {len(cs)} coin-days, {len(ds)} dates, {len(ss)} coins\n"
            f"  - best {k} coin-days: " + "; ".join(one(c_) for c_ in cs.head(k).index) + "\n"
            f"  - worst {k} coin-days: " + "; ".join(one(c_) for c_ in cs.tail(k).index) + "\n"
            f"  - best {k} dates ({sh(ds)} of the sum): " + ", ".join(f"{d} {v / 100:+.1f}" for d, v in ds.head(k).items())
            + f"; best {k} coins ({sh(ss)}): " + ", ".join(f"{d} {v / 100:+.1f}" for d, v in ss.head(k).items()) + "\n")


def line_ab(A, X, kind):
    """Money per fill ($) at a limit of X $, L 4 ms: line A size = min(X, capA); line B size = min(X, capA, capX) for wins, losses in full."""
    gross, net, cls, D = wa.outcome(A["E"], 2)
    sa = np.minimum(X, A["E"][:, 8])
    if kind == "A":
        return net * sa / 1e4
    cx = np.where(cls == 1, np.nan_to_num(A["E"][:, 12 + 6 * 2 + 5], nan=0.0), 1e18)
    return net * np.minimum(sa, cx) / 1e4


def agg(out, picked_out):
    E, T, X, meta, planned, wall = load_set(out)
    assert X is not None and len(X) == len(E), "run the `run` step of this tool (columns X)"
    dr = json.load(open(os.path.join(out, "draw.json")))
    Ep, Tp, _, metap, _, _ = load_set(picked_out)
    MK, TK = wa.MK, wa.TK
    months = sorted({m["date"][:7] for m in meta})
    KS, SN = wa.KS, {1: "buy under", -1: "sell over"}
    LN = {2: "L 4 ms", 3: "L 230 ms"}

    def arrays(E_, T_, meta_):
        cd_ = E_[:, wa.NCOL].astype(int)
        mo_ = np.array([m["date"][:7] for m in meta_])[cd_]
        return dict(E=E_, T=T_, cd=cd_, month=mo_, side=E_[:, 0], k=E_[:, 1], rng=E_[:, 5])
    U = arrays(E, T, meta)
    P = arrays(Ep, Tp, metap)
    pk = np.array([m["grp"] for m in metap])[P["cd"]] != "new"           # the day-picked set of pass 2 (pass 1's 159 coin-days)
    P = {k_: v[pk] for k_, v in P.items()}
    f = open(os.path.join(out, f"unpicked-mk{MK:g}-tk{TK:g}.md"), "w")
    W = f.write

    def net_of(A, l):
        return wa.outcome(A["E"], l)

    rb_edges = [3, 10, 30]
    BK = [(-1, "range n/a (first 10 min)"), (0, "range < 3 %"), (1, "3-10 %"), (2, "10-30 %"), (3, ">= 30 %")]

    def bmask(A, b):
        rb = np.where(np.isnan(A["rng"]), -1, np.digitize(A["rng"], rb_edges))
        return rb == b

    def cut(A, name):
        if name == "all":
            return np.ones(len(A["E"]), bool)
        if name == "in-state":
            return A["rng"] >= 10
        if name == ">= 30":
            return A["rng"] >= 30
        return bmask(A, int(name))

    def parts(A, m, l):
        gross, net, cls, D = net_of(A, l)
        w, big, sm = m & (cls == 1), m & (cls != 1) & (net <= -D), m & (cls != 1) & (net > -D)

        def pt(x):
            return f"{int(x.sum())} × {net[x].mean() / 100:+.2f} %" if x.any() else "0"
        return pt(w), pt(sm), pt(big), net, cls

    def months_pos(A, m, val):
        return sum(1 for mo in months if (m & (A["month"] == mo)).any() and val[m & (A["month"] == mo)].sum() > 0)

    def vrow(label, A, m, l):
        if not m.any():
            return f"| {label} | 0 |" + " |" * 8 + "\n"
        w, s, b, net, cls = parts(A, m, l)
        g = pd.Series(net[m]).groupby(A["cd"][m]).sum()
        return (f"| {label} | {int(m.sum())} | {w} | {s} | {b} | {net[m].mean() / 100:+.3f} % | {net[m].mean() / 10:+.2f} $ | {net[m].min() / 100:+.1f} % | "
                f"{int((g > 0).sum())} of {len(g)} | {months_pos(A, m, net)} of {len(months)} |\n")
    VH = "| cut | fills | wins n × net | small n × net | big losses n × net | net / fill (% of the limit) | $ per 1 000 $ limit, tiny size | worst fill | positive coin-days | months > 0 |\n|" + "---|" * 10 + "\n"

    nd = len(meta)
    h10 = sum(m["h10"] for m in meta)
    h10p = sum(m["h10"] for m in metap if m["grp"] != "new")
    W(f"# TK-1125 pass 3: the pass-2 fills on UN-PICKED coin-days (uniform draw), state split (measured, seen data <= 2026-11-13, descriptive; fees maker {MK:g} / taker {TK:g} bps a side)\n\n"
      f"Draw: seed {dr['seed']}, {dr['n']} coin-days uniformly from the population of coin-days with >= 1 in-state minute (bars, range >= 10 %) = {dr['facts']['population']} after the filters "
      f"({dr['facts']['bars_in_state_coin_days']} in-state coin-days in the window; {dr['facts']['not_in_store_or_small']} not in the tick store / under 20 000 bytes / coin under 60 days; {dr['facts']['opened_in_pass_2']} opened in pass 2), "
      f"month-proportional allocation. Done {nd} of {planned} coin-days, wall {wall:.0f} s, fills {len(E)}, coin-days that hit the per-call event cap {sum(m['capped'] > 0 for m in meta)}. "
      f"In-state hours of the drawn coin-days on the tape: {h10:.1f} ({h10 / max(nd, 1):.2f} a coin-day; pass 2's day-picked 159: {h10p:.1f}, {h10p / max(len(metap) - sum(m['grp'] == 'new' for m in metap), 1):.2f} a coin-day).\n\n"
      "Money: % of the notional of one limit (0.01 % = 1 bp) and $ at a 1 000 $ limit (0.01 % = 0.10 $); tiny size = one unit per fill, no capacity cap. Same fills and exits as pass 2 (exit armed at fill + L, no stop, time-out 600 s). "
      "Vessels: wins = exit at the centre; small = other exits with net > −D; big = net <= −D (D = the fill's own level → centre distance).\n\n")

    W("## 1. By the state at the fill (trailing 60-min range at the fill), L 4 ms; cuts: < 3 % · 3-10 % · 10-30 % · >= 30 % · in-state (>= 10 %) · all fills\n\n" + VH)
    for kk in KS:
        for sd in (1, -1):
            base = (U["k"] == kk) & (U["side"] == sd)
            for nm, lab in (("-1", "n/a"), ("0", "< 3 %"), ("1", "3-10 %"), ("2", "10-30 %"), (">= 30", ">= 30 %"), ("in-state", "in-state >= 10 %"), ("all", "all fills")):
                W(vrow(f"k {kk:g} · {SN[sd]} · {lab} · L 4 ms", U, base & cut(U, nm), 2))
            for nm, lab in (("in-state", "in-state >= 10 %"), (">= 30", ">= 30 %")):
                W(vrow(f"k {kk:g} · {SN[sd]} · {lab} · L 230 ms", U, base & cut(U, nm), 3))

    W("\n## 2. The same cuts on the day-picked set of pass 2 (pass 1's 159 coin-days: 20 a month by the day's own total + 40 random), L 4 ms\n\n" + VH)
    for kk in KS:
        for sd in (1, -1):
            base = (P["k"] == kk) & (P["side"] == sd)
            for nm, lab in (("0", "< 3 %"), ("1", "3-10 %"), ("2", "10-30 %"), (">= 30", ">= 30 %"), ("in-state", "in-state >= 10 %"), ("all", "all fills")):
                W(vrow(f"day-picked · k {kk:g} · {SN[sd]} · {lab} · L 4 ms", P, base & cut(P, nm), 2))

    W("\n## 3. By month, in-state (range >= 10 %) and >= 30 %: net sum in % of one limit (fills), L 4 ms | L 230 ms; months > 0 in the last column\n\n| cut | " + " | ".join(months) + " | months > 0 L 4 / L 230 |\n|" + "---|" * (len(months) + 2) + "\n")
    for nm, lab in (("in-state", ">= 10 %"), (">= 30", ">= 30 %")):
        for kk in KS:
            for sd in (1, -1):
                for A, an in ((U, "un-picked"), (P, "day-picked")):
                    cells, pos = [], [0, 0]
                    for mo in months:
                        m = (A["k"] == kk) & (A["side"] == sd) & (A["month"] == mo) & cut(A, nm)
                        c = []
                        for ci, l in enumerate((2, 3)):
                            sm_ = net_of(A, l)[1][m].sum() / 100
                            pos[ci] += int(m.any() and sm_ > 0)
                            c.append(f"{sm_:+.1f}")
                        cells.append(f"{c[0]} / {c[1]} ({int(m.sum())})")
                    W(f"| {an} · range {lab} · k {kk:g} · {SN[sd]} | " + " | ".join(cells) + f" | {pos[0]} / {pos[1]} of {len(months)} |\n")

    W("\n## 4. Concentration of the in-state sum (range >= 10 % and >= 30 %), L 4 ms, un-picked set; shares only where the sum is > 0\n\n"
      "| cut | fills | sum, % of one limit | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | net / fill without the top 10 fills | worst fill | coin-days with a fill |\n|" + "---|" * 10 + "\n")
    for nm, lab in (("in-state", ">= 10 %"), (">= 30", ">= 30 %")):
        for kk in KS:
            for sd in (1, -1):
                m = (U["k"] == kk) & (U["side"] == sd) & cut(U, nm)
                if not m.any():
                    W(f"| range {lab} · k {kk:g} · {SN[sd]} | 0 |" + " |" * 8 + "\n")
                    continue
                net = net_of(U, 2)[1]
                tot = net[m].sum()
                cdsum = pd.Series(net[m]).groupby(U["cd"][m]).sum().sort_values(ascending=False)
                mosum = pd.Series(net[m]).groupby(U["month"][m]).sum()
                top10 = np.sort(net[m])[::-1][:10].sum()
                sh = (f"{mosum.max() / tot:.0%}", f"{cdsum.head(5).sum() / tot:.0%}", f"{top10 / tot:.0%}") if tot > 0 else ("n/a", "n/a", "n/a")
                top5 = set(cdsum.head(5).index)
                keep = m & ~np.isin(U["cd"], list(top5))
                keep10 = np.sort(net[m])[:-10] if m.sum() > 10 else np.array([])
                W(f"| range {lab} · k {kk:g} · {SN[sd]} | {int(m.sum())} | {tot / 100:+.1f} | {sh[0]} | {sh[1]} | {sh[2]} | "
                  f"{(net[keep].mean() / 100 if keep.any() else float('nan')):+.3f} % | {(keep10.mean() / 100 if len(keep10) else float('nan')):+.3f} % | {net[m].min() / 100:+.1f} % | {len(cdsum)} |\n")
    W("\n### 4b. The best and the worst 5 coin-days of each cut by name (the turbo-critic's FIX: the table above prints shares, not names); twin = the time-shift twin's sum on the same fills\n\n")
    net4 = net_of(U, 2)[1]
    nt4 = twin_net(U["T"], U["side"], net_of(U, 2)[3], 2)
    for nm, lab in (("in-state", ">= 10 %"), (">= 30", ">= 30 %")):
        for kk in KS:
            for sd in (1, -1):
                W(names_block(f"range {lab} · k {kk:g} · {SN[sd]}", (U["k"] == kk) & (U["side"] == sd) & cut(U, nm), U["cd"], net4, nt4, meta))

    W("\n## 5. Money at a size, L 4 ms (модель: no queue, no impact, capacity = the notional printed in the sweep). Line A: size = min(X, capA), the exit always completes; line B: size = min(X, capA, capX) for wins, losses in full. "
      "$ per fill at a limit of X $; per 1 000 $ of the limit = $ per fill × 1 000 / X (equal at X = 1 000). Months > 0 on line B at 1 000 $ in the last column.\n\n"
      "| cut | fills | tiny size: % per fill | tiny size: $ per 1 000 $ | A at 500 $ | A at 1 000 $ | B at 500 $ | B at 1 000 $ | B at 1 000 $, months > 0 | A at 1 000 $, months > 0 |\n|" + "---|" * 10 + "\n")
    for A, an in ((U, "un-picked"), (P, "day-picked")):
        gross, net, cls, D = net_of(A, 2)
        cxl = np.where(cls == 1, np.nan_to_num(A["E"][:, 12 + 6 * 2 + 5], nan=0.0), 1e18)

        def line(X, kind):
            sa = np.minimum(X, A["E"][:, 8])
            return net * (sa if kind == "A" else np.minimum(sa, cxl)) / 1e4
        for nm, lab in (("in-state", ">= 10 %"), (">= 30", ">= 30 %"), ("1", "3-10 %")):
            for kk in KS:
                for sd in (1, -1):
                    m = (A["k"] == kk) & (A["side"] == sd) & cut(A, nm)
                    if not m.any():
                        continue
                    a5, a1, b5, b1 = line(500, "A"), line(1000, "A"), line(500, "B"), line(1000, "B")
                    W(f"| {an} · range {lab} · k {kk:g} · {SN[sd]} | {int(m.sum())} | {net[m].mean() / 100:+.3f} % | {net[m].mean() / 10:+.2f} $ | {a5[m].mean():+.2f} $ | {a1[m].mean():+.2f} $ | {b5[m].mean():+.2f} $ | {b1[m].mean():+.2f} $ | "
                      f"{months_pos(A, m, b1)} of {len(months)} | {months_pos(A, m, a1)} of {len(months)} |\n")

    W("\n## 6. The time-shift twin by state (the same fills replayed 3 600 s away, same distance and exits; the shift leaves the state, so it is the exit machinery's null, not an in-state twin), L 4 ms\n\n"
      "| cut | fills | with a twin | real net / fill | twin net / fill | real − twin |\n|---|---|---|---|---|---|\n")
    for A, an in ((U, "un-picked"), (P, "day-picked")):
        gross, net, cls, D = net_of(A, 2)
        Tt = A["T"]
        for kk in KS:
            for sd in (1, -1):
                for nm, lab in (("in-state", ">= 10 %"), ("2", "10-30 %"), (">= 30", ">= 30 %"), ("1", "3-10 %"), ("0", "< 3 %")):
                    m0 = (A["k"] == kk) & (A["side"] == sd) & cut(A, nm)
                    m = m0 & ~np.isnan(Tt[:, 0])
                    if not m.any():
                        continue
                    tc, txp, ttk, ent = Tt[m, 2 + 4 * 2], Tt[m, 3 + 4 * 2], Tt[m, 5 + 4 * 2], Tt[m, 0]
                    gt = np.where(tc == 1, D[m], A["side"][m] * (txp - ent) / ent * 1e4)
                    nt = gt - np.where(tc == 1, MK + np.where(ttk == 1, TK, MK), MK + TK)
                    W(f"| {an} · range {lab} · k {kk:g} · {SN[sd]} | {int(m0.sum())} | {int(m.sum())} | {net[m].mean() / 100:+.3f} % | {nt.mean() / 100:+.3f} % | {(net[m].mean() - nt.mean()) / 100:+.3f} % |\n")

    W("\n## 7. The state known IN ADVANCE: the same in-state fills by the trailing 60-min range 60 s / 600 s BEFORE the fill's bin (the tag without the fall that fills us), L 4 ms. "
      "Rows: tag at the fill >= 10 % AND the lagged tag >= 10 % (the state was already there) · tag at the fill >= 10 % with the lagged tag < 10 % (the fall made the state) · lagged tag >= 10 % whatever the tag at the fill\n\n" + VH)
    for A, an, XX in ((U, "un-picked", X), ):
        for lag, ci in ((60, 4), (600, 5)):
            lt = XX[:, ci]
            for kk in KS:
                for sd in (1, -1):
                    base = (A["k"] == kk) & (A["side"] == sd)
                    W(vrow(f"{an} · lag {lag} s ≥ 10 % and tag ≥ 10 % · k {kk:g} · {SN[sd]}", A, base & (A["rng"] >= 10) & (lt >= 10), 2))
                    W(vrow(f"{an} · lag {lag} s < 10 % or n/a, tag ≥ 10 % · k {kk:g} · {SN[sd]}", A, base & (A["rng"] >= 10) & ~(lt >= 10), 2))
                    W(vrow(f"{an} · lag {lag} s ≥ 10 % (any tag at the fill) · k {kk:g} · {SN[sd]}", A, base & (lt >= 10), 2))

    W(f"\n## 8. The continuation (reverse) on the same fills: taker entry WITH the move at the first print later than fill + {REV_L} ms, taker exit at the first print through the centre or at the first print later than 600 s; taker fee {TK:g} bps a side both ways. "
      "Mirror model = minus the limit's gross on the same entered fills minus 2 taker fees (entry at the level price, exit at the centre price).\n\n"
      "| cut | limit fills | no trade (already through the centre at the entry print) | entered | centre exit n × net | time-out n × net | open at day end | net / fill (measured) | $ per 1 000 $ | worst | months > 0 | mirror model net / fill |\n|" + "---|" * 12 + "\n")
    cls_r, pe, px = X[:, 0], X[:, 1], X[:, 2]
    s_ = U["side"]
    gross_l = net_of(U, 2)[0]
    rev_net = (-s_ * (px - pe) / pe * 1e4) - 2 * TK
    mirror = -gross_l - 2 * TK
    for nm, lab in (("in-state", ">= 10 %"), (">= 30", ">= 30 %"), ("2", "10-30 %"), ("1", "3-10 %"), ("0", "< 3 %")):
        for kk in KS:
            for sd in (1, -1):
                m0 = (U["k"] == kk) & (U["side"] == sd) & cut(U, nm)
                m = m0 & (cls_r > 0)
                if not m0.any():
                    continue

                def pt(x):
                    return f"{int(x.sum())} × {rev_net[x].mean() / 100:+.2f} %" if x.any() else "0"
                W(f"| range {lab} · k {kk:g} · {SN[sd]} (continuation = {SN[-sd]} with the move) | {int(m0.sum())} | {int((m0 & (cls_r < 0)).sum())} | {int(m.sum())} | {pt(m & (cls_r == 1))} | {pt(m & (cls_r == 3))} | {int((m & (cls_r == 4)).sum())} | "
                  f"{(rev_net[m].mean() / 100 if m.any() else float('nan')):+.3f} % | {(rev_net[m].mean() / 10 if m.any() else float('nan')):+.2f} $ | {(rev_net[m].min() / 100 if m.any() else float('nan')):+.1f} % | {months_pos(U, m, rev_net)} of {len(months)} | "
                  f"{(mirror[m].mean() / 100 if m.any() else float('nan')):+.3f} % |\n")

    W("\n## 9. Fills per in-state coin-hour (tape hours with range >= 10 %), un-picked against day-picked; the in-state hours of each set\n\n| set | coin-days | in-state hours | in-state hours a coin-day | k 4 buy fills / hour | k 8 buy | k 16 buy | k 4 sell | k 8 sell | k 16 sell |\n|---|---|---|---|---|---|---|---|---|---|\n")
    for A, an, hh, n_ in ((U, "un-picked", h10, nd), (P, "day-picked", h10p, len(metap) - sum(m["grp"] == "new" for m in metap))):
        W(f"| {an} | {n_} | {hh:.1f} | {hh / max(n_, 1):.2f} | " + " | ".join(f"{((A['k'] == kk) & (A['side'] == sd) & (A['rng'] >= 10)).sum() / max(hh, 1e-9):.2f}" for sd in (1, -1) for kk in KS) + " |\n")
    W("\n## 10. Noise: 90 % bootstrap interval over the drawn coin-days (2 000 resamples of the 1 000 coin-days, ratio of sums: net per fill), un-picked set, in-state cuts, L 4 ms; "
      "line A / B at 1 000 $ per fill. A coin-day with no fill in the cut stays in the resample.\n\n"
      "| cut | fills | coin-days with a fill | net / fill (% of the limit) [90 %] | A at 1 000 $ per fill [90 %] | B at 1 000 $ per fill [90 %] |\n|---|---|---|---|---|---|\n")
    gross, net, cls, D = net_of(U, 2)
    cxl = np.where(cls == 1, np.nan_to_num(U["E"][:, 12 + 6 * 2 + 5], nan=0.0), 1e18)
    sa = np.minimum(1000.0, U["E"][:, 8])
    A1, B1 = net * sa / 1e4, net * np.minimum(sa, cxl) / 1e4
    for nm, lab in (("in-state", ">= 10 %"), (">= 30", ">= 30 %")):
        for kk in KS:
            for sd in (1, -1):
                m = (U["k"] == kk) & (U["side"] == sd) & cut(U, nm)
                if not m.any():
                    continue
                cells = []
                for val, sc, fmt in ((net, 100.0, "{:+.3f} %"), (A1, 1.0, "{:+.2f} $"), (B1, 1.0, "{:+.2f} $")):
                    lo, hi = boot(U, m, val, nd)
                    cells.append(f"{fmt.format(val[m].mean() / sc)} [{fmt.format(lo / sc)}, {fmt.format(hi / sc)}]")
                W(f"| range {lab} · k {kk:g} · {SN[sd]} | {int(m.sum())} | {len(set(U['cd'][m]))} | " + " | ".join(cells) + " |\n")
    # reading rule of the critic's R3, written before the run, decided by code: cell = 8 d buy under, range >= 10 % at the fill, un-picked set, L 4 ms
    c8 = (U["k"] == 8) & (U["side"] == 1) & cut(U, "in-state")
    c8s = (U["k"] == 8) & (U["side"] == 1) & cut(U, ">= 30")
    a1000, b1000, b500 = line_ab(U, 1000.0, "A"), line_ab(U, 1000.0, "B"), line_ab(U, 500.0, "B")
    tiny = net[c8].mean() / 100
    b1, mb = b1000[c8].mean(), months_pos(U, c8, b1000)
    cond = dict(tiny_plus=tiny > 0, b1000_plus=b1 > 0, months_b1000_ge4=mb >= 4)
    small_obj = (a1000[c8].mean() > 0) or (b500[c8].mean() > 0) or (c8s.any() and b1000[c8s].mean() > 0)
    if cond["tiny_plus"] and cond["b1000_plus"] and cond["months_b1000_ge4"]:
        branch = "1 — the state is the selector of the pre-registration (the in-state twin must still be above: not counted here)"
    elif not cond["tiny_plus"]:
        branch = "3 — plus of the day pick, not of the state"
    elif small_obj:
        branch = "2 — the pre-registration of the smaller object (deep levels, >= 30 %, 500 $ a limit); provisional: the in-state twin is not counted and could only move 2 -> 3"
    else:
        branch = "3 — plus of the day pick, not of the state"
    W("\n## 11. The reading rule of the record's R3 (written before the run), decided by code; cell = 8 d buy under, range >= 10 % at the fill, un-picked set, L 4 ms\n\n"
      f"- net per fill, tiny size: {tiny:+.3f} % ({cond['tiny_plus']}); line B at 1 000 $ per fill: {b1:+.2f} $ ({cond['b1000_plus']}); months > 0 on line B at 1 000 $: {mb} of {len(months)} ({cond['months_b1000_ge4']}, needs >= 4)\n"
      f"- other lines of the same cell: A at 1 000 $ {a1000[c8].mean():+.2f} $, B at 500 $ {b500[c8].mean():+.2f} $; the >= 30 % cut, B at 1 000 $ {(b1000[c8s].mean() if c8s.any() else float('nan')):+.2f} $ ({int(c8s.sum())} fills)\n"
      f"- real − time-shift twin: see section 6 (the in-state twin of R3 is not counted)\n- branch by the rule: {branch}\n")
    f.close()
    print(open(os.path.join(out, f"unpicked-mk{MK:g}-tk{TK:g}.md")).read()[:3000])


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "draw":
        draw(a[2], int(a[3]) if len(a) > 3 else 1000, int(a[4]) if len(a) > 4 else 1127)
    elif a[1] == "run":
        run(a[2], int(a[3]), int(a[4]), float(a[5]))
    elif a[1] == "recon":
        recon(a[2], a[3], int(a[4]) if len(a) > 4 else 3, int(a[5]) if len(a) > 5 else 40)
    else:
        agg(a[2], a[3])
