#!/usr/bin/env python3
"""TK-1040 (PS-1383 §6.2): the per-coin tables and the T20 / B20 lists of every month, from the feature table (`coinfeat.py`) and the past records only.
Risk value of a coin = higher means riskier by the thesis. The valid pool of a score in month m = the pool coins (`in_pool` = 1) with valid data; list size k = round(q x n_valid), n_valid >= 10;
T = the k riskiest, B = the k safest; ties by vol30 (higher first), then symbol. Record scores: S1 (own past P&L of the line's first-come trades that EXITED before the month start, >= 2 trades),
S1b (a stop exit in the 90 UTC days before the month start; a flag), S6 (mean % per candidate over ALL candidates of the unfiltered cell with exit < month start, >= 3 candidates).
"""
import csv
import datetime as dt

import numpy as np
from scipy.stats import rankdata

UTC = dt.timezone.utc
MONTHS = [f"2025-{m:02d}" for m in range(8, 13)] + [f"2026-{m:02d}" for m in range(1, 12)]
MIN_VALID = 10
DAY = 86_400_000


def mstart(m):
    return int(dt.datetime(int(m[:4]), int(m[5:]), 1, tzinfo=UTC).timestamp() * 1000)


def month_of(ms):
    return dt.datetime.fromtimestamp(ms / 1000, UTC).strftime("%Y-%m")


def load_feats(path):
    F = {}
    for r in csv.DictReader(open(path)):
        F.setdefault(r["month"], {})[r["sym"]] = {k: float(v) for k, v in r.items() if k not in ("month", "sym")}
    return F


def records(cands, base_fc):
    """REC[score][month] = {sym: risk value}: S6 from the candidates (rows with ext, pnl), S1 from the base first-come rows; S1b[month] = set of flagged coins. pct = pnl / 25."""
    rec = {"S6": {}, "S1": {}}
    s1b = {}
    for m in MONTHS:
        m0 = mstart(m)
        for sc, rows, mn in (("S6", cands, 3), ("S1", base_fc, 2)):
            acc = {}
            for r in rows:
                if r["ext"] < m0:
                    a = acc.setdefault(r["sym"], [0, 0.0])
                    a[0] += 1
                    a[1] += r["pnl"] / 25.0
            rec[sc][m] = {s: (-(v[1] / v[0]) if sc == "S6" else -v[1]) for s, v in acc.items() if v[0] >= mn}
        s1b[m] = {r["sym"] for r in base_fc if r["kind"] == "stop" and m0 - 90 * DAY <= r["ext"] < m0}
    return rec, s1b


def _pct(vals):
    n = len(vals)
    return (rankdata(vals) - 1.0) / (n - 1)


def raw(score, m, F, REC):
    """{sym: risk value} over the valid coins of month m."""
    if score in REC:
        return dict(REC[score].get(m, {}))
    fm = {s: d for s, d in F.get(m, {}).items() if d["in_pool"] >= 1}
    ok = lambda x: x == x
    if score == "S2":
        return {s: d["s2"] for s, d in fm.items() if ok(d["s2"])}
    if score == "S3":
        return {s: d["s3"] for s, d in fm.items() if ok(d["s3"])}
    if score == "S4":
        return {s: -d["liq30"] for s, d in fm.items() if ok(d["liq30"])}
    if score == "S5":
        return {s: d["ratio"] for s, d in fm.items() if ok(d["ratio"])}
    if score == "V30":
        return {s: d["vol30"] for s, d in fm.items() if ok(d["vol30"])}
    if score == "AGE":
        return {s: -d["age"] for s, d in fm.items() if ok(d["age"])}
    if score == "C":
        comp = [raw(c, m, F, REC) for c in ("S2", "S3", "S4", "S5", "V30")]
        syms = sorted(set.intersection(*[set(c) for c in comp]))
        if len(syms) < MIN_VALID:
            return {}
        pc = np.mean([_pct([c[s] for s in syms]) for c in comp], axis=0)
        return dict(zip(syms, pc.tolist()))
    raise KeyError(score)


def order(score, m, F, REC):
    """valid pool coins of the month, riskiest first; [] when fewer than 10."""
    r = raw(score, m, F, REC)
    if len(r) < MIN_VALID:
        return []
    v30 = lambda s: F.get(m, {}).get(s, {}).get("vol30", 0.0)
    return sorted(r, key=lambda s: (-r[s], -(v30(s) if v30(s) == v30(s) else 0.0), s))


def klist(n, q):
    return int(q * n + 0.5)


def lists(score, q, F, REC, s1b=None):
    """{month: (T set, B set, n_valid)}; S1b = the flag set itself (no B)."""
    out = {}
    for m in MONTHS:
        if score == "S1b":
            out[m] = (set(s1b[m]), set(), len(s1b[m]))
            continue
        o = order(score, m, F, REC)
        k = klist(len(o), q)
        out[m] = (set(o[:k]), set(o[len(o) - k:]) if k else set(), len(o))
    return out


def quintile(score, m, sym, F, REC, _cache={}):
    """risk quintile 1..5 (5 = riskiest) of the coin among the valid pool coins of the month, None if not valid."""
    k = (score, m, id(F), id(REC))
    if k not in _cache:
        o = order(score, m, F, REC)
        _cache[k] = {s: min(4, int(5 * (len(o) - 1 - i) / len(o))) + 1 for i, s in enumerate(o)} if o else {}
    return _cache[k].get(sym)
