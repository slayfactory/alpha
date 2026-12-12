#!/usr/bin/env python3
"""TK-1024 shared reader (one reader, amendment 1 fix 3): rows by `ev_tape.load_cell`, first-come flag `fc`, entries cut at LAST_DAY by the ENTRY day,
daily series and перехай by the EXIT day (as tools/p42/tk999/report.py), months 2025 = 5, 2026 = 11 (2026 = 1 Jan – 13 Nov = 10,4 months, divided by 11 as TK-985 part3 / TK-999).
Money = % of the deposit at position = deposit (pnl / 25 of load_cell's engine net x 5). Intervals: 7-day block bootstrap, 90 % = percentiles 5 / 95 (affected.boot_ci with q).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1024/code /data/tk592/venv/bin/python -I -c "import lib"   (report.py = tools/p42/tk999/report.py, affected.py = tools/p42/affected.py copied beside)
"""
from __future__ import annotations

import collections
import datetime as dt
import sys

import numpy as np

sys.path.insert(0, "/data/tk985/code-s1b-a3")
sys.path.insert(0, "/data/tk1024/code")
import affected as A  # noqa: E402
import ev_tape as T  # noqa: E402
import report as R  # noqa: E402

LAST_DAY = R.LAST_DAY
MONTHS = R.MONTHS
PER = R.PER
LINES = ("K0N", "K5N")
PERIODS = [(ln, p) for ln in LINES for p in PER]            # order of every Δ list: K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026
BASE = {"K0N": "x_e25_cn", "K5N": "k5n_e25"}
Q = (5, 95)
MCODE = {0.5: "05", 0.75: "075", 1: "1", 1.5: "15", 2: "2", 2.5: "25", 3: "3", 4: "4"}


def scode(s) -> str:
    return f"{float(s):.1f}".replace(".", "p")


def name(line: str, s, m) -> str:
    """stored names: base `x_e25_cn` / `k5n_e25` = (2,5; 1); the others `cn_s<S>_m<M>` / `k5_s<S>_m<M>`."""
    if float(s) == 2.5 and float(m) == 1:
        return BASE[line]
    return f"{'cn' if line == 'K0N' else 'k5'}_s{scode(s)}_m{MCODE[float(m)]}"


_cache: dict = {}


def rows(root: str, cell: str) -> list:
    """first-come trades of the cell, entries up to LAST_DAY (all windows)."""
    k = (root, cell)
    if k not in _cache:
        _cache[k] = [r for r in T.load_cell(root, cell) if r["day"] <= LAST_DAY and r["fc"]]
    return _cache[k]


def sel(rr: list, per: str) -> list:
    return [r for r in rr if (r["mo"] < "2026") == (per == "2025")]


def pp(rr: list, per: str) -> float:
    return sum(r["pnl"] for r in sel(rr, per)) / 25.0 / MONTHS[per]


def skey(r) -> tuple:
    return (r["w"], r["sym"], r["level"], r["sig"])


def delta_list(cell: dict, base: dict) -> list:
    """Δ pp a month in the four periods; cell / base = {line: rows}."""
    return [pp(cell[ln], p) - pp(base[ln], p) for ln, p in PERIODS]


def blocks_sum(d: np.ndarray, rng, per: str) -> tuple:
    lo, hi = A.boot_ci(d, rng, 7, 4000, Q)
    return lo / MONTHS[per], hi / MONTHS[per]


def interval(a: list, b: list, per: str, seed: int = 1024) -> tuple:
    """90 % 7-day-block interval of (a − b) in pp a month for the period."""
    d = R.daily_sum(sel(a, per), per) - R.daily_sum(sel(b, per), per)
    return blocks_sum(d, np.random.default_rng(seed), per)


def gap_interval(a25: list, b25: list, a26: list, b26: list, seed: int = 1025) -> tuple:
    """90 % interval of (Δ2025 − Δ2026) in pp a month: the two periods resampled independently (7-day blocks)."""
    rng = np.random.default_rng(seed)
    d25 = R.daily_sum(sel(a25, "2025"), "2025") - R.daily_sum(sel(b25, "2025"), "2025")
    d26 = R.daily_sum(sel(a26, "2026"), "2026") - R.daily_sum(sel(b26, "2026"), "2026")
    s25 = _draws(d25, rng) / MONTHS["2025"]
    s26 = _draws(d26, rng) / MONTHS["2026"]
    g = s25 - s26
    return float(np.percentile(g, Q[0])), float(np.percentile(g, Q[1]))


def _draws(d: np.ndarray, rng, block: int = 7, draws: int = 4000) -> np.ndarray:
    n = len(d)
    k = -(-n // block)
    st = rng.integers(0, n - block + 1, (draws, k))
    idx = (st[:, :, None] + np.arange(block)[None, None, :]).reshape(draws, -1)[:, :n]
    return d[idx].sum(1)


def top_out(cell: list, base: list, per: str, k: int = 5, worst: bool = False) -> float:
    """Δ pp a month without the k setups with the largest gain (worst=True: the k with the largest loss), matched on (window, symbol, level, signal); a setup in one cell only counts with 0 in the other."""
    cs, bs = {skey(r): r["pnl"] for r in sel(cell, per)}, {skey(r): r["pnl"] for r in sel(base, per)}
    d = {x: cs.get(x, 0.0) - bs.get(x, 0.0) for x in set(cs) | set(bs)}
    v = sorted(d.values(), reverse=not worst)
    tot = sum(d.values()) - sum(v[:k])
    return tot / 25.0 / MONTHS[per]


def differ(cell: list, base: list, per: str) -> int:
    """number of setups whose outcome differs (presence, exit time, pnl)."""
    cs, bs = {skey(r): (r["ext"], round(r["pnl"], 6)) for r in sel(cell, per)}, {skey(r): (r["ext"], round(r["pnl"], 6)) for r in sel(base, per)}
    return sum(1 for x in set(cs) | set(bs) if cs.get(x) != bs.get(x))


def load_lines(root: str, fn) -> dict:
    """{line: rows} for the cell name function fn(line)."""
    return {ln: rows(root, fn(ln)) for ln in LINES}


def fmt(x: float, w: int = 2) -> str:
    return f"{x:+.{w}f}".replace(".", ",")
