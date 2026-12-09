#!/usr/bin/env python3
"""TK-973 v4 readout (prereg chron PS-1322): exchange-side stop-limit entry at the level, delay rows, take limit + market stop,
cell 50 / 60 / 60, Bybit VIP 3; per coin × {both sides, shorts} × delay, per year + months; family day-bootstrap (PS-1320 rule).

  python3 a7.py <ev4 dir> <out.md>      reads <SYM>-sl.npz (tk973.py sl)
"""
import glob
import os
import sys

import numpy as np

Y = 1765497600000                     # 12.12.2025 00:00 UTC: 2025 | 2026
D0 = np.datetime64("2025-01-01")
D1 = np.datetime64("2026-12-07")
MAKER, TAKER = 1.4, 3.5
STAGE1 = ["SOLUSDT", "ETHUSDT"]
MAJORS = ["XRPUSDT", "DOGEUSDT", "AVAXUSDT", "ADAUSDT", "LINKUSDT", "LTCUSDT", "BCHUSDT", "DOTUSDT"]
HEAD = 50                              # headline delay, ms
B = 10_000


def trades(z, k, side):
    """→ dict of arrays for filled trades of delay index k, side None = both / −1 shorts, sorted by entry."""
    r = z["res"][:, k]
    m = np.isfinite(r[:, 0])
    ev = np.ones(len(r), bool) if side is None else (z["ev_dir"] == side)
    m &= ev
    g, kind, te, ex = r[m, 0], r[m, 1].astype(int), r[m, 2].astype(np.int64), r[m, 3].astype(np.int64)
    net = g - MAKER - np.where(kind == 1, MAKER, TAKER)
    o = np.argsort(te, kind="stable")
    return dict(net=net[o], kind=kind[o], te=te[o], ex=ex[o], n_ev=int(ev.sum()), n_ev_y=(int((ev & (z["ev_t_b"] < Y)).sum()),
                                                                                         int((ev & (z["ev_t_b"] >= Y)).sum())))


def runs(b):
    best = cur = 0
    for x in b:
        cur = cur + 1 if x else 0
        best = max(best, cur)
    return best


def day_of(ms):
    return ms.astype("datetime64[ms]").astype("datetime64[D]")


def metrics(t, sel, d0, d1):
    net, kind = t["net"][sel], t["kind"][sel]
    n = len(net)
    if n == 0:
        return None
    win, loss = net > 0, net < 0
    stop, small = kind == 2, (kind == 3) & loss
    days = np.arange(d0, d1 + np.timedelta64(1, "D"))
    dr = np.zeros(len(days))
    np.add.at(dr, (day_of(t["te"][sel]) - d0).astype(int), net / 1e4)
    sh = dr.mean() / dr.std() * np.sqrt(365) if dr.std() > 0 else np.nan
    eq = np.cumprod(1 + net / 1e4)
    xd = day_of(t["ex"][sel])
    highs, peak = [d0], 1.0
    for v, d in zip(eq, xd):
        if v > peak:
            peak = v
            highs.append(d)
    highs.append(d1)
    mo = t["te"][sel].astype("datetime64[ms]").astype("datetime64[M]")
    mp = {m_: np.prod(1 + net[mo == m_] / 1e4) - 1 for m_ in np.unique(mo)}
    return dict(n=n, net=net.mean(), pct=(eq[-1] - 1) * 100, wr=win.mean() * 100, wins=(win.sum(), net[win].sum()),
                stops=(stop.sum(), net[stop].sum()), small=(small.sum(), net[small].sum()), losses=loss.sum(),
                rr=(net[win].mean() / -net[loss].mean()) if win.any() and loss.any() else np.nan, sharpe=sh,
                stop_run=runs(stop), loss_run=runs(loss), mpos=sum(v > 0 for v in mp.values()), mn=len(mp),
                worst=min(mp.values()) * 100, high=int(max(np.diff(np.array(highs, dtype="datetime64[D]")).astype(int))), months=mp)


def row(m, fill):
    if m is None:
        return "–"
    return (f"{m['n']} · {fill:.0f} % · **{m['net']:+.1f}** · {m['pct']:+.1f} % · WR {m['wr']:.0f} · stops {m['stops'][0]} · {m['stops'][1]:+.0f} · "
            f"small {m['small'][0]} · {m['small'][1]:+.0f} · R:R {m['rr']:.2f} · Sh {m['sharpe']:.1f} · run S{m['stop_run']} L{m['loss_run']} · "
            f"{m['mpos']}/{m['mn']} · worst {m['worst']:+.1f} % · high {m['high']} d")


def years(t):
    y = (t["te"] < Y, t["te"] >= Y)
    bounds = ((D0, np.datetime64("2025-12-11")), (np.datetime64("2025-12-12"), D1))
    return [metrics(t, s, *b) for s, b in zip(y, bounds)]


def day_arrays(t):
    """per-day sums / counts of the net, two-year centred, and per year."""
    nd = int((D1 - D0).astype(int)) + 1
    di = (day_of(t["te"]) - D0).astype(int)
    c = t["net"] - t["net"].mean()
    s = np.bincount(di, c, nd)
    n = np.bincount(di, None, nd)
    yr = t["te"] >= Y
    s25 = np.bincount(di[~yr], c[~yr], nd)
    s26 = np.bincount(di[yr], c[yr], nd)
    n25 = np.bincount(di[~yr], None, nd)
    n26 = np.bincount(di[yr], None, nd)
    return s, n, s25, s26, n25, n26, t["net"].mean(), t["net"][~yr].mean() if (~yr).any() else np.nan, t["net"][yr].mean() if yr.any() else np.nan


def bootstrap(lines):
    """lines: {name: trades} → per line (z_obs, p alone, p in family), W; joint day multinomial resampling, centred to zero net."""
    nd = int((D1 - D0).astype(int)) + 1
    rng = np.random.default_rng(973)
    W = rng.multinomial(nd, np.full(nd, 1 / nd), size=B).astype(np.float64)
    zs, zo, boots = {}, {}, {}
    for nm, t in lines.items():
        s, n, s25, s26, n25, n26, mu, mu25, mu26 = day_arrays(t)
        bm = (W @ s) / np.maximum(W @ n, 1)
        sd = bm.std()
        zs[nm] = bm / sd
        zo[nm] = mu / sd
        boots[nm] = ((W @ s25) / np.maximum(W @ n25, 1), (W @ s26) / np.maximum(W @ n26, 1))
    mx = np.max(np.stack(list(zs.values())), axis=0)
    out = {nm: (zo[nm], float((zs[nm] >= zo[nm]).mean()), float((mx >= zo[nm]).mean())) for nm in lines}
    return out, boots


def main(ev_dir, out_md):
    Z = {os.path.basename(f)[:-7]: np.load(f) for f in sorted(glob.glob(f"{ev_dir}/*-sl.npz"))}
    coins = [c for c in STAGE1 + MAJORS if c in Z]
    delays = list(Z[coins[0]]["delays"])
    L = ["# TK-973 v4 — stop-limit entry at the level (exchange-side), take limit + market stop, 50 / 60 / 60, Bybit VIP 3 (prereg PS-1322)\n",
         "Cell: «trades · entry fill % · net bps per trade · % (1× notional, reinvest) · win rate · stops n · bps · small losses n · bps · "
         "R:R · Sharpe (daily) · max stops / losses in a row · months + · worst month · max days to a new high». "
         "2025 = 01.01–11.12.2025, 2026 = 12.12.2025–07.12.2026.\n",
         "| coin | sides | delay ms | 2025 | 2026 |", "|---|---|---|---|---|"]
    T = {}
    for c in coins:
        for side, sn in ((None, "both"), (-1, "shorts")):
            for k, dl in enumerate(delays):
                t = trades(Z[c], k, side)
                T[(c, sn, dl)] = t
                ms = years(t)
                fills = [100 * (m["n"] if m else 0) / max(ne, 1) for m, ne in zip(ms, t["n_ev_y"])]
                L.append(f"| {c[:-4]} | {sn} | {dl} | {row(ms[0], fills[0])} | {row(ms[1], fills[1])} |")
    # pooled 8 majors
    mj = [c for c in MAJORS if c in Z]
    for side, sn in ((None, "both"), (-1, "shorts")):
        for k, dl in enumerate(delays):
            parts = [T[(c, sn, dl)] for c in mj]
            if not parts:
                continue
            t = {key: np.concatenate([p[key] for p in parts]) for key in ("net", "kind", "te", "ex")}
            o = np.argsort(t["te"], kind="stable")
            t = {key: v[o] for key, v in t.items()}
            t["n_ev_y"] = tuple(sum(p["n_ev_y"][i] for p in parts) for i in range(2))
            T[("MAJORS8", sn, dl)] = t
            ms = years(t)
            fills = [100 * (m["n"] if m else 0) / max(ne, 1) for m, ne in zip(ms, t["n_ev_y"])]
            L.append(f"| 8 majors pooled | {sn} | {dl} | {row(ms[0], fills[0])} | {row(ms[1], fills[1])} |")
    # family bootstrap at the headline delay
    fam = {(c, sn): T[(c, sn, HEAD)] for c in coins for sn in ("both", "shorts")}
    res, boots = bootstrap(fam)
    L += ["", f"## Verdict at {HEAD} ms (rule PS-1320: both years > 0 AND family chance < 5 %; family = {len(fam)} lines)\n",
          "| line | net bps 2025 / 2026 | trades | z | chance alone | chance in family | verdict |", "|---|---|---|---|---|---|---|"]
    for (c, sn), t in fam.items():
        ms = years(t)
        y = [m["net"] if m else np.nan for m in ms]
        z_, pa, pf = res[(c, sn)]
        ok = all(v > 0 for v in y) and pf < 0.05
        L.append(f"| {c[:-4]} {sn} | {y[0]:+.1f} / {y[1]:+.1f} | {len(t['net'])} | {z_:.2f} | {pa * 100:.1f} % | {pf * 100:.1f} % | "
                 f"{'WORKING' if ok else ('candidate' if all(v > 0 for v in y) and pa < 0.05 else 'no')} |")
    # pooled majors own chance + count of majors with both years > 0 vs zero-net expectation
    for sn in ("both", "shorts"):
        if ("MAJORS8", sn, HEAD) not in T:
            continue
        r1, _ = bootstrap({"p": T[("MAJORS8", sn, HEAD)]})
        ms = years(T[("MAJORS8", sn, HEAD)])
        y = [m["net"] for m in ms]
        L.append(f"| 8 majors pooled {sn} | {y[0]:+.1f} / {y[1]:+.1f} | {len(T[('MAJORS8', sn, HEAD)]['net'])} | {r1['p'][0]:.2f} | "
                 f"{r1['p'][1] * 100:.1f} % | – | {'CARRIES' if all(v > 0 for v in y) and r1['p'][1] < 0.05 else 'no'} |")
    obs = 0
    cnt = np.zeros(B)
    for c in mj:
        t = T[(c, "both", HEAD)]
        ms = years(t)
        obs += int(all(m is not None and m["net"] > 0 for m in ms))
        b25, b26 = boots[(c, "both")]
        cnt += (b25 > 0) & (b26 > 0)
    if mj:
        L.append(f"\nMajors with both years > 0 (both sides, {HEAD} ms): {obs} of {len(mj)}; under zero net expected {cnt.mean():.1f}, "
                 f"chance of ≥ {obs} = {(cnt >= obs).mean() * 100:.1f} %.")
    # months of the headline lines
    L += ["", f"## Months, {HEAD} ms, both sides (net bps per trade · trades · stops · %)\n"]
    hdr = [c for c in coins] + (["MAJORS8"] if mj else [])
    allm = sorted({m_ for c in hdr for m in years(T[(c, 'both', HEAD)]) if m for m_ in m["months"]})
    L += ["| month | " + " | ".join(c.replace("USDT", "") for c in hdr) + " |", "|---" * (len(hdr) + 1) + "|"]
    for m_ in allm:
        cells = []
        for c in hdr:
            t = T[(c, "both", HEAD)]
            s = t["te"].astype("datetime64[ms]").astype("datetime64[M]") == m_
            if not s.any():
                cells.append("–")
                continue
            nt = t["net"][s]
            cells.append(f"{nt.mean():+.0f} · {s.sum()} · {(t['kind'][s] == 2).sum()} · {(np.prod(1 + nt / 1e4) - 1) * 100:+.1f} %")
        L.append(f"| {m_} | " + " | ".join(cells) + " |")
    open(out_md, "w").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
