#!/usr/bin/env python3
"""TK-1125 levers, exit family by the EXPECTED class of the window (the class its coin's earlier bursts expect: A >= 80 % back within 1 s / B break / C other): (1) the base fills of the main selector by the time from the fill to the exit
and by vessel; (2) per exit rule, the same-fill changes (tails cut, wins lost) by expected class. Counts and sums only, no averages.
usage: python exit_by_class.py <rep dir> <shard dirs joined by commas> <attrs.npz> <out md>"""
import glob
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import levers_agg as la

CL = {0.0: "A", 1.0: "B", 2.0: "C"}


def main(rep, shard_dirs, attrs, out):
    syms = [str(x) for x in np.load(attrs, allow_pickle=True)["syms"]]
    rows = []
    for f in sorted(glob.glob(f"{shard_dirs.split(',')[0]}/shard*.npz")):
        W = np.load(f, allow_pickle=True)["W"][:, :20]
        rows.append(pd.DataFrame(W, columns=list(lv.WCOLS[:20])))
    W = pd.concat(rows)
    W = W[W["fam"] == 1]
    pred = {(syms[int(c)], round(float(d))): CL.get(float(p), "unknown") for c, d, p in zip(W["coin"], W["D"], W["pred"])}
    fl = pd.read_csv(f"{rep}/casebook-fills.csv")
    fl["cls"] = [pred.get((c, round(float(d))), "unknown") for c, d in zip(fl["coin"], fl["window_ms"])]
    d = (fl["t_out_ms"] - fl["t_in_ms"]) / 1000.0
    ves = np.where(fl["usd"] > 0, "win", np.where(fl["usd"] >= la.TAIL_USD, "small minus", "tail"))
    bi = np.full(len(fl), len(la.BUCKETS) - 1)
    for k, (lo, hi) in enumerate(la.BUCKETS):
        bi = np.where((d > lo) & (d <= hi) if k else (d <= hi), k, bi)
    md = ["# Exit family by the expected class of the window (main selector, base = 600-s time-out)\n",
          "Expected class = what the coin's earlier bursts expect (A: >= 80 % back within 1 s; B: a break; C: other; unknown: fewer than 3 earlier). Sums and counts only.\n",
          "\n## Base fills by the time from the fill to the exit, by expected class and vessel (n / $)\n"]
    for cl in ("A", "B", "C", "unknown"):
        m = fl["cls"] == cl
        t = []
        for k, nm in enumerate(la.BUCKET_NAMES):
            r = dict(fill_to_exit=nm)
            for v in ("win", "small minus", "tail"):
                mm = m.to_numpy() & (bi == k) & (ves == v)
                r[v] = f"{int(mm.sum())} / {fl.loc[mm, 'usd'].sum():+,.0f}"
            t.append(r)
        md.append(f"\n### expected class {cl}: {int(m.sum())} fills, {fl.loc[m, 'usd'].sum():+,.0f} $; wins {int((m & (fl['usd'] > 0)).sum())}, tails {int((m & (fl['usd'] < la.TAIL_USD)).sum())}\n")
        md.append(la.ag.md(pd.DataFrame(t), 0))
    md.append("\n## Per exit rule: the same fills changed, by expected class (tails cut = base tail that is not a tail under the rule; wins lost = base win that nets <= 0 under the rule; n / $ change)\n")
    for f in sorted(glob.glob(f"{rep}/exit-family/*-fills-changed.csv")):
        c = pd.read_csv(f)
        name = os.path.basename(f)[3:].split("-fills-changed")[0].replace("_", " ")
        both = c[c["same_fill"] == "yes"]
        t = []
        for cl in ("A", "B", "C", "?"):
            x = both[both["expected_class"] == cl]
            cut = x[(x["base_vessel"] == "tail") & (x["rule_vessel"] != "tail")]
            sm = x[(x["base_vessel"] == "tail") & (x["rule_vessel"] == "tail") & (x["delta_usd"] > 0.005)]
            lost = x[(x["base_vessel"] == "win") & (x["rule_usd"] <= 0)]
            short = x[(x["base_vessel"] == "win") & (x["rule_usd"] > 0) & (x["delta_usd"] < -0.005)]
            t.append(dict(expected_class=cl, tails_cut=f"{len(cut)} / {cut['delta_usd'].sum():+,.0f}", tails_smaller=f"{len(sm)} / {sm['delta_usd'].sum():+,.0f}", wins_lost=f"{len(lost)} / {lost['delta_usd'].sum():+,.0f}", wins_cut_short=f"{len(short)} / {short['delta_usd'].sum():+,.0f}",
                          all_changed_same_fills=f"{len(x)} / {x['delta_usd'].sum():+,.0f}"))
        md.append(f"\n### {name}\n")
        md.append(la.ag.md(pd.DataFrame(t), 0))
    open(out, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("done", out)


if __name__ == "__main__":
    main(*sys.argv[1:5])
