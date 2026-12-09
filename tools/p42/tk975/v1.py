#!/usr/bin/env python3
"""TK-975 V1 / V3 (prereg «Prereg V1 / V3 / V2» in kb/task/TK-975.md): aged-extreme tags on P-42 base trades (TK-960 b3 k5n_e25) and on
the detector-level touches of the stored npz.

  python3 v1.py <ev_dir> <out.json>          (srv: needs /data/tk960/code/cmp.py)
"""
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, "/data/tk960/code")
import tk975 as T  # noqa: E402
import cmp as C  # noqa: E402

ROOT, CELL = "/data/tk960/b3", "k5n_e25"
D0 = dt.date(2024, 12, 12)
TAGS = {"T24": (1440, 240), "T168": (10080, 1440)}
NEAR = 10.0
STOP = 0.025
FEES = {"F0": (5.0, 2.0), "F1": (4.5, 1.8), "F2": (2.88, 1.08), "F3": (1.7, 0.0)}


def trades():
    out = []
    for w, t0, lo, hi in C.W25 + C.W26:
        p = f"{ROOT}/run/{w}/{CELL}"
        b = C.ms(t0)
        lv = {}
        for r in csv.DictReader(open(f"{p}/short-setup.csv")):
            if r["role"] == "level":
                lv[(r["sym"], r["level"], r["sig_ms"])] = int(r["px_e8"])
        for r in csv.DictReader(open(f"{p}/short-trades.csv")):
            ent = b + int(r["entry_ms"])
            d = C.day_of(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > C.FWD_FORCED_AFTER and r["kind"] == "forced":
                continue
            pnl = float(r["net"]) * 5.0
            out.append(dict(sym=r["sym"], ent=ent, ext=b + int(r["exit_ms"]), day=d, pnl=pnl, kind=r["kind"],
                            cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small",
                            px=lv.get((r["sym"], r["level"], r["sig_ms"])), e=int(r["entry_px_e8"])))
    return out


class Bars:
    def __init__(self):
        self.c = {}

    def get(self, sym):
        if sym not in self.c:
            self.c.clear()
            m0, o, h, l, ok = T.load_bars(sym, d0=D0)
            ext = {}
            for tg, (w, age) in TAGS.items():
                ext[tg] = (T.roll_ext_idx(h.astype(np.float64), ok, w, int(0.9 * w)), T.roll_ext_idx(-l.astype(np.float64), ok, w, int(0.9 * w)), age)
            self.c[sym] = (m0, o, h, l, ok, ext)
        return self.c[sym]


def near_aged(bars, sym, ms, px, side, tg):
    """side +1: an aged high within NEAR bps of px; −1: an aged low."""
    m0, o, h, l, ok, ext = bars.get(sym)
    m = ms // 60_000 - m0
    if m <= 0 or m >= len(h):
        return False
    ih, il, age = ext[tg]
    k = (ih if side == 1 else il)[m]
    if k < 0 or m - k < age:
        return False
    x = h[k] if side == 1 else l[k]
    return abs(x - px) / px * 1e4 <= NEAR


def speed(bars, sym, ms, side):
    """bps moved toward the level (side −1: falling) over the 5 closed minutes before the entry minute (close-to-close)."""
    m0, o, h, l, ok, ext = bars.get(sym)
    m = ms // 60_000 - m0
    _ = o
    if m < 7 or not ok[m - 6] or not ok[m - 1]:
        return np.nan
    c = (h + l) / 2.0
    return float((c[m - 1] - c[m - 6]) / c[m - 6] * 1e4 * side)


def stat(rs):
    if not rs:
        return dict(n=0)
    p = np.array([r["pnl"] for r in rs])
    st = [r["pnl"] for r in rs if r["cl"] == "stop"]
    sm = [r["pnl"] for r in rs if r["cl"] == "small"]
    w = p[p > 0]
    lo = p[p <= 0]
    return dict(n=len(rs), usd=float(p.sum()), per=float(p.mean()), win=float((p > 0).mean()), avg_win=float(w.mean()) if len(w) else 0.0,
                avg_loss=float(lo.mean()) if len(lo) else 0.0, rr=float(w.mean() / -lo.mean()) if len(w) and len(lo) and lo.mean() < 0 else None,
                stop_n=len(st), stop_usd=float(sum(st)), small_n=len(sm), small_usd=float(sum(sm)))


def run_metrics(rs):
    rs = sorted(rs, key=lambda r: r["ext"])
    best = cur = bs = cs = 0
    for r in rs:
        cur = cur + 1 if r["pnl"] <= 0 else 0
        cs = cs + 1 if r["cl"] == "stop" else 0
        best, bs = max(best, cur), max(bs, cs)
    daily = {}
    for r in rs:
        daily[r["day"]] = daily.get(r["day"], 0.0) + r["pnl"]
    days = sorted(daily)
    hi, last, longest, cum = -1e18, None, 0, 0.0
    if days:
        d0 = dt.date.fromisoformat(days[0])
        for d in days:
            cum += daily[d]
            k = (dt.date.fromisoformat(d) - d0).days
            if cum > hi + 1e-9:
                hi, last = cum, k
            longest = max(longest, k - last)
    return dict(max_losses_row=best, max_stops_row=bs, max_days_to_high=longest)


def boot_diff(a, b, reps=2000, seed=975):
    """Δ mean $ per trade (a − b), bootstrap over days (all trades of a day together)."""
    days = sorted({r["day"] for r in a + b})
    di = {d: i for i, d in enumerate(days)}
    sa, na, sb, nb = (np.zeros(len(days)) for _ in range(4))
    for r in a:
        sa[di[r["day"]]] += r["pnl"]
        na[di[r["day"]]] += 1
    for r in b:
        sb[di[r["day"]]] += r["pnl"]
        nb[di[r["day"]]] += 1
    rng = np.random.default_rng(seed)
    k = rng.integers(0, len(days), size=(reps, len(days)))
    st = sa[k].sum(1) / np.maximum(na[k].sum(1), 1) - sb[k].sum(1) / np.maximum(nb[k].sum(1), 1)
    return [float(x) for x in np.quantile(st, [0.025, 0.975])]


def v1a(bars):
    rs = trades()
    rs.sort(key=lambda r: (r["sym"], r["ent"]))
    miss = 0
    for r in rs:
        if r["px"] is None:
            miss += 1
            for tg in TAGS:
                r[tg] = False
            r["spd"] = np.nan
            r["stop_tag"] = {tg: False for tg in TAGS}
            continue
        for tg in TAGS:
            r[tg] = near_aged(bars, r["sym"], r["ent"], r["px"], -1, tg)
        r["spd"] = speed(bars, r["sym"], r["ent"], -1)
        stop_px = r["e"] * (1 + STOP)
        r["stop_tag"] = {tg: near_aged(bars, r["sym"], r["ent"], stop_px, 1, tg) for tg in TAGS}
    sp = np.array([r["spd"] for r in rs if np.isfinite(r["spd"])])
    terc = np.quantile(sp, [1 / 3, 2 / 3]).tolist() if len(sp) else [0, 0]
    for r in rs:
        r["sterc"] = -1 if not np.isfinite(r["spd"]) else int(np.searchsorted(terc, r["spd"]))
    out = dict(n=len(rs), no_level=miss, speed_terciles_bps=terc, tags={}, v3={})
    years = ("2025", "2026")
    for tg in TAGS:
        tgd = [r for r in rs if r[tg]]
        un = [r for r in rs if not r[tg]]
        o = dict(all=dict(tagged=stat(tgd), untagged=stat(un), d_per_trade_ci=boot_diff(tgd, un)),
                 tagged_runs=run_metrics(tgd), untagged_runs=run_metrics(un))
        for y in years:
            a = [r for r in tgd if r["day"][:4] == y]
            b = [r for r in un if r["day"][:4] == y]
            o[y] = dict(tagged=stat(a), untagged=stat(b), d_per_trade_ci=boot_diff(a, b) if a and b else None)
        o["p42_window_25.09-24.11"] = dict(tagged=stat([r for r in tgd if "2026-09-25" <= r["day"] <= "2026-11-24"]),
                                           untagged=stat([r for r in un if "2026-09-25" <= r["day"] <= "2026-11-24"]))
        o["by_month"] = {m: dict(tagged=stat([r for r in tgd if r["day"][:7] == m]), untagged=stat([r for r in un if r["day"][:7] == m]))
                         for m in sorted({r["day"][:7] for r in rs})}
        o["by_speed"] = {str(k): dict(tagged=stat([r for r in tgd if r["sterc"] == k]), untagged=stat([r for r in un if r["sterc"] == k]))
                         for k in (0, 1, 2)}
        out["tags"][tg] = o
        st = [r for r in rs if r["stop_tag"][tg]]
        ot = [r for r in rs if not r["stop_tag"][tg]]
        out["v3"][tg] = dict(stop_behind_aged=stat(st), rest=stat(ot),
                             by_year={y: dict(stop_behind_aged=stat([r for r in st if r["day"][:4] == y]), rest=stat([r for r in ot if r["day"][:4] == y]))
                                      for y in years})
    return out


def v1b(evdir, bars):
    j = T.CELLS.index((0, 0, 300))
    acc = {}
    for f in sorted(os.listdir(evdir)):
        if not f.endswith(".npz") or f.endswith("-agg.npz"):
            continue
        a = np.load(f"{evdir}/{f}")
        sym = str(a["sym"])
        sel = np.nonzero((a["di"] == 2) & (a["rank"] <= 50) & np.isin(a["z"], [10, 30]) & a["E5_has"])[0]
        if not len(sel):
            continue
        for i in sel:
            kd = int(a["E5_kind"][i, j])
            if kd < 1:
                continue
            g = a["E5_g"][i, j] / 10.0
            px, d, t0 = int(a["px"][i]), int(a["d"][i]), int(a["t0"][i])
            tag = "T168" if near_aged(bars, sym, t0, px, d, "T168") else "T24" if near_aged(bars, sym, t0, px, d, "T24") else "none"
            mo = dt.datetime.fromtimestamp(t0 / 1000, dt.timezone.utc).strftime("%Y-%m")
            for key in ((int(a["z"][i]), tag, mo), (int(a["z"][i]), tag, "all"), (int(a["z"][i]), "T24+" if tag != "none" else "none", "all")):
                s = acc.setdefault(key, dict(n=0, take=0, gross=0.0, **{fk: 0.0 for fk in FEES}))
                s["n"] += 1
                s["take"] += kd == 1
                s["gross"] += g
                for fk, (tk, mk) in FEES.items():
                    s[fk] += g - tk - (mk if kd == 1 else tk)
    res = {}
    for (z, tag, mo), s in acc.items():
        n = s["n"]
        res[f"Z{z}|{tag}|{mo}"] = dict(n=n, reach=s["take"] / n, gross=s["gross"] / n, **{fk: s[fk] / n for fk in FEES})
    return res


def main(evdir, out):
    bars = Bars()
    r = dict(v1a_v3=v1a(bars))
    bars = Bars()
    r["v1b"] = v1b(evdir, bars)
    json.dump(r, open(out, "w"), indent=1, default=float)
    print("done", r["v1a_v3"]["n"], r["v1a_v3"]["no_level"])


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
