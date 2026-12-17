#!/usr/bin/env python3
"""TK-1125, turbo-critic reading of pass 3: read-only arithmetic on the stored pass-3 events (`/data/tk1125/out-unp`), no tape, no new fills.

What the record `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` («Reading of pass 3») needs and the pass-3 report does not print:
the best coin-days by name, the same sum grouped by calendar date and by coin, the interval when the resampled unit is the calendar date or the coin,
the months without the best coin-days, the two halves of the window, the size at which line B crosses zero, and what one month of the same population can see.

  srv: nice -n 19 /data/tk592/venv/bin/python critic_pass3.py /data/tk1125/out-unp
       nice -n 19 /data/tk592/venv/bin/python critic_pass3.py prior /data/tk1125/out-armed     (the depth-in-% cut re-read on the pass-2 events)
"""
import sys

import numpy as np
import pandas as pd

import unpicked as up
import wick_armed as wa

MK, TK = wa.MK, wa.TK


def main(out):
    E, T, X, meta, planned, wall = up.load_set(out)
    cd = E[:, wa.NCOL].astype(int)
    sym = np.array([m["sym"] for m in meta])[cd]
    date = np.array([m["date"] for m in meta])[cd]
    month = np.array([d[:7] for d in date])
    side, k, rng = E[:, 0], E[:, 1], E[:, 5]
    gross, net, cls, D = wa.outcome(E, 2)
    nd = len(meta)
    A = dict(E=E, cd=cd)
    months = sorted(set(month))
    early = np.isin(month, months[:3])
    tw_ok = ~np.isnan(T[:, 0])
    tc, txp, ttk, ent = T[:, 2 + 4 * 2], T[:, 3 + 4 * 2], T[:, 5 + 4 * 2], T[:, 0]
    with np.errstate(invalid="ignore", divide="ignore"):
        gt = np.where(tc == 1, D, side * (txp - ent) / ent * 1e4)
        nt = gt - np.where(tc == 1, MK + np.where(ttk == 1, TK, MK), MK + TK)

    def boot_by(m, val, key, reps=4000, seed=7, n=None):
        """Ratio of sums over resampled groups of `key` (all groups that hold a drawn coin-day, fills or not)."""
        allk = pd.Series(np.array([mm[key] for mm in meta]) if key in ("sym", "date") else np.arange(nd))
        if key == "cd":
            g = cd
            ng = nd
        else:
            codes, uniq = pd.factorize(allk)
            lut = dict(zip(uniq, range(len(uniq))))
            g = np.array([lut[x] for x in (sym if key == "sym" else date)])
            ng = len(uniq)
        s = np.bincount(g[m], weights=val[m], minlength=ng)
        c = np.bincount(g[m], minlength=ng)
        idx = np.random.default_rng(seed).integers(0, ng, size=(reps, n or ng))
        r = s[idx].sum(axis=1) / np.maximum(c[idx].sum(axis=1), 1)
        return np.percentile(r, [5, 95]), float((r > 0).mean()), ng

    def cell(name, m):
        print(f"\n=== {name}: fills {int(m.sum())}, sum {net[m].sum() / 100:+.1f} % of one limit, net / fill {net[m].mean() / 100:+.3f} %")
        tot = net[m].sum()
        cs = pd.Series(net[m]).groupby(cd[m]).sum().sort_values(ascending=False)
        cn = pd.Series(net[m]).groupby(cd[m]).count()
        print("best 8 coin-days: sym date | fills | sum % | share of the sum | wins / small / big | fills at range >= 30 % | twin sum % | hours >= 10 % / >= 30 % | day range %")
        for c_ in cs.head(8).index:
            mm = m & (cd == c_)
            w = int((cls[mm] == 1).sum())
            b = int(((cls[mm] != 1) & (net[mm] <= -D[mm])).sum())
            print(f"  {meta[c_]['sym']} {meta[c_]['date']} | {int(mm.sum())} | {net[mm].sum() / 100:+.1f} | {net[mm].sum() / tot:.0%} | {w} / {int(mm.sum()) - w - b} / {b} | {int((rng[mm] >= 30).sum())} | "
                  f"{np.nansum(nt[mm & tw_ok]) / 100:+.1f} | {meta[c_]['h10']:.1f} / {meta[c_]['h30']:.1f} | {meta[c_]['day_rng']}")
        print("worst 5 coin-days:")
        for c_ in cs.tail(5).index:
            mm = m & (cd == c_)
            print(f"  {meta[c_]['sym']} {meta[c_]['date']} | {int(mm.sum())} | {net[mm].sum() / 100:+.1f} | hours {meta[c_]['h10']:.1f} / {meta[c_]['h30']:.1f}")
        for nb in (1, 2, 3, 5, 10, 20):
            keep = m & ~np.isin(cd, list(cs.head(nb).index))
            both = keep & ~np.isin(cd, list(cs.tail(nb).index))
            print(f"  without the best {nb} coin-days: {net[keep].mean() / 100:+.3f} % ({int(keep.sum())} fills); without the best {nb} and the worst {nb}: {net[both].mean() / 100:+.3f} % ({int(both.sum())})")
        ds = pd.Series(net[m]).groupby(date[m]).sum().sort_values(ascending=False)
        ss = pd.Series(net[m]).groupby(sym[m]).sum().sort_values(ascending=False)
        print(f"  calendar dates with a fill {len(ds)}, best 5 dates {ds.head(5).sum() / tot:.0%} of the sum: " + ", ".join(f"{d} {v / 100:+.0f}" for d, v in ds.head(5).items()))
        print(f"  coins with a fill {len(ss)}, best 5 coins {ss.head(5).sum() / tot:.0%}: " + ", ".join(f"{d} {v / 100:+.0f}" for d, v in ss.head(5).items()))
        top5 = list(cs.head(5).index)
        print("  by month, all | without the best 5 coin-days (sum % of one limit, fills):")
        for mo in months:
            a = m & (month == mo)
            b = a & ~np.isin(cd, top5)
            print(f"    {mo}: {net[a].sum() / 100:+.1f} ({int(a.sum())}) | {net[b].sum() / 100:+.1f} ({int(b.sum())})")
        for nm, mk_ in (("first three months", early), ("last three months", ~early)):
            a = m & mk_
            (lo, hi), ppos, _ = boot_by(a, net, "cd")
            print(f"  {nm}: {int(a.sum())} fills, net / fill {net[a].mean() / 100:+.3f} % [{lo / 100:+.3f}, {hi / 100:+.3f}] (coin-day resample), twin {np.nanmean(nt[a & tw_ok]) / 100:+.3f} %")
        for key in ("cd", "date", "sym"):
            (lo, hi), ppos, ng = boot_by(m, net, key)
            print(f"  90 % interval, unit = {key} ({ng} units): [{lo / 100:+.3f}, {hi / 100:+.3f}] %, share of resamples > 0: {ppos:.1%}")
        print("  money per fill, $ (line A | line B) [90 % by coin-day], months > 0 of 6 on B:")
        for Xs in (100, 200, 300, 500, 1000):
            a_, b_ = up.line_ab(A, Xs, "A"), up.line_ab(A, Xs, "B")
            (la, ha), _, _ = boot_by(m, a_, "cd")
            (lb, hb), _, _ = boot_by(m, b_, "cd")
            mp = sum(1 for mo in months if b_[m & (month == mo)].sum() > 0)
            keep = m & ~np.isin(cd, top5)
            print(f"    limit {Xs} $: A {a_[m].mean():+.2f} [{la:+.2f}, {ha:+.2f}] | B {b_[m].mean():+.2f} [{lb:+.2f}, {hb:+.2f}], months {mp}; per 1 000 $ of the limit A {a_[m].mean() * 1000 / Xs:+.2f} B {b_[m].mean() * 1000 / Xs:+.2f}; "
                  f"B without the best 5 coin-days {b_[keep].mean():+.2f}")
        # what one month of the whole population (about 1 450 coin-days) can see: resample 1 450 coin-days from all, and from the last three months only
        (lo, hi), ppos, _ = boot_by(m, net, "cd", n=1450)
        print(f"  one month = 1 450 coin-days drawn from these 1 000: 90 % [{lo / 100:+.3f}, {hi / 100:+.3f}] %, share > 0 {ppos:.1%}")
        late_cd = np.array([i for i, mm in enumerate(meta) if mm["date"][:7] in months[3:]])
        s = np.bincount(cd[m], weights=net[m], minlength=nd)[late_cd]
        c = np.bincount(cd[m], minlength=nd)[late_cd]
        idx = np.random.default_rng(11).integers(0, len(late_cd), size=(4000, 1450))
        r = s[idx].sum(axis=1) / np.maximum(c[idx].sum(axis=1), 1)
        print(f"  the same from the last three months only ({len(late_cd)} coin-days): 90 % [{np.percentile(r, 5) / 100:+.3f}, {np.percentile(r, 95) / 100:+.3f}] %, share > 0 {(r > 0).mean():.1%}")

    ins = rng >= 10
    lag60 = X[:, 4] >= 10
    cell("8 d buy under, range >= 10 % at the fill", (k == 8) & (side == 1) & ins)
    cell("8 d buy under, range >= 10 % 60 s BEFORE the fill (any tag at the fill)", (k == 8) & (side == 1) & lag60)
    cell("8 d buy under, range >= 30 % at the fill", (k == 8) & (side == 1) & (rng >= 30))
    cell("8 d buy under, range 10-30 % at the fill", (k == 8) & (side == 1) & ins & (rng < 30))
    cell("16 d buy under, range >= 10 % at the fill", (k == 16) & (side == 1) & ins)
    cell("8 + 16 d buy under, range >= 10 % at the fill", (k >= 8) & (side == 1) & ins)
    cell("8 d sell over, range >= 10 % at the fill", (k == 8) & (side == -1) & ins)
    cell("8 d both sides, range >= 10 % at the fill", (k == 8) & ins)
    cell("4 d both sides, range >= 10 % at the fill", (k == 4) & ins)
    lag600 = X[:, 5] >= 10
    cell("8 d buy under, range >= 30 % 60 s BEFORE the fill (any tag at the fill)", (k == 8) & (side == 1) & (X[:, 4] >= 30))
    cell("8 d buy under, range >= 30 % 600 s BEFORE the fill (any tag at the fill)", (k == 8) & (side == 1) & (X[:, 5] >= 30))
    cell("4 d buy under, range >= 30 % at the fill", (k == 4) & (side == 1) & (rng >= 30))
    cell("4 d buy under, range >= 30 % 60 s BEFORE the fill (any tag at the fill)", (k == 4) & (side == 1) & (X[:, 4] >= 30))
    cell("4 + 8 + 16 d buy under, range >= 30 % at the fill", (side == 1) & (rng >= 30))
    # the coin's own history as the bot could know it (pass 2's last-10 key: share of returns later than L among the last 10 resolved fills of the same rung), L 4 ms
    r10 = wa.last10(E, cd, 4)
    ake = (sym == "AKEUSDT") & (date == "2026-07-18")
    print("\n=== last-10 key (wa.last10, L 4 ms) on in-state fills: bucket | fills | net / fill % | the same without AKEUSDT 2026-07-18 (fills, net / fill %)")
    for nm, base in (("8 d buy under", (k == 8) & (side == 1) & ins), ("4 d buy under", (k == 4) & (side == 1) & ins), ("8 d sell over", (k == 8) & (side == -1) & ins), ("4 d sell over", (k == 4) & (side == -1) & ins)):
        for lab, mm in (("no 10 resolved yet", np.isnan(r10)), ("< 0.5", r10 < 0.5), ("0.5-0.8", (r10 >= 0.5) & (r10 < 0.8)), (">= 0.8", r10 >= 0.8)):
            a = base & mm
            b = a & ~ake
            print(f"  {nm} · {lab} | {int(a.sum())} | {(net[a].mean() / 100 if a.any() else float('nan')):+.3f} | {int(b.sum())}, {(net[b].mean() / 100 if b.any() else float('nan')):+.3f}; coin-days {len(set(cd[a]))}")
    # the level's own distance from the centre (known before the fill) against the tag 60 s in advance: is the plus the state or the depth in %
    print("\n=== by the level's distance D (% of price, known in advance) x the range 60 s BEFORE the fill, all depths k: fills | net / fill % | months > 0 | best coin-day share of the sum | coin-days | B at 500 $")
    b5 = up.line_ab(A, 500, "B")
    lt = X[:, 4]
    for sd, sn in ((1, "buy under"), (-1, "sell over")):
        for dl, dh in ((0, 100), (100, 200), (200, 400), (400, 800), (800, 1e9)):
            for tl, th, tn in ((-1, 3, "< 3 %"), (3, 10, "3-10 %"), (10, 30, "10-30 %"), (30, 1e9, ">= 30 %")):
                a = (side == sd) & (D >= dl) & (D < dh) & (lt >= tl) & (lt < th)
                if a.sum() < 5:
                    continue
                cs = pd.Series(net[a]).groupby(cd[a]).sum()
                mp = sum(1 for mo in months if net[a & (month == mo)].sum() > 0)
                print(f"  {sn} · D {dl / 100:g}-{dh / 100:g} % · range {tn} | {int(a.sum())} | {net[a].mean() / 100:+.3f} | {mp} | {(cs.max() / net[a].sum() if net[a].sum() > 0 else float('nan')):.0%} | {len(cs)} | {b5[a].mean():+.2f}")
    for sd, sn in ((1, "buy under"), (-1, "sell over")):
        for dl in (200, 300, 400):
            a = (side == sd) & (D >= dl) & ~np.isnan(lt)
            cell(f"{sn}, level >= {dl / 100:g} % from the centre, any state, all k", a)
    # the population the draw leaves: how the drawn coin-days split by in-state hours on the tape
    h10 = np.array([m["h10"] for m in meta])
    m8 = (k == 8) & (side == 1) & ins
    print("\n=== 8 d buy under in state by the coin-day's in-state hours on the tape (coin-days | fills | sum % | net / fill %)")
    for lo, hi in ((0, 0.5), (0.5, 2), (2, 6), (6, 25)):
        cds = np.where((h10 >= lo) & (h10 < hi))[0]
        mm = m8 & np.isin(cd, cds)
        print(f"  hours [{lo}, {hi}): {len(cds)} | {int(mm.sum())} | {net[mm].sum() / 100:+.1f} | {(net[mm].mean() / 100 if mm.any() else float('nan')):+.3f}")


def prior(out):
    """The depth-in-% cut (found on the 1 000 un-picked coin-days) re-read on the stored pass-2 events: day-picked 159 and random 160 coin-days. Tag = range at the fill (pass 2 has no lagged tag)."""
    E, T, X, meta, planned, wall = up.load_set(out)
    cd = E[:, wa.NCOL].astype(int)
    grp = np.array([m["grp"] for m in meta])[cd]
    month = np.array([m["date"][:7] for m in meta])[cd]
    months = sorted(set(month))
    side, rng = E[:, 0], E[:, 5]
    gross, net, cls, D = wa.outcome(E, 2)
    A = dict(E=E, cd=cd)
    b5, b10 = up.line_ab(A, 500, "B"), up.line_ab(A, 1000, "B")
    nd = len(meta)
    for gn, gm in (("day-picked 159", grp != "new"), ("random 160", grp == "new")):
        print(f"\n=== pass-2 events, {gn}: side · D bucket | fills | net / fill % | months > 0 of {len(months)} | best coin-day share | coin-days | B at 500 $ | B at 1 000 $ | 90 % by coin-day | last three months net / fill % (fills)")
        for sd, sn in ((1, "buy under"), (-1, "sell over")):
            for dl, dh in ((0, 100), (100, 200), (200, 400), (400, 800), (800, 1e9), (400, 1e9)):
                a = gm & (side == sd) & (D >= dl) & (D < dh)
                if a.sum() < 5:
                    continue
                cs = pd.Series(net[a]).groupby(cd[a]).sum()
                mp = sum(1 for mo in months if net[a & (month == mo)].sum() > 0)
                s_ = np.bincount(cd[a], weights=net[a], minlength=nd)
                c_ = np.bincount(cd[a], minlength=nd)
                ids = np.unique(cd[gm])
                idx = np.random.default_rng(5).choice(ids, size=(4000, len(ids)))
                r = s_[idx].sum(axis=1) / np.maximum(c_[idx].sum(axis=1), 1)
                late = a & np.isin(month, months[3:])
                print(f"  {sn} · D {dl / 100:g}-{dh / 100:g} % | {int(a.sum())} | {net[a].mean() / 100:+.3f} | {mp} | {(cs.max() / net[a].sum() if net[a].sum() > 0 else float('nan')):.0%} | {len(cs)} | {b5[a].mean():+.2f} | {b10[a].mean():+.2f} | "
                      f"[{np.percentile(r, 5) / 100:+.3f}, {np.percentile(r, 95) / 100:+.3f}] | {(net[late].mean() / 100 if late.any() else float('nan')):+.3f} ({int(late.sum())})")
            for tl, th, tn in ((-1, 3, "< 3 %"), (3, 10, "3-10 %"), (10, 30, "10-30 %"), (30, 1e9, ">= 30 %")):
                a = gm & (side == sd) & (D >= 400) & (rng >= tl) & (rng < th)
                if a.sum() >= 5:
                    print(f"    {sn} · D >= 4 % · range at the fill {tn} | {int(a.sum())} | {net[a].mean() / 100:+.3f} | B at 500 $ {b5[a].mean():+.2f}")


if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "prior":
        prior(sys.argv[2])
    else:
        main(sys.argv[1])
