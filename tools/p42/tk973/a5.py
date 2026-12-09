#!/usr/bin/env python3
"""TK-973 v3 readout (prereg chron PS-1315): fixed cells MAIN 50/60/60 and SECOND 30/50/60, both directions, 2025 and 2026 separately,
VIP 0 / VIP 1 + break-even taker; monthly tables for the MAIN cell; entry-speed rows (SECOND cell); combined BTC account.

  python3 a5.py <ev3 dir> <out.md>
"""
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report as R  # noqa: E402

MAIN, SECOND = (50, 60, 60), (30, 50, 60)
Y25 = (1735689600000, 1765497600000)            # 01.01.2025 – 12.12.2025 00:00 UTC
TIERS = ("byb3", "vip0", "vip1")        # headline = Bybit VIP 3 (owner 10.12); VIP 0 / VIP 1 side rows
KEY = ("n", "wr", "mean_bps", "gross_mean", "be_taker_m2", "stops", "stops_bps", "small", "small_bps", "loss_row", "stop_row",
       "perehai_days", "sharpe", "rr", "months_pos", "months")


def reprice(net, kind, maker, tier):
    tf, mf = R.TIERS[tier]
    tl, ml = R.legs(kind, maker)
    return net + tl * (5.0 - tf) + ml * (2.0 - mf)


def year_stats(te, net, kind, maker, tier):
    out = {}
    for y, (period, sel) in {"2025": ("bar", te < Y25[1]), "2026": ("tick", te >= Y25[1])}.items():
        if sel.sum() == 0:
            out[y] = None
            continue
        x = reprice(net[sel], kind[sel], maker, tier)
        s = R.line_stats(x[:, None], kind[sel][:, None], te[sel], period, maker)
        s = {k: float(v[0]) for k, v in s.items()}
        s["pct"] = s["total_pct"]
        out[y] = s
    return out


def monthly(te, net, kind, maker, tier):
    x = reprice(net, kind, maker, tier)
    mo = te.astype("datetime64[ms]").astype("datetime64[M]").astype(str)
    rows = []
    for k in sorted(set(mo)):
        a, kk = x[mo == k], kind[mo == k]
        st, sm = kk == 2, (kk == 3) & (a < 0)
        rows.append(f"| {k} | {len(a)} | {(a > 0).mean() * 100:.0f} | {a.sum():+.0f} | {(np.prod(1 + a / 1e4) - 1) * 100:+.2f} | "
                    f"{st.sum()} · {a[st].sum():+.0f} | {sm.sum()} · {a[sm].sum():+.0f} |")
    return rows


def line(z, dn, vn, cell, flt=None):
    """→ (te, net, kind, maker) of one line (both directions) at the cell; None if absent."""
    if dn not in list(z["defs"]):
        return None
    vs = R.variants(z)
    if vn not in vs:
        return None
    idx, netq, kindq, maker, _, vc = vs[vn]
    vc = [tuple(map(int, c)) for c in vc]
    if cell not in vc:
        return None
    ci = vc.index(cell)
    m = (netq[:, ci] != R.MISSING) & (z["ev_def"][idx] == list(z["defs"]).index(dn))
    if flt is not None:
        m &= flt[idx]
    o = np.nonzero(m)[0]
    o = o[np.argsort(z["ev_t_b"][idx[o]], kind="stable")]
    return z["ev_t_b"][idx[o]].astype(np.int64), netq[o, ci] / 10, kindq[o, ci], maker


def fmt_row(name, L, cellname):
    te, net, kind, maker = L
    cells = [name, cellname]
    for tier in TIERS:
        ys = year_stats(te, net, kind, maker, tier)
        for y in ("2025", "2026"):
            s = ys[y]
            cells.append("–" if s is None else f"{int(s['n'])} · {s['mean_bps']:+.1f} · {s['pct']:+.1f} % · {int(s['months_pos'])}/{int(s['months'])}")
    ys = year_stats(te, net, kind, maker, "gross")
    cells.append(" / ".join("–" if ys[y] is None else f"{ys[y]['mean_bps']:+.1f}" for y in ("2025", "2026")))
    ys0 = year_stats(te, net, kind, maker, "vip0")
    cells.append(" / ".join("–" if ys0[y] is None else f"{ys0[y]['be_taker_m2']:.1f}" for y in ("2025", "2026")))
    yb = year_stats(te, net, kind, maker, "byb3")
    ok = all(yb[y] is not None and yb[y]["bps"] > 0 for y in ("2025", "2026"))
    cells.append("WORKING" if ok else "no")
    return "| " + " | ".join(cells) + " |"


def key_block(name, L, tier):
    te, net, kind, maker = L
    out = [f"\n#### {name} · MAIN 50/60/60 · {tier}\n", "| year | n | WR % | net bps/trade | gross bps/trade | stops n · bps | small losses n · bps | "
           "losses in a row | stops in a row | перехай days | Sharpe | R:R | months + |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for y, s in year_stats(te, net, kind, maker, tier).items():
        if s is None:
            continue
        g = year_stats(te, net, kind, maker, "gross")[y]
        out.append(f"| {y} | {int(s['n'])} | {s['wr']:.0f} | {s['mean_bps']:+.1f} | {g['mean_bps']:+.1f} | {int(s['stops'])} · {s['stops_bps']:+.0f} | "
                   f"{int(s['small'])} · {s['small_bps']:+.0f} | {int(s['loss_row'])} | {int(s['stop_row'])} | {s['perehai_days']:.0f} | "
                   f"{s['sharpe']:.2f} | {s['rr']:.2f} | {int(s['months_pos'])}/{int(s['months'])} |")
    out += ["\n| month | n | win % | net bps | % | stops n · bps | small losses n · bps |", "|---|---|---|---|---|---|---|"]
    out += monthly(te, net, kind, maker, tier)
    return out


def account(parts, slots, tier):
    """one account: equal slots, a trade skipped when all slots are busy (busy = entry … entry + exit offset ≈ 60 min + 15 min wait)."""
    te = np.concatenate([p[0] for p in parts])
    net = np.concatenate([reprice(p[1], p[2], p[3], tier) for p in parts])
    o = np.argsort(te, kind="stable")
    te, net = te[o], net[o]
    busy, eq, mon, n = [], 1.0, {}, 0
    for t, x in zip(te, net):
        busy = [b for b in busy if b > t]
        if len(busy) >= slots:
            continue
        busy.append(t + 75 * 60_000)
        g = 1 + x / 1e4 / slots
        eq *= g
        n += 1
        k = str(np.datetime64(int(t), "ms").astype("datetime64[M]"))
        mon[k] = mon.get(k, 1.0) * g
    return n, (eq - 1) * 100, mon


def main(d, out):
    L = ["# TK-973 v3 readout (prereg PS-1315)\n", "Cells: per year «n · net bps/trade · % (1× notional, reinvest) · months +»; gross = before fees; "
         "BE = break-even taker fee at maker 2; headline fee = Bybit VIP 3 taker 3,5 / maker 1,4 bps (owner 10.12, PS-1317 amends PS-1315); "
         "verdict = net > 0 in BOTH years at Bybit VIP 3.\n",
         "| line | cell | Bybit VIP 3 2025 | Bybit VIP 3 2026 | VIP 0 2025 | VIP 0 2026 | VIP 1 2025 | VIP 1 2026 | gross 25 / 26 | BE taker 25 / 26 | verdict (Bybit VIP 3) |",
         "|---|---|---|---|---|---|---|---|---|---|---|"]
    blocks, speed = [], []
    btc = {}
    for f in sorted(glob.glob(f"{d}/*USDT.npz")):
        sym = os.path.basename(f)[:-4]
        z = R.load(f)
        in72 = z["ev_in72"] > 0 if "ev_in72" in z else None
        for dn in ("H72p12", "H72", "L30"):
            for vn in ("E5", "RT0"):
                for cell, cn in ((MAIN, "MAIN"), (SECOND, "SECOND")):
                    ln = line(z, dn, vn, cell)
                    if ln is None or len(ln[0]) == 0:
                        continue
                    L.append(fmt_row(f"{sym} {dn} {vn}", ln, cn))
                    if cn == "MAIN" and sym == "BTCUSDT" and dn in ("H72p12", "L30"):
                        btc[(dn, vn)] = ln
                    if cn == "MAIN" and dn in ("H72p12", "L30"):
                        blocks += key_block(f"{sym} {dn} {vn}", ln, "byb3")
            if dn == "L30" and in72 is not None:
                for vn in ("E5", "RT0"):
                    for flag, nm in ((True, "in72"), (False, "out72")):
                        ln = line(z, dn, vn, MAIN, in72 if flag else ~in72)
                        if ln is not None and len(ln[0]):
                            L.append(fmt_row(f"{sym} L30 {vn} {nm}", ln, "MAIN"))
            for vn in ("E0", "E5", "E50", "E250"):
                ln = line(z, dn, vn, SECOND)
                if ln is not None and len(ln[0]):
                    g = year_stats(*ln, "gross")
                    speed.append(f"| {sym} {dn} | {vn} | " + " | ".join("–" if g[y] is None else f"{g[y]['mean_bps']:+.1f}" for y in ("2025", "2026")) + " |")
    for f in sorted(glob.glob(f"{d}/*-follow.npz")):
        z = R.load(f)
        alt = os.path.basename(f)[:-11]
        for li, en in ((1, "E5"), (0, "E0")):
            for dn in ("H72p12", "H72"):
                di = list(z["defs"]).index(dn)
                for cell, cn in ((MAIN, "MAIN"), (SECOND, "SECOND")):
                    ci = [tuple(map(int, c)) for c in z["cells"]].index(cell)
                    m = z["ev_def"] == di
                    if m.sum():
                        ln = (z["ev_t_b"][m], z["net"][m, li, ci] / 10, z["kind"][m, li, ci], False)
                        L.append(fmt_row(f"{alt} at BTC {dn} {en}", ln, cn))
    L += ["\n### Entry speed (SECOND cell, gross bps / trade, 2025 / 2026)\n", "| line | entry | 2025 | 2026 |", "|---|---|---|---|"] + speed
    L.append("\n### One BTC account H72p12 + L30, 2 slots (MAIN cell)\n")
    for vn in ("E5", "RT0"):
        parts = [btc[k] for k in (("H72p12", vn), ("L30", vn)) if k in btc]
        if len(parts) == 2:
            for tier in TIERS:
                n, tot, mon = account(parts, 2, tier)
                L.append(f"- {vn} {tier}: trades {n}, total {tot:+.1f} %, months + {sum(v > 1 for v in mon.values())}/{len(mon)}: "
                         + " ".join(f"{k[2:]} {(v - 1) * 100:+.1f}" for k, v in sorted(mon.items())))
    L += blocks
    open(out, "w").write("\n".join(L) + "\n")
    print("\n".join(L[:80]))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
