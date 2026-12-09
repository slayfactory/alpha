#!/usr/bin/env python3
"""Critic «level + wall» stage 2: owner key metrics for the two cuts that showed (15-min run into the level, 24-h coin vol), their
overlap, direction, months, stop enrichment, 2026 tick cross-check of the bar model, a year without its 10 best days under leverage.
  python3 cuts2.py <out_dir>      (needs all.npy / all.json from `cuts.py report`)
"""
import glob
import json
import sys

import numpy as np

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import cuts as C  # noqa: E402

D = 1440
out = sys.argv[1]
a = np.load(f"{out}/all.npy")
J = json.load(open(f"{out}/all.json"))
S, Y = np.array(J["sym"]), np.array(J["year"])
v0 = a[:, C.CI["var"]] == 0
a, S, Y = a[v0], S[v0], Y[v0]
col = lambda n: a[:, C.CI[n]]  # noqa: E731
d, m, kx, kind, g = col("d").astype(int), col("m"), col("kx"), col("kind").astype(int), col("g")
nt = C.net(kind, g)
day = (m // D).astype(int)
P15, RV = 118.3, 549.3   # 2024 upper-tercile edges (cuts.py report)
hot15, hotrv = col("pre15") >= P15, col("rv24") >= RV


def runs(b):
    best = cur = 0
    for v in b:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def key(label, q):
    n = int(q.sum())
    if n < 8:
        return f"| {label} | {n} | — |" + " |" * 11
    x, k, dd, mm = nt[q], kind[q], day[q], m[q]
    o = np.argsort(mm, kind="stable")
    lo, hi = C.boot(dd, x)
    full = np.zeros(dd.max() - dd.min() + 1)
    np.add.at(full, dd - dd.min(), x)
    cum = np.cumsum(full)
    hv, last, longest = -1e18, 0, 0
    for i, v in enumerate(cum):
        if v > hv + 1e-9:
            hv, last = v, i
        longest = max(longest, i - last)
    w, ls = x[x > 0], x[x <= 0]
    st, sm = k == 2, (k == 3) & (x <= 0)
    mon = np.array([C.CB.ym(t) for t in mm])
    mp = sum(x[mon == u].sum() > 0 for u in np.unique(mon))
    sh = full.mean() / full.std() * np.sqrt(365) if full.std() > 0 else 0
    return (f"| {label} | {n} | {x.mean():+.1f} [{lo:+.1f}; {hi:+.1f}] | {100 * (x > 0).mean():.0f} % | {w.mean() / -ls.mean():.2f} | "
            f"{len(w)} · {w.sum() * .05:+.0f} | {int(st.sum())} · {x[st].sum() * .05:+.0f} | {int(sm.sum())} · {x[sm].sum() * .05:+.0f} | "
            f"{runs((x <= 0)[o])} / {runs(st[o])} | {sh:.1f} | {longest} | {mp} / {len(np.unique(mon))} |")


KH = ("| set | n | net bps [day-boot 95 %] | win | R:R | wins n · $ | stops n · $ | small losses n · $ | max minuses / stops in a row | "
      "Sharpe (daily) | max days to a new high | months + |\n|" + "---|" * 12)
print("## Owner key metrics (bars, VIP 3, 500 $ per trade)\n\n" + KH)
for y in (2024, 2025, 2026, 0):
    qy = (Y == y) if y else np.ones(len(Y), bool)
    yl = y or "pooled"
    for lab, q in (("all", qy), ("15-min run ≥ 118 bps", qy & hot15), ("15-min run < 118", qy & ~hot15 & ~np.isnan(col("pre15"))),
                   ("24-h vol ≥ 549 bps", qy & hotrv), ("24-h vol < 549", qy & ~hotrv & ~np.isnan(col("rv24"))),
                   ("both hot", qy & hot15 & hotrv), ("neither", qy & ~hot15 & ~hotrv)):
        print(key(f"{yl} {lab}", q))
    for lab, q in (("15-min run ≥ 118, longs", qy & hot15 & (d == 1)), ("15-min run ≥ 118, shorts", qy & hot15 & (d == -1)),
                   ("24-h vol ≥ 549, longs", qy & hotrv & (d == 1)), ("24-h vol ≥ 549, shorts", qy & hotrv & (d == -1)),
                   ("rest (run < 118), longs", qy & ~hot15 & (d == 1)), ("rest (run < 118), shorts", qy & ~hot15 & (d == -1))):
        print(key(f"{yl} {lab}", q))

print("\n## Difference hot − rest, day-bootstrap 95 % (2 000 draws of days)\n")
rng = np.random.default_rng(975)
for nm, hot in (("15-min run ≥ 118", hot15), ("24-h vol ≥ 549", hotrv)):
    for y in (2024, 2025, 2026, 0):
        q = (Y == y) if y else np.ones(len(Y), bool)
        ud, inv = np.unique(day[q] + 100000 * Y[q], return_inverse=True)
        h = hot[q]
        sh, ch = np.bincount(inv, weights=nt[q] * h, minlength=len(ud)), np.bincount(inv, weights=h, minlength=len(ud))
        sr, cr = np.bincount(inv, weights=nt[q] * ~h, minlength=len(ud)), np.bincount(inv, weights=~h, minlength=len(ud))
        k = rng.integers(0, len(ud), (2000, len(ud)))
        df = sh[k].sum(1) / np.maximum(ch[k].sum(1), 1) - sr[k].sum(1) / np.maximum(cr[k].sum(1), 1)
        print(f"- {nm}, {y or 'pooled'}: Δ {nt[q][h].mean() - nt[q][~h].mean():+.1f} [{np.quantile(df, .025):+.1f}; {np.quantile(df, .975):+.1f}]")

print("\n## Stop enrichment of the hot bucket (share of all, pooled and by year)\n")
print("| year | cut | trades | takes | stops | small losses | Σ net |\n|---|---|---|---|---|---|---|")
for nm, hot in (("15-min run ≥ 118", hot15), ("24-h vol ≥ 549", hotrv)):
    for y in (2024, 2025, 2026, 0):
        q = (Y == y) if y else np.ones(len(Y), bool)
        sm = (kind == 3) & (nt <= 0)
        f = lambda z: f"{100 * (z & q & hot).sum() / max((z & q).sum(), 1):.0f} %"  # noqa: E731
        print(f"| {y or 'pooled'} | {nm} | {f(np.ones(len(Y), bool))} | {f(kind == 1)} | {f(kind == 2)} | {f(sm)} | "
              f"{100 * nt[q & hot].sum() / nt[q].sum():.0f} % |")

print("\n## Rank correlation of the entry-time features (pooled) and overlap of the hot buckets\n")
names = ["sp", "pre5", "pre15", "pre60", "rng60", "rv24", "vol30", "rvx", "acc5", "vb5"]
X = np.array([col(n) for n in names])
ok = ~np.isnan(X).any(0)
R = np.corrcoef(np.argsort(np.argsort(X[:, ok], axis=1), axis=1))
print("| | " + " | ".join(names) + " |\n|" + "---|" * (len(names) + 1))
for i, n in enumerate(names):
    print(f"| {n} | " + " | ".join(f"{R[i, j]:+.2f}" for j in range(len(names))) + " |")
print(f"\nhot15 n {int(hot15.sum())}, hotrv n {int(hotrv.sum())}, both {int((hot15 & hotrv).sum())}")

print("\n## Concentration inside the hot bucket and the 10 best days of the base\n")
for y in (2024, 2025, 2026):
    q = Y == y
    ud, inv = np.unique(day[q], return_inverse=True)
    ds = np.bincount(inv, weights=nt[q])
    top = set(ud[np.argsort(ds)[-10:]])
    intop = np.array([x in top for x in day])
    for nm, hot in (("15-min run ≥ 118", hot15), ("24-h vol ≥ 549", hotrv)):
        qh = q & hot
        udh, invh = np.unique(day[qh], return_inverse=True)
        dh = np.bincount(invh, weights=nt[qh])
        t10 = set(udh[np.argsort(dh)[-10:]])
        wo = qh & ~np.array([x in t10 for x in day])
        print(f"- {y} {nm}: n {int(qh.sum())} on {len(udh)} days; trades on the base's 10 best days {int((qh & intop).sum())} of "
              f"{int((q & intop).sum())}; hot net without the base's 10 best days {nt[qh & ~intop].mean():+.1f} (n {int((qh & ~intop).sum())}); "
              f"without its own 10 best days {nt[wo].mean():+.1f}; rest of the base without the base's 10 best days "
              f"{nt[q & ~hot & ~intop].mean():+.1f}")

print("\n## 15-min run ≥ 118 bps by month: n · net bps · stops n · $ · small losses n · $  (rest of the base beside)\n")
print("| month | hot n · net | hot stops n · $ | hot small n · $ | rest n · net | rest stops n · $ | rest small n · $ |\n|---|---|---|---|---|---|---|")
mon = np.array([C.CB.ym(t) for t in m])
for u in sorted(np.unique(mon)):
    c = []
    for q in ((mon == u) & hot15, (mon == u) & ~hot15):
        st, sm = q & (kind == 2), q & (kind == 3) & (nt <= 0)
        c += [f"{int(q.sum())} · {nt[q].mean() if q.any() else 0:+.0f}", f"{int(st.sum())} · {nt[st].sum() * .05:+.0f}", f"{int(sm.sum())} · {nt[sm].sum() * .05:+.0f}"]
    print(f"| {u} | " + " | ".join(c) + " |")

print("\n## 2026 tick cross-check of the bar model (stored tick rows, fixed cell, matched to the bar rows by coin, side, minute ± 1)\n")
OS, SS, TAUS = [30, 50, 75, 100, 150, 200], [0, 150], [300, 900, 1800]
j = [(o, s, t) for o in OS for s in SS for t in TAUS].index((200, 150, 1800))
T = []
for f in sorted(glob.glob("/data/tk-975/v2b/ev/*.npz")):
    z = np.load(f)
    if "li" not in z.files:
        continue
    q = (z["li"] == 1) & (z["rank"] <= 100) & (z["kind"][:, j] >= 1)
    for i in np.nonzero(q)[0]:
        T.append((str(z["sym"]), int(z["d"][i]), int(z["te"][i]) // 60000, int(z["kind"][i, j]), float(z["g"][i, j]), float(z["g250"][i, j]), float(z["m60"][i])))
idx = {}
for i in np.nonzero(Y == 2026)[0]:
    idx.setdefault((S[i], d[i]), []).append(i)
pairs = []
for sym, dd, mi, k, gg, g2, m60 in T:
    best = None
    for i in idx.get((sym, dd), []):
        if abs(m[i] - mi) <= 1:
            best = i
    if best is not None:
        pairs.append((best, k, gg, g2))
print(f"tick rows {len(T)}, matched {len(pairs)}\n")
pi = np.array([p[0] for p in pairs])
tk, tg, tg2 = np.array([p[1] for p in pairs]), np.array([p[2] for p in pairs]), np.array([p[3] for p in pairs])
tn, tn2 = C.net(tk, tg), C.net(tk, tg2)
print("| matched set | n | bar net | tick net [day-boot 95 %] | tick net, 250-ms entry | tick takes | tick stops |\n|---|---|---|---|---|---|---|")
for lab, q in (("all", np.ones(len(pi), bool)), ("15-min run ≥ 118", hot15[pi]), ("15-min run < 118", ~hot15[pi]),
               ("24-h vol ≥ 549", hotrv[pi]), ("24-h vol < 549", ~hotrv[pi]),
               ("15-min run ≥ 118, longs", hot15[pi] & (d[pi] == 1)), ("15-min run ≥ 118, shorts", hot15[pi] & (d[pi] == -1))):
    if q.sum() < 8:
        print(f"| {lab} | {int(q.sum())} | — | | | | |")
        continue
    lo, hi = C.boot(day[pi][q], tn[q])
    print(f"| {lab} | {int(q.sum())} | {nt[pi][q].mean():+.1f} | {tn[q].mean():+.1f} [{lo:+.1f}; {hi:+.1f}] | {tn2[q].mean():+.1f} | "
          f"{int((tk[q] == 1).sum())} | {int((tk[q] == 2).sum())} |")

print("\n## Leverage: the year as it was, and the same year without its 10 best days (one position at a time, full equity × L)\n")
print("| year | L | as it was: equity × / max drawdown | without the 10 best days: equity × / max drawdown |\n|---|---|---|---|")
for y in (2024, 2025, 2026):
    q = Y == y
    ud, inv = np.unique(day[q], return_inverse=True)
    ds = np.bincount(inv, weights=nt[q])
    top = set(ud[np.argsort(ds)[-10:]])
    q2 = q & ~np.array([x in top for x in day])
    for L in (1, 2, 3, 5, 10):
        e1, d1, _ = C.seq_equity(m[q], kx[q], nt[q], L)
        e2, d2, _ = C.seq_equity(m[q2], kx[q2], nt[q2], L)
        print(f"| {y} | {L} | ×{e1:.2f} / {100 * d1:.0f} % | ×{e2:.2f} / {100 * d2:.0f} % |")
