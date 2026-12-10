#!/usr/bin/env python3
"""TK-973 readout of bkl.py: book and aggressor flow at the level for the limit entry, against 0,1 / 0,5 / 1,5 M$.

  python3 bkla.py <bkl csv> [...]      → markdown table to stdout
Fill of a size-Q order (FIFO behind q_ahead = resting $ at the level at placement): min(1, max(0, flow − q_ahead) / Q).
"""
import sys

import numpy as np
import pandas as pd

QS = [100_000, 500_000, 1_500_000]


def main(paths):
    d = pd.concat([pd.read_csv(p) for p in paths])
    d = d.dropna(subset=["flow_5ms_1s"])
    print("| coin | n | delay | window | resting $ at level at placement (median / p90) | flow into level (median / p25) | "
          + " | ".join(f"{q / 1e6:g} M$: full fill % · mean fill %" for q in QS) + " |")
    print("|---" * (6 + len(QS)) + "|")
    for sym, g in d.groupby("sym"):
        for dl, qcol in ((5, "q_p5"), (50, "q_p50")):
            for wn in (1, 60):
                f = g[f"flow_{dl}ms_{wn}s"].to_numpy(float)
                qa = g[qcol].to_numpy(float)
                net = np.maximum(0.0, f - qa)
                cells = []
                for q in QS:
                    fr = np.minimum(1.0, net / q)
                    cells.append(f"{100 * (fr >= 1).mean():.0f} · {100 * fr.mean():.0f}")
                print(f"| {sym[:-4]} | {len(g)} | {dl} ms | t_f + {wn} s | {np.median(qa) / 1e3:.0f} k / {np.percentile(qa, 90) / 1e3:.0f} k | "
                      f"{np.median(f) / 1e3:.0f} k / {np.percentile(f, 25) / 1e3:.0f} k | " + " | ".join(cells) + " |")
    print()
    print("| coin | resting $ at level just before the through-print (median / p90) | max over 1-s steps (median / p90) | "
          "$ within 5 bps of the level before the through-print (median) | time break → fill (median / p90, ms) |")
    print("|---|---|---|---|---|")
    for sym, g in d.groupby("sym"):
        dt = (g.t_f - g.t_b).to_numpy(float)
        print(f"| {sym[:-4]} | {g.q_pre_fill.median() / 1e3:.0f} k / {g.q_pre_fill.quantile(.9) / 1e3:.0f} k | "
              f"{g.q_max.median() / 1e3:.0f} k / {g.q_max.quantile(.9) / 1e3:.0f} k | {g.near5_pre_fill.median() / 1e3:.0f} k | "
              f"{np.median(dt):.0f} / {np.percentile(dt, 90):.0f} |")


if __name__ == "__main__":
    main(sys.argv[1:])
