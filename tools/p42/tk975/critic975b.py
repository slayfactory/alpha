#!/usr/bin/env python3
"""TK-975 Fable critic, second pass on the stored npz (read-only): tail anatomy, PIT tail-coin filter, slow approaches at
Z 10 / 20 / 30, continuation beyond the level, L30 levels that coincide with an aged extreme.

  python3 critic975b.py <ev_dir>
"""
import glob
import sys

import numpy as np

OS = [-5, -2, 0, 2, 5]
SS = [20, 30, 50, 100, 0]
TAUS = [30, 60, 120, 300]
ERA_B_MS = 1782864000000
DN = ["X24", "X168", "L30", "PL"]


def cj(o, s, tau):
    return OS.index(o) * 20 + SS.index(s) * 4 + TAUS.index(tau)


COLS = [cj(0, 0, 60), cj(0, 0, 300), cj(5, 0, 60), cj(5, 0, 300), cj(5, 100, 300)]
R60, R300, G60, G300, G100 = range(5)


def main(evdir):
    files = sorted(f for f in glob.glob(f"{evdir}/*.npz") if not f.endswith("-agg.npz"))
    acc = {}
    names = []
    for si, f in enumerate(files):
        z = np.load(f, allow_pickle=False)
        names.append(str(z["sym"]))
        s = (z["rank"] <= 50) & (z["z"] <= 30)
        if not s.any():
            continue
        acc.setdefault("sym", []).append(np.full(s.sum(), si))
        for k in ("t0", "di", "z", "d", "px", "m60", "dist0"):
            acc.setdefault(k, []).append(z[k][s])
        for en in ("E5", "M"):
            acc.setdefault(f"{en}_has", []).append(z[f"{en}_has"][s])
            acc.setdefault(f"{en}_e", []).append(z[f"{en}_e"][s])
            acc.setdefault(f"{en}_kind", []).append(z[f"{en}_kind"][s][:, COLS])
            acc.setdefault(f"{en}_g", []).append(z[f"{en}_g"][s][:, COLS])
    A = {k: np.concatenate(v) for k, v in acc.items()}
    eraB = A["t0"] >= ERA_B_MS
    mon = (A["t0"] // 86_400_000 // 30.44).astype(np.int64)
    z10 = A["z"] == 10

    def st(en, col, sel):
        k = A[f"{en}_kind"][:, col]
        v = sel & A[f"{en}_has"] & (k >= 1)
        g = A[f"{en}_g"][v, col] / 10.0
        return int(v.sum()), (float((k[v] == 1).mean()) if v.any() else 0.0), (float(g.mean()) if v.any() else 0.0)

    print("## A tail: worst 1 % of trades, cell Z10 o+5 S- τ300, U50")
    for di in (0, 1):
        for en in ("E5", "M"):
            k = A[f"{en}_kind"][:, G300]
            v = np.nonzero(z10 & (A["di"] == di) & A[f"{en}_has"] & (k >= 1))[0]
            g = A[f"{en}_g"][v, G300] / 10.0
            o = np.argsort(g)[: max(1, len(g) // 100)]
            w = v[o]
            cs, cn = np.unique(A["sym"][w], return_counts=True)
            top = sorted(zip(cn.tolist(), [names[c] for c in cs]), reverse=True)[:8]
            clip = (A[f"{en}_g"][v, G300] <= -29990).sum()
            print(f"{DN[di]} {en}: n {len(g)} tail n {len(o)} mean {g[o].mean():+.0f} · coins in tail {len(cs)} · top {top} · long share {np.mean(A['d'][w] > 0) * 100:.0f} %"
                  f" · era B share {eraB[w].mean() * 100:.0f} % · m60 median tail {np.median(A['m60'][w]):.0f} vs all {np.median(A['m60'][v]):.0f} · clipped at -3000: {int(clip)}")
            # distinct days
            print(f"    tail distinct days {len(np.unique(A['t0'][w] // 86_400_000))} · same cell with S100: gross {(A[f'{en}_g'][v, G100] / 10.0).mean():+.2f}")

    print("\n## B PIT tail-coin filter: a coin is skipped in month M if it had a trade < −300 bps (same cell, any definition) in any earlier month")
    for en in ("E5", "M"):
        k = A[f"{en}_kind"][:, G300]
        valid = z10 & (A["di"] < 3) & A[f"{en}_has"] & (k >= 1)
        g = A[f"{en}_g"][:, G300] / 10.0
        bad = valid & (g < -300)
        first_bad = {}
        for s_, m_ in zip(A["sym"][bad], mon[bad]):
            first_bad[s_] = min(first_bad.get(s_, 10**9), m_)
        fb = np.array([first_bad.get(s_, 10**9) for s_ in A["sym"]])
        keep = mon <= fb
        slow_e = {di: np.quantile(A["m60"][valid & (A["di"] == di)], 0.4) for di in range(3)}
        for di in (1, 0, 2):
            slow = A["m60"] <= slow_e[di]
            for nm, sel in (("all", valid), ("PIT clean coins", valid & keep), ("slow 40 %", valid & slow), ("slow ∧ clean", valid & slow & keep)):
                out = []
                for era, em in (("A", ~eraB), ("B", eraB)):
                    x = sel & (A["di"] == di) & em
                    out.append(f"{era}: n {int(x.sum())} gross {g[x].mean() if x.any() else 0:+.2f} take {(k[x] == 1).mean() * 100 if x.any() else 0:.0f} % worst {g[x].min() if x.any() else 0:+.0f}")
                print(f"{DN[di]} {en} {nm}: " + " | ".join(out))

    print("\n## C slow approaches (bottom 40 % of the line's 60-s move) at Z 10 / 20 / 30, cell o+5 S- τ60 / τ300, E5 and M, by era; entry slippage E5")
    lq = A["px"].astype(np.float64)
    touch = lq * (1 - A["d"] * A["dist0"] / 1e4)
    for di in (1, 0, 2, 3):
        for zz in (10, 20, 30):
            base = (A["di"] == di) & (A["z"] == zz)
            edge = np.quantile(A["m60"][base], 0.4) if di < 3 else np.quantile(A["m60"][(A["di"] == 1) & (A["z"] == zz)], 0.4)
            for nm, sel in (("slow", base & (A["m60"] <= edge)), ("rest", base & (A["m60"] > edge))):
                out = []
                for en in ("E5", "M"):
                    for era, em in (("A", ~eraB), ("B", eraB)):
                        a6, a3 = st(en, G60, sel & em), st(en, G300, sel & em)
                        out.append(f"{en} {era}: n {a3[0]} τ60 {a6[2]:+.2f} τ300 {a3[2]:+.2f} take {a3[1] * 100:.0f} %")
                v = sel & A["E5_has"]
                sl = A["d"][v] * (A["E5_e"][v] - touch[v]) / touch[v] * 1e4
                print(f"{DN[di]} Z{zz} {nm} (edge {edge:.0f} bps): " + " | ".join(out) + f" | E5 slip mean {sl.mean():+.2f}")

    print("\n## D continuation: P(take o+5 | take o 0), τ300, E5, Z10, by line and slow / rest, era")
    for di in range(4):
        base = (A["di"] == di) & z10
        edge = np.quantile(A["m60"][(A["di"] == min(di, 1)) & z10], 0.4)
        for nm, sel in (("slow", base & (A["m60"] <= edge)), ("rest", base & (A["m60"] > edge))):
            out = []
            for era, em in (("A", ~eraB), ("B", eraB)):
                x = sel & em & A["E5_has"] & (A["E5_kind"][:, R300] >= 1) & (A["E5_kind"][:, G300] >= 1)
                r0 = A["E5_kind"][x, R300] == 1
                r5 = A["E5_kind"][x, G300] == 1
                out.append(f"{era}: n {int(x.sum())} reach {r0.mean() * 100:.1f} % · +5 beyond {r5.mean() * 100:.1f} % · conversion {r5.sum() / max(r0.sum(), 1) * 100:.1f} %")
            print(f"{DN[di]} {nm}: " + " | ".join(out))

    print("\n## E L30 (P-42 detector) levels that coincide with an aged extreme (same coin, direction, |price| ≤ 10 bps, |t0| ≤ 600 s), Z10")
    tag = np.zeros(len(A["t0"]), np.int8)
    for s_ in np.unique(A["sym"][z10 & (A["di"] == 2)]):
        ms = (A["sym"] == s_) & z10
        li = np.nonzero(ms & (A["di"] == 2))[0]
        for di, tg in ((0, 1), (1, 2)):
            xi = np.nonzero(ms & (A["di"] == di))[0]
            if len(xi) == 0:
                continue
            for i in li:
                c = (A["d"][xi] == A["d"][i]) & (np.abs(A["t0"][xi] - A["t0"][i]) <= 600_000) & (np.abs(A["px"][xi] / A["px"][i] - 1) * 1e4 <= 10)
                if c.any():
                    tag[i] = tg
    for tg, nm in ((0, "L30 only"), (1, "L30 = X24"), (2, "L30 = X168")):
        for en in ("E5", "M"):
            out = []
            for era, em in (("A", ~eraB), ("B", eraB)):
                sel = z10 & (A["di"] == 2) & (tag == tg) & em
                r6, r3, g6, g3 = st(en, R60, sel), st(en, R300, sel), st(en, G60, sel), st(en, G300, sel)
                out.append(f"{era}: n {g3[0]} reach60 {r6[1] * 100:.0f} % reach300 {r3[1] * 100:.0f} % +5 beyond {g3[1] * 100:.0f} % gross τ60 {g6[2]:+.2f} τ300 {g3[2]:+.2f}")
            print(f"{nm} {en}: " + " | ".join(out))


if __name__ == "__main__":
    main(sys.argv[1])
