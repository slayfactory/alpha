# Glue: TK-1125 H-535 step 2: the picture of the median paths of `spot-path.tsv`. usage: python picture.py <spot-path.tsv> <out.png>. Computes nothing: each line is the table's median less its own
# value 10 s before the blow, so that both lines start at zero.
import csv, sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

rows = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
fig, axes = plt.subplots(1, 3, figsize=(15, 4.6), sharey=True, constrained_layout=True)
for ax, (order, title) in zip(axes, (("all", "every order"), ("filled", "order filled"), ("not_filled", "order not filled"))):
    part = [r for r in rows if r["side"] == "both" and r["order"] == order]
    x = [int(r["ms"]) / 1000 for r in part]
    for key, label, colour in (("futures", "futures (last print)", "#2a78d6"), ("index", "index (spot), as known", "#eb6834")):
        first = float(part[0][key])
        y = [float(r[key]) - first for r in part]
        ax.plot(x, y, color=colour, linewidth=2, label=label)
        ax.annotate("%.2f" % y[-1], (x[-1], y[-1]), xytext=(4, 0), textcoords="offset points", va="center", fontsize=9, color="#333333")
    ax.axvline(0, color="#999999", linewidth=0.8)
    ax.set_title("%s (%d orders, four grids)" % (title, int(part[0]["blows"])), fontsize=10)
    ax.set_xlabel("seconds from the 5 % signal")
    ax.grid(True, color="#e5e5e5", linewidth=0.6)
    for side in ("top", "right"):
        ax.spines[side].set_visible(False)
axes[0].set_ylabel("median, share of the blow's way (from 10 s before)")
axes[0].legend(frameon=False, fontsize=9, loc="upper left")
fig.suptitle("A blow of 5 % in 1 s: the futures and the index, medians by the moment (H-535)", fontsize=11)
fig.savefig(sys.argv[2], dpi=110)
