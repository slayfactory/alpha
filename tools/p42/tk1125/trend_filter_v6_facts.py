#!/usr/bin/env python3
"""TK-1125 trend filter v6 (SPEC-v8.md): the run-facts file from the files of `run_trend_v6.sh`.

Glue only: counts and walls are read from the stored files, nothing is decided here.
usage: trend_filter_v6_facts.py --root /data/tk1125/trend-filter-v6 --out run-facts.md
reads  ROOT/logs/wall.txt, ROOT/logs/e0.txt, ROOT/logs/kstore.json, ROOT/source/source.csv + source-fail.txt,
       ROOT/regime-{A,B}/{missing,ebar,e5,ties}.csv + wall.txt + e1.txt, ROOT/twins/twins-{A,B}.csv, ROOT/logs/twins-{A,B}.json
"""
import argparse
import os
import re

import pandas as pd


def wall_lines(root):
    p = os.path.join(root, "logs", "wall.txt")
    return [l.rstrip() for l in open(p, encoding="utf-8")] if os.path.isfile(p) else []


def secs(lines, key):
    """The seconds of every WALL line whose name starts with `key`."""
    out = []
    for l in lines:
        m = re.match(r"WALL (\S+) threads=\d+ rc=(\d+) ([0-9.]+) s", l)
        if m and m.group(1).startswith(key):
            out.append((m.group(1), int(m.group(2)), float(m.group(3))))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    R = a.root
    L = wall_lines(R)
    out = ["# TK-1125 trend filter v6: run facts (measured, srv, one engine, spec v8 + amendment PS-1429)", ""]
    out.append("## Walls (measured; `logs/wall.txt`)")
    out.append("")
    out.append("| stage | wall s | rc |")
    out.append("|---|---:|---:|")
    for k in ["kstore", "source", "gate-A", "gate-B", "twins-A", "twins-B", "e0", "walk-all", "null-all", "shift", "labels", "r4 ", "r4pair", "choice"]:
        for n, rc, s in secs(L, k.strip()):
            if k == "r4 " and n != "r4":
                continue
            out.append(f"| {n} | {s:.1f} | {rc} |")
    w = [s for n, rc, s in secs(L, "walk-all")]
    cw = [int(x.split()[-1]) for x in L if x.startswith("CELLWALKS total")]
    if w and cw:
        out.append("")
        out.append(f"Cell-walks {cw[0]} in {w[0]:.1f} s = **{cw[0] / w[0]:.2f} cell-walks/s** (v5 base 1.98, measured).")
    ch = [x for x in L if x.startswith("PART-DRAWS")]
    nl = [s for n, rc, s in secs(L, "null-all")]
    if ch and nl:
        d = int(ch[0].split()[-1])
        out.append(f"Null R1 + R2: {d} part-draws in {nl[0]:.1f} s = {d / nl[0]:.0f} part-draws/s (v5: 19 085/s).")
    out.append("")
    ks = os.path.join(R, "logs", "kstore.json")
    if os.path.isfile(ks):
        out.append("kstore: " + open(ks, encoding="utf-8").read().strip().splitlines()[-1])
    out.append("")
    out.append("## Source check (EK5 c; `source/source.csv`)")
    s = pd.read_csv(os.path.join(R, "source", "source.csv"))
    fail = [x.strip() for x in open(os.path.join(R, "source", "source-fail.txt"), encoding="utf-8") if x.strip()]
    out.append("")
    out.append(
        f"{len(s)} coins, minutes compared {int(s.compared.sum())}: close equal {int(s.eq_close.sum())}, high equal {int(s.eq_high.sum())}, low equal {int(s.eq_low.sum())}; "
        f"minutes only in the tape {int(s.only_tape.sum())}, only in m42 {int(s.only_m42.sum())}; days missing {int(s.days_missing.sum())}."
    )
    out.append(f"**Source-fail coins: {len(fail)} of {len(s)}** (every price-cell verdict of these coins is unknown: kept, counted in `missing.csv`): " + ", ".join(fail))
    f = s[s.sym.isin(fail)]
    out.append(
        f"Of them, close / high / low share below 0.99: {int(((f.share_close < .99) | (f.share_high < .99) | (f.share_low < .99)).sum())}; one-sided share above 1 %: {int((f.one_sided_share > .01).sum())} "
        f"(max {f.one_sided_share.max():.4f}, min of the failing {f.one_sided_share.min():.4f}); min close share {s.share_close.min():.6f}."
    )
    out.append("")
    out.append("## Gate (`regime-A`, `regime-B`)")
    for m in "AB":
        d = os.path.join(R, f"regime-{m}")
        out.append("")
        out.append(f"### Month {m}")
        for line in open(os.path.join(d, "wall.txt"), encoding="utf-8"):
            if line.startswith(("gate stage", "coins without", "tick gate", "cells with no threshold")):
                out.append("- " + line.strip())
        out.append("- " + open(os.path.join(d, "e1.txt"), encoding="utf-8").read().strip().splitlines()[0])
        mi = pd.read_csv(os.path.join(d, "missing.csv"))
        mi["kind"] = mi.cell.str.match(r"^k[12]-").map({True: "K cells (K1, K2)", False: "price cells"})
        g = mi.groupby("kind")[["fills", "no_record", "unknown_verdict"]].sum()
        out.append("")
        out.append("missing.csv (cell-part pairs summed; `fills` counts a fill once per cell and part):")
        out.append("")
        out.append("| cells | fills | no gate record | unknown verdict |")
        out.append("|---|---:|---:|---:|")
        for k, r in g.iterrows():
            out.append(f"| {k} | {int(r.fills)} | {int(r.no_record)} | {int(r.unknown_verdict)} ({100 * r.unknown_verdict / max(r.fills, 1):.1f} %) |")
        eb = pd.read_csv(os.path.join(d, "ebar.csv"))
        out.append("")
        out.append(
            f"ebar.csv (check column, no label): refused by the tick reading {int(eb.refused_tick.sum())}, by the completed-minute reading {int(eb.refused_completed_minute.sum())}, "
            f"fills on which they differ {int(eb.differ.sum())} of {int(eb.fills.sum())} (cell-part pairs summed)."
        )
        e5 = pd.read_csv(os.path.join(d, "e5.csv"))
        out.append(
            f"e5.csv (print instant vs decision second): refused at the print {int(e5.refused_print.sum())}, at the decision second {int(e5.refused_decision.sum())}, print-only {int(e5.print_only.sum())}, decision-only {int(e5.decision_only.sum())}."
        )
        ties = os.path.join(d, "ties.csv")
        nt = max(sum(1 for _ in open(ties, encoding="utf-8")) - 1, 0) if os.path.isfile(ties) else 0
        out.append(f"ties.csv: {nt} (cell, coin) pairs with a tie mass >= 5 % or a degenerate threshold.")
    out.append("")
    out.append("## Twins (E8b; `alpha-wickfit twins`, base fill set equal in v6 and v5 for every part, else it stops)")
    for m in "AB":
        j = os.path.join(R, "logs", f"twins-{m}.json")
        if os.path.isfile(j):
            out.append(f"- month {m}: " + open(j, encoding="utf-8").read().strip().splitlines()[0])
    e0 = os.path.join(R, "logs", "e0.txt")
    if os.path.isfile(e0):
        out.append("")
        out.append("## E0 (the unfiltered base walked again equals the stored base)")
        out.append("")
        out.append(open(e0, encoding="utf-8").read().strip().splitlines()[-1])
    open(a.out, "w", encoding="utf-8").write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
