#!/usr/bin/env python3
"""TK-979 reader (prereg kb/task/TK-979/prereg-v2.md): V2 primary + rows, V1t / V3t against the matched no-wall base.

  read.py <out_dir> <read.md> [x_star $] [tk977 coin-days txt] [wall100 txt]

Money: 2 500 $ per trade; fees Bybit VIP 3 — taker 3,5 in, maker 1,4 at the take, taker 3,5 at stop / sharp / time (bps).
One position per coin at a time inside every row. Intervals: bootstrap by calendar day (UTC) over all coins, 2 000 draws, 95 %.
"""
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
CELLS = ("P", "take at L", "stop 1 NATR", "time only", "sharp 60 s", "time 30 min", "take at touch (bound)")
XS = (2500.0, 6250.0, 12500.0, 25000.0)
POS = 2500.0
TAKER, MAKER = 3.5, 1.4
NB = 2000
KN = {1: "take", 2: "stop", 3: "sharp", 4: "time"}


def load(src):
    acc, syms, lost = {}, [], {}
    for i, p in enumerate(sorted(glob.glob(f"{src}/*.npz"))):
        z = np.load(p)
        syms.append(os.path.basename(p)[:-4])
        for k, v in json.loads(str(z["lost"])).items():
            lost[k] = lost.get(k, 0) + v
        n = len(z["src"])
        for k in z.files:
            if k in ("lost", "bad"):
                continue
            acc.setdefault(k, []).append(z[k])
        acc.setdefault("coin", []).append(np.full(n, i, np.int32))
    A = {k: np.concatenate(v) for k, v in acc.items()}
    A["day"] = (A["t_e"] // 86_400_000).astype(np.int64)
    return A, syms, lost


def net_of(A, c):
    g = A["g"][:, c].astype(np.float64)
    k = A["kind"][:, c]
    return g - TAKER - np.where(k == 1, MAKER, TAKER), k


def one_pos(A, m, c):
    """Row mask → the same mask after «one position per coin at a time» (entry at / after the previous taken exit)."""
    ix = np.flatnonzero(m)
    ix = ix[np.lexsort((A["t_e"][ix], A["coin"][ix]))]
    keep = np.zeros(len(A["src"]), bool)
    ex = A["t_e"][ix] + A["off"][ix, c]
    last_c, last_x = -1, -1
    for j, i in enumerate(ix):
        if A["coin"][i] != last_c:
            last_c, last_x = A["coin"][i], -1
        if A["t_e"][i] >= last_x:
            keep[i] = True
            last_x = ex[j]
    return keep


def boot(v, day, rng, w=None):
    """Mean and the day-block 95 % interval of a per-trade value."""
    if len(v) == 0:
        return np.nan, np.nan, np.nan
    u, inv = np.unique(day, return_inverse=True)
    s = np.bincount(inv, v, len(u))
    c = np.bincount(inv, None, len(u))
    pick = rng.integers(0, len(u), (NB, len(u)))
    S, C = s[pick].sum(1), c[pick].sum(1)
    b = S / np.maximum(C, 1)
    return v.mean(), np.percentile(b, 2.5), np.percentile(b, 97.5)


def runs(x):
    best = cur = 0
    for b in x:
        cur = cur + 1 if b else 0
        best = max(best, cur)
    return best


def stats(A, m, c, rng):
    """→ dict of the owner's key metrics on the trades of mask m (already one-position filtered)."""
    ix = np.flatnonzero(m)
    ix = ix[np.argsort(A["t_e"][ix], kind="stable")]
    net, k = net_of(A, c)
    v, kk, day = net[ix], k[ix], A["day"][ix]
    r = dict(n=len(ix))
    if not len(ix):
        return r
    r["mean"], r["lo"], r["hi"] = boot(v, day, rng)
    r["take"], r["stop"], r["sharp"], r["time"] = [(kk == q).sum() for q in (1, 2, 3, 4)]
    small = ((kk == 3) | (kk == 4)) & (v < 0)
    r["small_n"], r["small_usd"] = int(small.sum()), float(v[small].sum() * POS / 1e4)
    r["stop_usd"] = float(v[kk == 2].sum() * POS / 1e4)
    r["win"] = float((v > 0).mean())
    w, lo_ = v[v > 0], v[v <= 0]
    r["rr"] = float(w.mean() / -lo_.mean()) if len(w) and len(lo_) and lo_.mean() < 0 else np.nan
    r["usd"] = float(v.sum() * POS / 1e4)
    r["max_stops"] = runs(kk == 2)
    r["max_minus"] = runs(v < 0)
    d0, d1 = int(day.min()), int(day.max())
    pnl = np.bincount(day - d0, v * POS / 1e4, d1 - d0 + 1)
    eq = np.cumsum(pnl)
    hi, last, worst = 0.0, -1, 0
    for i, e in enumerate(eq):
        if e > hi + 1e-9:
            worst = max(worst, i - last)
            hi, last = e, i
    worst = max(worst, len(eq) - 1 - last)
    r["days_to_high"] = int(worst)
    r["sharpe"] = float(pnl.mean() / pnl.std() * np.sqrt(365)) if pnl.std() > 0 else np.nan
    r["nmon"] = int(len(np.unique(month_of(day))))
    r["coins"] = int(len(np.unique(A["coin"][ix])))
    r["days"] = int(len(np.unique(day)))
    # max simultaneous positions (all coins) → unleveraged % a month; one position at a time overall (п. 44)
    te = A["t_e"][ix]
    tx = te + A["off"][ix, c]
    ev = np.r_[np.c_[te, np.ones(len(te))], np.c_[tx, -np.ones(len(tx))]]
    ev = ev[np.lexsort((ev[:, 1], ev[:, 0]))]
    r["max_sim"] = int(np.cumsum(ev[:, 1]).max())
    last_x, p1 = -1, []
    for j in range(len(ix)):
        if te[j] >= last_x:
            p1.append(v[j])
            last_x = tx[j]
    r["p1_n"], r["p1_pct"] = len(p1), float(np.sum(p1) / 100)
    return r


def month_of(day):
    return np.array([str(np.datetime64(int(x), "D"))[:7] for x in day])


def fm(x, f="{:+.1f}"):
    return "—" if x is None or (isinstance(x, float) and not np.isfinite(x)) else f.format(x)


HEAD = ("| {} | n | of 100: take / stop / sharp / time | win % | R:R | net bps [95 %] | stops n · $ | small minuses n · $ | "
        "max stops / minuses in a row | max days to a new high | Sharpe | net $ | % a month unlev. (max sim.) | 1 position: n · % |")


def line(name, r, months=None):
    if r.get("n", 0) == 0:
        return f"| {name} | 0 |" + " |" * 12
    n = r["n"]
    months = r["nmon"]
    of = " / ".join(f"{100 * r[q] / n:.0f}" for q in ("take", "stop", "sharp", "time"))
    pct = r["usd"] / (max(r["max_sim"], 1) * POS) * 100 / months
    return (f"| {name} | {n} | {of} | {100 * r['win']:.0f} | {fm(r['rr'], '{:.2f}')} | {fm(r['mean'])} [{fm(r['lo'])}; {fm(r['hi'])}] | "
            f"{r['stop']} · {r['stop_usd']:+,.0f} | {r['small_n']} · {r['small_usd']:+,.0f} | {r['max_stops']} / {r['max_minus']} | "
            f"{r['days_to_high']} | {fm(r['sharpe'], '{:.2f}')} | {r['usd']:+,.0f} | {pct:+.2f} ({r['max_sim']}) | "
            f"{r['p1_n']} · {r['p1_pct'] / months:+.2f} |")


def table(out, title, A, m, c, rng, by_month=True):
    out.append(f"\n### {title}\n")
    out.append(HEAD.format("cut"))
    out.append("|" + "---|" * 15)
    mm = one_pos(A, m, c)
    mon = month_of(A["day"])
    nmon = len(np.unique(mon[mm])) or 1
    r = stats(A, mm, c, rng)
    out.append(line("all (per month in % columns)", r, nmon))
    yr = np.array([x[:4] for x in mon])
    for y in sorted(np.unique(yr[mm])):
        ny = len(np.unique(mon[mm & (yr == y)]))
        out.append(line(y, stats(A, mm & (yr == y), c, rng), ny))
    if by_month:
        for mo in sorted(np.unique(mon[mm])):
            out.append(line(mo, stats(A, mm & (mon == mo), c, rng)))
    return r, mm


def matched_base(A, mv, mp, c, rng, xi):
    """V1t trades (mask mv, filtered) vs the pool (mask mp: no tape trigger at X within 10 s). Bins: distance band, NATR band, side,
    burst quartile (V1t edges), 10-s move tercile (V1t edges). → (V1t mean, base mean, Δ [95 %], base «of 100» take / stop / small)."""
    net, k = net_of(A, c)
    be = np.percentile(A["burst"][mv], [25, 50, 75]) if mv.any() else [0, 0, 0]
    me = np.percentile(A["move10"][mv], [33.3, 66.7]) if mv.any() else [0, 0]

    def key(m):
        dist = np.digitize(A["dist0"], [-50.0, -10.0])
        nat = (A["natr"] >= 2.0).astype(np.int64)
        side = (A["d"] > 0).astype(np.int64)
        b = np.digitize(A["burst"], be)
        mv_ = np.digitize(A["move10"], me)
        return (((dist * 2 + nat) * 2 + side) * 4 + b) * 3 + mv_
    K = key(None)
    nk = 3 * 2 * 2 * 4 * 3
    iv, ip = np.flatnonzero(mv), np.flatnonzero(mp)
    if not len(iv) or not len(ip):
        return None
    days = np.unique(np.r_[A["day"][iv], A["day"][ip]])
    dv = np.searchsorted(days, A["day"][iv])
    dp = np.searchsorted(days, A["day"][ip])

    def est(wd):
        wv = wd[dv]
        wp = wd[dp]
        cv = np.bincount(K[iv], wv, nk)
        sp = np.bincount(K[ip], wp * net[ip], nk)
        cp = np.bincount(K[ip], wp, nk)
        ok = (cv > 0) & (cp > 0)
        mean_v = np.sum(wv * net[iv] * ok[K[iv]]) / max(np.sum(wv * ok[K[iv]]), 1e-9)
        base = np.sum(cv[ok] * sp[ok] / cp[ok]) / max(cv[ok].sum(), 1e-9)
        return mean_v, base, ok
    mv0, b0, ok = est(np.ones(len(days)))
    D = []
    for _ in range(NB):
        wd = np.bincount(rng.integers(0, len(days), len(days)), None, len(days)).astype(np.float64)
        a, b, _ = est(wd)
        D.append(a - b)
    covered = float(ok[K[iv]].mean())
    wts = np.bincount(K[iv], None, nk)
    shares = {}
    for nm, q in (("take", k[ip] == 1), ("stop", k[ip] == 2), ("small minus", ((k[ip] == 3) | (k[ip] == 4)) & (net[ip] < 0))):
        sp = np.bincount(K[ip], q.astype(np.float64), nk)
        cp = np.bincount(K[ip], None, nk)
        okk = (wts > 0) & (cp > 0)
        shares[nm] = float(np.sum(wts[okk] * sp[okk] / cp[okk]) / max(wts[okk].sum(), 1e-9) * 100)
    return dict(v=mv0, base=b0, d=mv0 - b0, dlo=np.percentile(D, 2.5), dhi=np.percentile(D, 97.5), covered=covered,
                n_pool=int(len(ip)), shares=shares)


def verdict(r, A, m, c, rng, yrs_ok, side_rs):
    """Prereg rule (§ Verdict): «работает» / «кандидат, one side» / «не ясно» / «не работает» (+ «проверка слепа»)."""
    if r.get("n", 0) == 0:
        return "не измерено"
    if r["mean"] <= 0:
        return "не работает"
    conds = [r["lo"] > 0, all(yrs_ok)]
    net, _ = net_of(A, c)
    mon = month_of(A["day"])
    mm = [(mon == mo) & m for mo in np.unique(mon[m])]
    big = [x for x in mm if x.sum() >= 20]
    conds.append(sum(net[x].mean() > 0 for x in big) >= 2 * len(big) / 3 if big else False)
    for col in ("coin", "day"):
        u, cnt = np.unique(A[col][m], return_counts=True)
        s = np.array([net[m & (A[col] == x)].sum() for x in u])
        top = u[np.argsort(s)[::-1][:3]]
        conds.append(net[m & ~np.isin(A[col], top)].mean() > 0)
    if all(conds):
        if not all(sr.get("mean", -1) > 0 for sr in side_rs):
            return "кандидат, one side"
        return "работает"
    return "не ясно"


def mde(r):
    """Minimal detectable net (80 % power, 5 % two-sided) from the day-bootstrap width."""
    if r.get("n", 0) == 0 or not np.isfinite(r["hi"]):
        return np.nan
    se = (r["hi"] - r["lo"]) / (2 * 1.96)
    return 2.8 * se


def main(src, dst, x_star=6250.0, cd977="/data/tk979/tk977-cd.txt", w100="/data/tk979/wall100.txt"):
    rng = np.random.default_rng(979)
    A, syms, lost = load(src)
    sym_a = np.array(syms)
    excl = set()
    if os.path.exists(cd977):
        for ln in open(cd977).read().split():
            s, d_ = ln.split("/")
            excl.add((s, (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days))
    cd = list(zip(sym_a[A["coin"]], A["day"]))
    fresh = np.array([x not in excl for x in cd])
    wall100 = np.isin(sym_a[A["coin"]], open(w100).read().split()) if os.path.exists(w100) else np.zeros(len(fresh), bool)
    nat = A["natr"]
    hv = nat >= 1.0
    src_ = A["src"]
    xi = XS.index(x_star)
    yr = np.array([x[:4] for x in month_of(A["day"])])
    out = [f"# TK-979 read — V2 / V1t / V3t (prereg kb/task/TK-979/prereg-v2.md)\n",
           f"Coins {len(syms)}; records {len(src_)}; fresh (not a TK-977 coin-day) {fresh.mean():.4f}; lost {json.dumps(lost)}.",
           f"X* (tape threshold, from the calibration before outcomes) = {x_star:,.0f} $. Money 2 500 $ / trade, VIP 3.\n"]
    P = 0
    v2p = (src_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & hv & fresh
    v1t = (src_ == 1) & (A["zx"] == xi) & fresh
    v3t = v1t & (A["dist0"] >= -10)
    pool = (src_ == 2) & fresh & (A["dtrig"][:, xi] > 10_000)
    rows = [("V2 primary", v2p, P), ("V1t primary", v1t, P)]
    # one-at-a-time deviations (counted for «лучший из N»)
    for w in (240, 1440):
        rows.append((f"V2 · pivot {w} min", (src_ == 0) & (A["w"] == w) & (A["zx"] == 100) & hv & fresh, P))
    rows.append(("V2 · Z 10 (at the level)", (src_ == 0) & (A["w"] == 60) & (A["zx"] == 10) & hv & fresh, P))
    for c in range(1, len(CELLS)):
        rows.append((f"V2 · {CELLS[c]}", v2p, c))
        rows.append((f"V1t · {CELLS[c]}", v1t, c))
    for j, X in enumerate(XS):
        if j != xi:
            rows.append((f"V1t · X {X:,.0f} $", (src_ == 1) & (A["zx"] == j) & fresh, P))
    rows.append(("V3t (−10 … +5 bps)", v3t, P))
    res = []
    for nm, m, c in rows:
        r = stats(A, one_pos(A, m, c), c, rng)
        res.append((nm, r, m, c))
    work = [x for x in res if x[1].get("n", 0) >= 100 and "bound" not in x[0]]
    out.append(f"## 1. Best working cell first (search mode) — best of N = {len(work)} rows with n ≥ 100 (bound row excluded)\n")
    out.append(HEAD.format("row"))
    out.append("|" + "---|" * 15)
    for nm, r, m, c in sorted(work, key=lambda x: -x[1]["mean"])[:8]:
        nmon = len(np.unique(month_of(A["day"][one_pos(A, m, c)])))
        out.append(line(nm + (" ← лучший из %d" % len(work) if nm == sorted(work, key=lambda x: -x[1]["mean"])[0][0] else ""), r, nmon))
    # verdicts
    out.append("\n## 2. Verdicts by the prereg rule\n")
    out.append("| claim | row | n | net bps [95 %] | MDE bps | rule result | cell |")
    out.append("|---|---|---|---|---|---|---|")
    for nm, m, c in (("V2 pays", v2p, P), ("V1t pays", v1t, P)):
        mm = one_pos(A, m, c)
        r = stats(A, mm, c, rng)
        yrs = [stats(A, mm & (yr == y), c, rng).get("mean", -1) > 0 for y in ("2025", "2026")]
        sides = [stats(A, mm & (A["d"] == s), c, rng) for s in (1, -1)]
        vd = verdict(r, A, mm, c, rng, yrs, sides)
        blind = " · проверка слепа" if np.isfinite(mde(r)) and abs(r.get("mean", 0)) < mde(r) and vd != "работает" else ""
        out.append(f"| {nm} | {nm.split()[0]} primary | {r.get('n', 0)} | {fm(r.get('mean'))} [{fm(r.get('lo'))}; {fm(r.get('hi'))}] | "
                   f"{fm(mde(r))} | {vd}{blind} | — |")
    for nm, m in (("V1t above its matched base", v1t), ("V3t above its matched base", v3t)):
        mm = one_pos(A, m, P)
        if mm.sum() < 100 and nm.startswith("V3t"):
            out.append(f"| {nm} | V3t | {mm.sum()} | — | — | не измерено (< 100 events) | — |")
            continue
        pm = pool & ((A["dist0"] >= -10) if nm.startswith("V3t") else True)
        mb = matched_base(A, mm, pm, P, rng, xi)
        if mb is None:
            out.append(f"| {nm} | — | 0 | — | — | не измерено | — |")
            continue
        vd = "работает" if mb["dlo"] > 0 else ("не работает" if mb["d"] <= 0 else "не ясно")
        out.append(f"| {nm} | Δ = trade − matched base | {mm.sum()} (pool {mb['n_pool']}, covered {100 * mb['covered']:.0f} %) | "
                   f"{fm(mb['d'])} [{fm(mb['dlo'])}; {fm(mb['dhi'])}] (trade {fm(mb['v'])}, base {fm(mb['base'])}) | — | {vd} | — |")
        out.append(f"|  | base «из 100 без стены»: take / stop / small minus | | " +
                   " / ".join(f"{mb['shares'][q]:.0f}" for q in ("take", "stop", "small minus")) + " | | | |")
    # full tables of the primaries
    out.append("\n## 3. Primary rows by year and month (one position per coin; % columns per month)")
    for nm, m in (("V2 primary — W 60, Z 100, NATR(30) ≥ 1 %, take L + 1 NATR, stop 0,5 NATR, 5 min", v2p),
                  (f"V1t primary — tape wall X* {x_star:,.0f} $, −100 … +5 bps, NATR(30) ≥ 1 %, same exits", v1t)):
        table(out, nm, A, m, P, rng)
        mm = one_pos(A, m, P)
        out.append("\n" + HEAD.format("cut"))
        out.append("|" + "---|" * 15)
        for cn, cm in (("long", A["d"] == 1), ("short", A["d"] == -1), ("NATR 1–2 %", nat < 2), ("NATR ≥ 2 %", nat >= 2),
                       ("100 wall coins", wall100), ("other coins", ~wall100)):
            out.append(line(cn, stats(A, mm & cm, P, rng)))
        u, cnt = np.unique(A["coin"][mm], return_counts=True)
        net, _ = net_of(A, P)
        s = np.array([net[mm & (A["coin"] == x)].sum() for x in u])
        top = u[np.argsort(s)[::-1][:3]]
        out.append(line("without the top 3 coins (" + ", ".join(sym_a[top]) + ")", stats(A, mm & ~np.isin(A["coin"], top), P, rng)))
        u = np.unique(A["day"][mm])
        s = np.array([net[mm & (A["day"] == x)].sum() for x in u])
        top = u[np.argsort(s)[::-1][:3]]
        out.append(line("without the top 3 days", stats(A, mm & ~np.isin(A["day"], top), P, rng)))
    # context rows
    out.append("\n## 4. All counted rows (one-at-a-time deviations) and context\n")
    out.append(HEAD.format("row"))
    out.append("|" + "---|" * 15)
    for nm, r, m, c in res:
        nmon = len(np.unique(month_of(A["day"][one_pos(A, m, c)]))) or 1
        out.append(line(nm, r, nmon))
    for lo_, hi_, lab in ((0, 0.45, "NATR < 0,45 % (1 of 32 coin-days)"), (0.45, 1.0, "NATR 0,45–1 % (1 of 32 coin-days)"),
                          (1.0, 2.0, "NATR 1–2 %"), (2.0, 99, "NATR > 2 %")):
        m = (src_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & (nat >= lo_) & (nat < hi_) & fresh
        out.append(line(f"V2 W 60 Z 100 · {lab}", stats(A, one_pos(A, m, P), P, rng)))
    out.append(line("V2 primary incl. the TK-977 coin-days", stats(A, one_pos(A, (src_ == 0) & (A["w"] == 60) & (A["zx"] == 100) & hv, P), P, rng)))
    out.append("\nFixed holds (no exits, gross bps, mean): " + "; ".join(
        f"{nm}: " + " / ".join(fm(float(np.nanmean(A['fix'][one_pos(A, m, P), i]))) for i in range(4))
        for nm, m in (("V2 primary", v2p), ("V1t", v1t), ("pool", pool))) + " (2 s / 1 / 5 / 30 min)")
    out.append(f"\nEntry slip vs the decision print (bps, mean): V2 {np.nanmean(A['slip'][v2p]):+.1f}; V1t {np.nanmean(A['slip'][v1t]):+.1f}; "
               f"pool {np.nanmean(A['slip'][pool]):+.1f}.")
    out.append(f"\nCapacity (not return): trades a month of the primaries — V2 {v2p.sum() / max(len(np.unique(month_of(A['day'][v2p]))), 1):.0f}, "
               f"V1t {v1t.sum() / max(len(np.unique(month_of(A['day'][v1t]))), 1):.0f} (before the one-position filter).")
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out[:40]))


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], float(a[3]) if len(a) > 3 else 6250.0, *(a[4:6]))
