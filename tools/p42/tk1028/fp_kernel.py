#!/usr/bin/env python3
"""TK-1028 first-passage kernel (pure numpy, no tick store): the protocol `kb/task/TK-1028/prereg.md` (PS-1375) + `prereg-amend1.md`.

One short, one fill price `e8` (int, price x 1e8), the prints strictly after the entry fill `t` (ms, ascending) / `p` (int e8), the window end ent + 24 h.
`vectors` stores, for every level of the grid, the first-passage print of the whole window (offsets in ms from `ent`, -1 = none):
  rising levels e x (1 + b) b in S_BP + LIQ_BP: first print >= level (the stop trigger; the liquidation trigger for LIQ_BP); for S_BP also the stop FILL
    = the first EXIT-SIDE print (store flag b True; the engine's `xs` rule: a market exit fills on a trade of the exit side) at / after trigger + 4 ms
    (no such print left in the window -> the last print of the window);
  falling levels e x (1 - b) b in T_BP: first print STRICTLY below the level ('strict', the engine's limit rule) and at-or-below ('touch');
  the time-exit print of each horizon (1 h, 4 h, 24 h) = the last exit-side print before ent + H (no exit-side print -> the last print).
Levels are integer comparisons (e8 x basis points), never float prices. `eval_cell` reads ONE cell (take T or none, stop S or none, horizon, take rule,
liquidation level) from those vectors for all trades at once; the order of events is decided in ms and the most adverse event wins an equal ms
(liquidation > stop > take). Net is a simple return per unit position at e (short = 1 - c1/e), fees per leg by order type, funding by the stamps crossed.
"""
from __future__ import annotations

import numpy as np

BP = 10_000
S_BP = np.array([100, 150, 200, 250, 300, 400, 500, 600, 700, 800, 1000, 1200, 1500, 2000, 2500, 3000], np.int64)
T_BP = np.array([50, 100, 150, 200, 300, 400, 500, 600, 700, 800, 1000, 1200, 1500, 2000, 2500, 3000], np.int64)
LIQ_BP = np.array([9000, 9500], np.int64)
UP_BP = np.concatenate([S_BP, LIQ_BP])
NS, NT = len(S_BP), len(T_BP)
H_MS = np.array([3_600_000, 14_400_000, 86_400_000], np.int64)        # 1 h, 4 h, 24 h
HNAME = ("1h", "4h", "24h")
LAT = 4                                                               # lat_exit, ms
INF = 1 << 60
KS = 40                                                               # stamps stored per window
MAKER, TAKER, SLIP = 1.4e-4, 3.5e-4, 1e-4                             # VIP 3 per leg, slip 1 bp (fractions)
MAKER_REB, TAKER_REB = MAKER * 0.9, TAKER * 0.9                       # V3: the engine's 10 % rebate


def up_levels(e8: int) -> np.ndarray:
    """ceil(e x (1 + b)): a print p triggers when p >= level."""
    return -((-(int(e8) * (BP + UP_BP))) // BP)


def dn_levels(e8: int, strict: bool) -> np.ndarray:
    """strict: a print fills the take when p <= level (p x BP < e x (BP - b)); touch: p <= floor(e x (1 - b))."""
    n = int(e8) * (BP - T_BP)
    return (-((-n) // BP) - 1) if strict else (n // BP)


def vectors(t: np.ndarray, p: np.ndarray, b: np.ndarray, ent: int, e8: int) -> dict:
    """first-passage vectors of one window; t / p / b = the prints strictly after `ent` and before ent + 24 h, b = the exit-side flag of the store (True = a print the engine's market exit may fill on)."""
    n = len(t)
    out = dict(up_trig=np.full(len(UP_BP), -1, np.int64), up_fill_off=np.full(NS, -1, np.int64), up_fill_px=np.zeros(NS, np.int64),
               dn_strict=np.full(NT, -1, np.int64), dn_touch=np.full(NT, -1, np.int64), tx_off=np.full(3, -1, np.int64), tx_px=np.zeros(3, np.int64))
    if n == 0:
        return out
    cmax = np.maximum.accumulate(p)
    cmin_neg = -np.minimum.accumulate(p)                              # non-decreasing
    iu = np.searchsorted(cmax, up_levels(e8), side="left")
    hit = iu < n
    iuc = np.minimum(iu, n - 1)
    out["up_trig"] = np.where(hit, t[iuc] - ent, -1)
    xi = np.nonzero(b)[0]
    tx = t[xi]
    if len(xi):
        kk = np.searchsorted(tx, t[iuc[:NS]] + LAT, side="left")
        fi = np.where(kk < len(xi), xi[np.minimum(kk, len(xi) - 1)], n - 1)
    else:
        fi = np.full(NS, n - 1)
    out["up_fill_off"] = np.where(hit[:NS], t[fi] - ent, -1)
    out["up_fill_px"] = np.where(hit[:NS], p[fi], 0)
    for key, strict in (("dn_strict", True), ("dn_touch", False)):
        idn = np.searchsorted(cmin_neg, -dn_levels(e8, strict), side="left")
        out[key] = np.where(idn < n, t[np.minimum(idn, n - 1)] - ent, -1)
    for h in range(3):
        j = int(np.searchsorted(tx, ent + H_MS[h], side="left")) - 1
        j = int(xi[j]) if j >= 0 else int(np.searchsorted(t, ent + H_MS[h], side="left")) - 1
        if j >= 0:
            out["tx_off"][h], out["tx_px"][h] = t[j] - ent, p[j]
    return out


def stamps(rows: np.ndarray, ent: int, e8: int) -> tuple:
    """funding stamps ent < stamp ms < ent + 24 h of the engine's rows (abs_min, rate_e8, mark_e8): (offsets padded INF, values padded 0, n); value = rate x mark / e."""
    off = np.full(KS, INF, np.int64)
    val = np.zeros(KS)
    if len(rows) == 0:
        return off, val, 0
    ms = rows[:, 0] * 60_000
    m = (ms > ent) & (ms < ent + H_MS[2])
    k = int(m.sum())
    if k > KS:
        raise ValueError(f"more than {KS} funding stamps in one window")
    off[:k] = ms[m] - ent
    val[:k] = rows[m, 1] / 1e8 * rows[m, 2] / float(e8)
    return off, val, k


def stack(recs: list) -> dict:
    """list of per-window dicts -> arrays (one row per window)."""
    return {k: np.stack([r[k] for r in recs]) for k in recs[0]}


def eval_cell(G: dict, ti, sj, h: int, take: str = "strict", liq: int = 0, maker: float = MAKER, taker: float = TAKER) -> dict:
    """one cell for all windows of G. ti / sj = index into T_BP / S_BP or None (no take / no stop); h = horizon index; take 'strict' | 'touch'; liq 0 (1,90) | 1 (1,95).
    Returns net (fraction, funding NOT included), fund (fraction), kind (0 take, 1 stop, 2 liquidation, 3 time), off (exit offset ms), ties, inlat, ok."""
    Hm = H_MS[h]
    n = len(G["e8"])
    e = G["e8"].astype(float)

    def lim(x):
        return np.where((x >= 0) & (x < Hm), x, INF)

    tT = lim(G["dn_" + take][:, ti]) if ti is not None else np.full(n, INF, np.int64)
    tS = lim(G["up_trig"][:, sj]) if sj is not None else np.full(n, INF, np.int64)
    tL = lim(G["up_trig"][:, NS + liq])
    first = np.minimum(np.minimum(tT, tS), tL)
    live = first < INF
    isL = (tL == first) & live
    isS = ~isL & (tS == first) & live
    isT = ~isL & ~isS & (tT == first) & live
    txo, txp = G["tx_off"][:, h], G["tx_px"][:, h].astype(float)
    if sj is not None:
        fo, fp = G["up_fill_off"][:, sj], G["up_fill_px"][:, sj].astype(float)
        late = (fo >= Hm) | (fo < 0)                                  # the fill falls beyond the horizon: the time-exit print
        fo, fp = np.where(late, txo, fo), np.where(late, txp, fp)
    else:
        fo, fp = np.zeros(n, np.int64), np.zeros(n)
    liqS = isS & (tL <= fo)                                           # the liquidation print is not after the stop fill
    isL |= liqS
    isS &= ~liqS
    Tf = T_BP[ti] / BP if ti is not None else 0.0
    c1s = fp / e * (1 + SLIP)
    c1x = txp / e * (1 + SLIP)
    net = np.where(isL, -(1 + taker), np.where(isS, 1 - c1s - taker - taker * c1s,
                   np.where(isT, Tf - taker - maker * (1 - Tf), 1 - c1x - taker - taker * c1x)))
    off = np.where(isL, tL, np.where(isS, fo, np.where(isT, tT, txo)))
    kind = np.where(isL, 2, np.where(isS, 1, np.where(isT, 0, 3))).astype(np.int8)
    cnt = (G["fund_off"] < off[:, None]).sum(1)
    cum = G["fund_cum"] if "fund_cum" in G else np.concatenate([np.zeros((n, 1)), np.cumsum(G["fund_val"], axis=1)], axis=1)
    fund = cum[np.arange(n), cnt]
    ties = (tT == tS) & (tT < INF)
    inlat = (kind == 1) & (tT > tS) & (tT <= fo) & (tT < INF)
    ok = G["full"][:, h].astype(bool) & (txo >= 0)
    return dict(net=net, fund=fund, kind=kind, off=off, ties=ties, inlat=inlat, ok=ok)
