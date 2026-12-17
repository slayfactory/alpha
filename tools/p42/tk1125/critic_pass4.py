#!/usr/bin/env python3
"""TK-1125, turbo-critic reading of pass 4: read-only arithmetic on the stored pass-4 events (`/data/tk1125/out-p4`), no tape, no new fills.

What the record `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` («Reading of pass 4») needs and the pass-4 report does not print, for the cell D
(buy under, level >= 4 % from the centre, any state) and its mirror (sell over), on set a (7 575 coin-days, 06 - 13.11.2026) and set b (2 000 coin-days, 12.2025 - 05.2026):
the trim from both ends, where the sum sits by the number of fills of the coin-day, and what the bot could know BEFORE each fill - the ordinal of the fill on the coin-day,
the last visible outcome of the same cell on the coin-day (his «реакция на возврат» in its cheapest form: the coin showed a return / a time-out), the positions still open,
the state 60 s before, the rung's own last-10 key, the coin's own earlier coin-days (the per-coin mode), and the largest number of positions open at once.
Every split below is a description found after the look (labels: a lead), not a trial of the three fixed cells.

  srv: nice -n 19 /data/tk592/venv/bin/python critic_pass4.py /data/tk1125/out-p4 > critic-reading.txt
"""
import sys

import numpy as np

import unpicked as up
import wick_armed as wa

DMIN = 400.0
LI, LMS = 2, 4.0          # latency index of wa.LATS and its ms
XD, TWC = 6 + 18, 18      # the same-depth twin block of X (pass4.py)
DAY = 86_400_000.0


def main(out):
    E, T, X, meta, planned, wall = up.load_set(out)
    cd = E[:, wa.NCOL].astype(int)
    nd = len(meta)
    grp_cd = np.array([m.get("grp", "all") for m in meta])
    if "a" not in set(grp_cd):
        grp_cd[:] = "all"                                # the stored events of pass 2 / pass 3: one set
    sym_cd = np.array([m["sym"] for m in meta])
    date_cd = np.array([m["date"] for m in meta])
    mon_cd = np.array([d[:7] for d in date_cd])
    dnum_cd = np.array([np.datetime64(d).astype("datetime64[D]").astype(int) for d in date_cd])
    side, k, ti = E[:, 0], E[:, 1], E[:, 2]
    _, netb, cls, D = wa.outcome(E, LI)
    net = netb / 100.0                                   # % of the notional of one limit
    dt = E[:, 12 + 6 * LI + 2]
    lag60 = X[:, 4] if X is not None and X.shape[1] > 4 else np.full(len(E), np.nan)
    b500 = up.line_ab(dict(E=E), 500.0, "B")
    r10 = wa.last10(E, cd, LMS)
    twin = up.twin_net(X[:, XD:XD + TWC], side, D, LI) / 100.0 if X is not None and X.shape[1] >= XD + TWC else np.full(len(E), np.nan)
    end = ti + np.where((cls == 1) | (cls == 3), np.nan_to_num(dt, nan=wa.TIMEOUT), DAY) + LMS   # the moment the outcome is known to the bot; open at the day end = never
    P = print
    # the same rung (coin-day, side, k) still holds an EARLIER fill at L 4 ms: the fill code re-arms a rung on the L = 0 outcome, so the L 4 ms line can stack fills on one rung
    busy = np.zeros(len(E), bool)
    key = cd.astype(np.int64) * 10 + (k == 8) * 1 + (k == 16) * 2 + (side < 0) * 5
    order_ = np.lexsort((ti, key))
    for gi in np.split(order_, np.flatnonzero(np.diff(key[order_])) + 1):
        if len(gi) > 1:
            busy[gi[1:]] = np.maximum.accumulate(end[gi])[:-1] >= ti[gi[1:]]

    for g in [x for x in ("a", "b", "all") if x in set(grp_cd)]:
        gcd = np.flatnonzero(grp_cd == g)
        ng = len(gcd)
        pos = np.full(nd, -1)
        pos[gcd] = np.arange(ng)
        months = sorted(set(mon_cd[gcd]))
        inset = grp_cd[cd] == g
        mon = mon_cd[cd]
        rgen = np.random.default_rng(11)
        IDX = [rgen.integers(0, ng, size=(250, ng)) for _ in range(8)]

        def line(label, mm, tw=False):
            n = int(mm.sum())
            if n == 0:
                return f"  {label:<58} fills 0"
            s = np.bincount(pos[cd[mm]], weights=net[mm], minlength=ng)
            c = np.bincount(pos[cd[mm]], minlength=ng).astype(float)
            r = np.concatenate([s[i].sum(axis=1) / np.maximum(c[i].sum(axis=1), 1) for i in IDX])
            lo, hi = np.percentile(r, [5, 95])
            ms = [net[mm & (mon == m_)].sum() for m_ in months]
            l3 = mm & np.isin(mon, months[-3:])
            tot = s.sum()
            best = f"{s.max() / tot * 100:.0f}%" if tot > 0 else "n/a"
            bm = f"{max(ms) / tot * 100:.0f}%" if tot > 0 else "n/a"
            t10 = f"{np.sort(net[mm])[-10:].sum() / tot * 100:.0f}%" if tot > 0 else "n/a"
            bmon = sum(b500[mm & (mon == m_)].sum() > 0 for m_ in months)
            txt = (f"  {label:<58} fills {n:>6} cd {int((c > 0).sum()):>5} net/fill {net[mm].mean():+.3f} % [{lo:+.3f}, {hi:+.3f}] sum {tot:+9.1f} months>0 {sum(x > 0 for x in ms)}/{len(months)} "
                   f"last3 {net[l3].mean() if l3.any() else float('nan'):+.3f} ({int(l3.sum())}) best-cd {best} best-month {bm} top-10 fills {t10} B500 {b500[mm].mean():+.2f} $ (months>0 {bmon}/{len(months)}) wins {int((cls[mm] == 1).sum()) / n * 100:.0f}% big {int((net[mm] < -2).sum()) / n * 100:.0f}%")
            if tw:
                ok = mm & ~np.isnan(twin)
                txt += f" real-twin(same depth) {net[ok].mean() - twin[ok].mean():+.3f}" if ok.any() else ""
            return txt

        P(f"\n===== set {g} · the 8 d cells of the rule, by the same-rung stack =====")
        P(f"  coin-days of the set with >= 1 stacked fill of any rung, either side: {len(set(cd[busy & inset]))} of {ng}; stacked fills {int((busy & inset).sum())} of {int(inset.sum())}")
        for nm, mm in (("S 8 d, range >= 30 % 60 s before", (side == 1) & (k == 8) & (lag60 >= 30) & inset), ("W 8 d, range >= 10 % at the fill", (side == 1) & (k == 8) & (E[:, 5] >= 10) & inset)):
            P(line(nm + " · all", mm))
            P(line(nm + " · same rung free", mm & ~busy))
            P(line(nm + " · same rung still open (stacked)", mm & busy))
        for cname, cell in (("D buy under, level >= 4 %", (side == 1) & (D >= DMIN) & inset), ("sell over, level >= 4 %", (side == -1) & (D >= DMIN) & inset)):
            P(f"\n===== set {g} ({ng} coin-days, {months[0]} .. {months[-1]}) · {cname} =====")
            P(line("all", cell, tw=cname[0] == "D"))
            P(line("   same rung free at L 4 ms (the tool's «one fill per rung»)", cell & ~busy, tw=cname[0] == "D"))
            P(line("   same rung still open at L 4 ms (stacked)", cell & busy))
            idx = np.flatnonzero(cell)
            s_cd = np.bincount(cd[idx], weights=net[idx], minlength=nd)
            c_cd = np.bincount(cd[idx], minlength=nd)
            has = np.flatnonzero(c_cd > 0)
            o = has[np.argsort(s_cd[has])]
            P("  1. trim (net / fill %): n | without the best n | without the worst n | without both")
            for n_ in (1, 2, 5, 10, 20, 50):
                def wo(drop):
                    keep = np.setdiff1d(has, drop)
                    return s_cd[keep].sum() / max(c_cd[keep].sum(), 1)
                P(f"     {n_:>3} | {wo(o[-n_:]):+.3f} | {wo(o[:n_]):+.3f} | {wo(np.concatenate([o[-n_:], o[:n_]])):+.3f}")
            P(f"     coin-days with a fill {len(has)}, positive {int((s_cd[has] > 0).sum())}; coins {len(set(sym_cd[has]))}")
            P("  2. where the sum sits: coin-days by the number of the cell's fills on the coin-day (known only after the day)")
            for lo_, hi_ in ((1, 3), (4, 10), (11, 30), (31, 10 ** 9)):
                sel = has[(c_cd[has] >= lo_) & (c_cd[has] <= hi_)]
                if len(sel):
                    P(f"     fills {lo_}-{hi_ if hi_ < 10 ** 9 else 'inf'}: coin-days {len(sel)}, fills {int(c_cd[sel].sum())}, sum {s_cd[sel].sum():+.1f}, net/fill {s_cd[sel].sum() / c_cd[sel].sum():+.3f}, positive coin-days {int((s_cd[sel] > 0).sum())}")
            # ---- what the bot could know before the fill, per coin-day
            ordn = np.zeros(len(E), int)
            lastc = np.zeros(len(E), int)          # 0 no visible outcome of the cell on the coin-day, 1 the last visible one was a return, 2 a time-out
            anyto = np.zeros(len(E), bool)
            nto = np.zeros(len(E), int)
            nopen = np.zeros(len(E), int)
            order = idx[np.lexsort((ti[idx], cd[idx]))]
            cuts = np.flatnonzero(np.diff(cd[order])) + 1
            peak_cd = 0
            for gi in np.split(order, cuts):
                t_, e_, c_ = ti[gi], end[gi], cls[gi]
                for j in range(len(gi)):
                    ordn[gi[j]] = j + 1
                    vis = np.flatnonzero(e_[:j] < t_[j])
                    nopen[gi[j]] = j - len(vis)
                    if len(vis):
                        lv = vis[np.argmax(e_[vis])]
                        lastc[gi[j]] = 1 if c_[lv] == 1 else 2
                        nto[gi[j]] = int((c_[vis] == 3).sum())
                        anyto[gi[j]] = nto[gi[j]] > 0
                peak_cd = max(peak_cd, int(nopen[gi].max()) + 1)
            P("  3. the ordinal of the fill among the cell's fills of the coin-day (known before the fill)")
            for lo_, hi_ in ((1, 1), (2, 3), (4, 10), (11, 30), (31, 10 ** 9)):
                P(line(f"   ordinal {lo_}-{hi_ if hi_ < 10 ** 9 else 'inf'}", cell & (ordn >= lo_) & (ordn <= hi_)))
            P("  4. the last VISIBLE outcome of the cell on the coin-day (resolved + 4 ms before this fill)")
            P(line("   no visible outcome yet (resting blind)", cell & (lastc == 0)))
            P(line("   the last visible outcome was a return", cell & (lastc == 1)))
            P(line("   the last visible outcome was a time-out", cell & (lastc == 2)))
            P(line("   no visible time-out so far on the coin-day", cell & ~anyto))
            P(line("   >= 1 visible time-out so far (kill rule drops)", cell & anyto))
            P(line("   >= 2 visible time-outs so far", cell & (nto >= 2)))
            P(line("   no time-out so far AND a return seen (virtual row)", cell & ~anyto & (lastc == 1)))
            P("  5. the cell's positions of the coin still open at the fill")
            P(line("   open 0", cell & (nopen == 0)))
            P(line("   open 1-2", cell & (nopen >= 1) & (nopen <= 2)))
            P(line("   open >= 3", cell & (nopen >= 3)))
            P(line("   open 0 and no visible time-out so far (flat, not burned)", cell & (nopen == 0) & ~anyto, tw=cname[0] == "D"))
            P(line("   open 0, no time-out so far, range 60 s before < 10 %", cell & (nopen == 0) & ~anyto & (lag60 < 10)))
            P(f"     largest number of the cell's positions open at once on one coin-day: {peak_cd}")
            P("  6. the state 60 s before the fill (trailing 60-min range) and the rung")
            P(line("   range 60 s before < 10 % (the fall makes the state)", cell & (lag60 < 10), tw=cname[0] == "D"))
            P(line("   range 60 s before >= 10 % (already in state)", cell & (lag60 >= 10), tw=cname[0] == "D"))
            P(line("   range 60 s before unknown (first minutes)", cell & np.isnan(lag60)))
            q = cell & (lag60 < 10)
            qi = np.flatnonzero(q)
            if len(qi):
                sq = np.bincount(cd[qi], weights=net[qi], minlength=nd)
                cq = np.bincount(cd[qi], minlength=nd)
                hq = np.flatnonzero(cq > 0)
                oq = hq[np.argsort(sq[hq])]
                P("     < 10 %: best 5 coin-days " + "; ".join(f"{sym_cd[c]} {date_cd[c]} ({cq[c]} fills, {sq[c]:+.1f})" for c in oq[::-1][:5]))
                P("     < 10 %: worst 5 coin-days " + "; ".join(f"{sym_cd[c]} {date_cd[c]} ({cq[c]} fills, {sq[c]:+.1f})" for c in oq[:5]))
                for n_ in (5, 10):
                    keep = np.setdiff1d(hq, np.concatenate([oq[-n_:], oq[:n_]]))
                    P(f"     < 10 %: without the best and the worst {n_} coin-days {sq[keep].sum() / max(cq[keep].sum(), 1):+.3f} ({int(cq[keep].sum())} fills); without the best {n_} {sq[np.setdiff1d(hq, oq[-n_:])].sum() / max(cq[np.setdiff1d(hq, oq[-n_:])].sum(), 1):+.3f}")
                P(line("   < 10 % and no visible time-out so far", q & ~anyto))
                P(line("   < 10 % and ordinal 1-3", q & (ordn <= 3)))
                P("     < 10 % by month: " + " ".join(f"{m_} {net[q & (mon == m_)].sum():+.0f} ({int((q & (mon == m_)).sum())})" for m_ in months))
            for kk in (4, 8, 16):
                P(line(f"   rung {kk} d", cell & (k == kk)))
            P("  7. the rung's own last-10 key (returns later than 4 ms among its last 10 visible outcomes on the coin-day)")
            P(line("   no key (< 10 visible outcomes)", cell & np.isnan(r10)))
            P(line("   key < 0.5", cell & (r10 < 0.5)))
            P(line("   key 0.5-0.8", cell & (r10 >= 0.5) & (r10 < 0.8)))
            P(line("   key >= 0.8", cell & (r10 >= 0.8)))
            # ---- the per-coin mode: the coin's own EARLIER coin-days (both sets pooled, by date)
            allc = np.flatnonzero((side == (1 if cname[0] == "D" else -1)) & (D >= DMIN) & (grp_cd[cd] != "ctl"))
            S_all = np.bincount(cd[allc], weights=net[allc], minlength=nd)
            C_all = np.bincount(cd[allc], minlength=nd)
            prior_s = np.zeros(nd)
            prior_n = np.zeros(nd)
            prior_d = np.zeros(nd)
            ab = np.flatnonzero(grp_cd != "ctl")
            for s_ in set(sym_cd[ab]):
                ci = ab[sym_cd[ab] == s_]
                ci = ci[np.argsort(dnum_cd[ci], kind="stable")]
                cs_, cn_ = np.cumsum(S_all[ci]), np.cumsum(C_all[ci])
                cdy = np.cumsum(C_all[ci] > 0)
                # strictly earlier dates only
                dn = dnum_cd[ci]
                first = np.searchsorted(dn, dn, side="left")
                prior_s[ci] = np.where(first > 0, cs_[np.maximum(first - 1, 0)], 0.0)
                prior_n[ci] = np.where(first > 0, cn_[np.maximum(first - 1, 0)], 0.0)
                prior_d[ci] = np.where(first > 0, cdy[np.maximum(first - 1, 0)], 0.0)
            ps, pn, pd_ = prior_s[cd], prior_n[cd], prior_d[cd]
            P("  8. the per-coin mode: the coin's own earlier coin-days of this cell (sets a and b pooled, earlier dates only)")
            P(line("   no earlier fill of the coin", cell & (pn == 0)))
            P(line("   earlier sum > 0", cell & (pn > 0) & (ps > 0)))
            P(line("   earlier sum <= 0", cell & (pn > 0) & (ps <= 0)))
            P(line("   earlier >= 3 coin-days with a fill, sum > 0", cell & (pd_ >= 3) & (ps > 0)))
            P(line("   earlier >= 3 coin-days with a fill, sum <= 0", cell & (pd_ >= 3) & (ps <= 0)))
            # coins: halves of the set
            h1 = np.isin(mon, months[:3])
            coins = {}
            for c_ in has:
                a_, n_ = coins.setdefault(sym_cd[c_], [[0.0, 0], [0.0, 0]])[0 if mon_cd[c_] in months[:3] else 1], None
                a_[0] += s_cd[c_]
                a_[1] += c_cd[c_]
            both = [(v[0][0] / v[0][1], v[1][0] / v[1][1]) for v in coins.values() if v[0][1] >= 5 and v[1][1] >= 5]
            if len(both) >= 5:
                x, y = np.array(both).T
                rk = lambda z: np.argsort(np.argsort(z)).astype(float)
                P(f"     coins with >= 5 fills in each half of the set: {len(both)}; same sign in both halves {int(((x > 0) == (y > 0)).sum())}; first half > 0: {int((x > 0).sum())}, of them second half > 0: {int(((x > 0) & (y > 0)).sum())}; "
                  f"first half <= 0: {int((x <= 0).sum())}, of them second half > 0: {int(((x <= 0) & (y > 0)).sum())}; rank correlation {np.corrcoef(rk(x), rk(y))[0, 1]:+.2f}")
            # ---- largest number of the cell's positions open at once over the set (all coins)
            t0 = ti[idx]                                                   # ti is epoch ms
            t1 = np.minimum(end[idx], (np.floor(ti[idx] / DAY) + 1) * DAY)
            ev = np.concatenate([np.stack([t0, np.ones(len(idx))], 1), np.stack([t1, -np.ones(len(idx))], 1)])
            ev = ev[np.lexsort((ev[:, 1], ev[:, 0]))]
            run_ = np.cumsum(ev[:, 1])
            pk = int(np.argmax(run_))
            P(f"  9. largest number of the cell's positions open at once over the set (all coins of the set): {int(run_[pk])} on {np.datetime64(int(ev[pk, 0] // DAY), 'D')}")


if __name__ == "__main__":
    main(sys.argv[1])
