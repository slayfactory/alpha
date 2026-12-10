#!/usr/bin/env python3
"""TK-973 v2 pooled lines over a point-in-time universe (critic F7) and the capital-constrained portfolio (F9).

  python3 summary.py pool <npz dir> <rankpit.csv> <out.csv>
      universes: BTC · NB10 = BTC + PIT ranks 2–11 · TOP50 = PIT ranks 1–50 (coin in the universe for month M by the rank of the 90 days
      before M); every (universe, definition, direction, variant, cell) → one row of report.line_stats (equal notional per trade, no cap).
  python3 summary.py port <npz dir> <rankpit.csv> <universe> <def> <dir> <variant> <T> <S> <H> <slots> <out.md>
      one account, `slots` equal slots (1/slots of equity per trade), a trade is skipped when all slots are busy; busy = entry … exit
      (RT / FADE: from the break, the fill comes later); monthly % compounding, clustering (trades per day, max concurrent).
"""
import collections
import csv
import glob
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import report as R  # noqa: E402

UNIS = {"BTC": (1, 1), "NB10": (1, 11), "TOP50": (1, 50), "FINE": (1, 50)}
FINE_TICK_BPS = 0.3      # FINE = TOP50 coins whose median price step over the tick era is ≤ 0,3 bps (liquidity filter, no outcome)
if os.environ.get("TK973_UNIS"):
    UNIS = {k: UNIS[k] for k in os.environ["TK973_UNIS"].split(",")}


def rank_table(path):
    rk = collections.defaultdict(dict)
    for r in csv.DictReader(open(path)):
        rk[r["month"]][r["sym"]] = int(r["rank"])
    return rk


def in_uni(rk, sym, te, uni, tick_bps=0.0):
    """bool per trade: the coin is inside the universe in the month of the trade (BTC universe = BTC only)."""
    if uni == "BTC":
        return np.full(len(te), sym == "BTCUSDT")
    if uni == "FINE" and not tick_bps <= FINE_TICK_BPS:
        return np.zeros(len(te), bool)
    lo, hi = UNIS[uni]
    mk = te.astype("datetime64[ms]").astype("datetime64[M]").astype(str)
    return np.array([lo <= rk.get(m, {}).get(sym, 999) <= hi for m in mk], bool)


def collect(npz_dir, rk):
    """→ {(uni, def, dir, variant): [(te, net (n × C), kind, off s, t_e − t_b est)]} and cell lists per variant."""
    acc = collections.defaultdict(list)
    vcells = {}
    for f in sorted(glob.glob(f"{npz_dir}/*.npz")):
        sym = os.path.basename(f)[:-4]
        z = R.load(f)
        t_b = z["ev_t_b"]
        m3, m2 = R.placebo_mean(z)
        tsel = z["ev_era"] == 1
        tick_bps = float(np.median(z["ev_tick"][tsel] / np.maximum(z["ev_e5"][tsel], 1) * 1e4)) if tsel.any() else np.nan
        for vn, (idx, netq, kindq, maker, period, vc) in R.variants(z).items():
            vcells[vn] = (vc, maker, period)
            if len(idx) == 0:
                continue
            offq = {"E5": z["main_off"], "FADE": z["fade_off"], "bar": z["bar_off"][z["ev_era"] == 0],
                    "calbar": z["bar_off"][z["ev_era"] == 1]}.get(vn)
            has = netq[:, 0] != R.MISSING
            for uni in UNIS:
                inu = in_uni(rk, sym, t_b[idx], uni, tick_bps)
                if not inu.any():
                    continue
                for di, dn in enumerate(z["defs"]):
                    for dr in (1, -1):
                        sel = np.nonzero(has & inu & (z["ev_def"][idx] == di) & (z["ev_dir"][idx] == dr))[0]
                        if len(sel):
                            off = offq[sel] if offq is not None else np.full((len(sel), len(vc)), 3600, np.int16)
                            exc = np.zeros((len(sel), len(vc)), np.float32)
                            if vn in ("E5", "calbar"):
                                e = idx[sel]
                                a = (z["ev_dir"][e] < 0).astype(int)
                                hr = z["ev_hour"][e].astype(int)
                                tc = z["ev_terc"][e].astype(int)
                                pm = np.where((tc >= 0)[:, None], m3[a, hr, np.clip(tc, 0, 2)], m2[a, hr])
                                pm = np.where(np.isnan(pm), m2[a, hr], pm)
                                exc = np.nan_to_num(netq[sel].astype(np.float64) / 10 - pm).astype(np.float32)
                            acc[(uni, dn, dr, vn)].append((t_b[idx[sel]], netq[sel], kindq[sel], off, exc))
    return acc, vcells


def merged(parts):
    te = np.concatenate([p[0] for p in parts])
    o = np.argsort(te, kind="stable")
    return (te[o], np.concatenate([p[1] for p in parts])[o].astype(np.float64) / 10, np.concatenate([p[2] for p in parts])[o],
            np.concatenate([p[3] for p in parts])[o], np.concatenate([p[4] for p in parts])[o].astype(np.float64))


def cmd_pool(npz_dir, rank_path, out):
    acc, vcells = collect(npz_dir, rank_table(rank_path))
    rows, cols = [], None
    keys = sorted({(u, d, v) for u, d, _, v in acc})
    for uni, dn, vn in keys:
        vc, maker, period = vcells[vn]
        for dl, drs in (("L", (1,)), ("S", (-1,)), ("B", (1, -1))):
            parts = [p for dr in drs for p in acc.get((uni, dn, dr, vn), [])]
            if not parts:
                continue
            te, net, kind, _, exc = merged(parts)
            pl = vn in ("E5", "calbar")
            day = (te // 86_400_000).astype(np.int64)
            ch = [R.line_stats(net[:, a:a + 24], kind[:, a:a + 24], te, period, maker, exc[:, a:a + 24] if pl else None,
                               day if pl else None) for a in range(0, net.shape[1], 24)]       # cell chunks: memory
            s = {k: np.concatenate([np.atleast_1d(c[k]) for c in ch]) for k in ch[0]}
            if cols is None or len(s) > len(cols):
                cols = list(s)
            for ci, (T, S, H) in enumerate(vc):
                rows.append([uni, dn, dl, vn, T, S, H] + [s[c][ci] if c in s else np.nan for c in cols])
    with open(out, "w") as fo:
        fo.write(",".join(["uni", "def", "dir", "variant", "T", "S", "H"] + cols) + "\n")
        for r in rows:
            r = r + [np.nan] * (7 + len(cols) - len(r))
            fo.write(",".join(f"{v:.5g}" if isinstance(v, (float, np.floating)) else str(v) for v in r) + "\n")


def cmd_port(npz_dir, rank_path, uni, dn, dl, vn, T, S, H, slots, out, tier="vip0"):
    acc, vcells = collect(npz_dir, rank_table(rank_path))
    vc, maker, period = vcells[vn]
    ci = [tuple(map(int, c)) for c in vc].index((int(T), int(S), int(H)))
    drs = {"L": (1,), "S": (-1,), "B": (1, -1)}[dl]
    te, net, kind, off, _ = merged([p for dr in drs for p in acc.get((uni, dn, dr, vn), [])])
    net, kind, off = net[:, ci], kind[:, ci], off[:, ci].astype(np.int64)
    tf, mf = R.TIERS[tier]
    tl, ml = R.legs(kind, maker)
    net = net + tl * (R.TIERS["vip0"][0] - tf) + ml * (R.TIERS["vip0"][1] - mf)
    lead = R.RT_WAIT_MS if hasattr(R, "RT_WAIT_MS") else 0
    end = te + off * 1000 + (15 * 60_000 if vn.startswith("RT") else 0)
    slots = int(slots)
    busy = []
    eq, taken, skipped, conc = 1.0, [], 0, []
    mon = collections.defaultdict(lambda: 1.0)
    for t, x, e in zip(te, net, end):
        busy = [b for b in busy if b > t]
        conc.append(len(busy))
        if len(busy) >= slots:
            skipped += 1
            continue
        busy.append(e)
        g = 1 + x / 1e4 / slots
        eq *= g
        m = str(np.datetime64(int(t), "ms").astype("datetime64[M]"))
        mon[m] *= g
        taken.append(t)
    per_day = collections.Counter(np.array(taken, np.int64) // 86_400_000)
    with open(out, "w") as fo:
        fo.write(f"{uni} {dn} {dl} {vn} T {T} S {S} H {H} · slots {slots} · {tier}: trades {len(taken)} skipped {skipped} · total "
                 f"{(eq - 1) * 100:+.2f} % · max concurrent {max(conc) if conc else 0} · trades/day mean "
                 f"{np.mean(list(per_day.values())) if per_day else 0:.2f} max {max(per_day.values()) if per_day else 0}\n\n")
        fo.write("| month | % |\n|---|---|\n")
        for m in sorted(mon):
            fo.write(f"| {m} | {(mon[m] - 1) * 100:+.2f} |\n")
    print(open(out).read())


if __name__ == "__main__":
    if sys.argv[1] == "pool":
        cmd_pool(*sys.argv[2:5])
    elif sys.argv[1] == "port":
        cmd_port(*sys.argv[2:14])
