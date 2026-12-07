#!/usr/bin/env python3
"""TK-932 pictures: python3 pics.py <books dir> <out dir>

Fixed rule (PS-1202): the first two events in time of each outcome line (big stop / small minus / win) with book data on both markets.
Each picture: spot (left) and futures (right) book ±60 s around the spot wick moment t_w; colour = $ resting per 5-bp bucket of the
level (bids green below, asks red above); lines = best bid / best ask; dashed = the level (0) and the spot wick low.
"""
import csv
import os
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402


def main(bdir, out):
    os.makedirs(out, exist_ok=True)
    rows = [r for r in csv.DictReader(open(f"{bdir}/books.csv")) if r["status"] == "ok"]
    rows.sort(key=lambda r: int(r["t_w"]))
    pick = []
    for ln in ("stop", "minus", "win"):
        pick += [r for r in rows if r["line"] == ln][:2]
    for r in pick:
        tag = f"{r['kind']}-{r['sym']}-{r['sig_utc'][:10]}"
        z = np.load(f"{bdir}/series/{tag}.npz")
        fig, axs = plt.subplots(1, 2, figsize=(13, 4.6), sharey=True)
        for ax, key, bbo, nm in ((axs[0], "spot", "spot_bbo", f"spot {r['spot']}"), (axs[1], "fut", "fut_bbo", f"futures {r['sym']}")):
            g = z[key].T  # buckets × time
            v = np.nanpercentile(np.abs(g[g != 0]), 98) if (g != 0).any() else 1
            ax.imshow(g, aspect="auto", origin="lower", cmap="RdYlGn", vmin=-v, vmax=v, extent=[z["t"][0] / 1000, z["t"][-1] / 1000, -100, 100])
            b = z[bbo] * 1e4
            ax.plot(z["t"] / 1000, np.where(np.abs(b[:, 0]) < 100, b[:, 0], np.nan), color="navy", lw=1, label="best bid")
            ax.plot(z["t"] / 1000, np.where(np.abs(b[:, 1]) < 100, b[:, 1], np.nan), color="darkred", lw=1, label="best ask")
            ax.axhline(0, color="k", ls="--", lw=0.8)
            if key == "spot":
                ax.axhline(float(z["wick"]) * 1e4, color="purple", ls=":", lw=1, label="spot wick low")
            ax.axvline(0, color="grey", lw=0.6)
            ax.set_title(nm)
            ax.set_xlabel("s from the spot wick (t_w)")
        axs[0].set_ylabel("bp from the level (spot L_s / futures L)")
        axs[0].legend(loc="lower left", fontsize=7)
        fig.suptitle(f"{r['kind']} · {r['sym']} · signal {r['sig_utc']} UTC · {r['line']} {float(r['usd']):+.1f} $ · wall hit {r['wall_hit']} · emptiness {r['empty']}")
        fig.tight_layout()
        fig.savefig(f"{out}/{tag}.png", dpi=90)
        plt.close(fig)
        print(tag)


if __name__ == "__main__":
    main(*sys.argv[1:])
