"""TK-1125 P5b: the exit families of `wick_p5b_agg.py` cover R5's 89 stack cells (the six exits, together, the rest) and the dominance / picks arithmetic."""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import wick_p5b_agg as ag

R5 = os.environ.get("R5_SUMMARY", os.path.join(HERE, "..", "..", "..", "kb", "task", "TK-1125", "data", "wick-only", "r5-stack-exits", "cells-summary.csv"))


def test_families_cover_r5_stack_cells():
    rows = list(csv.reader(open(R5, encoding="utf-8")))
    names = [r[0] for r in rows[1:] if "stack" in r]
    assert len(names) == 89 and names[0] == "ctrl-live"
    fam = {}
    for n in names:
        fam.setdefault(ag.family(n), []).append(n)
    assert len(fam["ctrl"]) == 1
    # the six exits of the owner's list, each alone
    assert len(fam["stop"]) == 13 and len(fam["take"]) == 8 and len(fam["trail stop"]) == 9 and len(fam["trail take"]) == 4 and len(fam["breakeven"]) == 4 and len(fam["size cut"]) == 4
    assert all(n.startswith("tog-") for n in fam["together"]) and len(fam["together"]) >= 19
    assert ag.YARD in fam["stop"] and ag.TOGREF in fam["together"]
    other = fam["other"]
    assert all(n.startswith(("stk-rr-", "stk-avg", "stk-mem", "stk-frozen", "stk-far")) for n in other)
    assert sum(len(v) for v in fam.values()) == 89


def test_stop_codes():
    assert ag.STOPS == (8, 9, 17) and set(ag.STOPS) <= set(ag.TAKER_CLOSE) and 12 in ag.TAKER_CLOSE and 13 in ag.TAKER_CLOSE
