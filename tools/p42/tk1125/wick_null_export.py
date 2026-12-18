#!/usr/bin/env python3
"""TK-1125: the flat inputs of the Rust nulls (`alpha-wicknull`, `src/wicknull/`), written from the STORED run files of P5b / P7b / P9 (glue only: the computation is Rust, В-339).
Owner: «я не писал переделываем в раст. я писал всё в раст».

  p5b <run dir: run-r2-ph<P>.npz, run-r3-ph<P>.npz> <wick-only dir> <capitals.csv> <out dir>      -> <out>/nullin/ + <out>/jobs.tsv     (cells `ph<P>|<base>|<stack cell>`, the ungated reference `ph<P>|ref`)
  p7b <p7b dir> <p1 dir> <wick-only dir> <out dir> [<stored agg dir>]                              -> the same; the jobs are the (phase, cell, ref, excl) of the stored `null-phase-cell.csv` (or every cell x {L1, L0} x {UAI, worst})
  p9  <p9 dir> <p7b dir> <r6 dir> <wick-only dir> <out dir> [<stored agg dir>]                    -> the same for P9's selector cells

Files of `nullin/` (the formats are in `src/wicknull/io.rs`): fills.f64 (LE f64, 11 columns: cell, coin, t_in, t_out, net_bps, mfe_bps, mae_bps, sd, how, D, cut), m.f64 (7 columns, the walker's), cells.txt, coins.tsv.
Run on srv with the research venv, PYTHONPATH = a copy of tools/p42/tk1125:   /data/tk592/venv/bin/python wick_null_export.py p5b <run dir> <root> <caps.csv> <out>
The floats are written as binary doubles, so the Rust side reads the exact values of the stored arrays; the loaders are the aggregators' own (`wick_p5b_agg.load_cells`, `wick_p7_agg.load`, `wick_p9_agg.load_p9`)."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
UAI = "UAIUSDT"
PH = (0, 250, 500, 750)
FILL_COLS = ("t_in", "t_out", "net", "mfe", "mae", "sd", "how", "D", "cut")


def write_nullin(out, cells, mtm, cap, cap_src):
    """cells: {name: DataFrame(sym, t_in, t_out, net, mfe, mae, sd [, how, D, cut])} in the stored order; mtm: {name: {sym: (dd_mtm_usd, dd_real_usd[, float_min_usd])}}; cap, cap_src: {sym: ...}."""
    os.makedirs(out, exist_ok=True)
    syms = sorted(set(cap) | {s for d in cells.values() for s in d.sym.unique()})
    sid = {s: i for i, s in enumerate(syms)}
    missing = [s for s in syms if s not in cap]
    assert not missing, f"no capital for {missing}"
    names = list(cells)
    blocks = []
    for ci, nm in enumerate(names):
        d = cells[nm]
        a = np.full((len(d), 11), np.nan)
        a[:, 0] = ci
        a[:, 1] = d.sym.map(sid).to_numpy()
        for j, c in enumerate(FILL_COLS):
            if c in d.columns:
                a[:, 2 + j] = d[c].to_numpy(float)
        blocks.append(a)
    np.concatenate(blocks).astype("<f8").tofile(f"{out}/fills.f64")
    mrows, skipped = [], 0
    for ci, nm in enumerate(names):
        for s, v in mtm.get(nm, {}).items():
            if s not in sid:   # a coin with a stored mark-to-market row and no fill in any cell of the run: it enters no metric
                skipped += 1
                continue
            mrows.append([ci, sid[s], v[0], v[1], v[2] if len(v) > 2 else np.nan, 0.0, 0.0])
    print(f"m.f64: {len(mrows)} rows, {skipped} rows of coins without fills left out")
    np.array(mrows, dtype="<f8").reshape(-1, 7).tofile(f"{out}/m.f64")
    with open(f"{out}/cells.txt", "w") as f:
        f.write("\n".join(names) + "\n")
    with open(f"{out}/coins.tsv", "w") as f:
        f.write("coin\tsym\tcapital\tcap_src\n")
        for s in syms:
            f.write(f"{sid[s]}\t{s}\t{float(cap[s])!r}\t{cap_src.get(s, '')}\n")


def write_jobs(path, jobs):
    with open(path, "w") as f:
        f.write("phase\tcell\tref\texcl\tqkind\tqcell\tmodes\n")
        for j in jobs:
            f.write("\t".join(str(x) for x in j) + "\n")


def export_p5b(rund, root, capcsv, out):
    import wick_p5b_agg as p5b
    capdf = pd.read_csv(capcsv).set_index("coin")
    cap, cap_src = capdf.capital.to_dict(), capdf.cap_src.to_dict()
    p4f = pd.read_csv(f"{root}/p1-phases-r2/fills-by-phase-cell.csv.gz")
    cells, mtm, jobs = {}, {}, []
    for ph in PH:
        refd = p4f[(p4f.phase_ms == ph) & (p4f.cell == "ref")][["sym", "t_in", "t_out", "net", "mfe", "mae", "sd"]].reset_index(drop=True)
        cells[f"ph{ph}|ref"] = refd
        for tag, (eng, _) in p5b.BASES.items():
            f = f"{rund}/run-{eng}-ph{ph}.npz"
            if not os.path.exists(f):
                continue
            cs, ms = p5b.load_cells(f, ph)
            ctrl = f"ph{ph}|{tag}|ctrl-live"
            for nm, d in cs.items():
                full = f"ph{ph}|{tag}|{nm}"
                cells[full] = d
                mtm[full] = ms[nm]
                # the §1.2 null at the BASE's fill share (qcell = ctrl-live) and the money-matched null on the base's own fills
                jobs.append((f"{ph}|{tag}", full, f"ph{ph}|ref", UAI, "share", ctrl, "episode,fill"))
                jobs.append((f"{ph}|{tag}", full, ctrl, UAI, "money", "-", "episode"))
    write_nullin(f"{out}/nullin", cells, mtm, cap, cap_src)
    write_jobs(f"{out}/jobs.tsv", jobs)
    print("p5b: cells", len(cells), "jobs", len(jobs))


def export_p7b(p7d, p1d, root, out, stored=None):
    import wick_p7_agg as P7
    import wick_p7b_agg as P7B
    P7.P7D, P7.P1D, P7.ROOT = p7d, p1d, root
    runs, mtm, cfgs = P7.load()
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    cap, cap_src = P7B.capital(runs, base)
    cells = {f"ph{ph}|{k}": d for (ph, k), d in runs.items()}
    mt = {f"ph{ph}|{k}": v for (ph, k), v in mtm.items()}
    write_nullin(f"{out}/nullin", cells, mt, cap, cap_src)
    write_jobs(f"{out}/jobs.tsv", jobs_from_stored(stored, runs.keys(), (P7.L1, P7.L0), cfgs, (P7.L0, P7.L1)))


def jobs_from_stored(stored, keys, refs, cfgs, controls):
    """The jobs of P7b / P9: every (phase, cell, ref) of the stored null table with its excluded coins (the symbols, and `@worst` besides, both against the same stored rows); no stored table: every cell x ref x {UAI, @worst}."""
    jobs = []
    if stored and os.path.exists(f"{stored}/null-phase-cell.csv"):
        nl = pd.read_csv(f"{stored}/null-phase-cell.csv", usecols=["phase_ms", "cell", "ref", "excl"]).drop_duplicates()
        for ph, cell, ref, excl in nl.itertuples(index=False):
            jobs.append((ph, f"ph{ph}|{cell}", f"ph{ph}|{ref}", UAI if excl == "-" else excl, "share-guard", "-", "episode,fill"))
        seen = {(j[1], j[2]) for j in jobs}
        for ph, cell, ref in {(a, b, c) for a, b, c, _ in nl.itertuples(index=False)}:
            jobs.append((ph, f"ph{ph}|{cell}", f"ph{ph}|{ref}", "@worst", "share-guard", "-", "episode,fill"))
        return jobs
    for ph, key in sorted(keys):
        if key in controls:
            continue
        for ref in refs:
            for excl in (UAI, "@worst"):
                jobs.append((ph, f"ph{ph}|{key}", f"ph{ph}|{ref}", excl, "share-guard", "-", "episode,fill"))
    return jobs


def export_p9(p9d, p7bd, r6d, root, out, stored=None):
    import wick_p7_agg as P7
    import wick_p7b_agg as P7B
    import wick_p9_agg as P9
    P9.P9D, P9.P7BD, P9.R6D, P9.ROOT = p9d, p7bd, r6d, root
    runs9, mtm9, present, _wins, _files = P9.load_p9()
    runs7, mtm7 = P9.load_p7b()
    runs, mtm = {**runs7, **runs9}, {**mtm7, **mtm9}
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    cap, cap_src = P7B.capital(runs, base)
    cells = {f"ph{ph}|{k}": d for (ph, k), d in runs.items()}
    mt = {f"ph{ph}|{k}": v for (ph, k), v in mtm.items()}
    write_nullin(f"{out}/nullin", cells, mt, cap, cap_src)
    write_jobs(f"{out}/jobs.tsv", jobs_from_stored(stored, runs.keys(), (P7.L1, P7.L0), None, (P7.L0, P7.L1)))


if __name__ == "__main__":
    cmd, a = sys.argv[1], sys.argv[2:]
    if cmd == "p5b":
        export_p5b(*a[:4])
    elif cmd == "p7b":
        export_p7b(a[0], a[1], a[2], a[3], a[4] if len(a) > 4 else None)
    elif cmd == "p9":
        export_p9(a[0], a[1], a[2], a[3], a[4], a[5] if len(a) > 5 else None)
    else:
        sys.exit(__doc__)
