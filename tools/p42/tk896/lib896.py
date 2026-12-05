#!/usr/bin/env python3
"""TK-896 shared loader: the K5N trade list (engine c5n, 327 trades) with the entry-time signs of PS-<score> and the w2 30 twin pnl.
Imports the TK-886 / TK-882 / TK-894 helpers (srv: /data/tk896/repo/tools/p42, venv python with numpy).
Signs are the thresholds of the ORIGINAL tasks (no value here is fitted); every sign is a function of what is known at the signal.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GATE = "/data/tk886/gate"
W30_BATCH = "/data/tk893/batch"
OI_CSV = "/data/tk894/out/c5n-oi.csv"
sys.path.insert(0, os.path.join(HERE, "..", "tk894"))
_ARGV = sys.argv[:]
sys.argv = [_ARGV[0], GATE]
import tk894_desc as D  # noqa: E402  (imports tk886 report as R with GATE = argv[1])

sys.argv = _ARGV
R = D.R
C = R.C
L = R.L
T = R.T
DAY = T.DAY
HALVES = ("ALL", "A1", "A2", "F", "DEC")
MONTHS = ["2026-%02d" % m for m in range(1, 13)]

# ---------------------------------------------------------------- the seven candidate signs (+1 good / -1 warning), fixed before any number
SIGNS = [
    ("S1", +1, "3-day rise 13,5-33,8 % (TK-881 S1)", lambda r: r["s1"] == 1),
    ("R30", +1, "repeat coin: own base trade within 30 d (TK-882)", lambda r: bool(r["rep"])),
    ("OIup", +1, "24-h OI rising, d24h >= 0 (TK-894 O2)", lambda r: r["d24h"] >= 0),
    ("OIdn", -1, "24-h OI falling AND below its 7-d mean (TK-894 O1)", lambda r: r["d24h"] < 0 and r["lvl7"] < 0),
    ("quiet", -1, "quiet coin NATR30 <= 3 % (TK-863/866/867/869)", lambda r: r["natr30"] <= 3),
    ("warm", -1, "near-overheated 1,0 <= l685_n < 1,25 (TK-878 feature)", lambda r: 1.0 <= r["l685_n"] < 1.25),
    ("old", -1, "level active > 2 h (TK-880a)", lambda r: r["act_h"] > 2.0),
]


def load():
    """K5N rows with all features; pnl = engine net x 5 (500 $ margin, lev 5, p = 3); w30 = pnl of the same trade in the engine cell w2 = 30."""
    main, warm = L.cell_rows("c5n")
    for rs in (main, warm):
        R.flags(rs)
    L.add_flags(main, warm)
    for r in main:
        r["rep"] = not r["first_30"]
    rows = D.join(main, OI_CSV)
    w30 = {r["key"]: r for r in R.load_at(W30_BATCH, "w30")}
    for r in rows:
        r["pnl30"] = w30[r["key"]]["pnl"]
        for nm, sg, _, fn in SIGNS:
            r["f_" + nm] = bool(fn(r))
    assert len(w30) == len(rows), (len(w30), len(rows))
    return rows


def score(r, names):
    return sum(sg * r["f_" + nm] for nm, sg, _, _ in SIGNS if nm in names)


def size_of(sc):
    """the ONE fixed scheme: x1,5 at >= +1, x1 at 0, x0,75 at -1, x0,5 at <= -2."""
    return 1.5 if sc >= 1 else 1.0 if sc == 0 else 0.75 if sc == -1 else 0.5


def with_size(rows, fac, w30=False):
    return [dict(r, pnl=(r["pnl30"] if w30 else r["pnl"]) * fac(r), fac=fac(r)) for r in rows]
