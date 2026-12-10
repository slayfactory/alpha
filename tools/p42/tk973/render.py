#!/usr/bin/env python3
"""TK-973: markdown tables from grid.csv (report.py grid) and the per-coin npz.

  python3 render.py <npz dir> <grid.csv> <out.md> <neighbours comma list> <top50 comma list>
"""
import collections
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import report as R  # noqa: E402

DIRS = {"L": 1, "S": -1, "B": 0}


def f(x, n=1, sign=False):
    if x != x:
        return "–"
    s = f"{x:+.{n}f}" if sign else f"{x:.{n}f}"
    return s.replace(".", ",")


def ev_counts(npz_dir, sym):
    z = R.load(f"{npz_dir}/{sym}.npz")
    ev = z["ev"]
    rows = []
    for di, dn in enumerate(z["defs"]):
        m = ev[:, 0] == di
        rows.append((dn, int((m & (ev[:, 1] == 1) & (ev[:, 2] == 0)).sum()), int((m & (ev[:, 1] == -1) & (ev[:, 2] == 0)).sum()),
                     int((m & (ev[:, 1] == 1) & (ev[:, 2] == 1)).sum()), int((m & (ev[:, 1] == -1) & (ev[:, 2] == 1)).sum())))
    return rows


def path_table(npz_dir, sym, out):
    z = R.load(f"{npz_dir}/{sym}.npz")
    ev, hz = z["ev"], z["hz"]
    labels = ["1 s", "5 s", "15 s", "30 s", "1 m", "5 m", "15 m", "30 m", "60 m"]
    out.append("| definition | n | " + " | ".join(f"{h}: MFE ≥ 30 % · mean MFE / MAE" for h in ["1 s", "30 s", "1 m", "5 m", "60 m"]) + " |")
    out.append("|---|---|" + "---|" * 5)
    for di, dn in enumerate(z["defs"]):
        m = (ev[:, 0] == di) & (ev[:, 2] == 1)
        if not m.any():
            continue
        cells = []
        for h in ["1 s", "30 s", "1 m", "5 m", "60 m"]:
            k = labels.index(h)
            mf, ma = hz[m, k, 0], hz[m, k, 1]
            ok = ~np.isnan(mf)
            cells.append(f"{(mf[ok] >= 30).mean() * 100:.0f} % · {f(mf[ok].mean(), 0, True)} / {f(ma[ok].mean(), 0, True)}")
        out.append(f"| {dn} | {int(m.sum())} | " + " | ".join(cells) + " |")


def neighbours_ok(g, row):
    """T ± 10 and S ± one grid step on the same (sym, def, dir, period, H): all of the same sign of total_pct."""
    S = sorted(g.S.unique())
    si = S.index(row.S)
    nb = g[(g.H == row.H) & (((g["T"] - row["T"]).abs() == 10) & (g.S == row.S) | (g["T"] == row["T"]) & g.S.isin(S[max(si - 1, 0):si + 2]) & (g.S != row.S))]
    return len(nb), int((np.sign(nb.total_pct) == np.sign(row.total_pct)).sum())


def line_head(r):
    return (f"| {r['def']} | {r.dir} | {int(r['T'])} / {int(r.S)} / {int(r.H)} | {int(r.n)} | {f(r.wr, 0)} | {int(r.months_pos)} of {int(r.months)} | "
            f"{f(r.total_pct, 1, True)} | {f(r.m_mean, 2, True)} / {f(r.m_sd, 2)} | {f(r.sharpe, 1)} | {f(r.perehai_days, 0)} | {f(r.worst, 0, True)} | "
            f"{int(r.loss_row)} / {int(r.stop_row)} | {int(r.stops)} · {f(r.stops_bps / 100, 1, True)} | {int(r.small)} · {f(r.small_bps / 100, 1, True)} | {f(r.rr, 2)} |")


HEAD = ("| def | dir | T / S / H | n | win % | months + | Σ % unlev. | month mean / sd % | Sharpe | перехай d | worst bps | losses / stops in a row | "
        "stops n · Σ % | small losses n · Σ % | R:R |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")


def month_table(npz_dir, sym, dn, dl, T, S, H, period, out, fee="vip0"):
    z = R.load(f"{npz_dir}/{sym}.npz")
    di = list(z["defs"]).index(dn)
    ci = [tuple(c) for c in z["cells_def"]].index((int(T), int(S), int(H)))
    s, mon = R.stats(*R.trades(z, di, DIRS[dl], period, ci, fee), period)
    out.append(f"**{sym} · {dn} · {dl} · T {T} / S {S} / H {H} · {period} · {fee}** — n {s['n']}, win {f(s['wr'], 0)} %, months + {s['months_pos']} of {s['months']}, "
               f"Σ {f(s['total_pct'], 1, True)} %, перехай {f(s['perehai_days'], 0)} d, Sharpe {f(s['sharpe'], 1)}")
    out.append("")
    out.append("| month | n | win % | net bps | % unlev. | stops n · bps | small losses n · bps |")
    out.append("|---|---|---|---|---|---|---|")
    for m in mon:
        out.append(f"| {m['month']} | {m['n']} | {f(m['wr'], 0)} | {f(m['bps'], 0, True)} | {f(m['pct'], 2, True)} | {m['stops']} · {f(m['stops_bps'], 0, True)} | "
                   f"{m['small']} · {f(m['small_bps'], 0, True)} |")
    out.append("")


def portfolio(npz_dir, syms, dn, dl, T, S, H, period, fee="vip0"):
    """Each coin its own slot (one notional each): monthly Σ of the coins' % and n; months positive."""
    tot = collections.defaultdict(float)
    nn = collections.defaultdict(int)
    months = None
    for sym in syms:
        p = f"{npz_dir}/{sym}.npz"
        if not os.path.exists(p):
            continue
        z = R.load(p)
        di = list(z["defs"]).index(dn)
        ci = [tuple(c) for c in z["cells_def"]].index((int(T), int(S), int(H)))
        _, mon = R.stats(*R.trades(z, di, DIRS[dl], period, ci, fee), period)
        months = [m["month"] for m in mon]
        for m in mon:
            tot[m["month"]] += m["pct"]
            nn[m["month"]] += m["n"]
    return months, tot, nn


def main(npz_dir, grid, out_md, neigh, top50):
    ga = pd.read_csv(grid)
    g = ga[ga.fee == "vip0"]
    g9 = ga[ga.fee == "vip9"]
    out = ["Fees VIP 0 (taker 5 / maker 2 bps) unless stated; VIP 9 (taker 1,7 / maker 0) in its own section.\n"]
    neigh, top50 = neigh.split(","), top50.split(",")
    out.append("## Events (breaks taken; bar era 01.01–11.12.2025 / tick era 12.12.2025–07.12.2026)\n")
    out.append("| coin | def | long bar | short bar | long tick | short tick |\n|---|---|---|---|---|---|")
    for sym in ["BTCUSDT"] + neigh:
        if os.path.exists(f"{npz_dir}/{sym}.npz"):
            for r in ev_counts(npz_dir, sym):
                out.append(f"| {sym} | " + " | ".join(str(x) for x in r) + " |")
    out.append("\n## BTC path after the break print (tick era; bps signed for the side; MFE ≥ 30 = share of breaks that went +0,3 % by then)\n")
    path_table(npz_dir, "BTCUSDT", out)

    b = g[g.sym == "BTCUSDT"]
    out.append("\n## BTC — the owner's cell T = 30 bps (0,3 %), every stop, H = 60 min, both directions in one account (tick era)\n")
    out.append(HEAD)
    for _, r in b[(b.period == "tick") & (b["T"] == 30) & (b.H == 60)].sort_values(["def", "dir", "S"]).iterrows():
        if r.dir == "B":
            out.append(line_head(r))
    for per in ("tick", "bar"):
        out.append(f"\n## BTC — best cells per definition and direction ({per} era; ranked by months positive, then Σ %), neighbours same sign\n")
        out.append(HEAD.replace("| R:R |\n", "| R:R | neighbours same sign |\n") + "---|")
        bb = b[b.period == per]
        for (dn, dl), gg in bb.groupby(["def", "dir"]):
            top = gg.sort_values(["months_pos", "total_pct"], ascending=False).head(2)
            for _, r in top.iterrows():
                k, same = neighbours_ok(gg, r)
                out.append(line_head(r) + f" {same} of {k} |")
    for per in ("tick", "bar"):
        out.append(f"\n## BTC at VIP 9 fees (taker 1,7 / maker 0 bps) — best cell per definition and direction ({per} era)\n")
        out.append(HEAD)
        bb = g9[(g9.sym == "BTCUSDT") & (g9.period == per)]
        for (dn, dl), gg in bb.groupby(["def", "dir"]):
            for _, r in gg.sort_values(["months_pos", "total_pct"], ascending=False).head(1).iterrows():
                out.append(line_head(r))
        t30 = bb[(bb["T"] == 30) & (bb.H == 60) & (bb.dir == "B")]
        out.append(f"\nVIP 9, T 30 / H 60, both directions ({per}): " + "; ".join(
            f"{r['def']} S {int(r.S)}: {int(r.months_pos)} of {int(r.months)} months +, Σ {f(r.total_pct, 1, True)} %" for _, r in t30.iterrows() if r.S in (30, 50, 100)))
    out.append("\n## BTC gross edge before fees (tick era, both directions): mean bps per trade at zero fees; the VIP 0 round trip costs 7 (take) – 10 (stop / time) bps\n")
    out.append("| def | T 30 / S 50 / H 60: n · gross mean bps | T 20 / S 60 / H 60 | T 10 / S 80 / H 60 | T 50 / S 100 / H 60 |\n|---|---|---|---|---|")
    z = R.load(f"{npz_dir}/BTCUSDT.npz")
    cl = [tuple(c) for c in z["cells_def"]]
    for di, dn in enumerate(z["defs"]):
        cells = []
        for c in ((30, 50, 60), (20, 60, 60), (10, 80, 60), (50, 100, 60)):
            te, net, kind = R.trades(z, di, 0, "tick", cl.index(c))
            gross = net + np.where(kind == R.EXIT_TAKE, 7.0, 10.0)
            cells.append(f"{len(net)} · {f(gross.mean(), 1, True) if len(net) else '–'}")
        out.append(f"| {dn} | " + " | ".join(cells) + " |")
    out.append("\n## BTC monthly tables — the best VIP 9 cell by months positive (tick era, both directions), the same cell in the bar era, "
               "and the owner's T 30 / S 50 / H 60 on H24\n")
    bt = g9[(g9.sym == "BTCUSDT") & (g9.period == "tick") & (g9.dir == "B")].sort_values(["months_pos", "total_pct"], ascending=False).iloc[0]
    for per in ("tick", "bar"):
        month_table(npz_dir, "BTCUSDT", bt["def"], "B", int(bt["T"]), int(bt.S), int(bt.H), per, out, "vip9")
    for fee in ("vip0", "vip9"):
        month_table(npz_dir, "BTCUSDT", "H24", "B", 30, 50, 60, "tick", out, fee)
    out.append("\n## Calibration of the bar method (tick-era events: exact prints vs the bar rule) and reaction latency 250 ms — BTC, T 30, H 60, both directions\n")
    out.append("| def | S | exact Σ % · months + | bar rule Σ % · months + | entry +250 ms Σ % · months + |\n|---|---|---|---|---|")
    for dn in sorted(b["def"].unique()):
        for S in (20, 50, 100):
            q = {per: b[(b.period == per) & (b["def"] == dn) & (b.dir == "B") & (b["T"] == 30) & (b.S == S) & (b.H == 60)] for per in ("tick", "calbar", "tick250")}
            if any(len(v) == 0 for v in q.values()):
                continue
            cells = [f"{f(v.total_pct.iloc[0], 1, True)} · {int(v.months_pos.iloc[0])} of {int(v.months.iloc[0])}" for v in q.values()]
            out.append(f"| {dn} | {S} | " + " | ".join(cells) + " |")

    out.append("\n## Neighbours — best cell per coin (tick era, both directions, ranked by months positive then Σ %) and the BTC T 30 / S 50 / H 60 cell\n")
    out.append("| coin | best def · T / S / H | n | win % | months + | Σ % | перехай d | T 30 / S 50 / H 60 (H4, B): months + · Σ % |\n|---|---|---|---|---|---|---|---|")
    for sym in neigh:
        gg = g[(g.sym == sym) & (g.period == "tick") & (g.dir == "B")]
        if gg.empty:
            continue
        r = gg.sort_values(["months_pos", "total_pct"], ascending=False).iloc[0]
        c = gg[(gg["def"] == "H4") & (gg["T"] == 30) & (gg.S == 50) & (gg.H == 60)]
        cc = f"{int(c.months_pos.iloc[0])} of {int(c.months.iloc[0])} · {f(c.total_pct.iloc[0], 1, True)}" if len(c) else "–"
        out.append(f"| {sym} | {r['def']} · {int(r['T'])} / {int(r.S)} / {int(r.H)} | {int(r.n)} | {f(r.wr, 0)} | {int(r.months_pos)} of {int(r.months)} | "
                   f"{f(r.total_pct, 1, True)} | {f(r.perehai_days, 0)} | {cc} |")

    out.append("\n## Many coins — each coin its own slot, monthly Σ of % across coins (top-50, tick era, both directions)\n")
    for fee, gx in (("vip0", g), ("vip9", g9)):
        many(npz_dir, gx, top50, fee, out)
    open(out_md, "w").write("\n".join(out) + "\n")


def many(npz_dir, g, top50, fee, out):
    out.append(f"\n### fees {fee}\n")
    t50 = g[(g.sym.isin(top50)) & (g.period == "tick") & (g.dir == "B")]
    agg = t50.groupby(["def", "T", "S", "H"]).agg(coins=("sym", "nunique"), n=("n", "sum"), pct=("total_pct", "sum"),
                                                   coins_pos=("total_pct", lambda x: int((x > 0).sum()))).reset_index()
    out.append("| def | T / S / H | coins | coins Σ % > 0 | n | Σ of coin Σ % | months + of the Σ line | worst month Σ % |\n|---|---|---|---|---|---|---|---|")
    best = agg.sort_values("pct", ascending=False).head(8)
    for _, r in pd.concat([best, agg[(agg["T"] == 30) & (agg.S == 50) & (agg.H == 60)]]).drop_duplicates().iterrows():
        months, tot, nn = portfolio(npz_dir, top50, r["def"], "B", r["T"], r.S, r.H, "tick", fee)
        vals = [tot[m] for m in months]
        out.append(f"| {r['def']} | {int(r['T'])} / {int(r.S)} / {int(r.H)} | {int(r.coins)} | {int(r.coins_pos)} | {int(r.n)} | {f(r.pct, 0, True)} | "
                   f"{sum(v > 0 for v in vals)} of {len(vals)} | {f(min(vals), 1, True)} |")


if __name__ == "__main__" and sys.argv[1] != "capacity":
    main(*sys.argv[1:6])


def capacity(paths, out_md):
    """Book CSVs of book.py → mean slippage (bps vs best) per taker size, share of events where 1,5 M$ costs ≤ 1 bps, depth within 10 bps."""
    d = pd.concat([pd.read_csv(p) for p in paths if os.path.exists(p)])
    d = d[d.best.notna()]
    qs = [100_000, 250_000, 500_000, 1_000_000, 1_500_000, 3_000_000]
    out = ["\n## Capacity — taker entry walking the book just before the break print (CHFT L2, tick-era breaks, seed 973)\n",
           "| coin | def | n | " + " | ".join(f"{q / 1e6:g} M$ mean slip bps" for q in qs) + " | 1,5 M$ ≤ 1 bps share | 1,5 M$ fully in book share | depth ≤ 10 bps mean M$ | book gaps |",
           "|---|---|---|" + "---|" * len(qs) + "---|---|---|---|"]
    for (sym, dn), g in d.groupby(["sym", "def"]):
        cells = [f(g[f"slip_{q}"].mean(), 2) for q in qs]
        out.append(f"| {sym} | {dn} | {len(g)} | " + " | ".join(cells) + f" | {(g['slip_1500000'] <= 1).mean() * 100:.0f} % | "
                   f"{(g['fill_1500000'] >= 1_499_999).mean() * 100:.0f} % | {f(g['depth_10bps'].mean() / 1e6, 2)} | {int((g.gaps > 0).sum())} |")
    with open(out_md, "a") as fo:
        fo.write("\n".join(out) + "\n")


if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] == "capacity":
    capacity(sys.argv[3:], sys.argv[2])
