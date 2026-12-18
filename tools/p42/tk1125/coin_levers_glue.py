#!/usr/bin/env python3
"""TK-1125 coin levers (PS-1420), srv glue. Writes the input files of the walker and prints the control checks of
`alpha-wick walk --coin-cells`; it computes nothing a trading conclusion rests on (the walker and `blocknull` are Rust, В-339).

  coin_levers_glue.py cells  <cells-g56.tsv> <out dir>           writes cells-coin.tsv, coin-cells.tsv, coin-cells-off.tsv
  coin_levers_glue.py runs   <g56 dir> <walk root> <out runs.tsv> the 8 parts: label, fills, cache, walk dir
  coin_levers_glue.py ctl    <walk dir> [<walk dir> ...]          S+never == S, 0 pauses / bars / refusals, no blocks; S+A2-1M refuses 0
  coin_levers_glue.py count  <walk dir> [<walk dir> ...]          the pre-count of the floors (F7): fills refused by Q1 / Q2 (a count, no money)
  coin_levers_glue.py rank   <watch dir> <stored watch.npz>       rank.i16 of the Rust table against the stored rank on the common coins
"""
import json
import sys
from pathlib import Path

S = "stk-rgk0.25-offw"
# name -> (lost_n, day_r, pause_h, bar_r, r_pct, floor_q24, floor_natf)
CTRL = {
    "S+off": (0, 0, 0, 0, 0, 0, 0),
    "S+never": (1000, 0, 1, 0, 0, 0, 0),
    "S+A2-1M": (0, 0, 0, 0, 0, 1e6, 0),
}
LEVER = {}
for i, (n, h) in enumerate([(2, 4), (2, 24), (3, 4), (3, 24)], 1):
    LEVER[f"L{i}"] = (n, 0, h, 0, 0, 0, 0)
for i, (k, h) in enumerate([(2, 4), (2, 24), (4, 4), (4, 24)], 1):
    LEVER[f"D{i}"] = (0, k, h, 0, 1, 0, 0)
for i, x in enumerate([3, 6], 1):
    LEVER[f"B{i}"] = (0, 0, 0, x, 1, 0, 0)
for i, q in enumerate([3e6, 1e7], 1):
    LEVER[f"Q{i}"] = (0, 0, 0, 0, 0, q, 0)
# V1 (prior NATR floor) is not run: it needs the month B fills (PS-1420 F4); charged 0.05 through `blocknull --unrun 1`.
PARTS = ["r3-ph0", "r2-ph0", "r3-ph250", "r2-ph250", "r3-ph500", "r2-ph500", "r3-ph750", "r2-ph750"]


def fmt(v):
    return repr(float(v)) if v != int(v) or abs(v) >= 1e6 else str(int(v))


def cmd_cells(src, out):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    lines = Path(src).read_text().splitlines()
    srow = next(ln for ln in lines if ln.split("\t")[0] == S)
    rest = srow.split("\t")[1:]
    names = [S] + list(CTRL) + list(LEVER)
    body = ["# TK-1125 coin levers: the S row of cells-g56.tsv under each cell name"]
    body += ["\t".join([n] + rest) for n in names]
    (out / "cells-coin.tsv").write_text("\n".join(body) + "\n")
    hdr = "# name lost_n day_r pause_h bar_r r_pct floor_q24 floor_natf"
    pol = {**CTRL, **LEVER}
    (out / "coin-cells.tsv").write_text(
        "\n".join([hdr] + ["\t".join([n] + [fmt(v) for v in p]) for n, p in pol.items()]) + "\n")
    # equality control S+off: the whole G56 cells file walked with one all-zero line (F9)
    (out / "coin-cells-off.tsv").write_text(hdr + "\n" + "\t".join([S] + ["0"] * 7) + "\n")
    print(json.dumps({"cells": names, "n_cells": len(names), "unrun": ["V1"]}))


def cmd_runs(g56, root, out):
    rows = []
    for tag in PARTS:
        base = tag.split("-")[0]
        ph = tag.split("ph")[1]
        bn = "r0" if base == "r3" else "W10s10"
        W = "/data/tk1125/wickwalk"
        rows.append("\t".join([f"{bn}-ph{ph}", f"{W}/in/fills-{tag}.tsv", f"{W}/cache/{tag}.bin", f"{root}/coin-{tag}"]))
    Path(out).write_text("\n".join(rows) + "\n")
    print(len(rows), "parts ->", out)


def mat(path, ncols):
    import numpy as np
    p = Path(path)
    if not p.exists() or p.stat().st_size == 0:
        return np.zeros((0, ncols))
    return np.fromfile(p, dtype="<f64").reshape(-1, ncols)


def cells_of(d):
    return Path(d, "cells.txt").read_text().split("\n")


def cmd_ctl(dirs):
    import numpy as np
    out = []
    for d in dirs:
        names = [x for x in cells_of(d) if x]
        ix = {n: i for i, n in enumerate(names)}
        rows, m, g, b = mat(f"{d}/rows.f64", 13), mat(f"{d}/m.f64", 7), mat(f"{d}/gate.f64", 12), mat(f"{d}/blocks.f64", 5)
        sel = lambda a, n: a[a[:, 0] == ix[n]]
        rs, rn = sel(rows, S), sel(rows, "S+never")
        ms, mn = sel(m, S), sel(m, "S+never")
        gn, ga = sel(g, "S+never"), sel(g, "S+A2-1M")
        out.append({
            "part": Path(d).name,
            "never_rows_equal": bool(rs[:, 1:].tobytes() == rn[:, 1:].tobytes()),
            "never_m_equal": bool(ms[:, 1:].tobytes() == mn[:, 1:].tobytes()),
            "never_rows": int(len(rn)), "S_rows": int(len(rs)),
            "never_pauses": int(gn[:, 6].sum()), "never_barred": int((gn[:, 7] != 0).sum()),
            "never_refusals": int(gn[:, 2:6].sum()), "never_blocks": int((b[:, 0] == ix["S+never"]).sum()),
            "a2_1m_refused": int(ga[:, 4].sum()),
            "a2_1m_rows_equal": bool(rs[:, 1:].tobytes() == sel(rows, "S+A2-1M")[:, 1:].tobytes()),
        })
    for o in out:
        print(json.dumps(o))
    ok = all(o["never_rows_equal"] and o["never_m_equal"] and o["never_pauses"] == 0 and o["never_barred"] == 0
             and o["never_refusals"] == 0 and o["never_blocks"] == 0 and o["a2_1m_refused"] == 0 for o in out)
    print("CTL", "PASS" if ok else "FAIL")
    return 0 if ok else 1


def input_fills(path):
    n = 0
    with open(path) as f:
        for i, _ in enumerate(f):
            n = i
    return max(n - 1, 0)  # the meta line and the column line


def cmd_count(dirs):
    tot = {"Q1": 0, "Q2": 0, "S_rows": 0, "input": 0}
    for d in dirs:
        names = [x for x in cells_of(d) if x]
        ix = {n: i for i, n in enumerate(names)}
        rows, g = mat(f"{d}/rows.f64", 13), mat(f"{d}/gate.f64", 12)
        rs = rows[rows[:, 0] == ix[S]]
        rec = {"part": Path(d).name, "S_rows": int(len(rs))}
        for q in ("Q1", "Q2"):
            gq = g[g[:, 0] == ix[q]]
            rec[q + "_fills_refused"] = int(gq[:, 4].sum())
            rec[q + "_coins_refusing"] = int((gq[:, 4] > 0).sum())
            coins_s = {int(c) for c in rs[:, 1]}
            rq = rows[rows[:, 0] == ix[q]]
            rec[q + "_coins_all_refused"] = int(len(coins_s - {int(c) for c in rq[:, 1]}))
            tot[q] += rec[q + "_fills_refused"]
        tot["S_rows"] += rec["S_rows"]
        print(json.dumps(rec))
    print(json.dumps({"total": tot, "Q1_share_of_S_rows": tot["Q1"] / max(tot["S_rows"], 1),
                      "Q2_share_of_S_rows": tot["Q2"] / max(tot["S_rows"], 1)}))
    return 0


def cmd_rank(watch, npz):
    import numpy as np
    syms = Path(watch, "syms.txt").read_text().split()
    nh = Path(watch, "rank.i16").stat().st_size // 2 // len(syms)
    rk = np.fromfile(Path(watch, "rank.i16"), dtype="<i2").reshape(nh, len(syms))
    z = np.load(npz, allow_pickle=True)
    keys = list(z.keys())
    zs = [str(s) for s in z["syms"]] if "syms" in z else None
    zr = z["rank"] if "rank" in z else None
    common = [s for s in syms if zs and s in zs]
    res = {"rust_hours": int(nh), "rust_coins": len(syms), "npz_keys": keys, "common_coins": len(common)}
    if zr is not None and common:
        zr = np.asarray(zr)
        hz = min(nh, zr.shape[0])
        eq = [bool(np.array_equal(rk[:hz, syms.index(s)], zr[:hz, zs.index(s)])) for s in common]
        res.update({"hours_compared": int(hz), "coins_equal": int(sum(eq)), "all_equal": all(eq)})
    print(json.dumps(res))
    return 0


def main(a):
    c = a[1]
    if c == "cells":
        return cmd_cells(a[2], a[3])
    if c == "runs":
        return cmd_runs(a[2], a[3], a[4])
    if c == "ctl":
        return cmd_ctl(a[2:])
    if c == "count":
        return cmd_count(a[2:])
    if c == "rank":
        return cmd_rank(a[2], a[3])
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv) or 0)
