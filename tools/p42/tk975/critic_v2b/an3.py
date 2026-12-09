#!/usr/bin/env python3
"""TK-975 V2b critic — second pass (lib2.py = an2.py cut before its first print: head -n $((N-1)) an2.py > lib2.py).   python3 an3.py <ev dir>"""
from lib2 import *  # noqa: F401,F403

FIX = (200, 150, 1800)
j = cj(*FIX)


def selb(ln, u, lo, hi, jj, ent="E5"):
    a = sel(ln, u, slow=False, j=jj, drop_std=False, ent=ent)
    return a[(R["m60"][a] > lo) & (R["m60"][a] <= hi)]


def full(tag, a, jj):
    if len(a) < 5:
        print(f"{tag}: n {len(a)}")
        return
    nt = net(a, jj)
    lo, hi = boot(a, jj)
    w = boot(a, jj, block=7)
    ms = np.array([mon(t) for t in R["te"][a]])
    um = sorted(set(ms))
    A, B = a[R["t0"][a] < ERA_B], a[R["t0"][a] >= ERA_B]
    lg, dd = curve(a, jj)
    kd = R["kind"][a, jj]
    srt = np.sort(nt)[::-1]
    L, S = a[R["d"][a] == 1], a[R["d"][a] == -1]
    print(f"{tag}: n {len(a)} ({len(a) / 11.8:.0f} / month) gross {R['g'][a, jj].mean():+.1f} F0 {nt.mean():+.2f} day CI [{lo:+.1f}; {hi:+.1f}] week CI [{w[0]:+.1f}; {w[1]:+.1f}] VIP0 {net(a, jj, 'F0').mean():+.1f} | A n {len(A)} {net(A, jj).mean():+.1f} B n {len(B)} {net(B, jj).mean():+.1f} | long {net(L, jj).mean():+.1f} short {net(S, jj).mean():+.1f} | win {(nt > 0).mean() * 100:.0f}% months + {sum(1 for m in um if nt[ms == m].sum() > 0)}/{len(um)} | days to high {lg} dd {dd / 1e4 * 500:.0f} $ (500 $) Σ {nt.sum() / 1e4 * 500:+.0f} $ | stops {int((kd == 2).sum())} · {nt[kd == 2].sum() / 1e4 * 500:.0f} $ small {int(((kd == 3) & (nt <= 0)).sum())} · {nt[(kd == 3) & (nt <= 0)].sum() / 1e4 * 500:.0f} $ wins {int((nt > 0).sum())} · {nt[nt > 0].sum() / 1e4 * 500:.0f} $ | w/o top 5 % {srt[len(nt) // 20:].mean():+.1f}")


print("== A. X720 slow top-100, one fixed cell o200 S150 t1800 (the X336 pick cell, not picked on X720)")
a = sel("X720", "T100", j=j, drop_std=False)
full("X720|T100 slow", a, j)
a2 = sel("X720", "T100", j=j, drop_std=False, ent="E250")
print(f"   entry 250 ms: n {len(a2)} F0 {net(a2, j, ent='E250').mean():+.2f}; A {net(a2[R['t0'][a2] < ERA_B], j, ent='E250').mean():+.1f} B {net(a2[R['t0'][a2] >= ERA_B], j, ent='E250').mean():+.1f}")
nt = net(a, j)
ms = np.array([mon(t) for t in R["te"][a]])
kd = R["kind"][a, j]
for m in sorted(set(ms)):
    k = ms == m
    L, S = k & (R["d"][a] == 1), k & (R["d"][a] == -1)
    print(f"   {m}: n {int(k.sum())} F0 {nt[k].mean():+.1f} Σ {nt[k].sum() / 1e4 * 500:+.0f} $ | long n {int(L.sum())} {nt[L].mean() if L.any() else 0:+.1f} | short n {int(S.sum())} {nt[S].mean() if S.any() else 0:+.1f} | stops {int((k & (kd == 2)).sum())} · {nt[k & (kd == 2)].sum() / 1e4 * 500:.0f} $ | small {int((k & (kd == 3) & (nt <= 0)).sum())} · {nt[k & (kd == 3) & (nt <= 0)].sum() / 1e4 * 500:.0f} $ | wins {int((k & (nt > 0)).sum())} · {nt[k & (nt > 0)].sum() / 1e4 * 500:.0f} $")
tx = R["te"][a] + R["off"][a, j]
for h in (8, 4):
    step = h * 3_600_000
    print(f"   trades that hold through a {h}-h funding stamp: {int((R['te'][a] // step != tx // step).sum())} of {len(a)}")
box = [cj(o, s, t) for o in (50, 100, 200) for s in (0, 150) for t in (900, 1800)]
for ent in ("E5", "E250"):
    rA, rB = [], []
    for jj in box:
        b = sel("X720", "T100", j=jj, drop_std=False, ent=ent)
        rA.append(net(b[R["t0"][b] < ERA_B], jj, ent=ent).mean())
        rB.append(net(b[R["t0"][b] >= ERA_B], jj, ent=ent).mean())
    print(f"   V2b box (12 cells) mean net F0, entry {ent}: A {np.mean(rA):+.1f} B {np.mean(rB):+.1f}; cells > 0: A {sum(x > 0 for x in rA)} B {sum(x > 0 for x in rB)}")

print("\n== B. events the executor never selected on: 60-s move 38…80 bps (same cell)")
for ln in ("X336", "X720", "X1440", "X2160"):
    for u in ("U50", "U100", "T100"):
        full(f"{ln}|{u} (38…80]", selb(ln, u, 38, 80, j), j)
for ent in ("E5", "E250"):
    rA, rB = [], []
    for jj in box:
        b = selb("X720", "T100", 38, 80, jj, ent)
        rA.append(net(b[R["t0"][b] < ERA_B], jj, ent=ent).mean())
        rB.append(net(b[R["t0"][b] >= ERA_B], jj, ent=ent).mean())
    print(f"   X720|T100 (38…80] V2b box mean, entry {ent}: A {np.mean(rA):+.1f} B {np.mean(rB):+.1f}; cells > 0: A {sum(x > 0 for x in rA)} B {sum(x > 0 for x in rB)}")
b = selb("X720", "T100", 38, 80, j)
slip = (R["e"][b] * R["d"][b] - (R["px"][b] * R["d"][b] - np.abs(R["px"][b]) * R["dist0"][b] / 1e4)) / R["e"][b] * 1e4
print(f"   entry slip vs touch print: (38…80] mean {slip.mean():+.1f} p90 {np.percentile(slip, 90):+.1f}; > 80: ", end="")
b = selb("X720", "T100", 80, 1e9, j)
slip = (R["e"][b] * R["d"][b] - (R["px"][b] * R["d"][b] - np.abs(R["px"][b]) * R["dist0"][b] / 1e4)) / R["e"][b] * 1e4
print(f"mean {slip.mean():+.1f} p90 {np.percentile(slip, 90):+.1f}")

print("\n== C. speed cap 80 bps instead of 38 (same cell)")
for ln in ("X336", "X720", "X1440"):
    for u in ("U50", "U100", "T100"):
        full(f"{ln}|{u} ≤ 80", selb(ln, u, -1e9, 80, j), j)
b2 = selb("X720", "T100", -1e9, 80, j, "E250")
print(f"   X720|T100 ≤ 80, entry 250 ms: n {len(b2)} F0 {net(b2, j, ent='E250').mean():+.2f}")

print("\n== D. longer holds, X720 / X1440 / X2160 slow top-100 (busy until exit)")
for c in ((200, 150, 3600), (300, 150, 7200), (500, 300, 14400), (5000, 300, 14400)):
    jj = cj(*c)
    for ln in ("X168", "X720", "X1440", "X2160"):
        a = sel(ln, "T100", j=jj, busy="exit", drop_std=False)
        full(f"{ln}|T100 slow o{c[0]} S{c[1]} t{c[2]}", a, jj)

print("\n== E. age ladder on disjoint sets (slow, top-100, cell o200 S150 t1800): touches of an N-day extreme that is not an older one")
key = lambda i: (R["sym"][i], int(R["d"][i]), int(R["t0"][i] // 60_000))
sets = [{key(i) for i in np.nonzero(R["li"] == l)[0]} for l in range(5)]
for l, ln in enumerate(LN[:5]):
    a = sel(ln, "T100", j=j, drop_std=False)
    if l < 4:
        a = np.array([i for i in a if key(i) not in sets[l + 1]], np.int64)
    A, B = a[R["t0"][a] < ERA_B], a[R["t0"][a] >= ERA_B]
    lo, hi = boot(a, j)
    print(f"{ln}{' only' if l < 4 else ''}: n {len(a)} gross {R['g'][a, j].mean():+.1f} F0 {net(a, j).mean():+.1f} [{lo:+.1f}; {hi:+.1f}] A {net(A, j).mean():+.1f} B {net(B, j).mean():+.1f} take rate {(R['kind'][a, j] == 1).mean() * 100:.0f}% | U50 {net(a[R['rank'][a] <= 50], j).mean():+.1f} U100 {net(a[R['rank'][a] > 50], j).mean():+.1f}")
a = sel("R38", "T100", j=j, drop_std=False)
print(f"R38: n {len(a)} gross {R['g'][a, j].mean():+.1f} take rate {(R['kind'][a, j] == 1).mean() * 100:.1f}%")
