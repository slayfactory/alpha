#!/usr/bin/env python3
"""TK-979 4-ms read, addendum: the best row of the search (post-hoc «лид») in the owner's form — by year and month, book fills,
per coin, without the best coin / days, the same entry + exit at the causal no-burst pool moments of the same coins.
Descriptive only: picked as the best of 5 entries × 19 rows AFTER the read (search mode), so nothing here is a verdict.

  TK979_ENT=<k> TK979_BYSRC=<bysrc.npz> best.py <out_dir> <best.md> <cell name> [x_star] [tk977 cd] [fills-adj json]
"""
import datetime as dt
import json
import os
import sys

import numpy as np

import read as R


def main(src, dst, cell, x_star=12500.0, cd977="/data/tk979/tk977-cd.txt", adj_path=""):
    rng = np.random.default_rng(979)
    A, syms, lost = R.load(src)
    if adj_path and os.path.exists(adj_path):
        R.ADJ.update(json.load(open(adj_path)))
    bp = os.environ.get("TK979_BYSRC", "")
    if bp and os.path.exists(bp):
        z = np.load(bp)
        R.BYSRC.update({k: z[k] for k in z.files})
    sym_a = np.array(syms)
    excl = set()
    if os.path.exists(cd977):
        for ln in open(cd977).read().split():
            s, d_ = ln.split("/")
            excl.add((s, (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days))
    fresh = np.array([x not in excl for x in zip(sym_a[A["coin"]], A["day"])])
    A["_mon"] = R.month_of(A["day"])
    A["_yr"] = np.array([x[:4] for x in A["_mon"]])
    xi = R.XS.index(x_star)
    src_ = A["src"]
    v1t = (src_ == 1) & (A["zx"] == xi) & fresh
    A["_tick_edges"] = np.percentile(A["tick_bps"][v1t], [33.3, 66.7])
    pool_c = (src_ == 2) & fresh & (A["dprev"][:, xi] > 10_000)
    c = R.CELLS.index(cell)
    mm = R.one_pos(A, v1t, c)
    mp = R.one_pos(A, pool_c, c)
    net = R.net_of(A, c)[0]
    out = [f"# TK-979 4-ms read addendum — best row of the search: «V1t · {cell}», entry **{R.ENTS[R.ENT]}**\n",
           "Picked AFTER the read as the best of 5 entries × 19 rows (post-hoc, search mode): «лид», never «кандидат» (audit D4). "
           "Money 2 500 $ / trade, Bybit VIP 3 (fee in " + f"{R.FEE_IN} bps, out {R.TAKER} bps market). One position per coin.",
           f"Records of this entry: src 1 (bursts, all X) {int((src_ == 1).sum())}; lost of src 1 for this entry: "
           + ", ".join(f"{k} {v}" for k, v in lost.items() if k.startswith("1:") and k.endswith(f":{R.ENT}")) + ".", ""]
    out.append(R.HEAD.format("cut"))
    out.append(R.SEP)
    out.append(R.line("all", R.stats(A, mm, c, rng)))
    yr = A["_yr"]
    for y in sorted(np.unique(yr[mm])):
        out.append(R.line(y, R.stats(A, mm & (yr == y), c, rng)))
    for mo in sorted(np.unique(A["_mon"][mm])):
        out.append(R.line(mo, R.stats(A, mm & (A["_mon"] == mo), c, rng)))
    if R.ADJ:
        out.append(R.line("all, book-adjusted (G1, mean bias of the market exit)", R.stats(A, mm, c, rng, adj=True)))
        out.append(R.line("all, book-adjusted pessimistic (p90)", R.stats(A, mm, c, rng, adj="p90")))
    r = R.stats(A, mm, c, rng)
    bk = R.book_ci(r["mean"], r["lo"], r["hi"], R.book_shift(A, mm, c, 1)) if R.BYSRC else None
    out.append(R.line("same entry + exit at causal no-burst pool moments (base)", R.stats(A, mp, c, rng)))
    for cn, cm in (("long", A["d"] == 1), ("short", A["d"] == -1), ("NATR 1–2 %", A["natr"] < 2), ("NATR ≥ 2 %", A["natr"] >= 2)):
        out.append(R.line(cn, R.stats(A, mm & cm, c, rng)))
    tb = R.tick_band(A)
    for b in range(3):
        out.append(R.line(f"tick tercile {b + 1}", R.stats(A, mm & (tb == b), c, rng)))
    u = np.unique(A["coin"][mm])
    s = np.array([net[mm & (A["coin"] == x)].sum() for x in u])
    top = u[np.argsort(s)[::-1][:3]]
    out.append(R.line("without the best coin (" + sym_a[top[0]] + ")", R.stats(A, mm & (A["coin"] != top[0]), c, rng)))
    out.append(R.line("without the top 3 coins (" + ", ".join(sym_a[top]) + ")", R.stats(A, mm & ~np.isin(A["coin"], top), c, rng)))
    ud = np.unique(A["day"][mm])
    sd = np.array([net[mm & (A["day"] == x)].sum() for x in ud])
    out.append(R.line("without the top 3 days", R.stats(A, mm & ~np.isin(A["day"], ud[np.argsort(sd)[::-1][:3]]), c, rng)))
    out.append("")
    out.append(f"Book fills (event type, market exit bias only for a limit entry): "
               + (R.book_tag(bk) if bk else "not measured") + ".")
    out.append(f"Tail (S2): {R.tail_note(A, mm, c)}.")
    out.append(f"Of 100 trades: {100 * (net[mm] > 0).mean():.0f} net > 0. Coins: {len(u)}, of them Σ > 0: {int((s > 0).sum())}; "
               f"Σ $ of the positive coins {s[s > 0].sum() * R.POS / 1e4:+,.0f}, of the negative {s[s <= 0].sum() * R.POS / 1e4:+,.0f}.")
    mon = A["_mon"][mm]
    um = np.unique(mon)
    smon = np.array([net[mm][mon == x].sum() * R.POS / 1e4 for x in um])
    out.append(f"Months with Σ > 0: {int((smon > 0).sum())} of {len(um)}.")
    # critic review 11 R1 / R3: time from the decision print to the fill; taker-fee variant; tick size in bps per tercile
    wt = A["t_e"] - A["t0"]
    out.append("\n### by time from the decision print to the fill (critic review 11 R1)\n")
    out.append("| t_fill − t0 | trades | Σ net $ | net bps mean [95 %] | of 100 net > 0 | taker-fee variant bps |")
    out.append("|---|---|---|---|---|---|")
    for lo, hi, lab in ((0, 50, "< 50 ms"), (50, 250, "50–250 ms"), (250, 1000, "250 ms – 1 s"), (1000, 10 ** 12, "> 1 s")):
        mb = mm & (wt >= lo) & (wt < hi)
        if mb.sum() == 0:
            out.append(f"| {lab} | 0 | | | | |")
            continue
        mu, l_, h_ = R.boot(net[mb], A["day"][mb], rng)
        tf = mu - (R.TAKER - R.FEE_IN)
        out.append(f"| {lab} | {int(mb.sum())} | {net[mb].sum() * R.POS / 1e4:+,.0f} | {mu:+.1f} [{l_:+.1f}; {h_:+.1f}] | "
                   f"{100 * (net[mb] > 0).mean():.0f} | {tf:+.1f} |")
    out.append(f"\nTaker-fee variant (entry fee {R.TAKER} instead of {R.FEE_IN} bps), all trades: {net[mm].mean() - (R.TAKER - R.FEE_IN):+.1f} bps.")
    out.append("Tick size in bps per tercile (median [min; max]) · trades · net bps: " + "; ".join(
        f"tercile {b + 1}: {np.median(A['tick_bps'][mm & (tb == b)]):.2f} [{A['tick_bps'][mm & (tb == b)].min():.2f}; "
        f"{A['tick_bps'][mm & (tb == b)].max():.2f}] · {int((mm & (tb == b)).sum())} · {net[mm & (tb == b)].mean():+.1f}"
        for b in range(3) if (mm & (tb == b)).any()) + ".")
    out.append("\n### per coin × episode (found afterwards — «история, не результат»)\n")
    out += R.coin_episodes(A, mm, c, sym_a)
    out.append("\n### per coin (top 20 / bottom 10)\n")
    out += R.coin_table(A, mm, c, sym_a, csv=dst.replace(".md", "-coin.csv"))
    open(dst, "w").write("\n".join(out) + "\n")
    print("\n".join(out[:40]))


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3], float(a[4]) if len(a) > 4 else 12500.0, *(a[5:7]))
