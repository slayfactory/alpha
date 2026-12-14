#!/usr/bin/env python3
"""TK-1056 v3 gate G4: `fills()` of depth.py on synthetic paths (no /data). Stubs `collect` / `lib` (depth.py reads them and sys.argv at import).
  python test_fills.py"""
import importlib.util
import os
import sys
import types

import numpy as np

sys.argv = ["depth.py", "x", "y", "z"]
sys.modules["collect"] = types.ModuleType("collect")
lib = types.ModuleType("lib")
lib.LAST_DAY = "2026-11-13"
sys.modules["lib"] = lib
spec = importlib.util.spec_from_file_location("depth", os.path.join(os.path.dirname(os.path.abspath(__file__)), "depth.py"))
D = importlib.util.module_from_spec(spec)
spec.loader.exec_module(D)

L = 1_000_000_000                                   # level price x1e8 units (any integer scale)
T0 = 10_000_000


def path(points):
    """points = [(seconds after the break print, price as a fraction of L)] -> int arrays t, p at 100 ms ticks (linear between points)"""
    ts, ps = [], []
    for (s0, f0), (s1, f1) in zip(points, points[1:]):
        n = int((s1 - s0) * 10)
        for k in range(n):
            ts.append(T0 + int((s0 + k / 10) * 1000))
            ps.append(int(round(L * (f0 + (f1 - f0) * k / n))))
    ts.append(T0 + int(points[-1][0] * 1000))
    ps.append(int(round(L * points[-1][1])))
    return np.array(ts, dtype=np.int64), np.array(ps, dtype=np.int64)


def one(recs, anchor, line):
    return [r for r in recs if r["anchor"] == anchor and r["line"] == line][0]


# 1. break print at 0.989 L (b = 1.0 %), rises through L by second 3, up to 1.006 L at s 20, then falls to 0.97 L by minute 20 (then flat 80 min)
t, p = path([(0, 0.989), (3, 1.001), (20, 1.006), (1200, 0.97), (4800, 0.97)])
recs = D.fills(t, p, L, 0, 1.0, float("nan"))
a = one(recs, "p0", "touch")
assert a["filled"] == 1 and abs(a["tfill"] - 2.4) < 0.5, a                                    # first print strictly above L: 0.989 + (1.001 - 0.989) k/30 > 1.0 at k = 27.5 -> 2.75 s
assert a["dep"] <= 0.0 + 1e-9 and a["dep"] > -1.0, a                                          # fill at the anchor (depth 0 bps)
assert a["o1.0_1.0"] == "take" or a["o1.0_1.0"] == "stop", a
# price goes to 1.006 L (+0.6 % above the fill) before it falls: stop 0.5 % hit first, stop 1.0 % not hit; the fall to 0.97 L is -3 %: take 1 % hit
assert a["o0.5_1.0"] == "stop" and a["o1.0_1.0"] == "take" and a["o1.0_2.0"] == "take" and a["o0.5_2.0"] == "stop", a
assert abs(a["term"] - 3.0) < 0.05, a                                                         # 60-min close 0.97 L: short banks +3 %
# through2: needs a print > L x 1.0002: later than touch
b2 = one(recs, "p0", "through2")
assert b2["filled"] == 1 and b2["tfill"] >= a["tfill"], (a, b2)
# lat5: the order exists from 5 s, the price is already above L: fills at once at the market (px >= A): the fill time is 5 s, depth negative (above L)
l5 = one(recs, "p0", "lat5")
assert l5["filled"] == 1 and abs(l5["tfill"] - 5.0) < 0.2 and l5["dep"] < 0, l5
l1 = one(recs, "p0", "lat1")
assert l1["filled"] == 1 and abs(l1["tfill"] - a["tfill"]) < 0.2, (l1, a)                     # crossing after 1 s: same fill as touch
# anchors at / deeper than the break depth are not produced (p0.75 is shallower than 1.0 % and is)
assert {r["anchor"] for r in recs} == {"p0", "p0.1", "p0.3", "p0.5", "p0.75"}, {r["anchor"] for r in recs}
# 2. a path that never returns above 0.995 L: p0 not filled; p0.5 (0.995 L) filled only if a print is strictly above it
t, p = path([(0, 0.989), (10, 0.9948), (4800, 0.9948)])
recs = D.fills(t, p, L, 0, 1.0, float("nan"))
assert one(recs, "p0", "touch")["filled"] == 0 and one(recs, "p0.5", "touch")["filled"] == 0, recs
assert one(recs, "p0.75", "touch")["filled"] == 1, one(recs, "p0.75", "touch")             # 0.9925 L is crossed
# 3. NATR anchors appear only with a valid natr and only above the break depth
recs = D.fills(t, p, L, 0, 1.0, 0.4)
assert {r["anchor"] for r in recs} >= {"n0.5", "n1"}, {r["anchor"] for r in recs}              # 0.5 x 0.4 % = 0.2 %, 1 x 0.4 % = 0.4 %: both < 1.0 %
assert "n1" not in {r["anchor"] for r in D.fills(t, p, L, 0, 1.0, 1.2)}                        # 1 x 1.2 % >= the break depth: undefined
# 4. G5: first passage of a symmetric random walk (step 0.01 %) = the driftless value: stop-first share t / (s + t)
rng = np.random.default_rng(5)
A = L
res = {"0.5_1.0": [0, 0], "1.0_1.0": [0, 0], "0.5_2.0": [0, 0]}
for _ in range(1500):
    f = np.round(A * np.exp(np.cumsum(rng.choice([-1e-4, 1e-4], size=20_000)))).astype(np.int64)
    o = D.fp(np.maximum.accumulate(f), np.minimum.accumulate(f), A, L)
    for k in res:
        if o[k] != "open":
            res[k][0] += o[k] == "stop"
            res[k][1] += 1
for k, (st, n) in res.items():
    sv, tk = map(float, k.split("_"))
    exp = tk / (sv + tk)
    assert abs(st / n - exp) < 3.5 * (exp * (1 - exp) / n) ** 0.5 + 0.02, (k, st / n, exp, n)
print("G5 driftless stop-first:", {k: round(st / n, 3) for k, (st, n) in res.items()})
print("test_fills: all asserts passed")
