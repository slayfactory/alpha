#!/usr/bin/env python3
"""TK-975 Fable critic of D1 (2025 on minute bars), read-only on the stored results.

  python3 critic975d.py <d/bars dir> <v2b/ev dir> <ranks.csv>

1 per-trade match bar model vs tick result on the tick era (fixed cell +200 / 150 / 30 min, top-100, ≤ 38 bps) ·
2 tick stop fills · 3 2025 stress rows · 4 2025 concentration · 5 universe (coins that left the list).
"""
import csv
import datetime as dt
import glob
import os
import sys

import numpy as np

DAY = 86_400_000
CAL0 = (dt.date(2025, 12, 13) - dt.date(1970, 1, 1)).days * DAY
Y1 = ((dt.date(2025, 12, 12) - dt.date(1970, 1, 1)).days + 1) * DAY
J = 5 * 6 + 1 * 3 + 2          # v2b cell (o 200, S 150, τ 1800)
TK, MK = 3.5, 1.4


def net(kind, g, slip_stop=0.0, slip_time=0.0, slip_entry=0.0):
    return g - TK - np.where(kind == 1, MK, TK) - np.where(kind == 2, slip_stop, 0.0) - np.where(kind == 3, slip_time, 0.0) - slip_entry


def boot(nt, day):
    ud, inv = np.unique(day, return_inverse=True)
    s, c = np.bincount(inv, weights=nt), np.bincount(inv)
    k = np.random.default_rng(975).integers(0, len(ud), size=(2000, len(ud)))
    return np.quantile(s[k].sum(1) / c[k].sum(1), [0.025, 0.975])


def main(bdir, tdir, rankcsv):
    B = {}
    for f in sorted(glob.glob(f"{bdir}/*.npy")):
        a = np.load(f)
        if len(a):
            B[os.path.basename(f)[:-4]] = a
    Tk = {}
    for f in sorted(glob.glob(f"{tdir}/*.npz")):
        z = np.load(f)
        if "li" in z.files:
            Tk[str(z["sym"])] = {k: z[k] for k in ("li", "d", "t0", "m60", "rank", "te", "kind", "g", "g250", "off")}

    print("## 1 bar model vs ticks, same touches (tick era to 24.11.2026, top-100, R38)")
    mb, mt, bo, to_, tk_any = [], [], [], [], []
    conf = np.zeros((4, 4), int)
    for sym, a in B.items():
        r = a[(a[:, 0] == 0) & (a[:, 2] >= CAL0)]
        t = Tk.get(sym)
        tmap, amap = {}, {}
        if t is not None:
            top = t["rank"] <= 100
            for i in np.nonzero(top & (t["li"] == 1) & (t["kind"][:, J] >= 1))[0]:
                tmap[(int(t["d"][i]), int(t["t0"][i]) // 60_000)] = i
            for i in np.nonzero(top & (t["li"] == 2) & (t["kind"][:, J] >= 1))[0]:
                amap[(int(t["d"][i]), int(t["t0"][i]) // 60_000)] = i
        used = set()
        for row in r:
            key = (int(row[1]), int(row[2]) // 60_000)
            nb = float(net(row[4], row[5]))
            if key in tmap:
                i = tmap[key]
                used.add(key)
                mb.append(nb)
                mt.append(float(net(t["kind"][i, J], t["g"][i, J] / 1.0)))
                conf[int(row[4]), int(t["kind"][i, J])] += 1
            else:
                bo.append(nb)
                if key in amap:
                    i = amap[key]
                    tk_any.append((float(net(t["kind"][i, J], t["g"][i, J])), float(t["m60"][i])))
        for key, i in tmap.items():
            if key not in used and int(t["t0"][i]) < (dt.date(2026, 11, 25) - dt.date(1970, 1, 1)).days * DAY:
                to_.append(float(net(t["kind"][i, J], t["g"][i, J])))
    mb, mt, bo, to_ = map(np.array, (mb, mt, bo, to_))
    d = mb - mt
    print(f"matched n {len(mb)}: bar {mb.mean():+.2f} vs tick {mt.mean():+.2f} · per-trade diff mean {d.mean():+.2f} sd {d.std():.1f} · |diff| > 20 bps: {np.mean(np.abs(d) > 20) * 100:.0f} %"
          f" · corr {np.corrcoef(mb, mt)[0, 1]:.2f}")
    print("kind confusion rows bar (1 take 2 stop 3 time) × cols tick:\n", conf[1:, 1:])
    print(f"bar only n {len(bo)} mean {bo.mean() if len(bo) else 0:+.2f} · of them found among any-speed tick touches {len(tk_any)}: tick net {np.mean([x[0] for x in tk_any]) if tk_any else 0:+.2f},"
          f" tick 60-s move median {np.median([x[1] for x in tk_any]) if tk_any else 0:.0f} bps, > 80 bps {np.mean([x[1] > 80 for x in tk_any]) * 100 if tk_any else 0:.0f} %")
    print(f"tick only (to 24.11) n {len(to_)} mean {to_.mean() if len(to_) else 0:+.2f}")
    # g scale check
    print("tick g sample (cell J) quantiles:", np.percentile(np.concatenate([t["g"][:, J] for t in Tk.values() if len(t["g"])]), [1, 50, 99]))

    print("\n## 2 tick stop fills, fixed cell, top-100 slow 30-day line")
    gs, g2 = [], []
    kinds = []
    for t in Tk.values():
        s = (t["rank"] <= 100) & (t["li"] == 1) & (t["kind"][:, J] >= 1)
        kinds += list(t["kind"][s, J])
        st = s & (t["kind"][:, J] == 2)
        gs += list(t["g"][st, J])
        g2 += list(t["g250"][st, J])
    gs, g2, kinds = np.array(gs), np.array(g2), np.array(kinds)
    print(f"trades {len(kinds)} takes {int((kinds == 1).sum())} stops {len(gs)} time {int((kinds == 3).sum())} · stop gross mean {gs.mean():+.1f} median {np.median(gs):+.1f} worst {gs.min():+.0f}"
          f" · at the worst print within 250 ms mean {g2.mean():+.1f} worst {g2.min():+.0f}")

    print("\n## 3 2025 (bars, R38 and R80) stress rows, Bybit VIP 3")
    for ri, rule in ((0, "R38"), (1, "R80")):
        rows, syms = [], []
        for sym, a in B.items():
            r = a[(a[:, 0] == ri) & (a[:, 2] < Y1)]
            rows.append(r)
            syms += [sym] * len(r)
        A = np.concatenate(rows)
        syms = np.array(syms)
        day = A[:, 3].astype(np.int64) // DAY
        kind, g = A[:, 4], A[:, 5]
        print(f"{rule}: n {len(A)} takes {int((kind == 1).sum())} stops {int((kind == 2).sum())} time {int((kind == 3).sum())} · time-exit gross mean {g[kind == 3].mean():+.1f}"
              f" · speed proxy median {np.median(A[:, 6]):.0f} bps")
        for nm, kw in (("as reported", {}), ("stop −10", dict(slip_stop=10)), ("stop −10, time exit −1,5, entry −3,4 (slip × 2)", dict(slip_stop=10, slip_time=1.5, slip_entry=3.4)),
                       ("stop −20, time −3, entry −7 (250 ms + slip × 2)", dict(slip_stop=20, slip_time=3, slip_entry=7))):
            nt = net(kind, g, **kw)
            lo, hi = boot(nt, day)
            h = A[:, 3] < np.median(A[:, 3])
            print(f"   {nm}: {nt.mean():+.2f} [{lo:+.2f}; {hi:+.2f}] halves {nt[h].mean():+.2f} / {nt[~h].mean():+.2f}")
        nt = net(kind, g)
        o = np.argsort(nt)[::-1]
        k5 = max(1, len(nt) // 20)
        print(f"   without the best 5 % ({k5}): {nt[o[k5:]].mean():+.2f} · takes share of Σ: {nt[kind == 1].sum() / nt.sum() * 100:.0f} %")
        cs, inv = np.unique(syms, return_inverse=True)
        by = np.bincount(inv, weights=nt)
        top = np.argsort(by)[::-1][:5]
        print("   coins", len(cs), "· top 5 by Σ bps:", [(cs[i], int(by[i]), int((inv == i).sum())) for i in top], f"· without the top 3 coins {nt[~np.isin(inv, top[:3])].mean():+.2f}")
        for dd, nm in ((1, "longs"), (-1, "shorts")):
            q = A[:, 1] == dd
            lo, hi = boot(nt[q], day[q])
            print(f"   {nm}: n {int(q.sum())} {nt[q].mean():+.2f} [{lo:+.2f}; {hi:+.2f}]")
        rk = A[:, 7]
        for lo_, hi_ in ((1, 50), (51, 100)):
            q = (rk >= lo_) & (rk <= hi_)
            print(f"   ranks {lo_}–{hi_}: n {int(q.sum())} {nt[q].mean():+.2f}")

    print("\n## 5 universe: coins of the 2025 top-100 lists and where they are at the end")
    mon = {}
    with open(rankcsv) as f:
        for r in csv.DictReader(f):
            mon.setdefault(r["month"], {})[r["sym"]] = int(r["rank"])
    y25 = set()
    for m, v in mon.items():
        if m.startswith("2025"):
            y25 |= {s for s, r in v.items() if r <= 100}
    late = set()
    for m in ("2026-09", "2026-10", "2026-11", "2026-12"):
        late |= set(mon.get(m, {}))
    gone = sorted(y25 - late)
    print(f"coins in a 2025 top-100 month: {len(y25)} · not in the top-300 of any month 09–12.2026: {len(gone)}: {gone[:40]}")
    print("2025 bar trades on those coins (R38):", sum(int(((B[s][:, 0] == 0) & (B[s][:, 2] < Y1)).sum()) for s in gone if s in B))


if __name__ == "__main__":
    main(*sys.argv[1:4])
