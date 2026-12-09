#!/usr/bin/env python3
"""TK-973 v2: per-line statistics of the cell outcomes written by tk973.py events (npz keys ev_*, bar_*, main_*, fade_*, rt_*, sub_*,
pool_*; net bps ×10 int16, −32768 = no trade).

  python3 report.py grid <npz> <out.csv>     every (definition, direction, variant, cell) of one coin → one row
Variants: bar = 01.01–11.12.2025 minute bars · calbar = the bar rule on the tick-era events · E5 = taker entry after the sweep (main) ·
E0 / E5s / E50 / E250 = side rows (8 cells) · FADE = opposite side, maker at the level + 1 tick · RT0 / RT10 = maker entry with the
break: limit at the level / 10 bps back inside, filled on a retest within 15 min · PLC = placebo (random minutes, E5 rule).
Directions: L / S / B (both, one account, entry order). Fees: stored at VIP 0 (taker 5 / maker 2); gross = net + stored fees
(funding stays in); other tiers re-priced per leg; BE taker = break-even taker fee at maker 2 / 0 / −0,5 bps.
Placebo (critic F1): pool mean per (direction, UTC hour, 60-min volatility tercile); excess = net − placebo, CI = day bootstrap (1000, seed 973).
"""
import datetime as dt
import math
import sys

import numpy as np
import numba

EXIT_TAKE, EXIT_STOP, EXIT_TIME = 1, 2, 3
MISSING = -32768
# Binance USDⓈ-M (taker, maker) bps by VIP level — public schedule (to be re-checked on the live page), BNB = −10 %; rebate rows are
# hypothetical maker rebates (liquidity-provider programs) on top of the VIP 9 taker. byb3 = Bybit derivatives VIP 3 (taker 0,035 % /
# maker 0,014 %, bybit.com help center «Trading Fee Structure», read 10.12.2026) — the owner's default tier (10.12), applied to Binance too.
TIERS = {"gross": (0.0, 0.0), "byb3": (3.5, 1.4), "vip0": (5.0, 2.0), "vip0bnb": (4.5, 1.8), "vip1": (4.0, 1.6), "vip2": (3.5, 1.4), "vip3": (3.2, 1.2),
         "vip4": (3.0, 1.0), "vip5": (2.7, 0.8), "vip6": (2.5, 0.6), "vip7": (2.2, 0.4), "vip8": (2.0, 0.2), "vip9": (1.7, 0.0),
         "vip9bnb": (1.53, 0.0), "reb05": (1.7, -0.5), "reb10": (1.7, -1.0)}
TIER_VOL_M = {"vip0": 0, "vip1": 15, "vip2": 50, "vip3": 100, "vip4": 600, "vip5": 1_000, "vip6": 2_500, "vip7": 5_000, "vip8": 12_500,
              "vip9": 25_000}   # 30-day futures volume, M$
MAKER_ENTRY = {"FADE", "RT0", "RT10"}
PERIODS = {"bar": (dt.date(2025, 1, 1), dt.date(2025, 12, 11)), "tick": (dt.date(2025, 12, 12), dt.date(2026, 12, 7))}


def load(path):
    z = np.load(path)
    return {k: z[k] for k in z.files}


def month_keys(period):
    a, b = PERIODS[period]
    out, y, m = [], a.year, a.month
    while (y, m) <= (b.year, b.month):
        out.append(y * 12 + m - 1)
        y, m = (y + 1, 1) if m == 12 else (y, m + 1)
    return np.array(out)


def ms_month(ms):
    d = ms.astype("datetime64[ms]").astype("datetime64[M]").astype(np.int64)
    return d + 1970 * 12


def legs(kind, maker_entry):
    """→ (taker legs, maker legs) per trade."""
    take = kind == EXIT_TAKE
    if maker_entry:
        return (~take).astype(np.float64), 1.0 + take
    return 1.0 + (~take), take.astype(np.float64)


@numba.njit(cache=True)
def runs_and_perehai(net, kind, te, t0, t1):
    """per column: max losses in a row, max stops in a row, max days to a new equity high (compounding, period ends count)."""
    n, c = net.shape
    out = np.zeros((c, 3))
    for j in range(c):
        lr = sr = bl = bs = 0
        eq = 1.0
        hi = 1.0
        last = t0
        gap = 0.0
        for i in range(n):
            x = net[i, j]
            lr = lr + 1 if x < 0 else 0
            sr = sr + 1 if kind[i, j] == 2 else 0
            bl = max(bl, lr)
            bs = max(bs, sr)
            eq *= 1 + x / 1e4
            if eq > hi:
                gap = max(gap, (te[i] - last) / 864e5)
                hi = eq
                last = te[i]
        gap = max(gap, (t1 - last) / 864e5)
        out[j, 0], out[j, 1], out[j, 2] = bl, bs, gap
    return out


def line_stats(net, kind, te, period, maker_entry, exc=None, day=None):
    """net / kind (n × C) one line in entry order → dict of (C,) arrays."""
    n, C = net.shape
    a, b = PERIODS[period]
    t0 = dt.datetime(a.year, a.month, a.day, tzinfo=dt.timezone.utc).timestamp() * 1000
    t1 = (dt.datetime(b.year, b.month, b.day, tzinfo=dt.timezone.utc).timestamp() + 86400) * 1000
    mk = month_keys(period)
    mi = np.searchsorted(mk, ms_month(te))
    M = len(mk)
    win, loss = net > 0, net < 0
    stop, take = kind == EXIT_STOP, kind == EXIT_TAKE
    small = (kind == EXIT_TIME) & loss
    s = {"n": np.full(C, n), "takes": take.sum(0), "stops": stop.sum(0), "stops_bps": np.where(stop, net, 0).sum(0),
         "small": small.sum(0), "small_bps": np.where(small, net, 0).sum(0), "bps": net.sum(0)}
    with np.errstate(invalid="ignore", divide="ignore"):
        s["wr"] = win.mean(0) * 100 if n else np.full(C, np.nan)
        s["mean_bps"] = net.mean(0) if n else np.full(C, np.nan)
        s["n_win"], s["n_loss"] = win.sum(0), loss.sum(0)
        s["avg_win"] = np.where(win, net, 0).sum(0) / s["n_win"]
        s["avg_loss"] = np.where(loss, net, 0).sum(0) / s["n_loss"]
        s["rr"] = s["avg_win"] / -s["avg_loss"]
        s["worst"] = net.min(0) if n else np.full(C, np.nan)
        lg = np.zeros((M, C))
        np.add.at(lg, mi, np.log1p(net / 1e4))
        pct = np.expm1(lg) * 100
        s["total_pct"] = np.expm1(lg.sum(0)) * 100
        s["months"] = np.full(C, M)
        s["months_pos"], s["months_neg"] = (pct > 0).sum(0), (pct < 0).sum(0)
        s["m_mean"] = pct.mean(0)
        s["m_sd"] = pct.std(0, ddof=1)
        s["sharpe"] = s["m_mean"] / s["m_sd"] * math.sqrt(12)
        s["worst_month"] = pct.min(0)
        tl, ml = legs(kind, maker_entry)
        fee0 = tl * TIERS["vip0"][0] + ml * TIERS["vip0"][1]
        gross = net + fee0
        G, NT, NM = gross.sum(0), tl.sum(0), ml.sum(0)
        s["gross_bps"] = G
        s["gross_mean"] = G / n if n else np.full(C, np.nan)
        for m_ in (2.0, 0.0, -0.5):
            s[f"be_taker_m{m_:g}"] = np.where(NT > 0, (G - m_ * NM) / NT, np.nan)
        gm = np.zeros((M, C))
        tm = np.zeros((M, C))
        mm = np.zeros((M, C))
        np.add.at(gm, mi, gross)
        np.add.at(tm, mi, tl)
        np.add.at(mm, mi, ml)
        for tn, (tf, mf) in TIERS.items():
            mon = gm - tm * tf - mm * mf
            s[f"{tn}_bps"] = mon.sum(0)
            s[f"{tn}_mpos"] = (mon > 0).sum(0)
    r = runs_and_perehai(net, kind.astype(np.int8), te.astype(np.float64), t0, t1) if n else np.full((C, 3), np.nan)
    s["loss_row"], s["stop_row"], s["perehai_days"] = r[:, 0], r[:, 1], r[:, 2]
    if exc is not None and n:
        s["plc_exc_mean"] = exc.mean(0)
        ud, di = np.unique(day, return_inverse=True)
        ds = np.zeros((len(ud), C))
        np.add.at(ds, di, exc)
        dc = np.bincount(di, minlength=len(ud)).astype(np.float64)
        W = np.random.default_rng(973).multinomial(len(ud), np.full(len(ud), 1 / len(ud)), size=1000).astype(np.float64)
        bs = (W @ ds) / (W @ dc)[:, None]
        s["plc_exc_lo"], s["plc_exc_hi"] = np.percentile(bs, 2.5, 0), np.percentile(bs, 97.5, 0)
    return s


def placebo_mean(z):
    """→ (2, 24, 3, C) mean placebo net per (dir, hour, tercile), (2, 24, C) per (dir, hour)."""
    pn = z["pool_net"].astype(np.float64) / 10
    C = pn.shape[1] if pn.ndim == 2 else len(z["cells"])
    m3 = np.full((2, 24, 3, C), np.nan)
    m2 = np.full((2, 24, C), np.nan)
    if len(pn) == 0:
        return m3, m2
    d = (z["pool_dir"] < 0).astype(int)
    h, t = z["pool_hour"].astype(int), z["pool_terc"].astype(int)
    for a in range(2):
        for hr in range(24):
            k = (d == a) & (h == hr)
            if k.any():
                m2[a, hr] = pn[k].mean(0)
            for tc in range(3):
                kk = k & (t == tc)
                if kk.any():
                    m3[a, hr, tc] = pn[kk].mean(0)
    return m3, m2


def variants(z):
    """→ {name: (event index into ev_*, net (n × C) float bps, kind, maker entry, period, cells)} rows with no trade dropped later."""
    ev_era = z["ev_era"]
    tick_idx = np.nonzero(z["has_tick"])[0]
    cells = [tuple(c) for c in z["cells"]]
    sub = [tuple(c) for c in z["sub_cells"]]
    out = {"bar": (np.nonzero(ev_era == 0)[0], z["bar_net"][ev_era == 0], z["bar_kind"][ev_era == 0], False, "bar", cells),
           "calbar": (np.nonzero(ev_era == 1)[0], z["bar_net"][ev_era == 1], z["bar_kind"][ev_era == 1], False, "tick", cells),
           "E5": (tick_idx, z["main_net"], z["main_kind"], False, "tick", cells),
           "FADE": (tick_idx, z["fade_net"], z["fade_kind"], True, "tick", cells)}
    for i, off in enumerate(z["rt_off"]):
        out[f"RT{off}"] = (tick_idx, z["rt_net"][:, i], z["rt_kind"][:, i], True, "tick", cells)
    for i, v in enumerate(("E0", "E5s", "E50", "E250")):
        out[v] = (tick_idx, z["sub_net"][:, i], z["sub_kind"][:, i], False, "tick", sub)
    return out


BASE = ["sym", "def", "dir", "variant", "T", "S", "H"]


def cmd_grid(path, out):
    import os
    sym = os.path.basename(path)[:-4]
    z = load(path)
    m3, m2 = placebo_mean(z)
    cells = [tuple(c) for c in z["cells"]]
    rows, cols = [], None
    t_b = z["ev_t_b"]
    for vn, (idx, netq, kindq, maker, period, vc) in variants(z).items():
        if len(idx) == 0:
            continue
        has = netq[:, 0] != MISSING
        for di, dn in enumerate(z["defs"]):
            for dl, dr in (("L", 1), ("S", -1), ("B", 0)):
                m = has & (z["ev_def"][idx] == di)
                if dr:
                    m &= z["ev_dir"][idx] == dr
                sel = np.nonzero(m)[0]
                if len(sel) == 0:
                    continue
                o = sel[np.argsort(t_b[idx[sel]], kind="stable")]
                net = netq[o].astype(np.float64) / 10
                kind = kindq[o]
                te = t_b[idx[o]]
                exc = day = None
                if vn in ("E5", "calbar"):
                    e = idx[o]
                    a = (z["ev_dir"][e] < 0).astype(int)
                    hr = z["ev_hour"][e].astype(int)
                    tc = z["ev_terc"][e].astype(int)
                    pm = np.where((tc >= 0)[:, None], m3[a, hr, np.clip(tc, 0, 2)], m2[a, hr])
                    pm = np.where(np.isnan(pm), m2[a, hr], pm)
                    exc = net - pm
                    exc = np.nan_to_num(exc)
                    day = (te // 86_400_000).astype(np.int64)
                s = line_stats(net, kind, te, period, maker, exc, day)
                if cols is None or len(s) > len(cols):
                    cols = list(s)
                for ci, (T, S, H) in enumerate(vc):
                    rows.append([sym, dn, dl, vn, T, S, H] + [s[c][ci] if c in s else np.nan for c in (cols or [])])
        if vn == "E5" and len(z["pool_net"]):       # the placebo line itself
            for dl, dr in (("L", 1), ("S", -1)):
                k = np.nonzero(z["pool_dir"] == dr)[0]
                k = k[np.argsort(z["pool_t_b"][k], kind="stable")]
                s = line_stats(z["pool_net"][k].astype(np.float64) / 10, z["pool_kind"][k], z["pool_t_b"][k], "tick", False)
                for ci, (T, S, H) in enumerate(cells):
                    rows.append([sym, "PLC", dl, "PLC", T, S, H] + [s[c][ci] if c in s else np.nan for c in cols])
    with open(out, "w") as fo:
        fo.write(",".join(BASE + cols) + "\n")
        for r in rows:
            r = r + [np.nan] * (len(BASE) + len(cols) - len(r))
            fo.write(",".join(f"{v:.5g}" if isinstance(v, (float, np.floating)) else str(v) for v in r) + "\n")


if __name__ == "__main__":
    if sys.argv[1] == "grid":
        cmd_grid(sys.argv[2], sys.argv[3])
