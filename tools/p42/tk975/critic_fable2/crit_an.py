#!/usr/bin/env python3
"""Critic TK-975 (fable2): analysis of crit_bars.py output + the executor's stored trades (bars 2025, ticks 2026).
  python3 crit_an.py bars <out_dir> <m42|k24>
  python3 crit_an.py ticks
"""
import datetime as dt
import glob
import os
import sys

import numpy as np

DAY = 86_400_000
USD = 500.0


def net(kind, g):
    return g - 3.5 - np.where(kind == 1, 1.4, 3.5)


def mon(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m")


def ms_of(y, m, d):
    return int(dt.datetime(y, m, d, tzinfo=dt.timezone.utc).timestamp() * 1000)


def boot(day, nt, B=2000, seed=7):
    ud, inv = np.unique(day, return_inverse=True)
    s, c = np.bincount(inv, weights=nt), np.bincount(inv)
    k = np.random.default_rng(seed).integers(0, len(ud), (B, len(ud)))
    return np.quantile(s[k].sum(1) / np.maximum(c[k].sum(1), 1), [0.025, 0.975])


def runs(b):
    best = cur = 0
    for v in b:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def line(label, t0, t1, kind, g, d, months=False):
    n = len(g)
    if n < 5:
        return f"{label}: n {n}\n"
    nt = net(kind, g)
    day = t1 // DAY
    lo, hi = boot(day, nt)
    o = np.argsort(t0)
    full = np.zeros(int(day.max() - day.min() + 1))
    np.add.at(full, (day - day.min()).astype(int), nt)
    cum = np.cumsum(full)
    hiv, last, longest = -1e18, 0, 0
    for i, v in enumerate(cum):
        if v > hiv + 1e-9:
            hiv, last = v, i
        longest = max(longest, i - last)
    w, ls = nt[nt > 0], nt[nt <= 0]
    st, sm = kind == 2, (kind != 2) & (nt <= 0)
    usd = nt / 1e4 * USD
    sh = full.mean() / full.std() * np.sqrt(365) if full.std() > 0 else 0
    L, S = d == 1, d == -1
    txt = (f"{label}: n {n} | net {nt.mean():+.1f} [{lo:+.1f}; {hi:+.1f}] | gross {g.mean():+.1f} | win {100 * (nt > 0).mean():.0f} % | "
           f"R:R {w.mean() / -ls.mean():.2f} | wins {len(w)} · {usd[nt > 0].sum():+.0f} $ | stops {int(st.sum())} · {usd[st].sum():+.0f} $ | "
           f"small {int(sm.sum())} · {usd[sm].sum():+.0f} $ | takes {int((kind == 1).sum())} | runs minus/stop {runs(nt[o] <= 0)} / {runs(kind[o] == 2)} | "
           f"Sharpe {sh:.2f} | rehigh {longest} d | L {int(L.sum())} {nt[L].mean() if L.any() else 0:+.1f} S {int(S.sum())} {nt[S].mean() if S.any() else 0:+.1f}\n")
    if months:
        mo = np.array([mon(t) for t in t1])
        ms_ = sorted(set(mo))
        pos = sum(1 for m in ms_ if nt[mo == m].sum() > 0)
        txt += f"  months + {pos} / {len(ms_)}: " + " · ".join(
            f"{m[2:]} n{int((mo == m).sum())} {nt[mo == m].mean():+.0f} (st {int(((mo == m) & st).sum())}·{usd[(mo == m) & st].sum():+.0f} "
            f"sm {int(((mo == m) & sm).sum())}·{usd[(mo == m) & sm].sum():+.0f})" for m in ms_) + "\n"
    return txt


def conc(label, t0, t1, kind, g, sym):
    nt = net(kind, g)
    n = len(nt)
    o = np.argsort(-nt)
    k5 = max(1, int(round(0.05 * n)))
    day = t1 // DAY
    ud, inv = np.unique(day, return_inverse=True)
    ds = np.bincount(inv, weights=nt)
    us, sinv = np.unique(sym, return_inverse=True)
    ss = np.bincount(sinv, weights=nt)
    sc = np.bincount(sinv)
    so = np.argsort(-ss)
    do = np.argsort(-ds)
    tot = nt.sum()
    tk = kind == 1
    txt = (f"{label}: Σ {tot:+.0f} bps over {n} trades, {len(ud)} days, {len(us)} coins | takes {int(tk.sum())} carry {nt[tk].sum():+.0f}, the rest "
           f"{nt[~tk].sum():+.0f} ({nt[~tk].mean():+.1f} per trade)\n"
           f"  w/o top 5 % trades ({k5}): {nt[o[k5:]].mean():+.1f} | w/o top 1 % ({max(1, n // 100)}): {nt[o[max(1, n // 100):]].mean():+.1f} | "
           f"w/o top day: {nt[inv != do[0]].mean():+.1f} | w/o top 5 days: {nt[~np.isin(inv, do[:5])].mean():+.1f} | w/o top 10 days: "
           f"{nt[~np.isin(inv, do[:10])].mean():+.1f} | w/o top coin ({us[so[0]]} n{sc[so[0]]} Σ{ss[so[0]]:+.0f}): {nt[sinv != so[0]].mean():+.1f} | "
           f"w/o top 3 coins: {nt[~np.isin(sinv, so[:3])].mean():+.1f} | w/o top 10 coins: {nt[~np.isin(sinv, so[:10])].mean():+.1f}\n"
           f"  top 10 days Σ {ds[do[:10]].sum():+.0f} = {100 * ds[do[:10]].sum() / tot:.0f} % of Σ; days + {int((ds > 0).sum())} / {len(ds)}; coins + "
           f"{int((ss > 0).sum())} / {len(ss)}; top coins: " + ", ".join(f"{us[i]} n{sc[i]} {ss[i]:+.0f}" for i in so[:5]) + " | worst: "
           + ", ".join(f"{us[i]} n{sc[i]} {ss[i]:+.0f}" for i in so[-3:]) + "\n")
    return txt


def compound(label, t0, t1, nt, kind, lag=0):
    """one position at a time, 100 % equity. tie-breaks among same-t0 signals: theirs (earliest exit), random x300, best, worst.
    lag: a new entry is allowed only when t0 >= t1_prev + lag."""
    n = len(t0)
    res = {}

    def run(order):
        eq, free_at, taken = 1.0, -1, []
        for i in order:
            if t0[i] >= free_at:
                eq *= 1 + nt[i] / 1e4
                free_at = t1[i] + lag
                taken.append(i)
        return eq, taken
    res["theirs (earliest exit first)"] = run(np.lexsort((t1, t0)))
    res["best first (upper bound)"] = run(np.lexsort((-nt, t0)))
    res["worst first (lower bound)"] = run(np.lexsort((nt, t0)))
    rng = np.random.default_rng(5)
    rr = [run(np.lexsort((rng.random(n), t0)))[0] for _ in range(300)]
    ties = n - len(np.unique(t0))
    txt = f"{label} (lag {lag} ms; {ties} of {n} signals share an entry stamp with an earlier one):\n"
    for k, (eq, tk) in res.items():
        tk = np.array(tk)
        k_, n_ = kind[tk], nt[tk]
        txt += (f"  {k}: taken {len(tk)}, equity x{eq:.3f}, mean {n_.mean():+.1f} bps, win {100 * (n_ > 0).mean():.0f} %, stops {int((k_ == 2).sum())}, "
                f"runs minus/stop {runs(n_ <= 0)} / {runs(k_ == 2)}\n")
    txt += f"  random tie-break x300: equity median x{np.median(rr):.3f}, 5 % x{np.quantile(rr, .05):.3f}, 95 % x{np.quantile(rr, .95):.3f}\n"
    # simple no-compounding check: sum of taken nets
    return txt


def load_mine(out, src):
    A, S = [], []
    for f in sorted(glob.glob(f"{out}/{src}-*.npz")):
        z = np.load(f)
        if "a" in z.files and len(z["a"]):
            A.append(z["a"])
            S += [str(z["sym"])] * len(z["a"])
    return np.concatenate(A), np.array(S)


def cols(a):
    return (a[:, 2] * 60_000).astype(np.int64), (a[:, 3] * 60_000).astype(np.int64), a[:, 4].astype(int), a[:, 5], a[:, 1].astype(int)


def cmd_bars(out, src):
    A, S = load_mine(out, src)
    t0 = (A[:, 2] * 60_000).astype(np.int64)
    if src == "m42":
        periods = {"2025 (01.01-12.12.2025)": (ms_of(2025, 1, 1), ms_of(2025, 12, 13)), "2026 (13.12.2025-24.11.2026)": (ms_of(2025, 12, 13), ms_of(2026, 12, 1))}
    else:
        periods = {"2024 (01.01-11.12.2024)": (ms_of(2024, 1, 1), ms_of(2024, 12, 12))}
    names = {0: "30-day, D1 replica", 1: "30-day, harsh fills", 2: "30-day, next-minute-open entry + harsh fills", 3: "30-day, no speed cap",
             10: "1-day level", 11: "7-day level", 12: "14-day level", 13: "60-day level", 20: "random lines (D1 fills)",
             21: "random lines (next-minute open + harsh)"}
    P = []
    for pn, (a, b) in periods.items():
        P.append(f"\n===== {pn} =====\n")
        per = (t0 >= a) & (t0 < b)
        for v, nm in names.items():
            q = per & (A[:, 0] == v)
            P.append(line(f"[{v}] {nm}", *cols(A[q]), months=v in (0, 1, 2)))
            if v in (0, 2):
                P.append(conc(f"[{v}] concentration", t0[q], (A[q, 3] * 60_000).astype(np.int64), A[q, 4].astype(int), A[q, 5], S[q]))
        # halves of var 0
        q = per & (A[:, 0] == 0)
        med = np.median(t0[q])
        P.append(line("[0] first half", *cols(A[q & (t0 < med)])) + line("[0] second half", *cols(A[q & (t0 >= med)])))
        # speed buckets on var 3
        q3 = per & (A[:, 0] == 3)
        for lo_, hi_ in ((-1e9, 0), (0, 10), (10, 20), (20, 38), (38, 80), (80, 1e9)):
            qq = q3 & (A[:, 6] > lo_) & (A[:, 6] <= hi_)
            P.append(line(f"[3] speed ({lo_:.0f}; {hi_:.0f}] bps", *cols(A[qq])))
        # rank buckets on var 0
        for lo_, hi_ in ((1, 10), (11, 30), (31, 60), (61, 100)):
            qq = q & (A[:, 7] >= lo_) & (A[:, 7] <= hi_)
            P.append(line(f"[0] ranks {lo_}-{hi_}", *cols(A[qq])))
        # random lines by distance to the 30-day extreme
        q20 = per & (A[:, 0] == 20)
        dist = A[:, 8]
        for lo_, hi_ in ((-1e9, 0), (0, 60), (60, 200), (200, 500), (500, 1500), (1500, 1e9)):
            qq = q20 & (dist > lo_) & (dist <= hi_)
            P.append(line(f"[20] random lines, 30-day extreme {lo_:.0f}..{hi_:.0f} bps beyond the line", *cols(A[qq])))
        # random lines relative to a real event of the same coin and direction (var 0 trades)
        ev = {}
        for s, d_, t in zip(S[q], A[q, 1], t0[q]):
            ev.setdefault((s, int(d_)), []).append(t)
        ev = {k: np.sort(np.array(v)) for k, v in ev.items()}
        rel = np.full(len(A), np.nan)
        opp = np.full(len(A), np.nan)
        for i in np.nonzero(q20)[0]:
            for dd, arr in ((int(A[i, 1]), rel), (-int(A[i, 1]), opp)):
                e = ev.get((S[i], dd))
                if e is None:
                    continue
                j = np.searchsorted(e, t0[i])
                best = np.inf
                if j < len(e):
                    best = e[j] - t0[i]                     # event later: negative offset of the line
                    arr[i] = -best
                if j > 0 and t0[i] - e[j - 1] < abs(best):
                    arr[i] = t0[i] - e[j - 1]
        H = 3_600_000
        for nm, arr in (("same direction", rel), ("opposite direction", opp)):
            for lo_, hi_, lab in ((-24 * H, -H / 2, "24 h .. 30 min BEFORE a real trade"), (H / 2, 6 * H, "30 min .. 6 h AFTER"),
                                  (6 * H, 24 * H, "6 .. 24 h AFTER"), (24 * H, 72 * H, "1 .. 3 d AFTER")):
                qq = q20 & (arr > lo_) & (arr <= hi_)
                P.append(line(f"[20] random lines {lab} ({nm}, same coin)", *cols(A[qq])))
        far = q20 & ~(np.abs(rel) <= 72 * H) & ~(np.abs(opp) <= 72 * H)
        P.append(line("[20] random lines > 3 d from any real trade of the coin", *cols(A[far])))
        # compounding on my replica
        nt = net(A[q, 4], A[q, 5])
        P.append(compound("[0] compounding, my replica", t0[q], (A[q, 3] * 60_000).astype(np.int64), nt, A[q, 4].astype(int)))
        P.append(compound("[0] compounding, my replica, exit minute fully closed first", t0[q], (A[q, 3] * 60_000).astype(np.int64), nt, A[q, 4].astype(int), lag=60_000))
        q2 = per & (A[:, 0] == 2)
        P.append(compound("[2] compounding, next-minute-open entry + harsh fills", t0[q2] + 60_000, (A[q2, 3] * 60_000).astype(np.int64),
                          net(A[q2, 4], A[q2, 5]), A[q2, 4].astype(int), lag=60_000))
    if src == "m42":
        # the executor's stored D1 rows: reproduce and match
        T, TS = [], []
        for f in sorted(glob.glob("/data/tk-975/d/bars/*.npy")):
            a = np.load(f)
            if len(a):
                T.append(a)
                TS += [os.path.basename(f)[:-4]] * len(a)
        T, TS = np.concatenate(T), np.array(TS)
        y1 = ms_of(2025, 12, 13)
        r = (T[:, 0] == 0) & (T[:, 2] < y1)
        P.append("\n===== executor's stored D1 rows (R38, 2025) =====\n")
        tt0, tt1, tk, tg, td = T[r, 2].astype(np.int64), T[r, 3].astype(np.int64), T[r, 4].astype(int), T[r, 5], T[r, 1].astype(int)
        P.append(line("stored D1 R38 2025", tt0, tt1, tk, tg, td, months=True))
        P.append(conc("stored D1 concentration", tt0, tt1, tk, tg, TS[r]))
        P.append(compound("stored D1 compounding", tt0, tt1, net(tk, tg), tk))
        P.append(compound("stored D1 compounding, exit minute fully closed first", tt0, tt1, net(tk, tg), tk, lag=60_000))
        mine = per0 = (A[:, 0] == 0) & (t0 < y1)
        km = {(s, int(d_), int(t)): (int(k), g) for s, d_, t, k, g in zip(S[mine], A[mine, 1], t0[mine], A[mine, 4], A[mine, 5])}
        kt = {(s, int(d_), int(t)): (int(k), g) for s, d_, t, k, g in zip(TS[r], td, tt0, tk, tg)}
        both = set(km) & set(kt)
        dg = np.array([km[k][1] - kt[k][1] for k in both])
        P.append(f"match my replica vs stored: mine {len(km)}, stored {len(kt)}, both {len(both)}, kind equal {sum(km[k][0] == kt[k][0] for k in both)}, "
                 f"gross diff mean {dg.mean():+.3f} max |{np.abs(dg).max():.3f}|; only mine {len(set(km) - set(kt))}, only stored {len(set(kt) - set(km))}\n")
        del per0
    txt = "".join(P)
    open(f"{out}/report-{src}.txt", "w").write(txt)
    print(txt)


def cmd_ticks():
    OS, SS, TAUS = [30, 50, 75, 100, 150, 200], [0, 150], [300, 900, 1800]
    CELLS = [(o, s, t) for o in OS for s in SS for t in TAUS]
    j = CELLS.index((200, 150, 1800))
    K = {k: [] for k in ("li", "d", "t0", "m60", "rank", "te", "kind", "g", "g250", "off")}
    SY = []
    for f in sorted(glob.glob("/data/tk-975/v2b/ev/*.npz")):
        a = np.load(f)
        if "li" not in a.files:
            continue
        for k in K:
            K[k].append(a[k])
        SY += [str(a["sym"])] * len(a["li"])
    K = {k: np.concatenate(v) for k, v in K.items()}
    SY = np.array(SY)
    li, d, te, rank, m60 = K["li"], K["d"], K["te"].astype(np.int64), K["rank"], K["m60"]
    kind, g, g250, off = K["kind"].astype(int), K["g"].astype(float), K["g250"].astype(float), K["off"].astype(np.int64)
    P = [f"cell index {j} of {len(CELLS)} = {CELLS[j]} (last cell of the grid); rows {len(li)}; lines: " +
         ", ".join(f"{n}={int((li == i).sum())}" for i, n in enumerate(["X336", "X720", "X720a", "R38"])) + "\n"]
    base = (li == 1) & (rank <= 100) & (kind[:, j] >= 1)
    t1 = te + off[:, j]
    P.append(line("TICK 30-day top-100 <=38 (fixed cell)", te[base], t1[base], kind[base, j], g[base, j], d[base], months=True))
    P.append(conc("TICK concentration", te[base], t1[base], kind[base, j], g[base, j], SY[base]))
    P.append(line("TICK same, stop/time exits at the worst print of 250 ms", te[base], t1[base], kind[base, j], g250[base, j], d[base]))
    med = np.median(te[base])
    P.append(line("TICK first half", te[base & (te < med)], t1[base & (te < med)], kind[base & (te < med), j], g[base & (te < med), j], d[base & (te < med)]))
    P.append(line("TICK second half", te[base & (te >= med)], t1[base & (te >= med)], kind[base & (te >= med), j], g[base & (te >= med), j], d[base & (te >= med)]))
    for lo_, hi_ in ((1, 10), (11, 30), (31, 60), (61, 100)):
        q = base & (rank >= lo_) & (rank <= hi_)
        P.append(line(f"TICK ranks {lo_}-{hi_}", te[q], t1[q], kind[q, j], g[q, j], d[q]))
    alls = (li == 2) & (rank <= 100) & (kind[:, j] >= 1)
    for lo_, hi_ in ((-1e9, 0), (0, 10), (10, 20), (20, 38), (38, 80), (80, 1e9)):
        q = alls & (m60 > lo_) & (m60 <= hi_)
        P.append(line(f"TICK any-speed line, 60-s move ({lo_:.0f}; {hi_:.0f}]", te[q], t1[q], kind[q, j], g[q, j], d[q]))
    rl = (li == 3) & (rank <= 100) & (kind[:, j] >= 1)
    P.append(line("TICK random slow lines, same cell", te[rl], t1[rl], kind[rl, j], g[rl, j], d[rl]))
    P.append(compound("TICK compounding", te[base], t1[base], net(kind[base, j], g[base, j]), kind[base, j]))
    # selection surface: 36 cells x 3 lines x 3 universes, joint day bootstrap of the max (White reality check, centred)
    P.append("\nSurface (net VIP 3, bps) for the 30-day <=38 line, top-100 pooled; rows take o, columns stop none τ 300/900/1800, stop 150 τ 300/900/1800:\n")
    for io, o_ in enumerate(OS):
        row = []
        for c in range(6):
            jj = io * 6 + c
            q = (li == 1) & (rank <= 100) & (kind[:, jj] >= 1)
            row.append(f"{net(kind[q, jj], g[q, jj]).mean():+6.1f}")
        P.append(f"  o +{o_:<3}: " + " ".join(row) + "\n")
    unis = {"top-50": rank <= 50, "51-100": (rank > 50) & (rank <= 100), "top-100": rank <= 100}
    day_all = te // DAY
    ud = np.unique(day_all[li < 3])
    nd = len(ud)
    names, Ssum, Cnt = [], [], []
    for l_, ln in ((0, "X336"), (1, "X720"), (2, "X720a")):
        for un, um in unis.items():
            for jj, cell in enumerate(CELLS):
                q = (li == l_) & um & (kind[:, jj] >= 1)
                nt_ = net(kind[q, jj], g[q, jj])
                di = np.searchsorted(ud, (te[q] + off[q, jj]) // DAY)
                di = np.clip(di, 0, nd - 1)
                Ssum.append(np.bincount(di, weights=nt_, minlength=nd))
                Cnt.append(np.bincount(di, minlength=nd))
                names.append(f"{ln} {un} o{cell[0]} s{cell[1]} t{cell[2]}")
    Ssum, Cnt = np.array(Ssum), np.array(Cnt)
    obs = Ssum.sum(1) / np.maximum(Cnt.sum(1), 1)
    rng = np.random.default_rng(11)
    Bn = 3000
    mx_all = np.zeros(Bn)
    bm = np.zeros((Bn, len(obs)))
    for b in range(Bn):
        w = np.bincount(rng.integers(0, nd, nd), minlength=nd)
        bm[b] = (Ssum @ w) / np.maximum(Cnt @ w, 1)
    se = bm.std(0)
    tobs = obs / se
    tb = (bm - obs) / se
    P.append(f"\nSelection (tick era): {len(obs)} cells (3 lines x 3 universes x 36), day-block bootstrap x{Bn}, {nd} days\n")
    P.append(f"  cells with net > 0: {int((obs > 0).sum())} of {len(obs)}; mean of all cells {obs.mean():+.1f}; best cells: " +
             "; ".join(f"{names[i]} {obs[i]:+.1f} (t {tobs[i]:.2f})" for i in np.argsort(-obs)[:6]) + "\n")
    fams = {"all 324": np.ones(len(obs), bool), "X720 top-100 (36 cells)": np.array([n.startswith("X720 top-100") for n in names]),
            "X720 + X720a + X336, top-100 pooled (108)": np.array(["top-100" in n for n in names])}
    it = names.index("X720 top-100 o200 s150 t1800")
    P.append(f"  the claimed cell: {obs[it]:+.2f}, bootstrap se {se[it]:.2f}, t {tobs[it]:.2f}\n")
    for fn, fm in fams.items():
        mxm = (bm[:, fm] - obs[fm]).max(1)
        mxt = tb[:, fm].max(1)
        P.append(f"  family {fn}: expected max of centred noise {mxm.mean():+.1f} bps (95 % {np.quantile(mxm, .95):+.1f}); p(max noise mean >= claimed {obs[it]:+.1f}) = "
                 f"{(mxm >= obs[it]).mean():.3f}; studentized: E max t {mxt.mean():.2f}, p(max t >= {tobs[it]:.2f}) = {(mxt >= tobs[it]).mean():.3f}; "
                 f"family mean {obs[fm].mean():+.1f}, family best {obs[fm].max():+.1f}\n")
    txt = "".join(P)
    os.makedirs("/data/tk-975/crit3/out", exist_ok=True)
    open("/data/tk-975/crit3/out/report-ticks.txt", "w").write(txt)
    print(txt)


if __name__ == "__main__":
    if sys.argv[1] == "bars":
        cmd_bars(sys.argv[2], sys.argv[3])
    else:
        cmd_ticks()
