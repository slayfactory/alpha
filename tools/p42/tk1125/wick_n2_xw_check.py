#!/usr/bin/env python3
"""TK-1125 N2: the cross-window check of the cap (the verifier's RETURN: «cap 1 holds only inside one 2 h window, so wk-n2 has 2 doubled positions in 282 fills (AIN 06.11 04:53, ICNT 07.11 11:22); cap 2 exceeds its limit 4 times»).
Owner: «почему некоторые сделки задвоены некоторые затроены?» · «а нужно чтобы он не денег добавил а идиотизма сократил»
For every variant of a run: the fills entered while the coin already had `cap` or more positions of the same side open (the coin's windows together; a position is open on [t_in, t_out)), by the whole year and by the month 14.10-13.11 (UTC entry date), and the fills entered while any
same-side position of the coin was open at the same PRICE (one order per price). With a second run dir (the first N2 run, every window alone): which fills the carry removed / added / left with another exit, per variant, with the month's net $ per coin that moved.
  python wick_n2_xw_check.py <new run dir> <out md> [<old run dir>]"""
import sys
import os

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_n2_agg as ag
import wick_n2 as n2

CAPS = {v[1]: int(v[3][0]) for v in n2.VAR if int(v[3][0]) > 0}               # variant label -> its cap


def breaches(g, cap):
    """fills entered while >= cap same-side positions of the coin are open (cap 0: any), and while a same-side position at the same price is open; g = the fills of one variant."""
    n_cap = n_px = 0
    rows = []
    for (s, sd), x in g.sort_values(["sym", "sd", "t_in", "rung"]).groupby(["sym", "sd"]):
        ti, to, pi = x.t_in.to_numpy(float), x.t_out.to_numpy(float), x.p_in.to_numpy(float)
        for i in range(len(x)):
            op = (ti[:i] <= ti[i]) & (to[:i] > ti[i])
            k = int(op.sum())
            lim = cap if cap > 0 else 1
            if k >= lim:
                n_cap += 1
                rows.append((s, int(sd), ti[i], pi[i], k))
            if op.any() and (np.abs(pi[:i][op] - pi[i]) < 1e-9 * max(1.0, abs(pi[i]))).any():
                n_px += 1
    return n_cap, n_px, rows


def main(newd, out, oldd=None):
    F, W, order, lat = ag.load(newd)
    Fo = ag.load(oldd)[0] if oldd else None
    lines = [f"# N2 cross-window check, latency {lat:g} ms (new run `{newd}`" + (f", compared with the first run `{oldd}`" if oldd else "") + ")\n",
             "Fills entered while the coin already had `cap` or more same-side positions open (cap column; all windows of the coin together), and while a same-side position at the same price was open. `year` = the whole tape of the run (2025-12-12 .. 2026-11-13), `month` = entry date 14.10 - 13.11 UTC.\n",
             "| variant | cap | fills (year) | over the cap (year) | over the cap (month) | same price open (year) | same price open (month) |" + (" removed by the carry (year / month) | added | same fill, other exit |" if oldd else ""),
             "|---|---|---|---|---|---|---|" + ("---|---|---|" if oldd else "")]
    det = []
    for v in order:
        g = F[F.variant == v]
        cap = CAPS.get(v, 0)
        gm = ag.month(g)
        c_y, p_y, rows = breaches(g, cap) if cap else (0, breaches(g, 0)[1], [])
        c_m = sum(1 for r in rows if ag.LO <= r[2] <= ag.HI)
        if not cap:
            c_y = c_m = None
        p_m = breaches(gm, 0)[1]
        extra = ""
        if oldd:
            go = Fo[Fo.variant == v]
            kn = {k: i for i, k in enumerate(zip(g.sym, g.sd.astype(int), g.rung.astype(int), g.t_in.astype(np.int64)))}
            ko = list(zip(go.sym, go.sd.astype(int), go.rung.astype(int), go.t_in.astype(np.int64)))
            gone = np.array([k not in kn for k in ko], bool)
            ko_set = set(ko)
            new_only = sum(1 for k in kn if k not in ko_set)
            gone_m = int((gone & ((go.t_in >= ag.LO) & (go.t_in <= ag.HI)).to_numpy()).sum())
            both_o = go[~gone]
            ix = np.array([kn[k] for k, gg in zip(ko, gone) if not gg], np.int64)
            same = (np.abs(both_o.t_out.to_numpy(float) - g.t_out.to_numpy(float)[ix]) < 0.5) if len(ix) else np.zeros(0, bool)
            extra = f" {int(gone.sum())} / {gone_m} | {new_only} | {int((~same).sum())} |"
        lines.append(f"| {v} | {cap or '-'} | {len(g)} | {'-' if c_y is None else c_y} | {'-' if c_m is None else c_m} | {p_y} | {p_m} |" + extra)
        for r in rows[:12]:
            det.append(f"- {v}: {r[0]} {'long' if r[1] > 0 else 'short'} entry {ag.hm4(r[2], True)} GMT+4 price {r[3]:.6g}, {r[4]} open before")
    if det:
        lines += ["", "Fills over the cap (first 12 per variant):"] + det
    if oldd:
        lines += ["", "Month net $ per coin that moved between the first run and this one (a coin with any difference in a variant's month $; the variants with a cap only):", "", "| coin | variant | first run: fills / net $ | carry: fills / net $ | Δ $ |", "|---|---|---|---|---|"]
        for v in CAPS:
            a, b = ag.month(Fo[Fo.variant == v]), ag.month(F[F.variant == v])
            sa, sb = a.groupby("sym").usd.agg(["size", "sum"]), b.groupby("sym").usd.agg(["size", "sum"])
            for c in sorted(set(sa.index) | set(sb.index)):
                na, ua = (sa.loc[c, "size"], sa.loc[c, "sum"]) if c in sa.index else (0, 0.0)
                nb, ub = (sb.loc[c, "size"], sb.loc[c, "sum"]) if c in sb.index else (0, 0.0)
                if na != nb or abs(ua - ub) > 0.5:
                    lines.append(f"| {c} | {v} | {int(na)} / {ua:+.0f} | {int(nb)} / {ub:+.0f} | {ub - ua:+.0f} |")
    with open(out, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")
    print("\n".join(lines[:40]))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
