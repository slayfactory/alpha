#!/usr/bin/env python3
"""TK-1125, turbo-critic reading of the window 14.11 - 13.12.2026 (read 1, 30 dates): read-only arithmetic on the stored events, no tape, no new fills.

What the record `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` («Reading of the window») needs and the window report does not print, for the cell D1
(buy under, level >= 4 % from the centre, one position per rung at L 4 ms), on three sets: W = the window (`out-win`), H1 = sets i + b, a (the stored pass-5 / pass-4 events):
  A  the cap K on positions open at once: the whole row of K, both intervals, the capital, the registered label at each K;
  B  the gap «no cap - cap 25» opened: fills taken / skipped by the cap inside and outside the moments with >= 10 coins filled in the same 10 minutes; the fills of such moments by their time rank;
  C  a column the bot knows at the fill: other coins filled in the 60 s before it (m60) and in the 10 s before it (m10), against the rate; by depth;
  D  admission rules on that column, then the first-come cap of 25 (the whole row of thresholds, nothing picked);
  E  a far stop: the fill is closed by taker when the farthest print against it reaches S % of the entry (no slippage: модель);
  F  leave-outs on the window (the fall date, the worst coin) and the fills alone in their 10 minutes;
  G  lines A and B at 500 $: the size the wins and the losses get.
Every split is a description found after the look (a lead), not a trial; no cut is chosen on the window (registered text, section 2, outcome 3).

  srv: PYTHONPATH=/data/tk1125/code-win nice -n 19 /data/tk592/venv/bin/python critic_window.py /data/tk1125/out-win /data/tk1125/out-p5 /data/tk1125/out-p4 > critic-reading.txt
"""
import sys

import numpy as np

import critic_pass5 as cr
import pass4 as p4
import pass5 as p5
import unpicked as up
import wick_armed as wa
import window as win

LI = 2
LAG = 8.0
DMIN = 400.0
DAY = 86_400_000.0
NONE = 10 ** 9
P = print


def mk(E, meta, scd):
    """The D1 fills of the coin-days `scd`, in time order, with the units of both intervals."""
    cd = E[:, wa.NCOL].astype(int)
    side, k, ti = E[:, 0], E[:, 1], E[:, 2]
    _, netb, cls, D = wa.outcome(E, LI)
    r = np.flatnonzero((side == 1) & (D >= DMIN) & scd[cd])
    r = r[np.argsort(ti[r], kind="stable")]
    gcd = np.flatnonzero(scd)
    pos = np.full(len(meta), -1)
    pos[gcd] = np.arange(len(gcd))
    dates = sorted({meta[i]["date"] for i in gcd})
    dmap = {d: j for j, d in enumerate(dates)}
    syms = sorted({meta[i]["sym"] for i in gcd})
    smap = {s: j for j, s in enumerate(syms)}
    dt = E[:, 12 + 6 * LI + 2]
    xt = np.where((cls == 1) | (cls == 3), ti + np.nan_to_num(dt, nan=wa.TIMEOUT), ti - ti % DAY + DAY)
    PL, ext = E[:, 3], E[:, 12 + 6 * LI + 4]
    A = dict(E=E)
    return dict(ti=ti[r], xt=xt[r], net=netb[r] / 100.0, cls=cls[r], D=D[r], k=k[r], B=up.line_ab(A, 500.0, "B")[r], A=up.line_ab(A, 500.0, "A")[r],
                capA=E[r, 8], capX=E[r, 12 + 6 * LI + 5], adv=np.nan_to_num((PL[r] - ext[r]) / PL[r] * 100.0, nan=0.0),
                u_cd=pos[cd[r]], n_cd=len(gcd), u_dt=np.array([dmap[meta[i]["date"]] for i in cd[r]], int), n_dt=len(dates),
                sym=np.array([smap[meta[i]["sym"]] for i in cd[r]], int), dates=dates, syms=syms)


def iv(S, sel, v, unit):
    u = S["u_" + unit][sel]
    n = S["n_" + unit]
    cnt = np.bincount(u, minlength=n).astype(float)
    lo, hi = p4.boot_cl([np.bincount(u, weights=v[sel], minlength=n)], cnt, seed=11 if unit == "cd" else 12)[0][:2]
    return lo, hi


def cell(S, sel, v, unit=" %", p=3, with_iv=True):
    sel = np.asarray(sel)
    if sel.dtype == bool:
        sel = np.flatnonzero(sel)
    if not len(sel):
        return "n/a"
    s = f"{v[sel].mean():+.{p}f}{unit}"
    if with_iv:
        a, b = iv(S, sel, v, "cd"), iv(S, sel, v, "dt")
        s += f" [{a[0]:+.{p}f}, {a[1]:+.{p}f}] [{b[0]:+.{p}f}, {b[1]:+.{p}f}]"
    return s


def admit(S, allowed, K):
    r = np.flatnonzero(allowed)
    if K >= NONE or not len(r):
        return r
    return r[cr.cap_admit(S["ti"][r], S["xt"][r], K, LAG)]


def peak(S, r):
    return p4.peak_open(S["ti"][r], (S["xt"] - S["ti"])[r])[0] if len(r) else 0


def label(S, r):
    pt = S["B"][r].mean()
    if pt <= 0:
        return "3"
    return "1" if min(iv(S, r, S["B"], "cd")[0], iv(S, r, S["B"], "dt")[0]) > 0 else "2"


def coins_before(S, span):
    """Other coins with a D1 fill in (t - span, t - LAG]: what the bot knows at the fill."""
    ti, sym = S["ti"], S["sym"]
    lo = np.searchsorted(ti, ti - span, "right")
    hi = np.searchsorted(ti, ti - LAG, "right")
    out = np.zeros(len(ti), int)
    for i in range(len(ti)):
        if hi[i] > lo[i]:
            s = set(sym[lo[i]:hi[i]].tolist())
            s.discard(int(sym[i]))
            out[i] = len(s)
    return out


def mass(S):
    """Fills of the 10-minute buckets with >= 10 coins filled (the report's definition), the moment id (consecutive buckets joined) and the time rank inside the moment."""
    bk = (S["ti"] // 600_000).astype(np.int64)
    ub, inv = np.unique(bk, return_inverse=True)
    pair = np.unique(np.stack([inv, S["sym"]], 1), axis=0)
    nco = np.bincount(pair[:, 0], minlength=len(ub))[inv]
    m = nco >= 10
    mid = np.full(len(bk), -1)
    rank = np.zeros(len(bk), int)
    idx = np.flatnonzero(m)
    cur, last = -1, None
    for i in idx:
        if last is None or bk[i] - last > 1:
            cur += 1
            n = 0
        n += 1
        mid[i], rank[i], last = cur, n, bk[i]
    return nco, m, mid, rank


def section(name, S):
    n = len(S["ti"])
    net, B, A = S["net"], S["B"], S["A"]
    allr = np.arange(n)
    r25 = admit(S, np.ones(n, bool), 25)
    t25 = np.zeros(n, bool)
    t25[r25] = True
    P(f"\n# {name}: {n} D1 fills, {S['n_cd']} coin-days, {S['n_dt']} dates ({S['dates'][0]} … {S['dates'][-1]}), {len(set(S['sym'].tolist()))} coins with a fill\n")

    P("## A. The cap K (first come in time, knowledge and cancel 8 ms late); intervals 90 % [coin-days] [dates]\n")
    P("| K | fills | net / fill | B at 500 $ / fill | B sum | peak open | capital at 500 $ | B sum / capital | label |")
    P("|---|---|---|---|---|---|---|---|---|")
    for K in (5, 10, 15, 25, 50, 100, NONE):
        r = admit(S, np.ones(n, bool), K)
        pk = peak(S, r)
        P(f"| {'none' if K >= NONE else K} | {len(r)} | {cell(S, r, net)} | {cell(S, r, B, ' $', 2)} | {B[r].sum():+,.0f} $ | {pk} | {pk * 500:,} $ | {B[r].sum() / (pk * 500) * 100:+.1f} % | {label(S, r)} |")

    nco, m, mid, rank = mass(S)
    P(f"\n## B. The gap «no cap − cap 25» opened: {B.sum() - B[r25].sum():+,.0f} $ ({B.sum():+,.0f} $ against {B[r25].sum():+,.0f} $); moments with >= 10 coins filled in the same 10 minutes: {mid.max() + 1}\n")
    P("| fills | n | net / fill | B at 500 $ / fill | B sum | A at 500 $ sum |")
    P("|---|---|---|---|---|---|")
    for nm, mm in (("in such moments, taken by the cap of 25", m & t25), ("in such moments, skipped by it", m & ~t25), ("outside, taken", ~m & t25), ("outside, skipped", ~m & ~t25)):
        if mm.any():
            P(f"| {nm} | {int(mm.sum())} | {net[mm].mean():+.3f} % | {B[mm].mean():+.2f} $ | {B[mm].sum():+,.0f} $ | {A[mm].sum():+,.0f} $ |")
    P("\n| fills of such moments by their time rank inside the moment (no cap) | n | moments | net / fill | B at 500 $ / fill | B sum | mean depth of the level, % | big losses (net <= −distance) |")
    P("|---|---|---|---|---|---|---|---|")
    for nm, lo, hi in (("1 – 10", 1, 10), ("11 – 25", 11, 25), ("26 – 50", 26, 50), ("51 – 100", 51, 100), ("> 100", 101, NONE)):
        mm = m & (rank >= lo) & (rank <= hi)
        if mm.any():
            P(f"| {nm} | {int(mm.sum())} | {len(set(mid[mm].tolist()))} | {net[mm].mean():+.3f} % | {B[mm].mean():+.2f} $ | {B[mm].sum():+,.0f} $ | {S['D'][mm].mean() / 100:.2f} | {int((net[mm] <= -S['D'][mm] / 100).sum())} |")
    P("\n| moment (first fill, UTC) | fills | coins | net / fill | B sum, no cap | fills taken by the cap of 25 | their net / fill | their B sum |")
    P("|---|---|---|---|---|---|---|---|")
    for j in range(mid.max() + 1):
        mm = mid == j
        tk = mm & t25
        P(f"| {str(np.datetime64(int(S['ti'][mm][0]), 'ms')).replace('T', ' ')[:16]} | {int(mm.sum())} | {len(set(S['sym'][mm].tolist()))} | {net[mm].mean():+.3f} % | {B[mm].sum():+,.0f} $ | {int(tk.sum())} | "
          + (f"{net[tk].mean():+.3f} % | {B[tk].sum():+,.0f} $ |" if tk.any() else "n/a | n/a |"))

    m60, m10 = coins_before(S, 60_000.0), coins_before(S, 10_000.0)
    P("\n## C. Other coins filled before the fill (known to the bot at the fill; no cap)\n")
    P("| other coins filled in the 60 s before | n | dates | net / fill | B at 500 $ / fill | B sum | big losses |")
    P("|---|---|---|---|---|---|---|")
    for nm, lo, hi in (("0", 0, 0), ("1 – 2", 1, 2), ("3 – 4", 3, 4), ("5 – 9", 5, 9), ("10 – 24", 10, 24), (">= 25", 25, NONE)):
        mm = (m60 >= lo) & (m60 <= hi)
        if mm.any():
            P(f"| {nm} | {int(mm.sum())} | {len(set(S['u_dt'][mm].tolist()))} | {net[mm].mean():+.3f} % | {B[mm].mean():+.2f} $ | {B[mm].sum():+,.0f} $ | {int((net[mm] <= -S['D'][mm] / 100).sum())} |")
    P("\n| other coins in the 10 s before | n | dates | net / fill | B at 500 $ / fill | B sum |")
    P("|---|---|---|---|---|---|")
    for nm, lo, hi in (("0", 0, 0), ("1", 1, 1), ("2", 2, 2), ("3 – 4", 3, 4), ("5 – 9", 5, 9), (">= 10", 10, NONE)):
        mm = (m10 >= lo) & (m10 <= hi)
        if mm.any():
            P(f"| {nm} | {int(mm.sum())} | {len(set(S['u_dt'][mm].tolist()))} | {net[mm].mean():+.3f} % | {B[mm].mean():+.2f} $ | {B[mm].sum():+,.0f} $ |")
    P("\n| depth of the level × other coins in the 60 s before | n | net / fill | B at 500 $ / fill | B sum |")
    P("|---|---|---|---|---|")
    for dn, dlo, dhi in (("4 – 6 %", 400, 600), ("6 – 10 %", 600, 1000), (">= 10 %", 1000, 1e9)):
        for nm, lo, hi in (("0 – 2", 0, 2), ("3 – 9", 3, 9), (">= 10", 10, NONE)):
            mm = (S["D"] >= dlo) & (S["D"] < dhi) & (m60 >= lo) & (m60 <= hi)
            if mm.any():
                P(f"| {dn} × {nm} | {int(mm.sum())} | {net[mm].mean():+.3f} % | {B[mm].mean():+.2f} $ | {B[mm].sum():+,.0f} $ |")

    P("\n## D. Admission rules on those columns, then the first-come cap of 25 (the whole row; nothing picked)\n")
    P("| rule | fills | net / fill | B at 500 $ / fill | B sum | peak open | label |")
    P("|---|---|---|---|---|---|---|")
    rules = [("first come (registered)", np.ones(n, bool))]
    rules += [(f"skip a fill when >= {M} other coins were filled in the 10 s before", m10 < M) for M in (1, 2, 3, 5, 10)]
    rules += [(f"skip a fill when >= {M} other coins were filled in the 60 s before", m60 < M) for M in (3, 5, 10, 25)]
    rules += [(f"when >= {M} other coins in the 60 s before: only levels >= 8 %", (m60 < M) | (S["D"] >= 800)) for M in (3, 5, 10)]
    rules += [(f"only when >= {M} other coins in the 60 s before (the opposite)", m60 >= M) for M in (3, 10)]
    rules += [("levels >= 6 % only", S["D"] >= 600), ("levels >= 8 % only", S["D"] >= 800), ("rung 16 d only", S["k"] == 16)]
    for nm, al in rules:
        r = admit(S, al, 25)
        if len(r):
            P(f"| {nm} | {len(r)} | {cell(S, r, net)} | {cell(S, r, B, ' $', 2)} | {B[r].sum():+,.0f} $ | {peak(S, r)} | {label(S, r)} |")
    P("\n| the same rules with no cap | fills | net / fill | B at 500 $ / fill | B sum | peak open |")
    P("|---|---|---|---|---|---|")
    for nm, al in rules[1:10]:
        r = np.flatnonzero(al)
        if len(r):
            P(f"| {nm} | {len(r)} | {cell(S, r, net)} | {cell(S, r, B, ' $', 2)} | {B[r].sum():+,.0f} $ | {peak(S, r)} |")

    P("\n## E. A far stop: closed by taker when the farthest print against the fill reaches S % of the entry (no slippage, the cap list unchanged: модель)\n")
    P("| S | row | fills stopped | of them wins without the stop | net / fill | B at 500 $ / fill | B sum | worst fill |")
    P("|---|---|---|---|---|---|---|---|")
    fee = (wa.MK + wa.TK) / 100.0
    sz_loss = np.minimum(500.0, S["capA"])
    for Sx in (3, 5, 10, 15, 20, 30, NONE):
        hit = S["adv"] >= Sx
        net_s = np.where(hit, -Sx - fee, net)
        B_s = np.where(hit, (-Sx - fee) * sz_loss / 100.0, B)
        for rn, r in (("cap 25", r25), ("no cap", allr)):
            P(f"| {'none' if Sx >= NONE else str(Sx) + ' %'} | {rn} | {int(hit[r].sum())} | {int((hit[r] & (net[r] > 0)).sum())} | {cell(S, r, net_s)} | {cell(S, r, B_s, ' $', 2)} | {B_s[r].sum():+,.0f} $ | {net_s[r].min():+.1f} % |")

    P("\n## F. Leave-outs and the fills alone in their 10 minutes\n")
    P("| row | fills | net / fill | B at 500 $ / fill | B sum |")
    P("|---|---|---|---|---|")
    dsum = np.bincount(S["u_dt"], weights=B * t25, minlength=S["n_dt"])
    wd = int(np.argmin(dsum))
    csum = np.bincount(S["sym"], weights=B * t25, minlength=len(S["syms"]))
    wc = int(np.argmin(csum))
    nd_, nc_ = S["u_dt"] != wd, S["sym"] != wc
    for nm, mm in (("cap 25", t25), ("no cap", np.ones(n, bool)),
                   (f"cap 25 without the worst date ({S['dates'][wd]}, {dsum[wd]:+,.0f} $)", t25 & nd_), (f"no cap without that date", nd_),
                   (f"cap 25 without the worst coin ({S['syms'][wc]}, {csum[wc]:+,.0f} $)", t25 & nc_), ("no cap without that coin", nc_),
                   ("cap 25 without both", t25 & nd_ & nc_), ("no cap without both", nd_ & nc_),
                   ("alone in its 10 minutes (no cap)", nco == 1), ("2 – 9 coins in its 10 minutes (no cap)", (nco >= 2) & (nco <= 9)), (">= 10 coins (no cap)", nco >= 10)):
        if mm.any():
            P(f"| {nm} | {int(mm.sum())} | {cell(S, mm, net)} | {cell(S, mm, B, ' $', 2)} | {B[mm].sum():+,.0f} $ |")
    cs = np.sort(np.bincount(S["sym"], weights=B, minlength=len(S["syms"])))
    P(f"\n- Line B by coin, no cap: worst 5 coins {', '.join(f'{x:+,.0f}' for x in cs[:5])} $; best 5 {', '.join(f'{x:+,.0f}' for x in cs[-5:])} $; coins above / below zero {int((cs > 0).sum())} / {int((cs < 0).sum())}.")

    P("\n## G. Lines A and B at 500 $ (cap 25 | no cap): the size a fill gets\n")
    for rn, r in (("cap 25", r25), ("no cap", allr)):
        w = r[S["cls"][r] == 1]
        ls = r[net[r] <= 0]
        szw = np.minimum(np.minimum(500.0, S["capA"][w]), np.nan_to_num(S["capX"][w], nan=0.0))
        P(f"- {rn}: line A {A[r].mean():+.2f} $ a fill (sum {A[r].sum():+,.0f} $), line B {B[r].mean():+.2f} $ (sum {B[r].sum():+,.0f} $); exits at the centre {len(w)}: entry size {np.minimum(500.0, S['capA'][w]).mean():.0f} $, "
          f"size after the exit capacity {szw.mean():.0f} $, exits with capacity under 100 $ {int((np.nan_to_num(S['capX'][w], nan=0.0) < 100).sum())}; fills at or below zero {len(ls)}: size {np.minimum(500.0, S['capA'][ls]).mean():.0f} $; "
          f"A − B on the exits at the centre {(A[w] - B[w]).sum():+,.0f} $.")


def coins(name, SS, ST):
    """Forward by the coin's name: classes fixed on the earlier set SS (line B at 500 $, no cap), read on the later set ST (no cap and under the cap of 25)."""
    seen = {}
    for j, s_ in enumerate(SS["sym"]):
        a = seen.setdefault(SS["syms"][s_], [0, 0.0, 0.0, 0])
        a[0] += 1
        a[1] += SS["B"][j]
        a[2] += SS["net"][j]
        a[3] += int(SS["net"][j] <= -SS["D"][j] / 100)
    z = [0, 0.0, 0.0, 0]
    st = np.array([seen.get(ST["syms"][s_], z) for s_ in ST["sym"]], float)
    nf, bs, ns, bl = st[:, 0], st[:, 1], st[:, 2], st[:, 3]
    n = len(ST["ti"])
    t25 = np.zeros(n, bool)
    t25[admit(ST, np.ones(n, bool), 25)] = True
    worst = {k_ for k_, _ in sorted(seen.items(), key=lambda kv: kv[1][1])[:20]}
    best = {k_ for k_, _ in sorted(seen.items(), key=lambda kv: -kv[1][1])[:20]}
    names = np.array([ST["syms"][s_] for s_ in ST["sym"]])
    P(f"\n# Coins, forward: {name}. Earlier set: {len(seen)} coins with a D1 fill, {sum(1 for v in seen.values() if v[1] > 0)} with line B above zero\n")
    P("| class of the coin on the earlier set | coins in the later set | fills, no cap | net / fill | B at 500 $ / fill [coin-days] [dates] | B sum | fills under the cap of 25 | their B / fill | their B sum |")
    P("|---|---|---|---|---|---|---|---|---|")
    rows = [("no D1 fill earlier", nf == 0), ("1 – 9 fills earlier", (nf >= 1) & (nf <= 9)), ("10 – 49 fills earlier", (nf >= 10) & (nf <= 49)), (">= 50 fills earlier", nf >= 50),
            ("line B sum earlier > 0", (nf > 0) & (bs > 0)), ("line B sum earlier <= 0", (nf > 0) & (bs <= 0)), ("net % sum earlier > 0", (nf > 0) & (ns > 0)), ("net % sum earlier <= 0", (nf > 0) & (ns <= 0)),
            ("no big loss earlier (with fills)", (nf > 0) & (bl == 0)), ("1 – 2 big losses earlier", (bl >= 1) & (bl <= 2)), (">= 3 big losses earlier", bl >= 3),
            ("the 20 worst coins earlier by line B", np.isin(names, list(worst))), ("the 20 best coins earlier by line B", np.isin(names, list(best))), ("all", np.ones(n, bool))]
    for nm, mm in rows:
        if mm.any():
            c = mm & t25
            P(f"| {nm} | {len(set(names[mm].tolist()))} | {int(mm.sum())} | {ST['net'][mm].mean():+.3f} % | {cell(ST, mm, ST['B'], ' $', 2)} | {ST['B'][mm].sum():+,.0f} $ | {int(c.sum())} | "
              + (f"{ST['B'][c].mean():+.2f} $ | {ST['B'][c].sum():+,.0f} $ |" if c.any() else "n/a | n/a |"))

    for nm, mm in rows[:4]:
        if mm.any():
            per = {}
            for j in np.flatnonzero(mm):
                per[names[j]] = per.get(names[j], 0.0) + ST["B"][j]
            o = sorted(per.items(), key=lambda kv: kv[1])
            wn = names == o[0][0]
            P(f"\n- {nm}: coins above / below zero on the later set {sum(1 for _, v in o if v > 0)} / {sum(1 for _, v in o if v < 0)}; worst 3: {', '.join(f'{k_} {v:+,.0f} $' for k_, v in o[:3])}; best 3: "
              f"{', '.join(f'{k_} {v:+,.0f} $' for k_, v in o[-3:])}; without its worst coin: {int((mm & ~wn).sum())} fills, {ST['net'][mm & ~wn].mean():+.3f} %, B {ST['B'][mm & ~wn].mean():+.2f} $ a fill (sum {ST['B'][mm & ~wn].sum():+,.0f} $); "
              f"under the cap of 25 without it: {int((mm & ~wn & t25).sum())} fills, B {ST['B'][mm & ~wn & t25].mean():+.2f} $ (sum {ST['B'][mm & ~wn & t25].sum():+,.0f} $).")
    lt = nf < 50
    al = admit(ST, lt, 25)
    P(f"\n- Coins with fewer than 50 earlier fills (none included), the cap of 25 applied to their own fills: {len(al)} fills, net {cell(ST, al, ST['net'])}, B at 500 $ {cell(ST, al, ST['B'], ' $', 2)}, sum {ST['B'][al].sum():+,.0f} $, "
          f"label {label(ST, al)}; no cap: {int(lt.sum())} fills, B {cell(ST, lt, ST['B'], ' $', 2)}, sum {ST['B'][lt].sum():+,.0f} $, peak open {peak(ST, np.flatnonzero(lt))}.")
    days = {}
    for j in range(len(SS["ti"])):
        days.setdefault(SS["syms"][SS["sym"][j]], set()).add(int(SS["u_cd"][j]))
    P(f"- Earlier set: coins with >= 50 fills {sum(1 for v in seen.values() if v[0] >= 50)} of {len(seen)}, their fills {sum(v[0] for v in seen.values() if v[0] >= 50)} of {len(SS['ti'])}, "
      f"their line B sum earlier {sum(v[1] for v in seen.values() if v[0] >= 50):+,.0f} $ of {SS['B'].sum():+,.0f} $; coin-days with a fill per such coin (mean) {np.mean([len(days[k_]) for k_, v in seen.items() if v[0] >= 50]):.1f}.")


def main(out_w, out5, out4, mode="all"):
    N, meta, _, _ = win.load_many([out_w])
    if mode == "coins":
        SW = mk(N["E"], meta, np.ones(len(meta), bool))
        del N
        N5, meta5, _, _ = p5.load5(out5)
        U = p5.assemble(N5, meta5, out4)[0]
        grp = np.array([m_["grp"] for m_ in U["meta"]])
        SH, SA = mk(U["E"], U["meta"], np.isin(grp, ["i", "b"])), mk(U["E"], U["meta"], grp == "a")
        coins("H1 (12.2025 – 05.2026) → a (06 – 13.11.2026), both seen", SH, SA)
        coins("H1 + a (seen, <= 13.11.2026) → the window 14.11 – 13.12.2026", mk(U["E"], U["meta"], np.ones(len(U["meta"]), bool)), SW)
        return
    section("W = the window 14.11 – 13.12.2026", mk(N["E"], meta, np.ones(len(meta), bool)))
    del N
    N5, meta5, _, _ = p5.load5(out5)
    U = p5.assemble(N5, meta5, out4)[0]
    grp = np.array([m_["grp"] for m_ in U["meta"]])
    section("H1 = sets i + b, 12.12.2025 – 31.05.2026 (seen)", mk(U["E"], U["meta"], np.isin(grp, ["i", "b"])))
    section("a = 06 – 13.11.2026 (seen)", mk(U["E"], U["meta"], grp == "a"))


if __name__ == "__main__":
    main(*sys.argv[1:5])
