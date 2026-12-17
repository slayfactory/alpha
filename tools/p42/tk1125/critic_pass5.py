#!/usr/bin/env python3
"""TK-1125, turbo-critic reading of pass 5: read-only arithmetic on the stored pass-5 events (`/data/tk1125/out-p5` + the stored pass-4 events), no tape, no new fills.

What the record `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` («Reading of pass 5») needs and the pass-5 report does not print, for the cell D1
(buy under, level >= 4 % from the centre, any state, one position per rung at L 4 ms):
  A  the noise by the unit: 90 % bootstrap over coin-days (the report's) against the same over CALENDAR DATES (144 positions at once on one date are not 144 independent units);
  B  the sum opened by month and by date: rate per fill and share of fills, leave one month / the best date / both ends out, the same-depth twin on the best dates;
  C  the seen calendar months read as the unseen window will be read (line B at 500 $, the outcome label by each interval), and rolling 30-day windows;
  D  a cap K on the positions open at once (first come in time, the bot's knowledge 2 L late): what the cell keeps, the capital, the months;
  E  the money path at 500 $ on line B by date: the worst date, the draw-down, the worst and the best 10-minute buckets (the correlated tail);
  F  set b against set i: is the gap larger than the noise of the draw (b is a uniform 2 000 of the same 8 580 coin-days);
  G  the rule of the window on the capped line (seen months, rolling 30-day windows);
  H  where the money sits: fills by the number of coins filled in the same 10 minutes.
Sets: i, a, b as in the report; H1 = i + b (the whole in-state population of 12.2025 - 05.2026, 8 580 coin-days); a = 7 575 of the 8 575 of 06 - 13.11.2026.
Every split below is a description found after the look (labels: a lead), not a trial.

  srv: PYTHONPATH=/data/tk1125/code5 nice -n 19 /data/tk592/venv/bin/python critic_pass5.py /data/tk1125/out-p5 /data/tk1125/out-p4 > critic-reading.txt
"""
import sys

import numpy as np

import pass4 as p4
import pass5 as p5
import unpicked as up
import wick_armed as wa

LI, LMS = 2, 4.0
DMIN = 400.0
DAY = 86_400_000.0
CAPS = (3, 5, 10, 15, 25, 50, 100, 10 ** 9)
P = print


def ci(vals, cnt, reps=4000, seed=1):
    return p4.boot_cl(vals, cnt, reps=reps, seed=seed)


def fmt(m, lo_hi, unit=" %"):
    return f"{m:+.3f}{unit} [{lo_hi[0]:+.3f}, {lo_hi[1]:+.3f}]"


def by(idx, val, n):
    return np.bincount(idx, weights=val, minlength=n)


def cap_admit(ti, xt, K, lag):
    """First come in time: a fill at t is taken when fewer than K taken positions are known open, i.e. #{j taken: ti_j + lag <= t < xt_j + lag} < K (the bot learns a fill and an exit, and its
    cancel / re-place lands, `lag` ms late). Returns the mask of taken fills (input sorted by ti)."""
    take = np.zeros(len(ti), bool)
    st, en = [], []
    for i in range(len(ti)):
        t = ti[i]
        if K >= 10 ** 9:
            take[i] = True
            continue
        s_ = np.asarray(st)
        e_ = np.asarray(en)
        n_open = int(((s_ + lag <= t) & (t < e_ + lag)).sum()) if len(st) else 0
        if n_open < K:
            take[i] = True
            st.append(t)
            en.append(xt[i])
            if len(st) > 4000:                       # drop the long closed ones
                keep = np.asarray(en) + lag > t
                st = list(np.asarray(st)[keep])
                en = list(np.asarray(en)[keep])
    return take


def main(out, p4_out):
    N, meta5, _, _ = p5.load5(out)
    U, _ = p5.assemble(N, meta5, p4_out)
    E, X, meta = U["E"], U["X"], U["meta"]
    del N
    nd = len(meta)
    cd = E[:, wa.NCOL].astype(int)
    grp_cd = np.array([m["grp"] for m in meta])
    sym_cd = np.array([m["sym"] for m in meta])
    date_cd = np.array([m["date"] for m in meta])
    dates = sorted(set(date_cd.tolist()))
    dnum_cd = np.searchsorted(np.array(dates), date_cd)
    mon_cd = np.array([d[:7] for d in date_cd])
    side, k, ti = E[:, 0], E[:, 1], E[:, 2]
    _, netb, cls, D = wa.outcome(E, LI)
    net = netb / 100.0
    dt = E[:, 12 + 6 * LI + 2]
    xt = np.where((cls == 1) | (cls == 3), ti + np.nan_to_num(dt, nan=wa.TIMEOUT), ti - ti % DAY + DAY)      # the exit print; open at the day end = the day end
    b500 = up.line_ab(dict(E=E), 500.0, "B")
    twin = up.twin_net(X[:, p5.XD:p5.XD + p5.TWC], side, D, LI) / 100.0
    lag60 = X[:, 4]
    D1 = (side == 1) & (D >= DMIN)
    rungkey = cd.astype(np.int64) * 10 + (k == 8) * 1 + (k == 16) * 2 + (side < 0) * 5
    idx = np.flatnonzero(D1)
    first_rung = np.isin(np.arange(len(E)), p5.first_of(idx, rungkey, ti))
    first_cd = np.isin(np.arange(len(E)), p5.first_of(idx, cd, ti))
    CELLS = {"D1": D1, "D1 first touch per rung": first_rung, "D1 first fill of the coin-day": first_cd, "D1 range 60 s before < 10 %": D1 & (lag60 < 10)}
    SETS = {"i": grp_cd == "i", "a": grp_cd == "a", "b": grp_cd == "b", "H1 = i + b": np.isin(grp_cd, ["i", "b"]), "i + b + a": np.ones(nd, bool)}
    P(f"events {len(E)}, coin-days {nd} (i {int(SETS['i'].sum())}, a {int(SETS['a'].sum())}, b {int(SETS['b'].sum())}), dates {len(dates)} ({dates[0]} … {dates[-1]}); D1 fills {int(D1.sum())}; "
      f"classes of the D1 fills at L 4 ms: " + ", ".join(f"{int(c)}: {int((cls[D1] == c).sum())}" for c in np.unique(cls[D1])))

    # ---- A. the noise by the unit
    P("\n## A. Noise by the unit: net % of one limit per fill and line B at 500 $ per fill; 90 % bootstrap over coin-days | over calendar dates (4 000 resamples, ratio of sums, every unit of the set)\n")
    P("| set · cell | fills | coin-days with a fill | dates with a fill / dates | net / fill [coin-days] | [dates] | B at 500 $ / fill [coin-days] | [dates] | dates > 0 |")
    P("|---|---|---|---|---|---|---|---|---|")
    for sn, scd in SETS.items():
        gcd = np.flatnonzero(scd)
        pos = np.full(nd, -1)
        pos[gcd] = np.arange(len(gcd))
        sd = np.unique(dnum_cd[gcd])
        dpos = np.full(len(dates), -1)
        dpos[sd] = np.arange(len(sd))
        for cn, cm in CELLS.items():
            if cn != "D1" and sn in ("b", "i + b + a"):
                continue
            m = cm & scd[cd]
            n = int(m.sum())
            c1, c2 = pos[cd[m]], dpos[dnum_cd[cd[m]]]
            cnt1, cnt2 = by(c1, np.ones(n), len(gcd)), by(c2, np.ones(n), len(sd))
            r1 = ci([by(c1, net[m], len(gcd)), by(c1, b500[m], len(gcd))], cnt1)
            r2 = ci([by(c2, net[m], len(sd)), by(c2, b500[m], len(sd))], cnt2)
            dsum = by(c2, net[m], len(sd))
            P(f"| {sn} · {cn} | {n} | {int((cnt1 > 0).sum())} | {int((cnt2 > 0).sum())} / {len(sd)} | {fmt(net[m].mean(), r1[0])} | [{r2[0][0]:+.3f}, {r2[0][1]:+.3f}] | {fmt(b500[m].mean(), r1[1], ' $')} | "
              f"[{r2[1][0]:+.3f}, {r2[1][1]:+.3f}] | {int((dsum[cnt2 > 0] > 0).sum())} of {int((cnt2 > 0).sum())} |")

    # ---- B. the sum opened
    P("\n## B. D1 by month and by date: the rate and the share of fills; leave-outs; the same-depth twin on the best dates\n")
    for sn in ("i", "a", "b", "H1 = i + b"):
        m = D1 & SETS[sn][cd]
        mo = mon_cd[cd[m]]
        months = sorted(set(mon_cd[SETS[sn]].tolist()))
        tot, n = net[m].sum(), int(m.sum())
        P(f"- {sn}: {n} fills, sum {tot:+.1f} %, {tot / n:+.3f} % a fill, B at 500 $ sum {b500[m].sum():+.0f} $")
        P("  - by month (fills, share of fills, net / fill, share of the sum, B at 500 $ / fill): " + "; ".join(
            f"{x} {int((mo == x).sum())}, {(mo == x).mean():.0%}, {net[m][mo == x].mean():+.3f} %, {net[m][mo == x].sum() / tot:.0%}, {b500[m][mo == x].mean():+.2f} $" for x in months))
        P("  - without one month, net / fill (B at 500 $ / fill): " + "; ".join(f"−{x}: {net[m][mo != x].mean():+.3f} % ({b500[m][mo != x].mean():+.2f} $)" for x in months))
        dn = dnum_cd[cd[m]]
        ds, dc, db, dtw = by(dn, net[m], len(dates)), by(dn, np.ones(n), len(dates)), by(dn, b500[m], len(dates)), by(dn, np.nan_to_num(twin[m]), len(dates))
        act = np.flatnonzero(dc > 0)
        o = act[np.argsort(ds[act])]
        for nm, sel in (("best 5 dates", o[::-1][:5]), ("worst 5 dates", o[:5])):
            P(f"  - {nm}: " + "; ".join(f"{dates[j]} {ds[j]:+.1f} % ({int(dc[j])} fills, {ds[j] / dc[j]:+.2f} % a fill, B 500 $ {db[j]:+.0f} $, same-depth twin sum {dtw[j]:+.1f} %, "
                                          f"peak open {p4.peak_open(ti[m][dn == j], (xt - ti)[m][dn == j])[0]})" for j in sel))
        for nm, drop in (("the best date", o[-1:]), ("the best 5 dates", o[-5:]), ("the best 5 and the worst 5 dates", np.r_[o[:5], o[-5:]]), ("the best 10 % of dates", o[-max(1, len(o) // 10):])):
            kp = ~np.isin(dn, drop)
            P(f"  - without {nm}: {net[m][kp].mean():+.3f} % a fill ({int(kp.sum())} fills), B at 500 $ {b500[m][kp].mean():+.2f} $ a fill; real − same-depth twin {np.nanmean(net[m][kp] - twin[m][kp]):+.3f} %")
        P(f"  - dates with a fill: {len(act)}, positive {int((ds[act] > 0).sum())}; B at 500 $ positive {int((db[act] > 0).sum())}; the best date's share of the sum {ds[o[-1]] / tot:.0%}, of B at 500 $ {db[o[-1]] / db.sum():.0%}")

    # ---- C. the seen months read as the window will be read
    P("\n## C. The seen calendar months read by the rule of the window: D1, line B at 500 $ per fill, 90 % interval over the coin-days of the month | over its dates; the outcome label (1 lower end > 0, 2 point > 0, 3 point <= 0)\n")
    P("| half-year · month | in-state coin-days | fills | net / fill | B at 500 $ / fill [coin-days] | label | [dates] | label |")
    P("|---|---|---|---|---|---|---|---|")
    tally = {"cd": [0, 0, 0], "dt": [0, 0, 0]}
    for sn in ("H1 = i + b", "a"):
        for x in sorted(set(mon_cd[SETS[sn]].tolist())):
            scd = SETS[sn] & (mon_cd == x)
            gcd = np.flatnonzero(scd)
            pos = np.full(nd, -1)
            pos[gcd] = np.arange(len(gcd))
            sd = np.unique(dnum_cd[gcd])
            dpos = np.full(len(dates), -1)
            dpos[sd] = np.arange(len(sd))
            m = D1 & scd[cd]
            n = int(m.sum())
            c1, c2 = pos[cd[m]], dpos[dnum_cd[cd[m]]]
            r1 = ci([by(c1, b500[m], len(gcd))], by(c1, np.ones(n), len(gcd)))[0]
            r2 = ci([by(c2, b500[m], len(sd))], by(c2, np.ones(n), len(sd)))[0]
            pt = b500[m].mean()
            l1 = 1 if r1[0] > 0 else (2 if pt > 0 else 3)
            l2 = 1 if r2[0] > 0 else (2 if pt > 0 else 3)
            tally["cd"][l1 - 1] += 1
            tally["dt"][l2 - 1] += 1
            P(f"| {sn} · {x} | {len(gcd)} | {n} | {net[m].mean():+.3f} % | {fmt(pt, r1, ' $')} | {l1} | [{r2[0]:+.3f}, {r2[1]:+.3f}] | {l2} |")
    P(f"\n- 12 seen months, outcome 1 / 2 / 3 by the coin-day interval: {tally['cd']}; by the date interval: {tally['dt']}")
    for sn in ("H1 = i + b", "a"):
        scd = SETS[sn]
        sd = np.unique(dnum_cd[scd])
        d0 = np.array([np.datetime64(dates[j]) for j in sd]).astype("datetime64[D]").astype(int)
        m = D1 & scd[cd]
        fd = np.array([np.datetime64(x) for x in date_cd]).astype("datetime64[D]").astype(int)[cd[m]]
        cdd = np.array([np.datetime64(x) for x in date_cd]).astype("datetime64[D]").astype(int)
        res = []
        for s in range(d0.min(), d0.max() - 29 + 1):
            w = (fd >= s) & (fd < s + 30)
            if w.sum() < 30:
                continue
            gcd = np.flatnonzero(scd & (cdd >= s) & (cdd < s + 30))
            pos = np.full(nd, -1)
            pos[gcd] = np.arange(len(gcd))
            c1 = pos[cd[m][w]]
            r1 = p4.boot_cl([by(c1, b500[m][w], len(gcd))], by(c1, np.ones(int(w.sum())), len(gcd)), reps=1000, seed=3)[0]
            res.append((net[m][w].mean(), b500[m][w].mean(), r1[0], int(w.sum()), len(gcd)))
        r = np.array(res)
        P(f"- {sn}: rolling 30-day windows (step 1 day) {len(r)}; net / fill > 0 in {int((r[:, 0] > 0).sum())}; B at 500 $ / fill > 0 in {int((r[:, 1] > 0).sum())}; lower end of the coin-day interval of B > 0 (outcome 1) in "
          f"{int((r[:, 2] > 0).sum())}; B / fill min {r[:, 1].min():+.2f} $, quartiles {np.percentile(r[:, 1], 25):+.2f} / {np.percentile(r[:, 1], 50):+.2f} / {np.percentile(r[:, 1], 75):+.2f} $, max {r[:, 1].max():+.2f} $; "
          f"fills per window {int(r[:, 3].min())} … {int(r[:, 3].max())}, in-state coin-days per window {int(r[:, 4].min())} … {int(r[:, 4].max())}")

    # ---- D. the cap on the positions open at once
    P("\n## D. D1 under a cap K on the positions open at once over the whole set (first come in time; a fill is taken when fewer than K taken positions are known open, knowledge and cancel 2 L = 8 ms late; "
      "an approximation from the one-position list: a skipped fill frees no later fill that the list does not hold)\n")
    P("| set | K | capital at 500 $ | fills taken | share | net / fill [coin-days] | [dates] | sum, % | B at 500 $ sum | B / fill [coin-days] | [dates] | months B > 0 | last three months net / fill | "
      "best date share | peak open | dates with a skip | B sum / capital |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    KEEP = {}
    for sn in ("i", "H1 = i + b", "a"):
        scd = SETS[sn]
        gcd = np.flatnonzero(scd)
        pos = np.full(nd, -1)
        pos[gcd] = np.arange(len(gcd))
        sd = np.unique(dnum_cd[gcd])
        dpos = np.full(len(dates), -1)
        dpos[sd] = np.arange(len(sd))
        months = sorted(set(mon_cd[scd].tolist()))
        rows = np.flatnonzero(D1 & scd[cd])
        rows = rows[np.argsort(ti[rows], kind="stable")]
        for K in CAPS:
            tk = cap_admit(ti[rows], xt[rows], K, 2 * LMS)
            r = rows[tk]
            KEEP[(sn, K)] = r
            n = len(r)
            c1, c2 = pos[cd[r]], dpos[dnum_cd[cd[r]]]
            r1 = ci([by(c1, net[r], len(gcd)), by(c1, b500[r], len(gcd))], by(c1, np.ones(n), len(gcd)))
            r2 = ci([by(c2, net[r], len(sd)), by(c2, b500[r], len(sd))], by(c2, np.ones(n), len(sd)))
            mo = mon_cd[cd[r]]
            mpos = sum(b500[r][mo == x].sum() > 0 for x in months)
            last = np.isin(mo, months[-3:])
            ds = by(dnum_cd[cd[r]], net[r], len(dates))
            pk = p4.peak_open(ti[r], (xt - ti)[r])[0]
            skipd = len(set(dnum_cd[cd[rows[~tk]]].tolist()))
            capital = pk * 500 if K >= 10 ** 9 else K * 500
            P(f"| {sn} | {'none' if K >= 10 ** 9 else K} | {capital:,} $ | {n} | {n / len(rows):.0%} | {fmt(net[r].mean(), r1[0])} | [{r2[0][0]:+.3f}, {r2[0][1]:+.3f}] | {net[r].sum():+.1f} | {b500[r].sum():+.0f} $ | "
              f"{fmt(b500[r].mean(), r1[1], ' $')} | [{r2[1][0]:+.3f}, {r2[1][1]:+.3f}] | {mpos} of {len(months)} | {net[r][last].mean():+.3f} % | {ds.max() / net[r].sum():.0%} | {pk} | {skipd} | {b500[r].sum() / capital:.2f} |")

    # ---- E. the money path by date and the correlated tail
    P("\n## E. D1, line B at 500 $ a limit, by date of the fill: the path and the 10-minute buckets (the whole set trades at once)\n")
    for sn in ("H1 = i + b", "a"):
        for K in (10 ** 9, 25, 10):
            r = KEEP[(sn, K)]
            dn = dnum_cd[cd[r]]
            sd = np.unique(dnum_cd[SETS[sn]])
            day = by(dn, b500[r], len(dates))[sd]
            cum = np.cumsum(day)
            dd = cum - np.maximum.accumulate(np.r_[0.0, cum])[1:]
            dd0 = cum - np.maximum.accumulate(cum)
            under = 0
            longest = 0
            for v in dd0:
                under = under + 1 if v < 0 else 0
                longest = max(longest, under)
            jw, jb = int(np.argmin(day)), int(np.argmax(day))
            bk = (ti[r] // 600_000).astype(np.int64)
            ub, inv = np.unique(bk, return_inverse=True)
            bs, bn, bp = by(inv, b500[r], len(ub)), by(inv, np.ones(len(r)), len(ub)), by(inv, net[r], len(ub))
            ow = np.argsort(bs)

            def bl(j):
                return f"{str(np.datetime64(int(ub[j]) * 600_000, 'ms'))[:16].replace('T', ' ')} {bs[j]:+.0f} $ ({int(bn[j])} fills, {bp[j] / bn[j]:+.2f} % a fill)"
            P(f"- {sn}, cap {'none' if K >= 10 ** 9 else K}: sum {cum[-1]:+.0f} $ over {len(sd)} dates; worst date {dates[sd[jw]]} {day[jw]:+.0f} $, best date {dates[sd[jb]]} {day[jb]:+.0f} $; "
              f"largest draw-down {dd.min():+.0f} $ (ends {dates[sd[int(np.argmin(dd))]]}), longest run below the earlier high {longest} dates; dates > 0: {int((day > 0).sum())}, < 0: {int((day < 0).sum())}")
            P("  - worst 5 ten-minute buckets: " + "; ".join(bl(j) for j in ow[:5]))
            P("  - best 5 ten-minute buckets: " + "; ".join(bl(j) for j in ow[::-1][:5]))
            big = bn >= 20
            P(f"  - buckets with >= 20 fills: {int(big.sum())}, positive {int((bs[big] > 0).sum())}, their sum {bs[big].sum():+.0f} $ on {int(bn[big].sum())} fills; "
              f"buckets with >= 10 fills: {int((bn >= 10).sum())}, positive {int((bs[bn >= 10] > 0).sum())}, sum {bs[bn >= 10].sum():+.0f} $ on {int(bn[bn >= 10].sum())} fills; "
              f"fills alone in their bucket (1 fill): {int((bn == 1).sum())}, {bp[bn == 1].sum() / max(1, (bn == 1).sum()):+.3f} % a fill")

    # ---- F. set b against set i: the noise of the draw
    P("\n## F. Set b against set i (b = a uniform 2 000 of the 8 580 in-state coin-days of 12.2025 - 05.2026, i = the other 6 580): the gap against 4 000 random splits of the same size\n")
    h1 = np.flatnonzero(SETS["H1 = i + b"])
    pos = np.full(nd, -1)
    pos[h1] = np.arange(len(h1))
    m = D1 & SETS["H1 = i + b"][cd]
    s_net, s_b, s_n = by(pos[cd[m]], net[m], len(h1)), by(pos[cd[m]], b500[m], len(h1)), by(pos[cd[m]], np.ones(int(m.sum())), len(h1))
    isb = grp_cd[h1] == "b"
    obs = s_net[~isb].sum() / s_n[~isb].sum() - s_net[isb].sum() / s_n[isb].sum()
    obs_b = s_b[~isb].sum() / s_n[~isb].sum() - s_b[isb].sum() / s_n[isb].sum()
    rnd = np.random.default_rng(11)
    nb = int(isb.sum())
    g, gb = [], []
    for _ in range(4000):
        pb = np.zeros(len(h1), bool)
        pb[rnd.choice(len(h1), nb, replace=False)] = True
        g.append(s_net[~pb].sum() / s_n[~pb].sum() - s_net[pb].sum() / max(1, s_n[pb].sum()))
        gb.append(s_b[~pb].sum() / s_n[~pb].sum() - s_b[pb].sum() / max(1, s_n[pb].sum()))
    g, gb = np.array(g), np.array(gb)
    P(f"- net / fill: i − b = {obs:+.3f} points; random splits: 5 % … 95 % {np.percentile(g, 5):+.3f} … {np.percentile(g, 95):+.3f}, share with |gap| >= the observed {float((np.abs(g) >= abs(obs)).mean()):.2f}")
    P(f"- B at 500 $ / fill: i − b = {obs_b:+.2f} $; random splits: 5 % … 95 % {np.percentile(gb, 5):+.2f} … {np.percentile(gb, 95):+.2f} $, share with |gap| >= the observed {float((np.abs(gb) >= abs(obs_b)).mean()):.2f}")
    P(f"- a random 2 000 of the 8 580: net / fill of D1 5 % … 95 % of the splits {np.percentile([s_net[q].sum() / max(1, s_n[q].sum()) for q in [rnd.choice(len(h1), nb, replace=False) for _ in range(2000)]], [5, 95]).round(3).tolist()}")

    # ---- G. the rule of the window on the capped line: the seen months and rolling windows
    b100 = up.line_ab(dict(E=E), 100.0, "B")
    cdd = np.array([np.datetime64(x) for x in date_cd]).astype("datetime64[D]").astype(int)
    P("\n## G. D1 under the cap, read by the rule of the window: line B at 500 $ per fill by seen calendar month [90 % over the coin-days of the month], the outcome label, the month's sum and its share of the capital K x 500 $\n")
    for K in (25, 10, 10 ** 9):
        kn = "none" if K >= 10 ** 9 else str(K)
        P(f"\n| cap {kn} · half-year · month | fills | net / fill [coin-days] | B at 500 $ / fill [coin-days] | label | B sum | of the capital |\n|---|---|---|---|---|---|---|")
        tally = [0, 0, 0]
        for sn in ("H1 = i + b", "a"):
            r = KEEP[(sn, K)]
            for x in sorted(set(mon_cd[SETS[sn]].tolist())):
                scd = SETS[sn] & (mon_cd == x)
                gcd = np.flatnonzero(scd)
                pos = np.full(nd, -1)
                pos[gcd] = np.arange(len(gcd))
                w = r[mon_cd[cd[r]] == x]
                c1 = pos[cd[w]]
                r1 = ci([by(c1, net[w], len(gcd)), by(c1, b500[w], len(gcd))], by(c1, np.ones(len(w)), len(gcd)))
                pt = b500[w].mean()
                lb = 1 if r1[1][0] > 0 else (2 if pt > 0 else 3)
                tally[lb - 1] += 1
                P(f"| {kn} · {sn} · {x} | {len(w)} | {fmt(net[w].mean(), r1[0])} | {fmt(pt, r1[1], ' $')} | {lb} | {b500[w].sum():+.0f} $ | " + ("n/a |" if K >= 10 ** 9 else f"{b500[w].sum() / (K * 500):+.1%} |"))
        P(f"\n- cap {kn}: 12 seen months, outcome 1 / 2 / 3: {tally}")
        for sn in ("H1 = i + b", "a"):
            r = KEEP[(sn, K)]
            scd = SETS[sn]
            fd = cdd[cd[r]]
            d0 = np.unique(cdd[scd])
            res = []
            for s_ in range(d0.min(), d0.max() - 29 + 1):
                w = (fd >= s_) & (fd < s_ + 30)
                if w.sum() < 30:
                    continue
                gcd = np.flatnonzero(scd & (cdd >= s_) & (cdd < s_ + 30))
                pos = np.full(nd, -1)
                pos[gcd] = np.arange(len(gcd))
                c1 = pos[cd[r][w]]
                r1 = p4.boot_cl([by(c1, b500[r][w], len(gcd)), by(c1, net[r][w], len(gcd))], by(c1, np.ones(int(w.sum())), len(gcd)), reps=1000, seed=3)
                res.append((net[r][w].mean(), b500[r][w].mean(), r1[0][0], r1[1][0], b500[r][w].sum()))
            q = np.array(res)
            P(f"- cap {kn}, {sn}: rolling 30-day windows {len(q)}; B / fill > 0 in {int((q[:, 1] > 0).sum())}, its lower end > 0 (outcome 1) in {int((q[:, 2] > 0).sum())}, point <= 0 (outcome 3) in {int((q[:, 1] <= 0).sum())}; "
              f"net / fill > 0 in {int((q[:, 0] > 0).sum())}, its lower end > 0 in {int((q[:, 3] > 0).sum())}; B / fill min {q[:, 1].min():+.2f} $, quartiles {np.percentile(q[:, 1], 25):+.2f} / {np.percentile(q[:, 1], 50):+.2f} / "
              f"{np.percentile(q[:, 1], 75):+.2f} $; window sum min {q[:, 4].min():+.0f} $, quartiles {np.percentile(q[:, 4], 25):+.0f} / {np.percentile(q[:, 4], 50):+.0f} / {np.percentile(q[:, 4], 75):+.0f} $, max {q[:, 4].max():+.0f} $; "
              f"real − same-depth twin over the set {np.nanmean(net[r] - twin[r]):+.3f} %; B at 100 $ / fill {b100[r].mean():+.3f} $")

    # ---- H. where the money sits: fills by the number of coins filled in the same 10 minutes
    P("\n## H. D1 by the number of coins with a D1 fill in the same 10-minute bucket (the whole set at once): fills, net / fill, line B per fill at 100 $ and 500 $, the B at 500 $ sum\n")
    P("| set · cap | coins in the bucket | buckets | fills | net / fill | B at 100 $ / fill | B at 500 $ / fill | B at 500 $ sum | wins / time-outs and day ends |\n|---|---|---|---|---|---|---|---|---|")
    LST = []
    for sn in ("H1 = i + b", "a"):
        for K in (10 ** 9, 25):
            r = KEEP[(sn, K)]
            bk = (ti[r] // 600_000).astype(np.int64)
            ub, inv = np.unique(bk, return_inverse=True)
            pair = np.unique(np.stack([inv, np.searchsorted(np.unique(sym_cd), sym_cd[cd[r]])], 1), axis=0)
            nco = np.bincount(pair[:, 0], minlength=len(ub))[inv]
            for nm, mm in (("1", nco == 1), ("2 – 4", (nco >= 2) & (nco <= 4)), ("5 – 9", (nco >= 5) & (nco <= 9)), (">= 10", nco >= 10)):
                if not mm.any():
                    continue
                w = r[mm]
                P(f"| {sn} · {'none' if K >= 10 ** 9 else K} | {nm} | {len(set(inv[mm].tolist()))} | {len(w)} | {net[w].mean():+.3f} % | {b100[w].mean():+.3f} $ | {b500[w].mean():+.3f} $ | {b500[w].sum():+.0f} $ | "
                  f"{int((cls[w] == 1).sum())} / {int((cls[w] != 1).sum())} |")
            big = nco >= 10
            if K >= 10 ** 9 and big.any():
                LST.append(f"- {sn}, no cap, the buckets with >= 10 coins filled at once (UTC start, coins, fills, net % of one limit, line B at 500 $): " + "; ".join(
                    f"{str(np.datetime64(int(ub[j]) * 600_000, 'ms'))[:16].replace('T', ' ')} {int(np.bincount(pair[:, 0], minlength=len(ub))[j])} coins, {int((inv == j).sum())} fills, {net[r][inv == j].sum():+.1f} %, {b500[r][inv == j].sum():+.0f} $"
                    for j in sorted(set(inv[big].tolist()))) + f"; positive by line B {sum(b500[r][inv == j].sum() > 0 for j in set(inv[big].tolist()))} of {len(set(inv[big].tolist()))}")
    P("")
    for x in LST:
        P(x)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else p5.P4_OUT)
