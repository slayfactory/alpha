#!/usr/bin/env python3
"""TK-1125: the flat context of the Rust entry engines (`alpha-wickentry`, `src/wickentry/`), written from the same fit files the Python run (`wick_p5.py`) reads. Glue only: nothing is computed here that the engines compute.
Owner: «я не писал переделываем в раст. я писал всё в раст».

  ctx <attrs.npz> <events.npz> <watch.npz> <dir with frozen.npz, skipped.npz> <out dir>   -> out dir: windows.tsv, tk.tsv, rank.tsv, natr/<SYM>.f32
  (env ONLY = comma list of symbols to keep)

The fit inputs of a coin arrive as arrays (the `wickfit` module will write the same files): windows (D, wend, src, the coin's own floor `dfl` in sigma at the window start, `nan` = status 4: fewer than MINKNOWN earlier known wicks or no ladder),
the known wick times `tk`, the hour rank row, the NATR per minute. Run on srv with the research venv, PYTHONPATH = a copy of tools/p42/tk1125:
  PYTHONPATH=<code> /data/tk592/venv/bin/python wick_entry_export.py ctx <attrs> <events> <watch> /data/tk1125/wick-k1 <out>"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_burst as wb
from coin_fit import AI, MINKNOWN, known_mask, ladder_of

# the month: the base month 14.10 - 13.11.2026 by default; R7's second month 14.09 - 13.10.2026 = R7_MS0=1789344000000 R7_MS1=1791936000000 (`kb/task/TK-1125/r7-month-choice.md`)
MS0 = int(os.environ.get("R7_MS0", 1_791_936_000_000))       # 2026-10-14 00:00 UTC (wick_r2.MS0 = wick_r3.MS0)
MS1 = int(os.environ.get("R7_MS1", 1_794_614_400_000))       # 2026-11-14 00:00 UTC


def f(x):
    return repr(float(x))


def export_ctx(attrs, events, watch, srcd, out):
    import setups
    M, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    fz = np.load(f"{srcd}/frozen.npz")["Wf"]
    sk = np.load(f"{srcd}/skipped.npz")
    skw, why = sk["Wf"], sk["why"].astype(int)
    U = np.concatenate([np.column_stack([fz[:, 1], fz[:, 2], fz[:, 3], fz[:, 4], np.zeros(len(fz))]),
                        np.column_stack([skw[:, 1], skw[:, 2], skw[:, 3], skw[:, 4], 1 + why])])
    assert len(np.unique(U[:, [0, 1]], axis=0)) == len(U), "a window is in both sets"
    U = U[(U[:, 2] > MS0) & (U[:, 1] < MS1)]
    only = set(os.environ.get("ONLY", "").split(",")) - {""}
    os.makedirs(f"{out}/natr", exist_ok=True)
    wl, tl, rl = ["coin\tsym\tD\twend\tsrc\tdfl"], [], []
    nwin = 0
    for c in np.unique(U[:, 0]).astype(int):
        sym = str(asyms[c])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == c]
        t_last, depth = A[:, AI["t_last"]], A[:, AI["depth_sig"]]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        tk = np.sort(((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), kind="stable")
        w = U[U[:, 0] == c]
        w = w[np.argsort(w[:, 1])]
        for D, wend, src in w[:, [1, 2, 4]]:
            kn = known_mask(t_last, D)
            nk = int(kn.sum())
            ladder = ladder_of(depth[kn]) if nk >= 2 else None
            dfl = float("nan") if (ladder is None or nk < MINKNOWN) else float(wb.coin_floor(depth[kn]))
            assert D == int(D) and wend == int(wend)
            wl.append(f"{c}\t{sym}\t{int(D)}\t{int(wend)}\t{int(src)}\t{f(dfl)}")
            nwin += 1
        tl.append(sym + "\t" + ",".join(str(int(x)) for x in tk))
        rk = rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16)
        rl.append(sym + "\t" + ",".join(str(int(x)) for x in rk))
        nb = setups.coin_bars(sym)
        if nb is not None:
            np.asarray(nb[0], dtype="<f4").tofile(f"{out}/natr/{sym}.f32")
    open(f"{out}/windows.tsv", "w", encoding="utf-8", newline="\n").write("\n".join(wl) + "\n")
    open(f"{out}/tk.tsv", "w", encoding="utf-8", newline="\n").write("\n".join(tl) + "\n")
    open(f"{out}/rank.tsv", "w", encoding="utf-8", newline="\n").write("\n".join(rl) + "\n")
    print(f"ctx {out}: {len(tl)} coins, {nwin} windows")


if __name__ == "__main__":
    if sys.argv[1] == "ctx":
        export_ctx(*sys.argv[2:7])
    else:
        raise SystemExit(f"unknown command {sys.argv[1]}")
