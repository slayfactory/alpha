# Glue: TK-1125 H-528, the two charts of amendment 3 from `book hold` rows ($1 = the note's dir): $ against the pause from the start of
# the zone (zone-rows.tsv + zone2-rows.tsv) and against the time the peak has stood (zone2-rows.tsv), fine step, both sides, the band
# (3-day blocks) around each point, the live rule as a flat line. Draws what the tables say, computes nothing.
import csv
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

d = sys.argv[1]


def read(name):
    with open(f"{d}/{name}-rows.tsv", encoding="utf-8") as f:
        return [r for r in csv.DictReader(f, delimiter="\t") if r["set"] == "fine" and r["side"] == "all"]


def series(rows, kind):
    got = sorted((int(r["d_ms"]), float(r["usd"]), float(r["usd_lo"]), float(r["usd_hi"])) for r in rows if r["kind"] == kind)
    return [list(x) for x in zip(*got)]


def draw(file, title, xlabel, lines, live):
    fig, ax = plt.subplots(figsize=(10, 5.5), dpi=130)
    ax.axhspan(float(live["usd_lo"]), float(live["usd_hi"]), color="0.9", lw=0)
    ax.axhline(float(live["usd"]), color="0.25", lw=1.5, ls="--", label="live rule (bounce 2 %), with its band")
    ax.axhline(0, color="black", lw=0.8)
    for (x, y, lo, hi), label, color, marker in lines:
        ax.fill_between(x, lo, hi, color=color, alpha=0.15, lw=0)
        ax.plot(x, y, color=color, marker=marker, ms=4, lw=1.5, label=label)
    ax.set_xscale("symlog", linthresh=2, linscale=0.4)
    ticks = [0, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000]
    top = max(max(line[0][0]) for line in lines)
    ax.set_xticks([t for t in ticks if t <= top], [str(t) for t in ticks if t <= top])
    ax.set_xlim(left=0)
    ax.set_xlabel(xlabel)
    ax.set_ylabel("\\$ on a 500 \\$ deposit")
    ax.set_title(title, fontsize=10)
    ax.grid(alpha=0.3)
    ax.legend(fontsize=8)
    fig.tight_layout()
    fig.savefig(f"{d}/{file}")


two, three = read("zone"), read("zone2")
live = next(r for r in three if r["kind"] == "live")
ten, dense = series(two, "zone"), series(three, "zone")
both = [list(x) for x in zip(*sorted(zip(*[a + b for a, b in zip(ten, dense)])))]
draw(
    "zone-pause-d.png",
    "Pause from the START of the zone, one limit at its peak (fine step, seen days; 42 tries in all)",
    "d, ms (rows of amendments 2 and 3)",
    [(both, "pause d, life by MACD", "#2a78d6", "o")],
    live,
)
draw(
    "zone-peak-n.png",
    "Pause counted from the PEAK: it has stood N ms, one limit at it (fine step, seen days; 42 tries in all)",
    "N, ms",
    [
        (series(three, "peak"), "off the peak by 0.1 %", "#2a78d6", "o"),
        (series(three, "peak1"), "off the peak by 1 %", "#eb6834", "s"),
    ],
    live,
)
