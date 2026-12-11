"""TK-1003 critic helpers: rows + the setup's own stats (critic_setup.csv) + bins of every feature known at the entry."""
import csv
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403
from rules import add_history  # noqa: E402

Y = (("2025", "2025-08-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-10"))
NEW = ("14.11-10.12", "2026-11-14", "2026-12-10")
COIN = ("liq30", "vol30", "age", "pre1", "pre4", "pre24", "rng24", "pos24", "fund_bps", "beta30")
SETUP = ("lvl_age_min", "min_from_pivot", "setup_age_min", "oldest_age_min", "max_gap_min", "cascade_width_pct", "consol_share_pct", "consol_gap_pct", "sig_dist_bps", "tick_pct")
CAT = ("members", "other", "next", "touched", "consol_in_band", "pierced", "hour4", "weekend", "pn90c", "ps183c")
NUM = COIN + SETUP


def load_all(rows_csv, setup_csv):
    R = load(rows_csv)
    S = {}
    for r in csv.DictReader(open(setup_csv, encoding="utf-8")):
        S[(r["cell"], r["sym"], int(r["sig"]))] = r
    miss = 0
    for r in R:
        s = S.get((r["cell"], r["sym"], r["sig"]))
        if s is None:
            miss += 1
            s = {}
        for k in SETUP + ("members", "other", "next", "pierce_min", "max_wick_pct", "consol_in_band", "next_dist_pct", "other_live", "other_used"):
            v = s.get(k, "")
            r[k] = float(v) if v not in ("", None) else float("nan")
        r["touched"] = "n/a" if not s else ("no" if s.get("first_touch", "none") == "none" else "yes")
        r["pierced"] = "n/a" if r["pierce_min"] != r["pierce_min"] else ("yes" if (r["pierce_min"] > 0 or r["max_wick_pct"] > 0) else "no")
        t = dt.datetime.fromtimestamp(r["ent"] / 1000, dt.timezone.utc)
        r["hour4"] = f"{t.hour // 4 * 4:02d}-{t.hour // 4 * 4 + 3:02d}"
        r["weekend"] = "yes" if t.weekday() >= 5 else "no"
    out = {}
    for cell in CELLS:
        rows = [r for r in R if r["cell"] == cell]
        add_history(rows)
        for r in rows:
            r["pn90c"] = "0" if r["pn90"] == 0 else "1" if r["pn90"] == 1 else "2+"
            r["ps183c"] = "0" if r["ps183"] == 0 else "1+"
        rows.sort(key=lambda r: (r["ent"], r["sym"]))
        out[cell] = (rows, first_come(rows))
    return out, miss


def tercile_edges(rows, k):
    v = [r[k] for r in rows if r[k] == r[k]]
    return [float(x) for x in np.percentile(v, [100 / 3, 200 / 3])] if len(v) >= 30 else None


def lab(r, k, E):
    if k in NUM:
        x = r[k]
        if x != x or E.get(k) is None:
            return "n/a"
        e = E[k]
        return "T1" if x <= e[0] else "T2" if x <= e[1] else "T3"
    if k in ("members", "other", "next"):
        x = r[k]
        if x != x:
            return "n/a"
        if k == "members":
            return "2" if x <= 2 else "3+"
        if k == "other":
            return "0" if x == 0 else "1-2" if x <= 2 else "3+"
        return "0" if x == 0 else "1+"
    if k == "consol_in_band":
        return "n/a" if r[k] != r[k] else ("yes" if r[k] > 0 else "no")
    return r[k]


def three(g):
    x = lines(g)
    return x, f"{x['n']} | {x['stop'][0]} · {fc(x['stop'][1])} | {x['small'][0]} · {fc(x['small'][1])} | {x['win'][0]} · {fc(x['win'][1])} | {fc(x['net'])}"


def maxdd(rows, lo, hi, cell):
    d0 = dt.date.fromisoformat(lo)
    n = ndays(lo, hi, cell)
    day = np.zeros(n)
    for r in rows:
        day[(dt.date.fromisoformat(r["day"]) - d0).days] += r["w"] if isinstance(r.get("w"), float) else r["pct"]
    cum = np.cumsum(day)
    peak = np.maximum.accumulate(np.concatenate([[0.0], cum]))[1:]
    return float((peak - cum).max())
