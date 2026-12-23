# Glue: TK-1125 H-533, draws one PNG from the 1-s bars of `explosion dump` and the levels of one row of lots.tsv (typed below); no number rests on it.
import sys
from datetime import datetime, timedelta, timezone

import matplotlib
matplotlib.use("Agg")
import matplotlib.dates as md
import matplotlib.pyplot as plt

TZ = timezone(timedelta(hours=4))
at = lambda ms: datetime.fromtimestamp(ms / 1000, TZ)
rows = [line.split("\t") for line in open(sys.argv[1]).read().split("\n")[1:] if line]
t = [at(int(r[0])) for r in rows]
fig, ax = plt.subplots(figsize=(12, 6), dpi=130)
ax.fill_between(t, [float(r[3]) for r in rows], [float(r[2]) for r in rows], color="#9aa4b2", linewidth=0)
ax.plot(t, [float(r[4]) for r in rows], color="#1f2937", linewidth=0.8)
EVENT, EXTREME, FILL, EXIT = 1796606583131, 1796606651283, 1796606833221, 1796607833765
ENTRY, STOP, TARGET, AT_EVENT = 0.19043, 0.17493, 0.21367, 0.18395
for level, start, color, name in [(ENTRY, EXTREME, "#2563eb", "buy limit: half of the leg given back"),
                                  (STOP, FILL, "#dc2626", "stop: five sixths given back"),
                                  (TARGET, FILL, "#16a34a", "take: the old extreme")]:
    ax.hlines(level, at(start), at(EXIT if start == FILL else FILL), color=color, linewidth=1.4, label=f"{name} {level}")
for ms, price, mark, color, name in [(EVENT, AT_EVENT, "o", "#f59e0b", "event: +10 % in 12 s, 05:23:03"),
                                     (FILL, ENTRY, "^", "#2563eb", "filled 05:27:13"),
                                     (EXIT, TARGET, "*", "#16a34a", "take 05:43:53, +1.50 R")]:
    ax.plot([at(ms)], [price], mark, color=color, markersize=11, label=name)
ax.xaxis.set_major_formatter(md.DateFormatter("%H:%M", tz=TZ))
ax.set_title("POWERUSDT, 7 December 2026, GMT+4: the entry along an explosion by a limit on the pullback")
ax.set_ylabel("price, USDT")
ax.grid(alpha=0.25)
ax.legend(loc="lower right", fontsize=8)
fig.tight_layout()
fig.savefig(sys.argv[2])
