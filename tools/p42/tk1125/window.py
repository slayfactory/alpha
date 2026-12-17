#!/usr/bin/env python3
"""TK-1125 window 14.11 - 13.12.2026: the driver and the report of the registered protocol (Chronicle section «The window 14.11 – 13.12.2026», `kb/task/TK-1125/prereg-window-2026-12-17.md`).

Written and tested on SEEN data (<= 2026-11-13) before the registration; no day of the window was opened by it. The fill / exit machine is NOT here: it is `pass5.py run` with `wick_armed.py` (`rearm = 2`, one position
per rung at L 4 ms, the stacked `rearm = 0` machine beside), both unchanged since commit 6c8f63cc5 / f3881b3d0. This file only
  draw   lists the coin-days (every coin-day of the store in [first, last]: a coin with >= 60 day files, a file >= 20 000 bytes = the rule of `pass4.coin_days`, no pick, no draw; the seeded shuffle only balances the shards);
  run    calls `pass5.run` with its date assert (CUT) moved from 2026-11-13 to the last date of the list;
  agg    the report of section 7 / 10 / 11 of the protocol on the stored events of one or more run directories, cumulative up to a read date (30 / 60 / 90 dates):
         the deciding row D1 (buy under, level >= 4 % from the centre, any state, one position per rung) under at most 25 positions open at once, line B at a 500 $ limit, 90 % intervals over the coin-days and
         over the calendar dates of the read, the outcome label by the rule of section 11, and every row beside (no cap, 10, the described cuts, line A and sizes, latency 2 / 230 ms, fees 2 / 5.5, sell over,
         the continuation, the twin) and the described lists of section 7. The cap = `critic_pass5.cap_admit` (first come in time, knowledge and cancel 2 L late).

  srv: PYTHONPATH=<code dir> nice -n 19 /data/tk592/venv/bin/python window.py draw <out> [first last [n sample, for a test on seen days]]
       ... window.py run <out> <shard> <nshards> <deadline s>
       ... window.py agg <out>[,<out2>...] <last date of the read> [<report dir>] [grp,grp   a test filter on the coin-day groups of a pass-5 directory]
"""
import hashlib
import json
import os
import random
import sys
import time
from datetime import date as _date

import numpy as np
import pandas as pd

import critic_pass5 as cr
import pass4 as p4
import pass5 as p5
import unpicked as up
import wick_armed as wa
import wick_sample as ws

FIRST, LAST = "2026-11-14", "2026-12-13"
SEED = 1130
SEED_ID = 1131
MIN_BYTES = 20_000
CAPK = 25
LIDX = 2
DMIN = p5.DMIN
DAY = 86_400_000.0
CAPITAL = CAPK * 500
N_ID = 48


# ---------------------------------------------------------------- the driver
def draw(out, first=FIRST, last=LAST, n=None):
    ws.FIRST_DAY, ws.LAST_DAY = first, last
    rows = sorted((s, d, r, z, "w") for s, d, r, z in ws.day_rows() if z >= MIN_BYTES)
    rnd = random.Random(SEED)
    rnd.shuffle(rows)
    if n:
        rows = rows[:int(n)]
    facts = dict(first=first, last=last, coin_days=len(rows), coins=len({r[0] for r in rows}), dates=len({r[1] for r in rows}),
                 rule="ws.day_rows (a coin with >= 60 day files) and a file >= 20 000 bytes (the rule of pass4.coin_days); no pick, no draw; the seeded shuffle only balances the shards", sample=n)
    os.makedirs(out, exist_ok=True)
    json.dump(dict(seed=SEED, facts=facts, rows=rows), open(os.path.join(out, "draw.json"), "w"))
    print(json.dumps(facts))


def run(out, shard, nsh, deadline):
    dr = json.load(open(os.path.join(out, "draw.json")))
    p5.CUT = max(r[1] for r in dr["rows"])           # pass5.run asserts date <= CUT; the list is the whole of this run, its last date is the limit
    p5.run(out, shard, nsh, deadline)


# ---------------------------------------------------------------- loading
def load_many(outs):
    """The events of several run directories as one set: coin-day indices shifted by the coin-days before them."""
    acc = {k: [] for k in ("E", "T", "X", "E0", "R0")}
    meta, planned, wall = [], 0, 0.0
    for o in outs:
        N, m, pl, w = p5.load5(o)
        for k_ in acc:
            a = N[k_].copy()
            if k_ in ("E", "E0") and len(a):
                a[:, wa.NCOL] += len(meta)
            acc[k_].append(a)
        meta += m
        planned += pl
        wall += w
    return {k_: np.concatenate(v) for k_, v in acc.items()}, meta, planned, wall


def lf_md5(path):
    return hashlib.md5(open(path, "rb").read().replace(b"\r\n", b"\n")).hexdigest()


def outcome_label(point, lo_cd, lo_dt, n_dates):
    """Section 11 of the protocol: 1 point > 0 and both lower ends > 0; 2 point > 0 and an interval covers zero; 3 point <= 0 (at the 90-date read the label of section 4)."""
    k = 1 if (point > 0 and lo_cd > 0 and lo_dt > 0) else (2 if point > 0 else 3)
    txt = {1: "plus on unseen days at 500 $ a limit and 25 positions at once",
           2: f"not distinguishable in {n_dates} dates (6 of 12 seen months read so)",
           3: ("the plus of the 12 seen months is not in the 90 new days at this definition and size" if n_dates >= 90
               else "a month at or below zero (2 of 12 seen months, 42 of 279 seen 30-day windows)")}[k]
    return k, txt


# ---------------------------------------------------------------- the report
def agg(outs, read_last, rep_dir=None, grp_filter=None):
    N, meta, planned, wall = load_many(outs)
    nd = len(meta)
    date_cd = np.array([m["date"] for m in meta])
    sym_cd = np.array([m["sym"] for m in meta])
    inw = date_cd <= read_last
    if grp_filter:
        inw &= np.isin(np.array([m["grp"] for m in meta]), grp_filter)
    E, T, X, E0, R0 = N["E"], N["T"], N["X"], N["E0"], N["R0"]
    k1 = inw[E[:, wa.NCOL].astype(int)]
    E, T, X = E[k1], T[k1], X[k1]
    k0 = inw[E0[:, wa.NCOL].astype(int)]
    E0, R0 = E0[k0], R0[k0]
    cd = E[:, wa.NCOL].astype(int)
    cd0 = E0[:, wa.NCOL].astype(int)
    gcd = np.flatnonzero(inw)
    ng = len(gcd)
    pos = np.full(nd, -1)
    pos[gcd] = np.arange(ng)
    dates = sorted(set(date_cd[gcd].tolist()))
    nds = len(dates)
    dn_cd = np.searchsorted(np.array(dates), date_cd)
    wk_of = np.array(["%d-W%02d" % _date.fromisoformat(d).isocalendar()[:2] for d in dates])
    weeks = sorted(set(wk_of.tolist()))
    MK, TK = wa.MK, wa.TK
    side, k, ti = E[:, 0], E[:, 1], E[:, 2]
    OUT = {li: wa.outcome(E, li) for li in (1, 2, 3)}
    netb, cls, D = OUT[2][1], OUT[2][2], OUT[2][3]
    net = netb / 100.0
    NETL = {1: OUT[1][1] / 100.0, 2: net, 3: OUT[3][1] / 100.0}
    netf = wa.outcome(E, LIDX, 2.0, 5.5)[1] / 100.0
    ntD = up.twin_net(X[:, p5.XD:p5.XD + p5.TWC], side, D, LIDX)
    ntT = up.twin_net(T, side, D, LIDX)
    twin = ntD / 100.0
    lag60 = X[:, 4]
    LINE = {(kind, x): up.line_ab(dict(E=E), float(x), kind) for kind in "AB" for x in (100, 500, 1000)}
    B5 = LINE[("B", 500)]
    xt = {li: np.where((OUT[li][2] == 1) | (OUT[li][2] == 3), ti + np.nan_to_num(E[:, 12 + 6 * li + 2], nan=wa.TIMEOUT), ti - ti % DAY + DAY) for li in (1, 2, 3)}
    D1 = (side == 1) & (D >= DMIN)
    SELL = (side == -1) & (D >= DMIN)
    ar = np.arange(len(E))
    rungkey = cd.astype(np.int64) * 10 + (k == 8) * 1 + (k == 16) * 2 + (side < 0) * 5
    idx_D1 = np.flatnonzero(D1)
    FR = np.isin(ar, p5.first_of(idx_D1, rungkey, ti))
    FC = np.isin(ar, p5.first_of(idx_D1, cd, ti))
    sym_i = np.unique(sym_cd, return_inverse=True)[1]

    def admit(mask, li, K):
        r = np.flatnonzero(mask)
        r = r[np.argsort(ti[r], kind="stable")]
        if not len(r) or K >= 10 ** 9:
            return r
        return r[cr.cap_admit(ti[r], xt[li][r], K, 2.0 * float(wa.LATS[li]))]

    def iv(r, vs, unit):
        c = pos[cd[r]] if unit == "cd" else dn_cd[cd[r]]
        nu = ng if unit == "cd" else nds
        cnt = np.bincount(c, minlength=nu).astype(float)
        vals = [np.bincount(c, weights=v[r], minlength=nu) for v in vs]
        return [(x[0], x[1]) for x in p4.boot_cl(vals, cnt, seed=11 if unit == "cd" else 12)]

    def fm(pt, ci, unit="", p=3):
        return f"{pt:+.{p}f}{unit} [{ci[0]:+.{p}f}, {ci[1]:+.{p}f}]"

    def mean_or_nan(a):
        return float(a.mean()) if len(a) else float("nan")

    f = open(os.path.join(rep_dir or outs[0], f"window-read{nds}dates-mk{MK:g}-tk{TK:g}.md"), "w")
    W = f.write
    tag = f" (test filter on the coin-day groups {grp_filter})" if grp_filter else ""
    done_cd = [m for i, m in enumerate(meta) if inw[i]]
    W(f"# TK-1125 window: buy limits resting >= 4 % under the 30-s centre, one position per rung, at most {CAPK} positions open at once (measured; read {nds} dates {dates[0]} … {dates[-1]}{tag}; fees maker {MK:g} / taker {TK:g} bps a side)\n\n"
      f"Protocol: Chronicle section «The window 14.11 – 13.12.2026» (`kb/task/TK-1125/prereg-window-2026-12-17.md`), read rule section 11. Run directories {', '.join(outs)}: done {len(meta)} of {planned} coin-days, wall {wall:.0f} s "
      f"(sum over the directories), coin-days of the read {ng} on {nds} dates ({len({m['sym'] for m in done_cd})} coins), one-position fills {len(E)}, stacked-line fills {len(E0)}, coin-days at the per-call event cap "
      f"{sum(m['capped'] > 0 for m in done_cd)}. Code (md5 of the LF form): " + ", ".join(f"{os.path.basename(p_)} {lf_md5(p_)}" for p_ in (p5.__file__, wa.__file__, ws.__file__, p4.__file__, up.__file__, cr.__file__, __file__)) + ". "
      "Money: % of the notional of one limit, L 4 ms; line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional, Binance tape). "
      "Intervals: 90 % percentile bootstrap, 4 000 resamples, ratio of sums, the unit named: coin-day = every coin-day of the read (fills or not), date = every calendar date of the read. "
      "The cap: the fills of the row in time order, a fill at t is taken when fewer than K taken positions satisfy fill + 2 L <= t < exit print + 2 L (`critic_pass5.cap_admit`); every row beside is capped on its own fills.\n\n")

    # ---- 0. reconciliation
    W("## 0. Reconciliation before any number\n\n")
    ids = set(cd0[~np.isnan(R0[:, 0])].tolist())
    has = sorted(set(cd.tolist()) | set(cd0.tolist()))
    free = [c for c in has if c not in ids]
    o1, o0 = np.argsort(cd, kind="stable"), np.argsort(cd0, kind="stable")
    c1 = np.searchsorted(cd[o1], np.arange(nd + 1))
    c0 = np.searchsorted(cd0[o0], np.arange(nd + 1))

    def same_day(c):
        a, b = E[o1[c1[c]:c1[c + 1]]][:, :wa.NCOL], E0[o0[c0[c]:c0[c + 1]]][:, :wa.NCOL]
        return a.shape == b.shape and np.array_equal(a, b, equal_nan=True)
    rid = random.Random(SEED_ID)
    sample = sorted(rid.sample(free, min(N_ID, len(free))))
    ok_s = sum(same_day(c) for c in sample)
    ok_a = sum(same_day(c) for c in free)
    W(f"- Identity check: the one-position events (`rearm = 2`) equal the stacked events (`rearm = 0`, all {wa.NCOL} event columns) on {ok_s} of {len(sample)} seeded coin-days (seed {SEED_ID}) with fills and no stacked fill; "
      f"on all {len(free)} such coin-days of the read: {ok_a}; not equal: {[(meta[c]['sym'], meta[c]['date']) for c in free if not same_day(c)][:5]}.\n")
    anc = p5.stack_anchor_ti(E, cd)
    W(f"- Stacked fills (the same rung's earlier position still open at L 4 ms) among the {len(E)} one-position fills: {int((~np.isnan(anc)).sum())} (the property of the machine: 0). "
      f"Stacked-line fills that were refills of a busy rung: {int((~np.isnan(R0[:, 0])).sum())} of {len(E0)}.\n")
    k0_ = p5.fkey(cd0, E0[:, 0], E0[:, 1], E0[:, 2])
    k1_ = p5.fkey(cd, side, k, ti)
    W(f"- Fills of the one-position line that the stacked list did not hold: {int((~np.isin(k1_, k0_)).sum())} of {len(E)}; planned coin-days not in the events (skipped by `prep_day` — no tape or too short — or cut by the deadline): {planned - len(meta)} (the run logs list them).\n\n")

    # ---- 1. the deciding row
    r25 = admit(D1, LIDX, CAPK)
    rall = admit(D1, LIDX, 10 ** 9)
    r10 = admit(D1, LIDX, 10)
    W(f"## 1. The deciding row: D1 under at most {CAPK} positions open at once, line B at a 500 $ limit\n\n")
    n25 = len(r25)
    if n25:
        cc, dd_ = iv(r25, [net, B5], "cd"), iv(r25, [net, B5], "dt")
        pt = float(B5[r25].mean())
        k_out, txt = outcome_label(pt, cc[1][0], dd_[1][0], nds)
        W(f"**Net $ a fill on line B at 500 $: {fm(pt, cc[1], ' $', 2)} over coin-days, [{dd_[1][0]:+.2f}, {dd_[1][1]:+.2f}] over dates ({n25} fills). Outcome {k_out} by the rule of section 11: «{txt}».**\n\n")
    else:
        pt, k_out, txt = float("nan"), 3, "no fills"
        W("**No D1 fill under the cap in this read.**\n\n")
    tw = r25[~np.isnan(twin[r25])]
    real_twin = float(np.nanmean(net[tw] - twin[tw])) if len(tw) else float("nan")
    W(f"- Same-depth twin beside: real − twin {real_twin:+.3f} % a fill over {len(tw)} fills with a twin (twin alone {mean_or_nan(twin[tw]):+.3f} %). "
      + ("Label beside the outcome: **plus, not distinguishable from the day's move** (real − twin <= 0).\n" if (len(tw) and real_twin <= 0) else "Real above the twin: no label beside.\n"))
    if n25:
        wm, big = cls[r25] == 1, (cls[r25] != 1) & (netb[r25] <= -D[r25])
        sm = (cls[r25] != 1) & ~big

        def part(x):
            return f"{int(x.sum())} × {netb[r25][x].mean() / 100:+.2f} %" if x.any() else "0"
        tot, bsum = net[r25].sum(), B5[r25].sum()
        W(f"- Fills {n25}; coin-days with a fill {len(set(cd[r25].tolist()))} of {ng}; dates with a fill {len(set(dn_cd[cd[r25]].tolist()))} of {nds}. Net % of one limit a fill {fm(net[r25].mean(), cc[0], ' %')} over coin-days, "
          f"[{dd_[0][0]:+.3f}, {dd_[0][1]:+.3f}] over dates.\n"
          f"- Wins {part(wm)}; small losses (time-out or day end, loss < the distance) {part(sm)}; big losses (net <= −distance) {part(big)}; worst fill {net[r25].min():+.1f} %.\n"
          f"- Sum {tot:+.1f} % of one limit; line B at 500 $ sum {bsum:+,.0f} $ = {bsum / CAPITAL:+.1%} of {CAPITAL:,} $ (модель: capacity = printed notional, no queue).\n")
        # money at sizes
        W("\n| size | A per fill [coin-days] | A sum | B per fill [coin-days] | B sum |\n|---|---|---|---|---|\n")
        for x in (100, 500, 1000):
            ia = iv(r25, [LINE[("A", x)]], "cd")[0]
            ib = iv(r25, [LINE[("B", x)]], "cd")[0]
            W(f"| {x} $ | {fm(LINE[('A', x)][r25].mean(), ia, ' $', 2)} | {LINE[('A', x)][r25].sum():+,.0f} $ | {fm(LINE[('B', x)][r25].mean(), ib, ' $', 2)} | {LINE[('B', x)][r25].sum():+,.0f} $ |\n")
        # concentration
        cs = pd.Series(net[r25]).groupby(cd[r25]).sum().sort_values(ascending=False)
        ds = pd.Series(net[r25]).groupby(dn_cd[cd[r25]]).sum().sort_values(ascending=False)
        top10 = np.sort(net[r25])[::-1][:10].sum()
        sh = (lambda x: f"{x / tot:.0%}") if tot > 0 else (lambda x: "n/a")
        bd = pd.Series(B5[r25]).groupby(dn_cd[cd[r25]]).sum()
        W(f"\n- Concentration (share of the sum in %): best coin-day {sh(cs.max())}, best date {sh(ds.max())} (its share of line B {bd.max() / bd.sum():.0%})" if bd.sum() > 0 else
          f"\n- Concentration (share of the sum in %): best coin-day {sh(cs.max())}, best date {sh(ds.max())} (line B sum not above zero)")
        W(f", best 5 coin-days {sh(cs.head(5).sum())}, top-10 fills {sh(top10)}; without the best 5 coin-days {net[r25][~np.isin(cd[r25], cs.head(5).index)].mean():+.3f} % a fill.\n")
        W(up.names_block("D1 under the cap", np.isin(ar, r25), cd, netb, ntT, meta))
        dsum = pd.Series(net[r25]).groupby(dn_cd[cd[r25]]).sum()
        dtw = pd.Series(np.nan_to_num(twin[r25])).groupby(dn_cd[cd[r25]]).sum()
        dcn = pd.Series(np.ones(n25)).groupby(dn_cd[cd[r25]]).sum()
        dbs = pd.Series(B5[r25]).groupby(dn_cd[cd[r25]]).sum()
        o = dsum.sort_values(ascending=False)
        W("  - best 5 dates with their same-depth twins: " + "; ".join(f"{dates[j]} {v:+.1f} % ({int(dcn[j])} fills, B {dbs[j]:+.0f} $, twin {dtw[j]:+.1f} %)" for j, v in o.head(5).items()) + "\n")
        W("  - worst 5 dates with their twins: " + "; ".join(f"{dates[j]} {v:+.1f} % ({int(dcn[j])} fills, B {dbs[j]:+.0f} $, twin {dtw[j]:+.1f} %)" for j, v in o.tail(5).items()) + "\n")
        wf = int(np.argmin(net[r25]))
        W(f"- Worst fill: {meta[cd[r25][wf]]['sym']} {meta[cd[r25][wf]]['date']} {net[r25][wf]:+.1f} % of the limit (B {B5[r25][wf]:+.1f} $).\n")
        # by week and by date; draw-down
        W("\n| week | dates | fills | net sum, % | net / fill | B at 500 $ sum | B / fill |\n|---|---|---|---|---|---|---|\n")
        wkr = wk_of[dn_cd[cd[r25]]]
        for w_ in weeks:
            mm = wkr == w_
            nw = int(mm.sum())
            W(f"| {w_} | {int((wk_of == w_).sum())} | {nw} | {net[r25][mm].sum():+.1f} | " + (f"{net[r25][mm].mean():+.3f} %" if nw else "n/a") + f" | {B5[r25][mm].sum():+,.0f} $ | " + (f"{B5[r25][mm].mean():+.2f} $" if nw else "n/a") + " |\n")
        day = np.bincount(dn_cd[cd[r25]], weights=B5[r25], minlength=nds)
        cum = np.cumsum(day)
        dd0 = cum - np.maximum.accumulate(np.r_[0.0, cum])[1:]
        under = longest = 0
        for v in dd0:
            under = under + 1 if v < 0 else 0
            longest = max(longest, under)
        W(f"\n- Line B at 500 $ by date: sum {cum[-1]:+,.0f} $, dates above / below zero {int((day > 0).sum())} / {int((day < 0).sum())} (of {nds}), largest draw-down {dd0.min():+,.0f} $ (ends {dates[int(np.argmin(dd0))]}), "
          f"longest run below the earlier high {longest} dates, worst date {dates[int(np.argmin(day))]} {day.min():+,.0f} $, best date {dates[int(np.argmax(day))]} {day.max():+,.0f} $.\n")
        W("\n| date | fills | net sum, % | B at 500 $ sum | coins |\n|---|---|---|---|---|\n")
        for j in range(nds):
            mm = dn_cd[cd[r25]] == j
            W(f"| {dates[j]} | {int(mm.sum())} | {net[r25][mm].sum():+.1f} | {B5[r25][mm].sum():+,.0f} $ | {len(set(sym_i[cd[r25]][mm].tolist()))} |\n")
        # coins at once, uncapped peak
        W("\n| coins filled in the same 10 minutes (capped row) | buckets | fills | net / fill | B at 500 $ sum |\n|---|---|---|---|---|\n")

        def bucket_table(r, label):
            bk = (ti[r] // 600_000).astype(np.int64)
            ub, inv = np.unique(bk, return_inverse=True)
            pair = np.unique(np.stack([inv, sym_i[cd[r]]], 1), axis=0)
            nco = np.bincount(pair[:, 0], minlength=len(ub))[inv]
            for nm, mm in (("1", nco == 1), ("2 – 4", (nco >= 2) & (nco <= 4)), ("5 – 9", (nco >= 5) & (nco <= 9)), (">= 10", nco >= 10)):
                if mm.any():
                    W(f"| {nm}{label} | {len(set(inv[mm].tolist()))} | {int(mm.sum())} | {net[r][mm].mean():+.3f} % | {B5[r][mm].sum():+,.0f} $ |\n")
            return nco
        bucket_table(r25, "")
        pk, tpk = p4.peak_open(ti[rall], (xt[LIDX] - ti)[rall]) if len(rall) else (0, float("nan"))
        W(f"\n- Largest number of positions open at once without the cap: {pk} = {pk * 500:,} $ at 500 $ ({str(np.datetime64(int(tpk), 'ms')).replace('T', ' ')[:19] if pk else 'n/a'}); with the cap: "
          f"{p4.peak_open(ti[r25], (xt[LIDX] - ti)[r25])[0]}.\n")
    # ---- 2. the rows beside
    W("\n## 2. Rows beside (described; the cap is applied to the row's own fills)\n\n")
    W("| row | cap | fills | coin-days / dates with a fill | net / fill [coin-days] | [dates] | B at 500 $ / fill [coin-days] | [dates] | B at 500 $ sum | peak open at once | real − same-depth twin |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
    ROWS = [("D1 (the deciding row)", D1, 2, CAPK, "B"), ("D1, no cap", D1, 2, 10 ** 9, "B"), ("D1, 10 positions", D1, 2, 10, "B"),
            ("D1 first fill per rung per coin-day", FR, 2, CAPK, "B"), ("D1 first fill of the coin-day", FC, 2, CAPK, "B"),
            ("D1, range 60 s before < 10 %", D1 & (lag60 < 10), 2, CAPK, "B"), ("D1, range 60 s before >= 10 %", D1 & (lag60 >= 10), 2, CAPK, "B"),
            ("D1 at L 2 ms (net only)", D1, 1, CAPK, "net"), ("D1 at L 230 ms (net only)", D1, 3, CAPK, "net"), ("D1 at fees 2 / 5.5 (net only)", D1, 2, CAPK, "netf"),
            ("sell over, level >= 4 % (the mirror)", SELL, 2, CAPK, "B")]
    for name, mask, li, K, kind in ROWS:
        r = r25 if (name.startswith("D1 (") ) else admit(mask, li, K)
        if not len(r):
            W(f"| {name} | {'none' if K >= 10 ** 9 else K} | 0 |" + " |" * 8 + "\n")
            continue
        base = {"B": net, "net": NETL[li], "netf": netf}[kind]
        a1, a2 = iv(r, [base, B5], "cd"), iv(r, [base, B5], "dt")
        mt = r[~np.isnan(twin[r])]
        rt = f"{np.nanmean(base[mt] - twin[mt]):+.3f} %" if len(mt) else "n/a"
        pk_ = p4.peak_open(ti[r], (xt[li] - ti)[r])[0]
        bcol = (f"{fm(B5[r].mean(), a1[1], ' $', 2)} | [{a2[1][0]:+.2f}, {a2[1][1]:+.2f}] | {B5[r].sum():+,.0f} $") if kind == "B" else "n/a | n/a | n/a"
        W(f"| {name} | {'none' if K >= 10 ** 9 else K} | {len(r)} | {len(set(cd[r].tolist()))} / {len(set(dn_cd[cd[r]].tolist()))} | {fm(base[r].mean(), a1[0], ' %')} | [{a2[0][0]:+.3f}, {a2[0][1]:+.3f}] | {bcol} | {pk_} | {rt} |\n")
    # uncapped above capped only through the mass moments
    if len(rall) and n25:
        bk = (ti[rall] // 600_000).astype(np.int64)
        ub, inv = np.unique(bk, return_inverse=True)
        pair = np.unique(np.stack([inv, sym_i[cd[rall]]], 1), axis=0)
        nco = np.bincount(pair[:, 0], minlength=len(ub))[inv]
        gap = B5[rall].sum() - B5[r25].sum()
        small = B5[rall][nco < 10].sum()
        thr = (gap > 0) and (small <= B5[r25].sum())
        W(f"\n- The uncapped row against the capped one: line B at 500 $ sum {B5[rall].sum():+,.0f} $ against {B5[r25].sum():+,.0f} $ (gap {gap:+,.0f} $); the uncapped fills outside the moments with >= 10 coins filled in the same 10 minutes sum {small:+,.0f} $ "
          f"({int((nco >= 10).sum())} of {len(rall)} fills are in such moments, {int(len(set(inv[nco >= 10].tolist())))} moments, their sum {B5[rall][nco >= 10].sum():+,.0f} $). "
          + (f"**The uncapped row is above the capped one only through moments with >= 10 coins filled at once; it needs {pk * 500:,} $ of capital at 500 $ a limit.**\n" if thr else "No: the uncapped row is not above the capped one only through such moments (or is not above it).\n"))
    # continuation
    if n25:
        cls_r, pe, px = X[:, 0], X[:, 1], X[:, 2]
        with np.errstate(invalid="ignore", divide="ignore"):
            rev_net = (-side * (px - pe) / pe * 1e4) - 2 * TK
        ent = r25[np.nan_to_num(cls_r[r25], nan=0) > 0]
        W(f"\n- The continuation with a taker entry on the {n25} capped D1 fills (taker entry WITH the move at the first print later than the fill + {up.REV_L} ms, taker exit at the first print through the centre or after 600 s, taker fee {TK:g} bps both ways): "
          f"entered {len(ent)}, no trade {int((np.nan_to_num(cls_r[r25], nan=0) < 0).sum())}, net {(rev_net[ent].mean() / 100 if len(ent) else float('nan')):+.3f} % an entered fill, "
          f"sum {(rev_net[ent].sum() / 100 if len(ent) else 0.0):+.1f} % of one limit, = {(rev_net[ent].sum() * 500 / 1e4 if len(ent) else 0.0):+,.0f} $ at 500 $ with no capacity cut (модель).\n")
    # ---- 3. the 'virtual' rows
    W("\n## 3. «Virtual» (described, no real order): the refill of a busy rung on the stacked machine (`rearm = 0`), reactions known before its print\n\n")
    _, net0, cls0, D0 = wa.outcome(E0, LIDX)
    stk0 = ~np.isnan(R0[:, 0])
    d0 = (E0[:, 0] == 1) & (D0 >= DMIN)
    sk = d0 & stk0
    b500_0 = up.line_ab(dict(E=E0), 500.0, "B")
    W(f"Stacked line, D fills (buy under, level >= 4 %): {int(d0.sum())}, net {(net0[d0].mean() / 100 if d0.any() else float('nan')):+.3f} % a fill; of them refills of a busy rung {int(sk.sum())} at "
      f"{(net0[sk].mean() / 100 if sk.any() else float('nan')):+.3f} % a fill (sum {net0[sk].sum() / 100:+.1f} % of one limit); free-rung fills {int((d0 & ~stk0).sum())} at {(net0[d0 & ~stk0].mean() / 100 if (d0 & ~stk0).any() else float('nan')):+.3f} %; "
      f"the one-position line on the same read: {len(idx_D1)} D1 fills at {net[idx_D1].mean() if len(idx_D1) else float('nan'):+.3f} %.\n\n"
      "| reaction | skipped refills | net / fill | sum, % of one limit | B at 500 $ per fill | dates |\n|---|---|---|---|---|---|\n")
    dtA, v500, v500a, peak, n1k, n1ka, wus, ret = (R0[:, 1 + c] for c in range(8))
    with np.errstate(invalid="ignore", divide="ignore"):
        rv, sp = v500 / v500a, n1k / n1ka
        decay = (dtA >= 500) & (v500 <= 0.25 * peak)
        flip = (n1k >= 5) & (wus >= 0.6)
        turn = ret >= 0.25
    dn0 = dn_cd[cd0]
    for lab_, mm in [("all skipped refills", sk), ("decay (last 500 ms <= 25 % of its peak since the earlier fill)", sk & decay), ("no decay", sk & ~decay),
                     ("flip (>= 5 prints and with-us share >= 60 % in the last 1 s)", sk & flip), ("no flip", sk & ~flip), ("turn (retrace >= 25 % of the way to the centre)", sk & turn), ("no turn", sk & ~turn),
                     ("repeating volume: last 500 ms / the earlier fill's 500 ms < 0.25", sk & (rv < 0.25)), ("... 0.25 – 1", sk & (rv >= 0.25) & (rv < 1)), ("... >= 1", sk & (rv >= 1)),
                     ("tape speed: prints in the last 1 s / at the earlier fill < 0.5", sk & (sp < 0.5)), ("... 0.5 – 1", sk & (sp >= 0.5) & (sp < 1)), ("... >= 1", sk & (sp >= 1))]:
        if mm.any():
            W(f"| {lab_} | {int(mm.sum())} | {net0[mm].mean() / 100:+.3f} % | {net0[mm].sum() / 100:+.1f} | {b500_0[mm].mean():+.2f} $ | {len(set(dn0[mm].tolist()))} |\n")
    # ---- 4. Bybit
    W("\n## 4. Bybit tape companion\n\n")
    man = ""
    try:
        man = open("/data/bybit-tape/fetch-manifest.json").read()
    except OSError:
        pass
    has_win = any(d in man for d in dates)
    W("- " + ("the manifest of `/data/bybit-tape` names a date of this read: the companion run is a separate step (`bybit_pass.py`), not part of this file.\n" if has_win else
              "not on srv: `/data/bybit-tape` holds the earlier 20 coin-days only and no date of this read; nothing was downloaded in this task. No sentence about Bybit.\n"))
    f.close()
    print(open(f.name).read()[:6000])
    print("report:", f.name)


if __name__ == "__main__":
    a = sys.argv
    if a[1] == "draw":
        draw(a[2], a[3] if len(a) > 3 else FIRST, a[4] if len(a) > 4 else LAST, a[5] if len(a) > 5 else None)
    elif a[1] == "run":
        run(a[2], int(a[3]), int(a[4]), float(a[5]))
    else:
        t0 = time.time()
        agg(a[2].split(","), a[3], a[4] if len(a) > 4 and a[4] != "-" else None, a[5].split(",") if len(a) > 5 else None)
        print(f"wall {time.time() - t0:.0f} s")
