#!/usr/bin/env python3
"""TK-975 Fable critic checks on the stored event npz (no tick re-read). Read-only.

  python3 critic975.py <ev_dir>

Blocks: 1 gross / take by o × τ (real vs placebo, unweighted) · 2 anatomy of the best cell · 3 maker entry selection ·
4 entry slippage · 5 coin-matched placebo reach · 6 reach by 60-s-move decile · 7 ladder 30→20→10→0 on the same approach ·
8 direction · 9 feature slices by era.
"""
import glob
import sys

import numpy as np

OS = [-5, -2, 0, 2, 5]
SS = [20, 30, 50, 100, 0]
TAUS = [30, 60, 120, 300]
DAY_MS = 86_400_000
ERA_B_MS = 1782864000000        # 2026-07-01 UTC


def cj(o, s, tau):
    return OS.index(o) * 20 + SS.index(s) * 4 + TAUS.index(tau)


COLS = sorted({cj(o, 0, t) for o in OS for t in TAUS} | {cj(5, s, 300) for s in SS} | {cj(5, s, 60) for s in SS})
CI = {c: i for i, c in enumerate(COLS)}
DN = ["X24", "X168", "L30", "PL"]


def main(evdir):
    files = sorted(f for f in glob.glob(f"{evdir}/*.npz") if not f.endswith("-agg.npz"))
    acc = {}
    lad = []

    def push(k, v):
        acc.setdefault(k, []).append(v)
    for si, f in enumerate(files):
        z = np.load(f, allow_pickle=False)
        a = {k: z[k] for k in ("t0", "di", "z", "d", "px", "key", "rank", "m60", "dist0", "ecap")}
        n = len(a["t0"])
        if n == 0:
            continue
        real = a["di"] < 3
        lad.append(np.c_[np.full(real.sum(), si), a["di"][real], a["d"][real], a["key"][real], a["z"][real], a["t0"][real], a["rank"][real]])
        s = (a["z"] == 10) & (a["rank"] <= 100)
        push("sym", np.full(s.sum(), si))
        for k in a:
            push(k, a[k][s])
        for en in ("E5", "E250", "M"):
            push(f"{en}_has", z[f"{en}_has"][s])
            push(f"{en}_te", z[f"{en}_te"][s])
            push(f"{en}_e", z[f"{en}_e"][s])
            if en != "E250":
                push(f"{en}_kind", z[f"{en}_kind"][s][:, COLS])
                push(f"{en}_g", z[f"{en}_g"][s][:, COLS])
                push(f"{en}_off", z[f"{en}_off"][s][:, COLS])
    A = {k: np.concatenate(v) for k, v in acc.items()}
    L = np.concatenate(lad)
    N = len(A["t0"])
    u50 = A["rank"] <= 50
    eraB = A["t0"] >= ERA_B_MS
    print("Z10 events", N, {DN[i]: int((A["di"] == i).sum()) for i in range(4)}, "U50", int(u50.sum()))

    def cell(en, o, s, tau, sel):
        """→ n, take share, stop share, mean gross of valid trades in sel."""
        j = CI[cj(o, s, tau)]
        k = A[f"{en}_kind"][:, j]
        v = sel & A[f"{en}_has"] & (k >= 1)
        g = A[f"{en}_g"][v, j] / 10.0
        kk = k[v]
        return int(v.sum()), float((kk == 1).mean()) if v.any() else 0, float((kk == 2).mean()) if v.any() else 0, float(g.mean()) if v.any() else 0

    print("\n## 1 gross bps (take %) by take offset o × τ, Z10, no stop, U50")
    for en in ("E5", "M"):
        for di in range(4):
            sel = (A["di"] == di) & u50
            print(f"\n{DN[di]} {en}: n {cell(en, 0, 0, 60, sel)[0]}")
            print("o\\τ   " + "".join(f"{t:>16}" for t in TAUS))
            for o in OS:
                row = [cell(en, o, 0, t, sel) for t in TAUS]
                print(f"{o:+3d}   " + "".join(f"{r[3]:+8.2f} ({r[1] * 100:4.1f})" for r in row))

    print("\n## 2 anatomy: X168 / X24 U50 Z10 o+5 τ300 by stop")
    for di in (1, 0):
        for en in ("M", "E5"):
            sel = (A["di"] == di) & u50
            for s in SS:
                j = CI[cj(5, s, 300)]
                k = A[f"{en}_kind"][:, j]
                v = sel & A[f"{en}_has"] & (k >= 1)
                g = A[f"{en}_g"][v, j] / 10.0
                kk = k[v]
                parts = " · ".join(f"{nm} n {int((kk == c).sum())} mean {g[kk == c].mean() if (kk == c).any() else 0:+.1f}" for c, nm in ((1, "take"), (2, "stop"), (3, "time")))
                tl = g[kk == 3]
                q = np.percentile(tl, [1, 5, 25, 50, 75, 95]) if len(tl) else [0] * 6
                srt = np.sort(g)
                w1 = srt[: max(1, len(g) // 100)].sum()
                print(f"{DN[di]} {en} S{s or '-'}: n {len(g)} gross {g.mean():+.2f} · {parts} · time-exit q1/5/25/50/75/95 "
                      + "/".join(f"{x:+.0f}" for x in q) + f" · worst 1 % Σ {w1:+.0f} of Σ {g.sum():+.0f} · gross w/o worst 1 % {srt[max(1, len(g) // 100):].mean():+.2f}"
                      + f" · time exits > 0: {int((tl > 0).sum())} mean {tl[tl > 0].mean() if (tl > 0).any() else 0:+.1f}; < 0: {int((tl < 0).sum())} mean {tl[tl < 0].mean() if (tl < 0).any() else 0:+.1f}")

    print("\n## 3 maker entry: fill share and selection (U50 Z10, E5 cell o+5 S- τ300)")
    j = CI[cj(5, 0, 300)]
    for di in range(4):
        sel = (A["di"] == di) & u50
        e5 = sel & A["E5_has"] & (A["E5_kind"][:, j] >= 1)
        m = A["M_has"]
        g5 = A["E5_g"][:, j] / 10.0
        tk5 = A["E5_kind"][:, j] == 1
        gm = A["M_g"][:, j] / 10.0
        mv = sel & m & (A["M_kind"][:, j] >= 1)
        print(f"{DN[di]}: events {int(sel.sum())} E5 has {int((sel & A['E5_has']).sum())} valid {int(e5.sum())} · M has {int((sel & m).sum())} valid {int(mv.sum())}"
              f" · E5 gross | M filled {g5[e5 & m].mean():+.2f} (take {tk5[e5 & m].mean() * 100:.0f} %, n {int((e5 & m).sum())})"
              f" | M not filled {g5[e5 & ~m].mean() if (e5 & ~m).any() else 0:+.2f} (take {tk5[e5 & ~m].mean() * 100 if (e5 & ~m).any() else 0:.0f} %, n {int((e5 & ~m).sum())})")
        dly = A["M_te"] - A["t0"]
        for lo, hi in ((0, 100), (100, 1000), (1000, 3000), (3000, 10001)):
            b = mv & (dly >= lo) & (dly < hi)
            if b.any():
                print(f"    M fill delay {lo}–{hi} ms: n {int(b.sum())} gross {gm[b].mean():+.2f} take {(A['M_kind'][b, j] == 1).mean() * 100:.0f} %")

    print("\n## 4 entry slippage vs the touch print, bps (U50 Z10)")
    lq = A["px"].astype(np.float64)
    touch = lq * (1 - A["d"] * A["dist0"] / 1e4)
    for di in range(4):
        sel = (A["di"] == di) & u50
        out = []
        for en in ("E5", "E250", "M"):
            v = sel & A[f"{en}_has"]
            sl = A["d"][v] * (A[f"{en}_e"][v] - touch[v]) / touch[v] * 1e4
            out.append(f"{en} mean {sl.mean():+.2f} med {np.median(sl):+.2f} p90 {np.percentile(sl, 90):+.2f}")
        print(f"{DN[di]}: dist0 mean {A['dist0'][sel].mean():.2f} · " + " · ".join(out))

    print("\n## 5 coin-matched placebo reach (E5, o 0, no stop), U50 Z10: Σ over (coin, month, direction) weighted by real n")
    mon = (A["t0"] // DAY_MS // 30.44).astype(np.int64)
    for tau in (60, 300):
        j0 = CI[cj(0, 0, tau)]
        j5 = CI[cj(5, 0, tau)]
        v = A["E5_has"] & (A["E5_kind"][:, j0] >= 1) & u50
        tk = (A["E5_kind"][:, j0] == 1).astype(float)
        g = A["E5_g"][:, j5] / 10.0
        for keyname, key in (("coin×month×dir", (A["sym"] * 1000 + mon) * 2 + (A["d"] > 0)), ("coin×dir", A["sym"] * 2 + (A["d"] > 0)),
                             ("pooled month×dir (as report, no m60)", mon * 2 + (A["d"] > 0))):
            p = v & (A["di"] == 3)
            uk, inv = np.unique(key[p], return_inverse=True)
            cn = np.bincount(inv, minlength=len(uk)).astype(float)
            ct = np.bincount(inv, weights=tk[p], minlength=len(uk))
            cg = np.bincount(inv, weights=g[p], minlength=len(uk))
            for di in range(3):
                r = v & (A["di"] == di)
                pos = np.searchsorted(uk, key[r])
                pos = np.clip(pos, 0, len(uk) - 1)
                ok = (uk[pos] == key[r]) & (cn[pos] >= 5)
                rt, rg = tk[r][ok], g[r][ok]
                pt, pg = ct[pos][ok] / cn[pos][ok], cg[pos][ok] / cn[pos][ok]
                print(f"τ{tau} {DN[di]} {keyname}: matched {int(ok.sum())} of {int(r.sum())} · reach real {rt.mean() * 100:.1f} % vs placebo {pt.mean() * 100:.1f} %"
                      f" · gross(o+5) real {rg.mean():+.2f} vs placebo {pg.mean():+.2f}")

    print("\n## 6 reach within 60 s (E5, o 0) by decile of the 60-s move toward the level (edges from real X168 ∪ X24, U50 Z10)")
    j0 = CI[cj(0, 0, 60)]
    j5 = CI[cj(5, 0, 60)]
    v = A["E5_has"] & (A["E5_kind"][:, j0] >= 1) & u50
    tk = (A["E5_kind"][:, j0] == 1).astype(float)
    g = A["E5_g"][:, j5] / 10.0
    edges = np.quantile(A["m60"][v & (A["di"] <= 1)], np.linspace(0.1, 0.9, 9))
    b = np.searchsorted(edges, A["m60"])
    print("edges bps", " ".join(f"{x:.0f}" for x in edges))
    for di in range(4):
        r = v & (A["di"] == di)
        print(f"{DN[di]:5}" + " ".join(f"{tk[r & (b == q)].mean() * 100 if (r & (b == q)).any() else 0:5.1f}" for q in range(10))
              + "   n " + " ".join(f"{int((r & (b == q)).sum())}" for q in range(10)))
    for di in range(4):
        r = v & (A["di"] == di)
        print(f"{DN[di]:5} gross o+5 τ60 " + " ".join(f"{g[r & (b == q)].mean() if (r & (b == q)).any() else 0:+6.1f}" for q in range(10)))
    # decile-reweighted placebo
    for di in range(3):
        r = v & (A["di"] == di)
        p = v & (A["di"] == 3)
        w = np.array([(r & (b == q)).sum() for q in range(10)], float)
        pr = np.array([tk[p & (b == q)].mean() if (p & (b == q)).any() else np.nan for q in range(10)])
        pg = np.array([g[p & (b == q)].mean() if (p & (b == q)).any() else np.nan for q in range(10)])
        print(f"{DN[di]}: real reach {tk[r].mean() * 100:.1f} % vs decile-matched placebo {np.nansum(w * pr) / w.sum() * 100:.1f} % · gross o+5 τ60 real {g[r].mean():+.2f} vs {np.nansum(w * pg) / w.sum():+.2f}")

    print("\n## 7 ladder on the same approach (real levels, U50): P(next 10 bps within 60 s)")
    Lu = L[L[:, 6] <= 50]
    for di in range(3):
        x = Lu[Lu[:, 1] == di]
        gid = (x[:, 0] * 4 + x[:, 2] + 1) * 10**10 + x[:, 3] % 10**10
        t = {}
        for zz in (50, 30, 20, 10):
            m = x[:, 4] == zz
            t[zz] = dict(zip(gid[m].tolist(), x[m, 5].tolist()))
        row = []
        for a_, b_ in ((30, 20), (20, 10)):
            dt_ = np.array([t[b_][k] - t[a_][k] if k in t[b_] else 10**12 for k in t[a_]])
            row.append(f"{a_}→{b_}: n {len(dt_)} ≤60 s {np.mean((dt_ >= 0) & (dt_ <= 60_000)) * 100:.1f} % (≤300 s {np.mean((dt_ >= 0) & (dt_ <= 300_000)) * 100:.1f} %)")
        # 10→0 from the Z10 trade cell
        s10 = (A["di"] == di) & u50 & A["E5_has"] & (A["E5_kind"][:, j0] >= 1)
        row.append(f"10→0: n {int(s10.sum())} ≤60 s {tk[s10].mean() * 100:.1f} %")
        # conditional on the previous step ≤ 60 s
        gA = (A["sym"] * 4 + A["d"] + 1) * 10**10 + A["key"] % 10**10
        prev = np.array([A["t0"][i] - t[20].get(int(gA[i]), -10**12) for i in np.nonzero(s10)[0]])
        fast = (prev >= 0) & (prev <= 60_000)
        c3020 = [k for k in t[20] if k in t[30] and 0 <= t[20][k] - t[30][k] <= 60_000]
        d2010 = np.array([t[10][k] - t[20][k] if k in t[10] else 10**12 for k in c3020])
        row.append(f"20→10 | 30→20 ≤60 s: n {len(d2010)} {np.mean((d2010 >= 0) & (d2010 <= 60_000)) * 100:.1f} %")
        row.append(f"10→0 | 20→10 ≤60 s: n {int(fast.sum())} {tk[s10][fast].mean() * 100:.1f} % · else n {int((~fast).sum())} {tk[s10][~fast].mean() * 100:.1f} %")
        print(DN[di], " · ".join(row))

    print("\n## 8 direction (U50 Z10 E5 o+5 S- τ300 / τ60): long toward a ceiling vs short toward a floor")
    for di in range(4):
        for d in (1, -1):
            sel = (A["di"] == di) & u50 & (A["d"] == d)
            a3, a6, r0 = cell("E5", 5, 0, 300, sel), cell("E5", 5, 0, 60, sel), cell("E5", 0, 0, 60, sel)
            print(f"{DN[di]} d {d:+d}: n {a3[0]} · reach60 {r0[1] * 100:.1f} % · gross τ300 {a3[3]:+.2f} · gross τ60 {a6[3]:+.2f}")

    print("\n## 9 slices by era (Z10, E5 and M, cell o+5 S- τ60 and τ300; gross bps · n) — X168 and X24, U50 / U100")
    ec3 = np.quantile(A["ecap"][(A["di"] <= 1)], [1 / 3, 2 / 3])
    eb = np.searchsorted(ec3, A["ecap"])
    m3 = np.quantile(A["m60"][(A["di"] <= 1)], [0.2, 0.4, 0.6, 0.8])
    mb = np.searchsorted(m3, A["m60"])
    hour = (A["t0"] // 3_600_000) % 24
    sess = np.select([hour < 8, hour < 13, hour < 21], [0, 1, 2], 3)
    print("ecap tercile edges $", ec3, "m60 quintile edges bps", m3)
    for di in (1, 0, 3):
        for en in ("E5", "M"):
            for nm, grp, vals in (("univ", np.where(u50, 0, 1), (0, 1)), ("m60 quintile", mb, range(5)), ("ecap tercile", eb, range(3)), ("session", sess, range(4))):
                for val in vals:
                    out = []
                    for era, em in (("A", ~eraB), ("B", eraB)):
                        sel = (A["di"] == di) & (grp == val) & em & (u50 if nm != "univ" else True)
                        c6, c3 = cell(en, 5, 0, 60, sel), cell(en, 5, 0, 300, sel)
                        out.append(f"{era}: n {c6[0]} τ60 {c6[3]:+.2f} τ300 {c3[3]:+.2f} take300 {c3[1] * 100:.0f} %")
                    print(f"{DN[di]} {en} {nm} {val}: " + " | ".join(out))


if __name__ == "__main__":
    main(sys.argv[1])
