# the limit part with the post-only sale at the best price so far (turn 100 ms, seconds, after +2 %) and with the cut of the lots more than 1 % behind at the 80-print turn: together, months, the shares of the row
from g4 import *
import collections
def usd(o): return sum(z[2] for z in o) / 4
def cutf(x):
    z = x["s"].get(("turn 80 prints", 0)); return (z[1], sale(x, z[2], COST["turn 80 prints"])) if z and z[4] <= -100 else None
P1 = ROW["sign turn 100ms sec, +2 %"]
def both_(x):
    P = late(x, limit(x), P1(x)); c = cutf(x)
    return cut(P, *c) if c else P
lo, hi = R[q][3:5]; b0, bl = deal(L, whole), deal(L, limit)
for nm, f in (("limit part", limit), ("limit part + post-only", lambda x: late(x, limit(x), P1(x))), ("limit part + post-only + the cut", both_), ("no part + post-only", lambda x: late(x, whole(x), P1(x)))):
    o = deal(L, f); g = usd(o); u = sorted((z[2] / 4 for z in o), reverse=True); m = collections.Counter(); [m.update({month(z[0]["t"]): z[2] / 4}) for z in o]; cl = hi - (hi - lo + 1) // 4; w = [z[2] for z in o]
    pw, mw = [v for v in w if v > 0], [v for v in w if v < 0]; a, c = paired(o, b0, q), paired(o, bl, q)
    print(f"{nm:34} {g:.0f}/{own(o):.0f} minus {sum(mw)/4:.0f} won {len(pw)/len(w):.0%} ratio {(sum(pw)/len(pw))/(-sum(mw)/len(mw)):.2f} | less no part {g-usd(b0):+.0f} [{a[0]:+.0f} .. {a[1]:+.0f}] less limit part {g-usd(bl):+.0f} [{c[0]:+.0f} .. {c[1]:+.0f}] | ten best {sum(u[:10])/g:.0%} best month {max(m.values())/g:.0%} last quarter {sum(z[2] for z in o if z[0]['t'] // DAY > cl)/4/g:.0%} | " + " ".join(f"{k[5:]} {v:.0f}" for k, v in sorted(m.items())))
