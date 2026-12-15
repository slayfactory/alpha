#!/usr/bin/env python3
"""TK-1107 Wave 2 · 2A: the stop readers on the path table P-PATH — shared pure pieces (money model, entry-aligned time helpers, aggregation by class / year / month). numpy only.

Money («модель»): one lot = 0.5 of the deposit (12.5 engine units per 1 % of price = 0.5 pp per 1 %), the second lot (`short-lots.csv`: fill ms and price) counts when it is filled by the moment of the act, else it is
never opened. The act (a cover, or a tightened stop that is hit) is a taker buy at the first print after the decision + 4 ms (1-s resolution: the last print of the 1-s bin that holds decision + 4 ms, ≤ 1 s of drift),
no slippage on a cover, 1 bp on a stop fill (engine slip_bps). Two ways to the change of a trade's money, both printed:
  dpp  (absolute)     = money of the act rebuilt from the lots (entry taker fee + exit taker fee, 3.15 bp each = 3.5 bp − 10 % rebate) − the engine's stored net `pnl_pct`;
  dpd  (differential) = 0.5 × [(cover return − return at the engine exit print) per filled lot]  (the model of Wave 1A: fees and funding not re-timed).
Money is % of the deposit (position = deposit, no leverage, 500 $); a month bucket holds the trades that ENTERED in it; the 27 read days 14.11 – 10.12.2026 are the 17th bucket `U27` (seen, used up: no cut is chosen on them).
"""
from __future__ import annotations

import math

import numpy as np

LAT_MS = 4                 # engine exit latency
FT = 3.15e-4               # taker leg fee after the 10 % rebate (3.5 bp x 0.9)
SLIP = 1.0e-4              # engine slip on a stop fill
LOT_PP = 0.5               # a lot = half of the deposit
STOP_FRAC = 0.025          # the base hard stop, above the fill
CLS = ("stop", "small", "win")
SEEN_MONTHS_25 = ("2025-08", "2025-09", "2025-10", "2025-11", "2025-12")
M16 = 16.0
M17 = 17.0
N25, N26 = 5.0, 11.0


def bucket(tr: dict) -> str:
    """month bucket of a trade: its entry month, the 27 read days as `U27`."""
    return "U27" if tr["unseen"] else tr["mo"]


def year(tr: dict) -> str:
    return "2025" if tr["mo"] < "2026" else "2026"


def g_ret(p: float, e: float) -> float:
    """short return in % of the fill price e for a close at p."""
    return 100.0 * (1.0 - p / e)


def lot_net_pp(pc: float, e: float) -> float:
    """pp of the deposit of one lot (0.5 of the deposit) entered short at e and covered at pc by a taker: gross − entry fee − exit fee."""
    return 100.0 * LOT_PP * ((1.0 - pc / e) - FT * (1.0 + pc / e))


def act_money(tr: dict, t_fill: int, pc: float) -> tuple[float, float]:
    """(dpp, dpd) of a taker exit of the whole position at ms `t_fill`, price pc, against the engine row of `tr`."""
    net = lot_net_pp(pc, tr["e8"])
    d = g_ret(pc, tr["e8"]) - g_ret(tr["pxe"], tr["e8"])
    if tr["lot2"] and tr["p2"]:
        if tr["t2"] <= t_fill:
            net += lot_net_pp(pc, tr["p2"])
            d += g_ret(pc, tr["p2"]) - g_ret(tr["pxe"], tr["p2"])
        else:
            d -= g_ret(tr["pxe"], tr["p2"])
    return net - tr["pnl"], LOT_PP * d


def ceil_div(a: int, b: int) -> int:
    return -(-a // b)


def life_bins(tr: dict) -> int:
    """number of 1-s bins that hold the life: bin k = age (k s, (k+1) s]."""
    return ceil_div(int(tr["ext"] - tr["ent"]), 1000)


def dec_ok(tr: dict, t_dec: int) -> bool:
    """a decision at ms t_dec is made while the position is open (the order arrives +4 ms, strictly before the engine exit)."""
    return t_dec + LAT_MS < tr["ext"]


def bin_of(tr: dict, t_abs: int) -> int:
    """1-s bin that holds the absolute ms t_abs (bin k = age (k s, (k+1) s])."""
    return max(0, ceil_div(int(t_abs - tr["ent"]), 1000) - 1)


def cover_at(tr: dict, z, t_dec: int):
    """market buy decided at ms t_dec: price = the last print of the 1-s bin that holds t_dec + 4 ms (≤ 1 s of drift). Returns (t_fill, pc, dpp, dpd) or None (decision not while open / path ends)."""
    if not dec_ok(tr, t_dec):
        return None
    t_f = t_dec + LAT_MS
    k = bin_of(tr, t_f)
    last = z["s_last"]
    if k >= len(last):
        return None
    pc = int(last[k])
    dpp, dpd = act_money(tr, t_f, pc)
    return t_f, pc, dpp, dpd


def tighten_at(tr: dict, z, t_dec: int, S: float):
    """the stop is moved to S (a price, e8 units) at ms t_dec while the position is open; it is hit when a 1-s bin high reaches S (fill = max(S × (1 + 1 bp), bin low), capped by the bin high) before the base exit;
    if the price is already at or above S at the activation the exit is at once. Returns (t_fill, px, dpp, dpd) or None (not hit before the base exit / not valid)."""
    if not dec_ok(tr, t_dec):
        return None
    t_a = t_dec + LAT_MS
    k0 = bin_of(tr, t_a)
    hi, lo, last = z["s_hi"], z["s_lo"], z["s_last"]
    nb = min(life_bins(tr), len(last))
    if k0 >= nb:
        return None
    if last[k0] >= S:
        px = int(last[k0])
        dpp, dpd = act_money(tr, t_a, px)
        return t_a, px, dpp, dpd
    seg = hi[k0 + 1:nb]
    idx = np.flatnonzero(seg >= S)
    if idx.size == 0:
        return None
    j = int(idx[0]) + k0 + 1
    t_f = min(tr["ent"] + (j + 1) * 1000, tr["ext"] - 1)
    px = int(min(hi[j], max(S * (1.0 + SLIP), lo[j])))
    dpp, dpd = act_money(tr, t_f, px)
    return t_f, px, dpp, dpd


def first_true(mask: np.ndarray):
    i = np.flatnonzero(mask)
    return int(i[0]) if i.size else None


# ───────────────────────────── aggregation ─────────────────────────────

def agg_fires(trades: list[dict], fires: list[tuple[int, float]]):
    """fires = [(trade index, Δ pp)]. Returns the counts and sums by class, year, month bucket, the 27 days apart, and the sums without the 3 / 10 largest seen fires."""
    out = {"n": len(fires), "cls": {c: [0, 0.0] for c in CLS}, "y25": 0.0, "y26": 0.0, "u27": [0, 0.0], "seen": 0.0, "nseen": 0, "mo": {}}
    seen_d = []
    for i, d in fires:
        tr = trades[i]
        c = out["cls"][tr["cl"]]
        if tr["unseen"]:
            out["u27"][0] += 1
            out["u27"][1] += d
            continue
        c[0] += 1
        c[1] += d
        out["seen"] += d
        out["nseen"] += 1
        out["y25" if tr["mo"] < "2026" else "y26"] += d
        m = out["mo"].setdefault(tr["mo"], [0, 0.0])
        m[0] += 1
        m[1] += d
        seen_d.append(d)
    seen_d.sort(reverse=True)
    out["wo3"] = out["seen"] - sum(seen_d[:3])
    out["wo10"] = out["seen"] - sum(seen_d[:10])
    return out


def agg_all(trades: list[dict], fires: list[tuple[int, float]]):
    """like agg_fires but the class cells hold the seen trades only and `cls_u` the 27 days by class."""
    a = agg_fires(trades, fires)
    cu = {c: [0, 0.0] for c in CLS}
    for i, d in fires:
        if trades[i]["unseen"]:
            cu[trades[i]["cl"]][0] += 1
            cu[trades[i]["cl"]][1] += d
    a["cls_u"] = cu
    return a


def f2(x, w=2):
    return "nc" if x is None or (isinstance(x, float) and math.isnan(x)) else f"{x:+.{w}f}"


def md_table(head, rows):
    out = ["| " + " | ".join(str(h) for h in head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    for r in rows:
        out.append("| " + " | ".join(str(c) for c in r) + " |")
    return "\n".join(out) + "\n"


def pp_month(sum25: float, sum26: float):
    """plan unit: Σ over the 16 seen buckets ÷ 16 (2025 ÷ 5, 2026 ÷ 11); a sum divided by a fixed bucket count, not a per-trade figure."""
    return (sum25 + sum26) / M16, sum25 / N25, sum26 / N26
