#!/usr/bin/env python3
"""TK-1125 gap rows 5 / 6: the null columns of the stop-cell table (glue only: the nulls and the verdicts are `alpha-wicknull`, Rust, В-339; this file writes its input files and joins its output tables).
Owner: «4% зачем стоп тестировал» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».

  jobs  <g56 runs.tsv> <out dir>     -> <out>/walks.tsv (the manifest of `--walks`: prefix `ph<P>|<base>|`, the walker output dir, its fills tsv) and <out>/jobs.tsv
                                        the jobs are P5b's (`wick_null_export.export_p5b`): per cell the §1.2 null at the base's fill share (ref `ph<P>|ref`, qcell `ph<P>|<base>|ctrl-live`, episode + fill)
                                        and the money-matched null on the base's own fills (ref `ph<P>|<base>|ctrl-live`, episode)
  table <rust out dir> <out dir>     -> <out>/nulls.csv (per base x phase x cell) and <out>/nulls-k.csv (per cell, k of 8 base-phases)
Run on srv with the research venv (pandas): /data/tk592/venv/bin/python wick_g56_nulls.py ...
"""
import os
import sys

import pandas as pd

UAI = "UAIUSDT"
PH = (0, 250, 500, 750)
BASE_OF_ENGINE = {"r2": "W10s10", "r3": "r0"}   # `wick_p5b_agg.BASES`: tag -> (engine, label)
LABEL = {"W10s10": "W10s10 (W10 / p15 / share 10 / 60 s)", "r0": "R0 gate cell"}


def write_jobs(runs_tsv, out):
    os.makedirs(out, exist_ok=True)
    rows = [ln.split("\t") for ln in open(runs_tsv).read().splitlines() if ln.strip()]
    manifest, jobs = [], []
    for name, _label, ph, fills, outdir in rows:
        eng = name.split("-")[0]
        tag = BASE_OF_ENGINE[eng]
        pre = f"ph{ph}|{tag}|"
        manifest.append("\t".join((pre, outdir, fills)))
        cells = [c for c in open(f"{outdir}/cells.txt").read().splitlines() if c]
        ctrl = f"{pre}ctrl-live"
        for c in cells:
            full = pre + c
            jobs.append((f"{ph}|{tag}", full, f"ph{ph}|ref", UAI, "share", ctrl, "episode,fill"))
            jobs.append((f"{ph}|{tag}", full, ctrl, UAI, "money", "-", "episode"))
    open(f"{out}/walks.tsv", "w").write("\n".join(manifest) + "\n")
    with open(f"{out}/jobs.tsv", "w") as f:
        f.write("phase\tcell\tref\texcl\tqkind\tqcell\tmodes\n")
        for j in jobs:
            f.write("\t".join(str(x) for x in j) + "\n")
    print(f"walks {len(manifest)}, jobs {len(jobs)}")


def table(rust, out):
    os.makedirs(out, exist_ok=True)
    nl = pd.read_csv(f"{rust}/null.tsv", sep="\t")
    vd = pd.read_csv(f"{rust}/verdict.tsv", sep="\t")
    for d in (nl, vd):
        d[["phase_ms", "base"]] = d.phase.str.split("|", expand=True)
        d["phase_ms"] = d.phase_ms.astype(int)
        d["cell_name"] = d.cell.str.split("|", n=2).str[2]
    key = ["phase_ms", "base", "cell_name"]
    sel = {}
    for col, kind, mode in (("money", "money", "episode"), ("share_ep", "share", "episode"), ("share_fill", "share", "fill")):
        n = nl[(nl.qkind == kind) & (nl["mode"] == mode)]
        v = vd[(vd.qkind == kind) & (vd["mode"] == mode)].set_index(key)
        dd = n[n.stat == "largest dd % ex-UAI"].set_index(key)
        da = n[n.stat == "largest dd %"].set_index(key)
        t = pd.DataFrame({f"{col}_q": dd.q, f"{col}_dd_exuai_p5": dd.p5, f"{col}_dd_exuai_p50": dd.p50, f"{col}_dd_all_p5": da.p5,
                          f"{col}_beats_dd": v.low_dd.astype(int), f"{col}_lower": v.lower.astype(int), f"{col}_low_i": v.low_i.astype(int), f"{col}_low_ii": v.low_ii.astype(int)})
        if col == "money":
            t.insert(0, "dd_exuai_obs", dd.obs)
            t.insert(1, "dd_all_obs", da.obs)
            t["money_exuai_usd_obs"] = n[n.stat == "ex-UAI money $"].set_index(key).obs
            t["money_null_exuai_p5"] = n[n.stat == "ex-UAI money $"].set_index(key).p5
            t["money_null_exuai_p95"] = n[n.stat == "ex-UAI money $"].set_index(key).p95
        sel[col] = t
    order = {c: i for i, c in enumerate(dict.fromkeys(vd.cell_name))}   # the walker's cell order
    T = pd.concat(sel.values(), axis=1).reset_index()
    T["o"] = T.cell_name.map(order)
    T = T.sort_values(["base", "o", "phase_ms"]).drop(columns="o").rename(columns={"cell_name": "cell"})
    T.to_csv(f"{out}/nulls.csv", index=False, float_format="%.6g")
    flags = [c for c in T.columns if c.endswith(("_beats_dd", "_lower", "_low_i", "_low_ii"))]
    K = T.groupby("cell", sort=False)[flags].sum().astype(int)   # a cell over its 8 base-phases (2 bases x 4 phases)
    K.insert(0, "n_base_phases", T.groupby("cell", sort=False).size())
    K.reset_index().to_csv(f"{out}/nulls-k.csv", index=False)
    print(f"nulls.csv {len(T)} rows, nulls-k.csv {len(K)} cells")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "jobs":
        write_jobs(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 4 and sys.argv[1] == "table":
        table(sys.argv[2], sys.argv[3])
    else:
        sys.exit(__doc__)
