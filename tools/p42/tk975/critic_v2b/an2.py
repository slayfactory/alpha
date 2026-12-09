#!/usr/bin/env python3
"""TK-975 V2b critic — descriptive analysis of the critic re-run (ev2.py).   python3 an2.py <ev dir> [p42]"""
import datetime as dt
import glob
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk-975/code/tools/p42/tk975")
OS_ = [50, 100, 200, 300, 500, 5000]
SS_ = [0, 150, 300]
TAUS_ = [900, 1800, 3600, 7200, 14400]
CELLS = [(o, s, tau) for o in OS_ for s in SS_ for tau in TAUS_]
NC = len(CELLS)
LN = ["X168", "X336", "X720", "X1440", "X2160", "R38"]
DAY = 86_400_000
ERA_B = (dt.date(2026, 7, 1) - dt.date(1970, 1, 1)).days * DAY
FEES = {"F0": (5.0, 2.0), "V3": (3.5, 1.4), "TT": (5.0, 5.0), "TT3": (3.5, 3.5)}
MAIN = os.environ.get("FEE", "V3")
THR = 38.0

parts = [(os.path.basename(f)[:-4], np.load(f)) for f in sorted(glob.glob(f"{sys.argv[1]}/*.npz"))]
parts = [(s, p) for s, p in parts if "li" in p.files]
KEYS = ("li", "d", "t0", "m60", "dist0", "px", "rank", "std_drop", "te", "e", "kind", "g", "g250", "off", "te2", "e2", "kind2", "g2", "off2")
R = {k: np.concatenate([p[k] for _, p in parts]) for k in KEYS}
R["sym"] = np.concatenate([np.full(len(p["li"]), s) for s, p in parts])
N = len(R["li"])
order = np.lexsort((R["t0"], R["d"], R["li"], R["sym"]))
grp = {}
for i in order:
    grp.setdefault((R["sym"][i], int(R["li"][i]), int(R["d"][i])), []).append(i)


def cj(o, s, tau):
    return CELLS.index((o, s, tau))


def sel(line, uni="T100", slow=True, j=0, busy="flat", drop_std=True, ent="E5", era=None, dirn=None):
    """→ indices of trades. busy 'flat' = the executor's rule (1 830 s from the touch); 'exit' = until this cell's exit."""
    li = LN.index(line)
    kd = R["kind"] if ent == "E5" else R["kind2"]
    te = R["te"] if ent == "E5" else R["te2"]
    off = R["off"] if ent == "E5" else R["off2"]
    out = []
    for (s, l, d), ii in grp.items():
        if l != li or (dirn is not None and d != dirn):
            continue
        b = -1
        for i in ii:
            rk = R["rank"][i]
            if uni == "U50" and rk > 50 or uni == "U100" and not (50 < rk <= 100) or rk > 100:
                continue
            tmin = R["t0"][i] if line == "R38" else R["t0"][i] // 60_000 * 60_000
            if tmin < b:
                continue
            if drop_std and R["std_drop"][i] == 1:
                continue
            if slow and R["m60"][i] > THR:
                continue
            b = R["t0"][i] + 1_830_000 if busy == "flat" else max(R["t0"][i] + 1_830_000, te[i] + int(off[i, j]) + 30_000)
            if kd[i, j] >= 1:
                out.append(i)
    out = np.array(out, np.int64)
    if era == "A":
        out = out[R["t0"][out] < ERA_B]
    elif era == "B":
        out = out[R["t0"][out] >= ERA_B]
    return out


def net(idx, j, fee=MAIN, ent="E5", col=None):
    tk, mk = FEES[fee]
    kd = (R["kind"] if ent == "E5" else R["kind2"])[idx, j]
    g = (R[col] if col else R["g"] if ent == "E5" else R["g2"])[idx, j]
    return g - tk - np.where(kd == 1, mk, tk)


def exday(idx, j):
    return (R["te"][idx] + R["off"][idx, j]) // DAY


def boot(idx, j, block=1, fee=MAIN, nb=2000, seed=975):
    nt = net(idx, j, fee)
    day = exday(idx, j) // block
    ud, inv = np.unique(day, return_inverse=True)
    s, c = np.bincount(inv, weights=nt), np.bincount(inv)
    k = np.random.default_rng(seed).integers(0, len(ud), size=(nb, len(ud)))
    bs = s[k].sum(1) / c[k].sum(1)
    return np.quantile(bs, [0.025, 0.975])


def curve(idx, j, fee=MAIN):
    nt = net(idx, j, fee)
    day = exday(idx, j)
    d0 = int(day.min())
    daily = np.bincount(day - d0, weights=nt)
    cum = np.cumsum(daily)
    hi, last, longest, dd = -1e18, 0, 0, 0.0
    for k, v in enumerate(cum):
        if v > hi + 1e-9:
            hi, last = v, k
        longest = max(longest, k - last)
        dd = min(dd, v - max(hi, 0.0))
    return longest, dd


def line(tag, idx, j, extra=""):
    if len(idx) == 0:
        print(f"{tag}: n 0")
        return
    nt = net(idx, j)
    lo, hi = boot(idx, j)
    print(f"{tag}: n {len(idx)} gross {R['g'][idx, j].mean():+.1f} F0 {nt.mean():+.2f} [{lo:+.1f}; {hi:+.1f}] VIP0 {net(idx, j, 'F0').mean():+.1f} win {(nt > 0).mean() * 100:.0f}% {extra}")


def mon(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m")


print(f"events {N}; by line {[(LN[i], int((R['li'] == i).sum())) for i in range(6)]}; std_drop=1: {[(LN[i], int(((R['li'] == i) & (R['std_drop'] == 1)).sum())) for i in range(6)]}")

print("\n== R0 replication of the executor's cells (slow, flat busy, executor's tail drop)")
CAND = [("X336", "U100", (200, 150, 1800)), ("X720", "U50", (100, 150, 1800)), ("X720", "U100", (200, 0, 1800))]
for ln, u, c in CAND:
    j = cj(*c)
    line(f"{ln}|{u} o{c[0]} S{c[1]} t{c[2]}", sel(ln, u, j=j), j)

print("\n== R1 with the quiet-tail events kept (no look-ahead drop); the dropped events alone")
for ln, u, c in CAND:
    j = cj(*c)
    a = sel(ln, u, j=j, drop_std=False)
    line(f"{ln}|{u} o{c[0]} S{c[1]} t{c[2]} all", a, j)
    dz = a[R["std_drop"][a] == 1]
    if len(dz):
        print(f"    dropped by the executor: n {len(dz)} mean net F0 {net(dz, j).mean():+.1f} gross {R['g'][dz, j].mean():+.1f}")

print("\n== R2 entry 250 ms instead of 5 ms (same events, quiet-tail kept)")
for ln, u, c in CAND:
    j = cj(*c)
    a = sel(ln, u, j=j, drop_std=False, ent="E250")
    nt = net(a, j, ent="E250")
    a5 = sel(ln, u, j=j, drop_std=False)
    slip = (R["e2"][a] - R["e"][a]) * R["d"][a] / R["e"][a] * 1e4
    print(f"{ln}|{u} o{c[0]} S{c[1]} t{c[2]}: E250 n {len(a)} F0 {nt.mean():+.2f} (E5 n {len(a5)} {net(a5, j).mean():+.2f}); E250 − E5 entry price {slip.mean():+.2f} bps mean, p90 {np.percentile(slip, 90):+.1f}")
    print(f"    all-taker fees (take as market 5 / 5): {net(a5, j, 'TT3' if MAIN == 'V3' else 'TT').mean():+.2f}; 250-ms worst stop / time fill: {net(a5, j, col='g250').mean():+.2f}; entry slip vs touch print mean {((R['e'][a5] * R['d'][a5] - (R['px'][a5] * R['d'][a5] - np.abs(R['px'][a5]) * R['dist0'][a5] / 1e4)) / R['e'][a5] * 1e4).mean():+.2f} bps")

print("\n== R3 what the sum rests on (quiet-tail kept from here on)")
POOL = [("X336", "T100", (200, 150, 1800)), ("X336", "U100", (200, 150, 1800)), ("X336", "U50", (200, 150, 1800)), ("X720", "T100", (200, 150, 1800)),
        ("X720", "U50", (100, 150, 1800)), ("X720", "U100", (200, 0, 1800))]
for ln, u, c in POOL:
    j = cj(*c)
    a = sel(ln, u, j=j, drop_std=False)
    nt = net(a, j)
    kd = R["kind"][a, j]
    tot = nt.sum()
    print(f"-- {ln}|{u} o{c[0]} S{c[1]} t{c[2]}: n {len(a)} Σ {tot:+.0f} bps mean {nt.mean():+.2f} median {np.median(nt):+.1f}")
    print(f"   takes n {int((kd == 1).sum())} Σ {nt[kd == 1].sum():+.0f} | stops n {int((kd == 2).sum())} Σ {nt[kd == 2].sum():+.0f} | time + n {int(((kd == 3) & (nt > 0)).sum())} Σ {nt[(kd == 3) & (nt > 0)].sum():+.0f} | time − n {int(((kd == 3) & (nt <= 0)).sum())} Σ {nt[(kd == 3) & (nt <= 0)].sum():+.0f} (q50 {np.median(nt[(kd == 3) & (nt <= 0)]):.0f}, q5 {np.percentile(nt[(kd == 3) & (nt <= 0)], 5):.0f}, worst {nt.min():.0f})")
    srt = np.sort(nt)[::-1]
    k1 = max(1, len(nt) // 100)
    print(f"   w/o top 1 % trades ({k1}): mean {srt[k1:].mean():+.2f}; w/o top 5 %: {srt[len(nt) // 20:].mean():+.2f}; trades ≥ +100 bps: n {int((nt >= 100).sum())} Σ {nt[nt >= 100].sum():+.0f}")
    day = exday(a, j)
    ud, inv = np.unique(day, return_inverse=True)
    ds = np.bincount(inv, weights=nt)
    best = ud[np.argsort(-ds)[:3]]
    print(f"   days {len(ud)}; w/o 3 best days: {nt[~np.isin(day, best)].mean():+.2f} (those days Σ {np.sort(ds)[::-1][:3].round(0).tolist()}); w/o 10 best days: {nt[~np.isin(day, ud[np.argsort(-ds)[:10]])].mean():+.2f}")
    us, invs = np.unique(R["sym"][a], return_inverse=True)
    ss = np.bincount(invs, weights=nt)
    bs = us[np.argsort(-ss)[:3]]
    print(f"   coins {len(us)}; w/o 3 best coins: {nt[~np.isin(R['sym'][a], bs)].mean():+.2f} ({list(bs)} Σ {np.sort(ss)[::-1][:3].round(0).tolist()}); coins with Σ > 0: {int((ss > 0).sum())}")
    ms = np.array([mon(t) for t in R["te"][a]])
    um = sorted(set(ms))
    msum = {m: nt[ms == m].sum() for m in um}
    b2 = sorted(um, key=lambda m: -msum[m])[:2]
    print(f"   w/o best month {b2[0]}: {nt[ms != b2[0]].mean():+.2f}; w/o 2 best {b2}: {nt[~np.isin(ms, b2)].mean():+.2f}; months + {sum(1 for m in um if msum[m] > 0)} / {len(um)}")
    lg, dd = curve(a, j)
    w7 = boot(a, j, block=7)
    print(f"   max days to a new high {lg}; max drawdown {dd:.0f} bps = {dd / 1e4 * 500:.0f} $ at 500 $ / trade ({dd / 1e4 * 1500:.0f} $ at 1 500 $); week-block CI [{w7[0]:+.1f}; {w7[1]:+.1f}]")
    for era in "AB":
        e = a[(R["t0"][a] < ERA_B) == (era == "A")]
        lo, hi = boot(e, j)
        print(f"   era {era}: n {len(e)} F0 {net(e, j).mean():+.2f} [{lo:+.1f}; {hi:+.1f}] long n {int((R['d'][e] == 1).sum())} {net(e[R['d'][e] == 1], j).mean():+.1f} short n {int((R['d'][e] == -1).sum())} {net(e[R['d'][e] == -1], j).mean():+.1f}")

print("\n== R4 month × direction, X336 top-100 slow o200 S150 t1800 (net F0 bps / trade)")
j = cj(200, 150, 1800)
a = sel("X336", "T100", j=j, drop_std=False)
nt = net(a, j)
ms = np.array([mon(t) for t in R["te"][a]])
for m in sorted(set(ms)):
    k = ms == m
    L, S = k & (R["d"][a] == 1), k & (R["d"][a] == -1)
    kd = R["kind"][a, j]
    print(f"{m}: n {int(k.sum())} F0 {nt[k].mean():+.1f} Σ {nt[k].sum():+.0f} | long n {int(L.sum())} {nt[L].mean() if L.any() else 0:+.1f} | short n {int(S.sum())} {nt[S].mean() if S.any() else 0:+.1f} | stops {int((k & (kd == 2)).sum())} · {nt[k & (kd == 2)].sum() / 1e4 * 500:.0f} $ | time − {int((k & (kd == 3) & (nt <= 0)).sum())} · {nt[k & (kd == 3) & (nt <= 0)].sum() / 1e4 * 500:.0f} $ | wins {int((k & (nt > 0)).sum())} · {nt[k & (nt > 0)].sum() / 1e4 * 500:.0f} $")

print("\n== R5 level-age ladder and neighbours (net F0, A / B; busy until exit; quiet-tail kept)")
for slow in (True, False):
    for u in ("U50", "U100", "T100"):
        print(f"-- {'slow ≤ 38' if slow else 'any speed'} · {u}")
        for c in ((100, 150, 1800), (200, 150, 1800), (200, 0, 1800), (200, 150, 3600), (300, 150, 7200), (500, 300, 14400), (5000, 300, 14400), (5000, 0, 14400)):
            j = cj(*c)
            row = []
            for ln in LN:
                a = sel(ln, u, slow=slow if ln != "R38" else True, j=j, busy="exit", drop_std=False)
                A, B = a[R["t0"][a] < ERA_B], a[R["t0"][a] >= ERA_B]
                row.append(f"{ln} n {len(a)} g {R['g'][a, j].mean():+.1f} {net(A, j).mean() if len(A) else 0:+.1f}/{net(B, j).mean() if len(B) else 0:+.1f}")
            print(f"   o{c[0]} S{c[1]} t{c[2]}: " + " | ".join(row))

print("\n== R5b plateau: cells > 0 at F0 in BOTH eras, and grid mean per era (90 cells; then the 12 cells inside the V2b box o 50–200 · S 0 / 150 · t 900 / 1800)")
box = [cj(o, s, t) for o in (50, 100, 200) for s in (0, 150) for t in (900, 1800)]
for slow in (True, False):
    for ln in LN:
        for u in ("U50", "U100", "T100"):
            if ln == "R38" and not slow:
                continue
            gA, gB = [], []
            for j in range(NC):
                a = sel(ln, u, slow=slow, j=j, busy="exit", drop_std=False)
                A, B = a[R["t0"][a] < ERA_B], a[R["t0"][a] >= ERA_B]
                gA.append(net(A, j).mean() if len(A) >= 30 else np.nan)
                gB.append(net(B, j).mean() if len(B) >= 30 else np.nan)
            gA, gB = np.array(gA), np.array(gB)
            both = (gA > 0) & (gB > 0)
            print(f"{'slow' if slow else 'any '} {ln}|{u}: both eras + {int(both.sum())}/90, A + {int((gA > 0).sum())}, B + {int((gB > 0).sum())}; grid mean A {np.nanmean(gA):+.1f} B {np.nanmean(gB):+.1f}; V2b box: both + {int(both[box].sum())}/12, mean A {np.nanmean(gA[box]):+.1f} B {np.nanmean(gB[box]):+.1f}")

print("\n== R6 X336 events that are / are not also X720 events (slow, top-100, o200 S150 t1800)")
j = cj(200, 150, 1800)
a = sel("X336", "T100", j=j, drop_std=False)
k720 = {(R["sym"][i], int(R["d"][i]), int(R["t0"][i] // 60_000)) for i in np.nonzero(R["li"] == 2)[0]}
is720 = np.array([(R["sym"][i], int(R["d"][i]), int(R["t0"][i] // 60_000)) in k720 for i in a])
line("X336 ∩ X720 (same touch)", a[is720], j)
line("X336 only (14-day, not 30-day)", a[~is720], j)
for u in ("U50", "U100"):
    b = sel("X336", u, j=j, drop_std=False)
    i7 = np.array([(R["sym"][i], int(R["d"][i]), int(R["t0"][i] // 60_000)) in k720 for i in b])
    line(f"  {u} ∩", b[i7], j)
    line(f"  {u} only", b[~i7], j)

print("\n== R9 speed gradient (60-s move before the touch), top-100, o200 S150 t1800, any speed")
for ln in ("X168", "X336", "X720", "X1440"):
    a = sel(ln, "T100", slow=False, j=j, drop_std=False)
    row = []
    for lo, hi in ((-1e9, 5), (5, 12), (12, 22), (22, 38), (38, 80), (80, 1e9)):
        k = a[(R["m60"][a] > lo) & (R["m60"][a] <= hi)]
        row.append(f"({lo if lo > -1e8 else ''}…{hi if hi < 1e8 else ''}] n {len(k)} g {R['g'][k, j].mean() if len(k) else 0:+.1f}")
    print(f"{ln}: " + " | ".join(row))

print("\n== R8 random slow lines, subsampled to the candidate's n (o200 S150 t1800, U100): share of 5 000 draws with mean net F0 > 0 / ≥ observed")
a = sel("R38", "U100", j=j, drop_std=False)
nt = net(a, j)
rng = np.random.default_rng(975)
obs_idx = sel("X336", "U100", j=j, drop_std=False)
obs = net(obs_idx, j).mean()
mm = np.array([nt[rng.integers(0, len(nt), len(obs_idx))].mean() for _ in range(5000)])
print(f"random n {len(a)} mean {nt.mean():+.2f} sd/trade {nt.std():.0f}; draws of n {len(obs_idx)}: mean {mm.mean():+.2f} sd {mm.std():.2f}; > 0: {(mm > 0).mean() * 100:.2f} %; ≥ {obs:+.1f}: {(mm >= obs).mean() * 100:.2f} %; real per-trade sd {net(obs_idx, j).std():.0f}")

print("\n== R10 concurrency, X336 top-100 slow o200 S150 t1800")
a = sel("X336", "T100", j=j, drop_std=False)
ev = sorted([(int(R["te"][i]), 1) for i in a] + [(int(R["te"][i] + R["off"][i, j]), -1) for i in a])
cur = mx = 0
hist = {}
for _, s in ev:
    cur += s
    mx = max(mx, cur)
    if s == 1:
        hist[cur] = hist.get(cur, 0) + 1
print(f"max concurrent {mx}; trades opened as the k-th concurrent position: {dict(sorted(hist.items()))}")
nt = net(a, j)
day = exday(a, j)
ud, c = np.unique(day, return_counts=True)
print(f"trade-days {len(ud)} of {int(day.max() - day.min() + 1)} calendar days; trades / trade-day mean {c.mean():.1f} p90 {np.percentile(c, 90):.0f} max {c.max()}")

if len(sys.argv) > 2:
    print("\n== R11 overlap with the P-42 base (TK-960 b3 k5n_e25), tick era")
    import v1 as V1
    tr = [t for t in V1.trades() if t["ent"] >= (dt.date(2025, 12, 13) - dt.date(1970, 1, 1)).days * DAY]
    print(f"P-42 trades in the tick era: {len(tr)}; Σ {sum(t['pnl'] for t in tr):+.0f} $")
    bys = {}
    for t in tr:
        bys.setdefault(t["sym"], []).append(t)
    for ln, u, dirn in (("X336", "T100", None), ("X336", "T100", -1), ("X720", "T100", None)):
        a = sel(ln, u, j=j, drop_std=False, dirn=dirn)
        h30 = h4 = hday = hopen = 0
        for i in a:
            te, tx = int(R["te"][i]), int(R["te"][i] + R["off"][i, j])
            pt = bys.get(R["sym"][i], [])
            h30 += any(abs(t["ent"] - te) <= 1_800_000 for t in pt)
            h4 += any(abs(t["ent"] - te) <= 14_400_000 for t in pt)
            hday += any(t["ent"] // DAY == te // DAY for t in pt)
            hopen += any(t["ent"] <= tx and t["ext"] >= te for t in pt)
        print(f"{ln}|{u} dir {dirn}: n {len(a)}; same coin, P-42 entry within 30 min: {h30}; within 4 h: {h4}; same day: {hday}; P-42 position open during the trade: {hopen}")
    a = sel("X336", "T100", j=j, drop_std=False)
    keys = {}
    for i in a:
        keys.setdefault(R["sym"][i], []).append(int(R["te"][i]))
    back = sum(1 for t in tr if any(abs(t["ent"] - x) <= 1_800_000 for x in keys.get(t["sym"], [])))
    print(f"P-42 trades with a V2b X336 entry on the same coin within 30 min: {back} of {len(tr)}")
    d0, d1 = (dt.date(2025, 12, 13) - dt.date(1970, 1, 1)).days, (dt.date(2026, 12, 6) - dt.date(1970, 1, 1)).days
    v = np.zeros(d1 - d0 + 1)
    p = np.zeros(d1 - d0 + 1)
    nt = net(a, j)
    for i, x in zip(a, nt):
        k = int((R["te"][i] + R["off"][i, j]) // DAY) - d0
        if 0 <= k < len(v):
            v[k] += x
    for t in tr:
        k = int(t["ext"] // DAY) - d0
        if 0 <= k < len(p):
            p[k] += t["pnl"]
    print(f"daily P&L correlation V2b X336 top-100 vs P-42 base: all days {np.corrcoef(v, p)[0, 1]:+.2f}; days both traded ({int(((v != 0) & (p != 0)).sum())}): {np.corrcoef(v[(v != 0) & (p != 0)], p[(v != 0) & (p != 0)])[0, 1]:+.2f}")
    wk = lambda x: np.add.reduceat(x, np.arange(0, len(x), 7))
    mo = lambda x: np.add.reduceat(x, np.arange(0, len(x), 30))
    print(f"weekly correlation {np.corrcoef(wk(v), wk(p))[0, 1]:+.2f}; 30-day correlation {np.corrcoef(mo(v), mo(p))[0, 1]:+.2f}; V2b 30-day sums {mo(v).round(0).tolist()}; P-42 30-day sums $ {mo(p).round(0).tolist()}")
