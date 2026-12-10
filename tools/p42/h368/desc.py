#!/usr/bin/env python3
"""H-368 restatement, Fable critic — descriptive cut of EXISTING outputs (not a prereg read, no verdict).

TK-977 fill files (`/data/tk977/out/f/<sym>/<day>.npz`, rows E / B / K with real book-walk prices at 5 holds) joined with the
minute bars (`/data/bars/m42`): where does the entry stand against the local extreme of the last 60 / 240 / 1440 closed minutes,
what is the 5-min NATR(14), and what did the price do after the wall was eaten.

  desc.py ext <tk977 out> <dst>     per-coin feature tables → <dst>/x/<sym>.npz
  desc.py rep <dst>                 tables → stdout

Direction d = «with the eaters»: +1 at an ask wall (long), −1 at a bid wall (short). q = d · price, favourable = higher q.
Per signal, no one-position filter. Gross = before fees.
"""
import glob
import os
import sys
from multiprocessing import Pool

import numba
import numpy as np

sys.path.insert(0, os.environ.get("P42", "/data/tk-975/code/tools/p42"))
M42 = "/data/bars/m42"
D = 1440
WS = (60, 240, 1440)
FW = (15, 60)
ROWS = (0, 1, 5)  # E, B, K


@numba.njit(cache=True)
def roll_ext(v, w, sign):
    """Trailing extreme of v over [i − w + 1, i] (sign +1 max, −1 min) and the index of the extreme bar (latest on ties)."""
    n = len(v)
    out = np.empty(n)
    idx = np.empty(n, np.int64)
    dq = np.empty(n, np.int64)
    h = 0
    t = 0
    for i in range(n):
        x = v[i] * sign
        while t > h and v[dq[t - 1]] * sign <= x:
            t -= 1
        dq[t] = i
        t += 1
        if dq[h] <= i - w:
            h += 1
        out[i] = v[dq[h]]
        idx[i] = dq[h]
    return out, idx


def bars(sym):
    import bars42 as B
    b, days, _ = B.read_store(f"{M42}/{sym}.m42")
    a0, a1 = days[0][0], days[-1][0]
    n = (a1 - a0 + 1) * D
    cols = np.zeros((4, n))
    ok = np.zeros(n, bool)
    for d, off, ln in days:
        k = (d - a0) * D
        cols[:, k:k + D] = B.decode_day(b[off:off + ln])[:4] / 1e8
        ok[k:k + D] = True
    ok &= cols[1] > 0
    o, h, l, c = cols
    # forward-fill gaps with the last close (flat bars), ok keeps the truth
    last = np.maximum.accumulate(np.where(ok, np.arange(n), -1))
    f = last >= 0
    cf = np.where(f, c[np.maximum(last, 0)], np.nan)
    h = np.where(ok, h, cf)
    l = np.where(ok, l, cf)
    c = cf
    return a0 * D, h, l, c, ok


def feats(sym, files):
    m0, h, l, c, ok = bars(sym)
    n = len(h)
    okc = np.r_[0, np.cumsum(ok)]
    hi = {w: roll_ext(h, w, 1.0) for w in WS + FW + (5,)}
    lo = {w: roll_ext(l, w, -1.0) for w in WS + FW + (5,)}
    pc5 = np.r_[np.full(5, np.nan), c[:-5]]
    tr5 = np.maximum(hi[5][0] - lo[5][0], np.maximum(np.abs(hi[5][0] - pc5), np.abs(lo[5][0] - pc5)))
    natr5 = np.full(n, np.nan)
    acc = np.zeros(n)
    for k in range(14):
        acc[70:] += tr5[70 - 5 * k:n - 5 * k]
    natr5[70:] = acc[70:] / 14 / c[70:] * 100
    pc1 = np.r_[np.nan, c[:-1]]
    tr1 = np.maximum(h - l, np.maximum(np.abs(h - pc1), np.abs(l - pc1)))
    cs = np.r_[0, np.cumsum(np.nan_to_num(tr1))]
    natr1 = np.full(n, np.nan)
    natr1[30:] = (cs[31:] - cs[1:-30]) / 30 / c[30:] * 100
    res = {}
    for p in files:
        z = np.load(p)
        row = z["row"].astype(np.int8)
        k = np.isin(row, ROWS) & ~z["dirty"].astype(bool)
        k &= ~((row == 1) & ((z["dk"] < 0) | (z["dk"] > 1)))
        ix = np.flatnonzero(k)
        if not len(ix):
            continue
        row = row[ix]
        tau = z["tau"][ix]
        side = z["side"][ix]
        dirn = z["dirn"][ix].astype(np.float64)
        d = np.where(side == 1, -1.0, 1.0)
        ent = z["ent"][ix][:, 0, :]                # 4 ms, [2500, 500]
        ex = z["ex"][ix][:, 0]                     # [n, 5 holds, 2 sizes]
        bad = ~np.isfinite(ent[:, 0]) | z["far"][ix].astype(bool)
        g = (ex / ent[:, None, :] - 1) * 1e4 * dirn[:, None, None]   # gross of the row's own trade
        g[bad] = np.nan
        P = ent[:, 1]
        m = tau // 60000 - m0                      # the entry minute; closed minutes are ≤ m − 1
        inb = (m - 1 - max(WS) >= 0) & (m + max(FW) < n) & np.isfinite(P)
        j = np.where(inb, m - 1, max(WS))
        out = dict(row=row, tau=tau, d=d.astype(np.int8), cov=z["cov"][ix].astype(bool), zl=z["zl_dec"][ix].astype(np.float32),
                   cell=z["cell"][ix].astype(np.int8), spread=z["spread"][ix].astype(np.float32),
                   spd10=z["spd10"][ix].astype(np.float32), g=g.astype(np.float32), inb=inb,
                   wsize=z["wsize"][ix].astype(np.float32), why=z["why"][ix].astype(np.int8),
                   te=np.clip(z["t10e"][ix] - tau, -1, 4 * 10 ** 9).astype(np.float64),
                   tn=np.clip(z["tend"][ix] - tau, -1, 4 * 10 ** 9).astype(np.float64),
                   natr5=np.where(inb, natr5[j], np.nan).astype(np.float32),
                   natr1=np.where(inb, natr1[j], np.nan).astype(np.float32),
                   run15=np.where(inb, d * (P / c[np.maximum(j - 15, 0)] - 1) * 1e4, np.nan).astype(np.float32),
                   okh=np.where(inb, (okc[j + 1] - okc[j - 59]) / 60.0, 0).astype(np.float32),
                   inbar=(P >= l[np.minimum(j + 1, n - 1)] * 0.9995) & (P <= h[np.minimum(j + 1, n - 1)] * 1.0005))
        for w in WS:
            lv = np.where(d > 0, hi[w][0][j], lo[w][0][j])
            ai = np.where(d > 0, hi[w][1][j], lo[w][1][j])
            out[f"x{w}"] = np.where(inb, d * (P - lv) / lv * 1e4, np.nan).astype(np.float32)
            out[f"age{w}"] = np.where(inb, j - ai, -1).astype(np.int32)
        for w in FW:
            jf = np.minimum(j + 1 + w, n - 1)       # window [m + 1, m + w]
            fav = np.where(d > 0, hi[w][0][jf], lo[w][0][jf])
            adv = np.where(d > 0, lo[w][0][jf], hi[w][0][jf])
            out[f"mfe{w}"] = np.where(inb, d * (fav - P) / P * 1e4, np.nan).astype(np.float32)
            out[f"mae{w}"] = np.where(inb, d * (adv - P) / P * 1e4, np.nan).astype(np.float32)
        day = os.path.basename(p)[:10]
        out["day"] = np.full(len(ix), int(day.replace("-", "")), np.int32)
        res[day] = out
    if not res:
        return None
    keys = next(iter(res.values())).keys()
    return {k: np.concatenate([r[k] for r in res.values()]) for k in keys}


def one(a):
    sym, files, dst = a
    try:
        r = feats(sym, files)
    except Exception as e:  # noqa: BLE001
        return sym, f"FAIL {type(e).__name__} {e}"
    if r is None:
        return sym, "empty"
    np.savez(f"{dst}/x/{sym}.npz", **r)
    return sym, f"ok {len(r['row'])}"


def ext(src, dst):
    os.makedirs(f"{dst}/x", exist_ok=True)
    jobs = []
    for sd in sorted(glob.glob(f"{src}/f/*")):
        sym = os.path.basename(sd)
        if not os.path.exists(f"{M42}/{sym}.m42"):
            print(sym, "no bars", flush=True)
            continue
        jobs.append((sym, sorted(glob.glob(f"{sd}/*.npz")), dst))
    with Pool(3, maxtasksperchild=4) as P:
        for sym, st in P.imap_unordered(one, jobs):
            print(sym, st, flush=True)
    print("EXT DONE", flush=True)


# ---------------------------------------------------------------- report

HN = ("2 s", "10 s", "1 min", "5 min", "30 min")
ZB = np.array([2500.0, 12500.0, 50000.0])
ZN = ("< 2,5 k$", "2,5–12,5 k$", "12,5–50 k$", "≥ 50 k$")


def load(dst):
    acc = {}
    for i, p in enumerate(sorted(glob.glob(f"{dst}/x/*.npz"))):
        z = np.load(p)
        for k in z.files:
            acc.setdefault(k, []).append(z[k])
        acc.setdefault("coin", []).append(np.full(len(z["row"]), i, np.int16))
    return {k: np.concatenate(v) for k, v in acc.items()}


def ci(v, day, nb=1000, seed=368):
    """Mean and the day-block bootstrap 95 % interval."""
    f = np.isfinite(v)
    v, day = v[f], day[f]
    if len(v) < 30:
        return np.nan, np.nan, np.nan
    u, inv = np.unique(day, return_inverse=True)
    s = np.bincount(inv, v)
    c = np.bincount(inv).astype(float)
    rng = np.random.default_rng(seed)
    pick = rng.integers(0, len(u), (nb, len(u)))
    b = s[pick].sum(1) / c[pick].sum(1)
    return v.mean(), np.percentile(b, 2.5), np.percentile(b, 97.5)


def fm(x):
    return "—" if not np.isfinite(x) else f"{x:+.1f}"


def line(name, m, A, size=1, holds=(0, 1, 2, 3, 4), with_ci=(3, 4)):
    g = A["g"][m][:, :, size]
    n = int(np.isfinite(g[:, 0]).sum())
    cd = len(np.unique(A["coin"][m].astype(np.int64) * 10 ** 9 + A["day"][m]))
    cd = f"{cd} / {len(np.unique(A['coin'][m].astype(np.int64) * 10 ** 8 + A['tau'][m] // 900_000))}"
    cells = []
    for hh in holds:
        if hh in with_ci:
            a, lo_, hi_ = ci(g[:, hh], A["day"][m])
            cells.append(f"{fm(a)} [{fm(lo_)}; {fm(hi_)}]")
        else:
            v = g[:, hh]
            cells.append(fm(np.nanmean(v)) if np.isfinite(v).sum() >= 30 else "—")
    return f"| {name} | {n} | {cd} | {len(np.unique(A['coin'][m]))} | " + " | ".join(cells) + " |"


def head(first):
    print(f"| {first} | n | coin-days / 15-min clusters | coins | " + " | ".join(HN) + " |")
    print("|---|---|---|---|" + "---|" * len(HN))


def pos(A, w=60, age=5):
    """0 inside (level > 100 bps away), 1 below the level (10–100 bps to go), 2 AT the level (−10 … +5 bps, extreme ≥ `age` min old),
    3 beyond (> +5 bps: a fresh extreme of the window), 4 at a running extreme (−10 … +5, extreme younger than `age`)."""
    x = A[f"x{w}"]
    a = A[f"age{w}"]
    p = np.full(len(x), -1, np.int8)
    p[x < -100] = 0
    p[(x >= -100) & (x < -10)] = 1
    p[(x >= -10) & (x <= 5) & (a >= age)] = 2
    p[x > 5] = 3
    p[(x >= -10) & (x <= 5) & (a < age)] = 4
    return p


PN = ("inside, level > 100 bps away", "below the level, 10–100 bps to go", "AT the level (−10 … +5 bps, extreme ≥ 5 min old)",
      "beyond the level (> +5 bps)", "at a running extreme (< 5 min old)")


def rep(dst):
    A = load(dst)
    year = A["day"] // 10000
    ok = A["inb"] & (A["okh"] >= 0.9)
    zb = np.searchsorted(ZB, A["zl"], "right")
    K, E, Bq = A["row"] == 5, A["row"] == 0, A["row"] == 1
    print(f"entries {len(year)}; E {E.sum()} B {Bq.sum()} K {K.sum()}; with bars {ok.mean():.3f}; entry price inside its minute bar "
          f"{A['inbar'][ok].mean():.4f}")
    q = np.nanpercentile(A["natr5"][ok & K], [10, 25, 50, 75, 90, 95, 99])
    print("NATR 5-min(14) % at K entries: p10/25/50/75/90/95/99 =", " / ".join(f"{x:.2f}" for x in q))
    q = np.nanpercentile(A["natr1"][ok & K], [10, 25, 50, 75, 90, 95, 99])
    print("NATR 1-min(30) % at K entries: p10/25/50/75/90/95/99 =", " / ".join(f"{x:.2f}" for x in q))
    ncol = os.environ.get("NCOL", "natr5")       # natr5 = 5-min NATR(14); natr1 = the owner's NATR(30) on 1-min bars
    edges = [float(x) for x in os.environ.get("NEDGES", "1,2").split(",")]
    hv_th = float(os.environ.get("HV", "1.0"))
    print(f"NATR column {ncol}, edges {edges} %, «volatile» = ≥ {hv_th} %")
    A["natr5"] = A[ncol]
    nb = np.digitize(A["natr5"], edges)
    NN = tuple([f"NATR < {edges[0]:g} %"] + [f"{lo_:g}–{hi_:g} %" for lo_, hi_ in zip(edges, edges[1:])] + [f"> {edges[-1]:g} %"])
    for w in WS:
        p = pos(A, w)
        print(f"\n## T1-{w}. K (never-wrong eat forecast, look-ahead), gross bps at 500 $, by wall left × place against the {w}-min extreme\n")
        for y in (2025, 2026):
            print(f"\n{y}\n")
            head("wall left · place")
            for b in (0, 2, 3):
                for pi in range(5):
                    m = K & ok & (year == y) & (zb == b) & (p == pi)
                    if m.sum() >= 30:
                        print(line(f"{ZN[b]} · {PN[pi]}", m, A))
        if w != 60:
            continue
        print(f"\n## T2-{w}. K, walls ≥ 12,5 k$, both years, gross bps at 500 $ (2 500 $ in the second block), place × NATR 5-min\n")
        for size in (1, 0):
            print(f"\nsize {'500 $' if size else '2 500 $'}\n")
            head("place · NATR")
            for pi in range(5):
                for ni in range(len(NN)):
                    m = K & ok & (zb >= 2) & (p == pi) & (nb == ni)
                    if m.sum() >= 30:
                        print(line(f"{PN[pi]} · {NN[ni]}", m, A, size))
        print("\n## T3. K at the level (60-min, ≥ 5 min old), walls ≥ 12,5 k$: by side, year, coverage, «hot» run; 500 $\n")
        base = K & ok & (zb >= 2) & (p == 2)
        head("cut")
        print(line("all", base, A))
        print(line("2 500 $ fills", base, A, 0))
        for y in (2025, 2026):
            print(line(str(y), base & (year == y), A))
        print(line("ask wall (long)", base & (A["d"] == 1), A))
        print(line("bid wall (short)", base & (A["d"] == -1), A))
        print(line("covered 30 min", base & A["cov"], A))
        print(line("run15 ≥ 118 bps", base & (A["run15"] >= 118), A))
        print(line("run15 < 118 bps", base & (A["run15"] < 118), A))
        print(line("≥ 50 k$", base & (zb == 3), A))
        for ni in range(len(NN)):
            print(line(NN[ni], base & (nb == ni), A))
        top = np.bincount(A["coin"][base]).argsort()[::-1][:3]
        print(line("without the top 3 coins", base & ~np.isin(A["coin"], top), A))
        mo = A["day"][base] // 100
        print("months n:", " ".join(f"{a}:{b}" for a, b in zip(*np.unique(mo, return_counts=True))))
        g5 = A["g"][base][:, 3, 1]
        f = np.isfinite(g5)
        print(f"5-min gross: of 100 → > +20 bps {100 * (g5[f] > 20).mean():.0f}, < −20 bps {100 * (g5[f] < -20).mean():.0f}, "
              f"median {np.median(g5[f]):+.1f}")
        for wv in FW:
            mf, ma = A[f"mfe{wv}"][base], A[f"mae{wv}"][base]
            print(f"bars m+1 … m+{wv}: MFE median {np.nanmedian(mf):+.0f} (p75 {np.nanpercentile(mf, 75):+.0f}), MAE median "
                  f"{np.nanmedian(ma):+.0f} (p25 {np.nanpercentile(ma, 25):+.0f})")
        print("\n## T4. Baselines for the level: K, 5-min gross at 500 $ [day bootstrap], «does the place / the wall add»\n")
        head("cut")
        for b in range(4):
            print(line(f"at the level · {ZN[b]}", K & ok & (p == 2) & (zb == b), A))
        for b in range(4):
            print(line(f"not at the level (inside / below) · {ZN[b]}", K & ok & (p <= 1) & (p >= 0) & (zb == b), A))
        for b in range(4):
            print(line(f"beyond · {ZN[b]}", K & ok & (p == 3) & (zb == b), A))
        print("\n## T5. E (the real model signal, no look-ahead): «из 100 сигналов съедено N» and money, by place × wall left\n")
        print("| cut | signals | of 100 eaten in 2 s | pulled | gross 2 s | 1 min | 5 min [95 %] | 30 min | net taker+taker 5 min | "
              "net taker + maker exit 5 min |")
        print("|---|---|---|---|---|---|---|---|---|---|")
        for y in (2025, 2026):
            for b in (0, 2, 3):
                for pi in (0, 1, 2, 3):
                    m = E & ok & (year == y) & (zb == b) & (p == pi)
                    if m.sum() < 30:
                        continue
                    g = A["g"][m][:, :, 1]
                    a, lo_, hi_ = ci(g[:, 3], A["day"][m])
                    cl = A["cell"][m]
                    print(f"| {y} · {ZN[b]} · {PN[pi]} | {m.sum()} | {100 * (cl == 0).mean():.0f} | {100 * (cl == 1).mean():.0f} | "
                          f"{fm(np.nanmean(g[:, 0]))} | {fm(np.nanmean(g[:, 2]))} | {fm(a)} [{fm(lo_)}; {fm(hi_)}] | "
                          f"{fm(np.nanmean(g[:, 4]))} | {fm(a - 7.0)} | {fm(a - 4.9)} |")
        print("\n## T6. E at the level, walls ≥ 12,5 k$, by NATR / run / side (500 $ gross; 2 500 $ beside)\n")
        base = E & ok & (zb >= 2) & (p == 2)
        head("cut")
        print(line("all", base, A))
        print(line("2 500 $ fills", base, A, 0))
        for ni in range(len(NN)):
            print(line(NN[ni], base & (nb == ni), A))
        print(line("run15 ≥ 118", base & (A["run15"] >= 118), A))
        print(line("ask wall (long)", base & (A["d"] == 1), A))
        print(line("bid wall (short)", base & (A["d"] == -1), A))
        print(line("eaten within 2 s", base & (A["cell"] == 0), A))
        print(line("not eaten", base & (A["cell"] != 0), A))
        AW = dict(A)                               # B touch traded WITH the eaters: −(bounce gross) − 2 × the entry spread
        AW["g"] = -A["g"] - 2 * A["spread"][:, None, None]
        print("\n## T7. «Перехай»: wall below the level (10–100 bps to go), is the 60-min extreme reached within 15 / 60 min (bars)\n")
        print("| row · wall left | n | of 100 reach the level in 15 min | in 60 min | of 100 go ≥ +20 bps beyond it in 60 min | "
              "MAE 15 min median | gross 5 min |")
        print("|---|---|---|---|---|---|---|")
        for nm, R, AA in (("K", K, A), ("E", E, A), ("B touch, with the eaters", Bq, AW)):
            for b in range(4):
                m = R & ok & (p == 1) & (zb == b)
                if m.sum() < 30:
                    continue
                need = -A["x60"][m]
                print(f"| {nm} · {ZN[b]} | {m.sum()} | {100 * (A['mfe15'][m] >= need).mean():.0f} | "
                      f"{100 * (A['mfe60'][m] >= need).mean():.0f} | {100 * (A['mfe60'][m] >= need + 20).mean():.0f} | "
                      f"{np.nanmedian(A['mae15'][m]):+.0f} | {fm(np.nanmean(AA['g'][m][:, 3, 1]))} |")
        print("\n## T8. First touch of a wall (≤ 1 tick, model silent): what happens to the wall, and the trade WITH the eaters "
              "(= −bounce gross − 2 × entry spread), 500 $\n")
        print("| place · wall left | touches | of 100 eaten in 2 s | 1 min | 5 min | 30 min | pulled in 5 min | gross 1 min | "
              "5 min [95 %] | 30 min [95 %] |")
        print("|---|---|---|---|---|---|---|---|---|---|")
        te, tn, why = A["te"], A["tn"], A["why"]
        for pi in (2, 1, 0, 3):
            for b in range(4):
                m = Bq & ok & (p == pi) & (zb == b)
                if m.sum() < 30:
                    continue
                e = [100 * ((te[m] >= 0) & (te[m] <= hms)).mean() for hms in (2000, 60000, 300000, 1800000)]
                pl = 100 * ((why[m] == 1) & (tn[m] <= 300000) & ~((te[m] >= 0) & (te[m] <= 300000))).mean()
                g = AW["g"][m][:, :, 1]
                a5 = ci(g[:, 3], A["day"][m])
                a30 = ci(g[:, 4], A["day"][m])
                print(f"| {PN[pi]} · {ZN[b]} | {m.sum()} | " + " | ".join(f"{x:.0f}" for x in e) + f" | {pl:.0f} | "
                      f"{fm(np.nanmean(g[:, 2]))} | {fm(a5[0])} [{fm(a5[1])}; {fm(a5[2])}] | {fm(a30[0])} [{fm(a30[1])}; {fm(a30[2])}] |")
        print(f"\n## T9. The owner's cell: volatile coin ({ncol} ≥ {hv_th} %) × wall × place; 500 $ gross\n")
        hv = A["natr5"] >= hv_th
        big = zb >= 2
        mid = zb >= 1
        rel = A["wsize"] >= 10
        for nm, R, AA in (("K (look-ahead)", K, A), ("E (model signal)", E, A), ("B touch, with the eaters", Bq, AW)):
            print(f"\n{nm}\n")
            head("cut")
            for pn, pm in (("AT the level", p == 2), ("below the level 10–100 bps", p == 1), ("at or below", (p == 1) | (p == 2)),
                           ("beyond", p == 3), ("inside", p == 0)):
                for wn, wm in (("≥ 12,5 k$", big), ("≥ 2,5 k$", mid), ("≥ 10 × normal", rel)):
                    m = R & ok & hv & pm & wm
                    if m.sum() >= 20:
                        print(line(f"{pn} · {wn}", m, AA))
            for y in (2025, 2026):
                m = R & ok & hv & ((p == 1) | (p == 2)) & big & (year == y)
                if m.sum() >= 20:
                    print(line(f"at or below · ≥ 12,5 k$ · {y}", m, AA))
            for dn, dv in (("long", 1), ("short", -1)):
                m = R & ok & hv & ((p == 1) | (p == 2)) & big & (A["d"] == dv)
                if m.sum() >= 20:
                    print(line(f"at or below · ≥ 12,5 k$ · {dn}", m, AA))
            m = R & ok & hv & ((p == 1) | (p == 2)) & big
            if m.sum() >= 20:
                top = np.bincount(A["coin"][m]).argsort()[::-1][:3]
                print(line("at or below · ≥ 12,5 k$ · without the top 3 coins", m & ~np.isin(A["coin"], top), AA))
                dd, cc = np.unique(A["day"][m], return_counts=True)
                print(line("at or below · ≥ 12,5 k$ · without the top 3 days", m & ~np.isin(A["day"], dd[cc.argsort()[::-1][:3]]), AA))
                print(line("at or below · ≥ 12,5 k$ · 2 500 $ fills", m, AA, 0))
                print("months n:", " ".join(f"{a}:{b_}" for a, b_ in zip(*np.unique(A["day"][m] // 100, return_counts=True))))
                if nm.startswith("E"):
                    print(f"of 100 signals eaten in 2 s: {100 * (A['cell'][m] == 0).mean():.0f}; pulled {100 * (A['cell'][m] == 1).mean():.0f}")
        print("\n## T10. Volatile × big wall hardly meet: K entries by NATR × wall left (share of the row, %)\n")
        print("| NATR 5-min | n | " + " | ".join(ZN) + " |")
        print("|---|---|---|---|---|---|")
        for ni in range(len(NN)):
            m = K & ok & (nb == ni)
            print(f"| {NN[ni]} | {m.sum()} | " + " | ".join(f"{100 * (zb[m] == b).mean():.2f}" for b in range(4)) + " |")
        print("\nB touches (walls met by the price) by NATR × wall left: n\n")
        for ni in range(len(NN)):
            m = Bq & ok & (nb == ni)
            print(f"| {NN[ni]} | {m.sum()} | " + " | ".join(str(int((zb[m] == b).sum())) for b in range(4)) + " |")
    print("\n## T11. Pivot type: place = AT the extreme of the last 60 / 240 / 1440 min (≥ 5 min old), walls ≥ 12,5 k$, 500 $ gross\n")
    head("row · window")
    AW = dict(A)
    AW["g"] = -A["g"] - 2 * A["spread"][:, None, None]
    for nm, R, AA in (("K (look-ahead)", K, A), ("E (model signal)", E, A), ("B touch, with the eaters", Bq, AW)):
        for w in WS:
            for an, ag in (("≥ 5 min old", 5), ("≥ 30 min old", 30)):
                m = R & ok & (zb >= 2) & (pos(A, w, ag) == 2)
                if m.sum() >= 20:
                    print(line(f"{nm} · {w} min · {an}", m, AA))

if __name__ == "__main__":
    if sys.argv[1] == "ext":
        ext(sys.argv[2], sys.argv[3])
    else:
        rep(sys.argv[2])
