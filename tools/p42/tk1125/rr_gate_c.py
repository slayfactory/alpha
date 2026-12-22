"""TK-1125 risk-reward, gate (c) of PS-1470: cell blow-b2-s1 (`rx=b`, stop 1 %) of the registered run against the critic's stored
replay (/data/tk1125/critic-blow/rp-*.pkl, read only). Glue: matching of two stored lists, no price is computed, no sum is printed.
Use: python3 rr_gate_c.py RUN_DIR PHASE [CELL]"""
import csv
import sys

import pandas as pd

OUT, PHASE = sys.argv[1], int(sys.argv[2])
CELL = sys.argv[3] if len(sys.argv) > 3 else "167"


def rows(name, cell):
    with open("%s/%s" % (OUT, name)) as f:
        return [r for r in csv.DictReader(f, delimiter="\t") if r["cell"] == cell]


rp = pd.concat([pd.read_pickle("/data/tk1125/critic-blow/rp-%d.pkl" % k) for k in range(3)])
rp = rp[(rp.nm == "b4") & (rp.Z == 0.02) & (rp.fl == 50) & (rp.cl == 0) & (rp.coin != "LYNUSDT")]
rp["side"] = rp.sd.map(lambda v: 1 if v > 0 else -1)
fills, orders = rows("fills.tsv", CELL), rows("blow-orders.tsv", CELL)
gone = {(o["coin"], int(o["sd"]), int(o["t_blow_ms"])): (int(o["t_gone_ms"]), o["gone"]) for o in orders}

# the replay's bar offset of this grid: the one whose unfilled orders leave at the engine's moments
none = rp[rp.ex == "none"]
fit = {}
for off, g in none.groupby("off"):
    fit[off] = sum(1 for c, s, t, tg in zip(g.coin, g.side, g.t0, g.tg) if gone.get((c, s, t), (0, ""))[0] == tg)
off = max(fit, key=fit.get)
if fit[off] == 0 or sorted(fit.values())[-2] >= fit[off]:
    sys.exit("no bar offset stands out: %s" % fit)
mine = rp[(rp.off == off) & (rp.ex == "p12") & (rp.Y == 0.05)]
theirs = {(c, s, tf): (px, mae) for c, s, tf, px, mae in zip(mine.coin, mine.side, mine.tf, mine.px, mine.mae)}
taken = none[none.off == off]
by_coin, away = {}, {}
# the engine's own order behind a fill: the last one of that coin and side sent before it
sent = {}
for o in orders:
    sent.setdefault((o["coin"], int(o["sd"])), []).append((int(o["t_order_ms"]), int(o["t_blow_ms"])))


def blow_of(key, t):
    return max((x for x in sent.get(key, []) if 0 < x[0] <= t), default=(0, 0))[1]


for (c, s, tf), v in theirs.items():
    by_coin.setdefault((c, s), []).append((tf, v))
for c, s, t0, tg in zip(taken.coin, taken.side, taken.t0, taken.tg):
    away.setdefault((c, s), []).append((int(t0), int(tg)))

hit, used, alone, stop_e, stop_r = 0, set(), [], 0, 0
for r in fills:
    key, t, p = (r["coin"], int(r["sd"])), int(r["t_in_ms"]), float(r["p_in"])
    for tf, (px, mae) in by_coin.get(key, []):
        if (key, tf) not in used and abs(tf - t) <= 100 and abs(px / p - 1) < 1e-9:
            used.add((key, tf))
            hit += 1
            stop_e += r["how"] == "4"
            stop_r += mae <= -100
            break
    else:
        alone.append((key, t, p))
bad = [a for a in alone if not any(t0 == blow_of(a[0], a[1]) and tg < a[1] for t0, tg in away.get(a[0], []))]
n_r, n_e = len(theirs), len(fills)
print("grid %d offset %s (orders gone at the same ms by offset: %s)" % (PHASE, off, fit))
print("(1) replay trades found: %d of %d = %.1f %% (bar 97)" % (hit, n_r, 100 * hit / n_r), "PASS" if hit >= 0.97 * n_r else "FAIL")
print("(2) engine alone: %d, not on their own blow given up by the replay before the fill: %d %s" % (len(alone), len(bad), bad), "PASS" if not bad else "STOP")
print("(3) share of engine alone: %.1f %% (bar 12)" % (100 * len(alone) / n_e), "PASS" if len(alone) <= 0.12 * n_e else "FAIL")
print("(4) ended at the stop, paired: engine %.1f %%, replay %.1f %% (bar 58.7 .. 64.7)" % (100 * stop_e / hit, 100 * stop_r / hit),
      "PASS" if abs(100 * stop_e / hit - 61.7) <= 3 else "FAIL")
print("not found in the engine:", [k for k in theirs if ((k[0], k[1]), k[2]) not in used][:12])
