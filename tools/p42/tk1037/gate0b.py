#!/usr/bin/env python3
"""TK-1037 Gate 0 (b): the true rt trigger of every rt exit from the engine order log (critic binding item, protocol §10.0 b).

The engine writes an exit order's fill with `aux_ms` = the trigger moment when it differs from the fill moment (src/breakout/tick/pos.rs `if trig != xm { f.aux = trig }`), so
trigger = aux of the rt fill (the fill moment itself when aux = 0). v2 / v3 used `ext` - 4 ms; this script prints how far that was from the true trigger, how many rows have prints in
(trigger, ext - 4 ms] (their sensor windows ran past the decision), and writes rows_Kprime2.csv / rows_K2.csv with D = the true trigger (R and the other columns as `probe.py rows`).

  srv: PYTHONPATH=/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python gate0b.py <retests.csv> <rows dir>   (one process)
"""
import csv
import os
import sys

import numpy as np

import lib as L
import ev_tape as T

NEW, BASE, DELAY = "/data/tk1024/run", "x_e25_cn", 4


def main(src, rows_dir):
    R = list(csv.DictReader(open(src)))
    eng = {(r["sym"], int(r["ent"])): r for r in L.rows(NEW, BASE)}
    S = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
    out, stats = {}, dict(rt=0, no_engine_row=0, no_rt_fill=0, aux0=0, aux_pos=0, after_n=0)
    diffs, gaps = [], []
    for r in R:
        if r["kind"] != "rt":
            continue
        stats["rt"] += 1
        e = eng.get((r["sym"], int(r["ent"])))
        if e is None:
            stats["no_engine_row"] += 1
            continue
        ext = int(r["ext"])
        fills = [o for o in e["orders"] if o[1] == "rt" and o[2] == "fill" and o[3] == ext]
        if not fills:
            stats["no_rt_fill"] += 1
            continue
        aux = fills[-1][7]
        trig = aux if aux else ext
        stats["aux_pos" if aux else "aux0"] += 1
        d_old = ext - DELAY
        diffs.append(d_old - trig)
        n_after = 0
        if d_old > trig:
            t, _p, _v, _b, _okd = S[r["period"]].span(r["sym"], trig + 1, d_old + 1)
            n_after = int(len(t))
        gaps.append(n_after)
        out[(r["sym"], r["ent"])] = (trig, n_after)
    d = np.array(diffs); g = np.array(gaps)
    print("rt exits", stats["rt"], "matched", len(out), {k: v for k, v in stats.items() if k != "rt"})
    print("d_old - trigger, ms: min", int(d.min()), "p10", int(np.quantile(d, .1)), "median", int(np.median(d)), "p90", int(np.quantile(d, .9)), "max", int(d.max()))
    print("rows where the trigger is before ext - 4 ms:", int((d > 0).sum()), "| rows with prints in (trigger, ext - 4 ms]:", int((g > 0).sum()), "| rows with the trigger after ext - 4 ms:", int((d < 0).sum()))
    ret = [r for r in R if r["cls"] in ("held", "failed")]
    sets = {
        "rows_Kprime2.csv": [(r, out[(r["sym"], r["ent"])][0], int(r["ent"])) for r in R if r["kind"] == "rt" and (r["sym"], r["ent"]) in out],
        "rows_K2.csv": [(r, min(int(r["t_in"]), out[(r["sym"], r["ent"])][0]) if r["kind"] == "rt" else int(r["t_in"]), int(r["t_break"])) for r in ret if int(r["t_in"]) < int(r["ext"]) and (r["kind"] != "rt" or (r["sym"], r["ent"]) in out)],
    }
    for name, rows in sets.items():
        rows.sort(key=lambda x: x[1])
        with open(os.path.join(rows_dir, name), "w", newline="") as f:
            w = csv.writer(f); w.writerow(["id", "period", "sym", "D", "R", "t_in", "ext", "kind"])
            for r, dd, ref in rows:
                w.writerow([f'{r["sym"]}_{r["ent"]}', r["period"], r["sym"], dd, ref, r.get("t_in", ""), r["ext"], r["kind"]])
        print(name, len(rows))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
