#!/usr/bin/env python3
"""TK-1107 R21: the stored vendor book windows of the paper bot's trades (TK-939 `fwd/w/*.npz`, +-60 s around the entry t_in) as the forward depth check.

  r21_bot_books.py <fwd dir> <out.md>

Replays the stored diff stream (init book + updates, u_t <= t_in) to the bot's entry, reads the bid / ask $ within 1 % of the mid and the spread, and compares with the depth rule of R6 / R7
(size = min(deposit, k x ask $); the < 25 k$ bid bucket).  Depth in $ = price x qty summed over the levels within 1 % of the mid (units as TK-984 side_depth).
"""
import json
import sys

import numpy as np


def book_at(z, t):
    b = dict(zip(z["init_b_px"].tolist(), z["init_b_q"].tolist()))
    a = dict(zip(z["init_a_px"].tolist(), z["init_a_q"].tolist()))
    ut, ub, up, uq = z["u_t"], z["u_bid"], z["u_px"], z["u_qty"]
    for i in range(len(ut)):
        if ut[i] > t:
            continue
        d = b if ub[i] else a
        if uq[i] <= 0:
            d.pop(float(up[i]), None)
        else:
            d[float(up[i])] = float(uq[i])
    return b, a


def depth(b, a):
    bb, aa = max(b), min(a)
    mid = (bb + aa) / 2
    bid = sum(p * q for p, q in b.items() if p >= mid * 0.99)
    ask = sum(p * q for p, q in a.items() if p <= mid * 1.01)
    return bid, ask, (aa - bb) / mid * 1e4


def main(fwd, out):
    meta = [json.loads(ln) for ln in open(f"{fwd}/meta.jsonl", encoding="utf-8")]
    meas = {(m["sym"], m["t_in"]): m for m in (json.loads(ln) for ln in open(f"{fwd}/measures.jsonl", encoding="utf-8"))}
    rows = []
    for m in meta:
        z = np.load(f"{fwd}/w/{m['sym']}-{m['t_ms']}.npz")
        b, a = book_at(z, int(m["t_in"]))
        bid, ask, spr = depth(b, a)
        mm = meas.get((m["sym"], str(m["t_in"])), {})
        vessel = "stop" if m["kind"] == "stop" else ("small" if float(m["pnl"]) < 0 else "win")
        rows.append(dict(sym=m["sym"], day=m["day"], kind=m["kind"], vessel=vessel, pnl=float(m["pnl"]), bid=bid, ask=ask, spr=spr, Zb_t=mm.get("Zb_t", ""), Za_t=mm.get("Za_t", "")))
    L = []
    P = L.append
    P("# TK-1107 R21 — the stored book windows of the paper bot's 18 trades as the forward depth check\n")
    P("Seen data (these 18 trades are all in the 14.11–10.12 window: signals 19.11–06.12.2026, so they are the unseen days of the base and used up once read). Source: TK-939 `fwd/w/*.npz` "
      "(init book + diff stream, ±60 s around the entry `t_in`), replayed here to `t_in`; depth in $ within 1 % of the mid (price × qty); `pnl` = the bot's paper result in $ (net × 5, 500 $ deposit). Label: измерено. "
      "Not live: the vendor book arrives about 10 min late.\n")
    P("| coin | day | exit kind · vessel | pnl $ | bid $ within 1 % | ask $ within 1 % | spread bps | TK-939 Zb_t | TK-939 Za_t | k 0.15 × ask $ | cap binds at 500 $ | at 2 500 $ |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        k15 = 0.15 * r["ask"]
        P(f"| {r['sym']} | {r['day']} | {r['kind']} · {r['vessel']} | {r['pnl']:+.2f} | {r['bid']:,.0f} | {r['ask']:,.0f} | {r['spr']:.1f} | {r['Zb_t']} | {r['Za_t']} | {k15:,.0f} | {'yes' if k15 < 500 else 'no'} | {'yes' if k15 < 2500 else 'no'} |")
    n = len(rows)
    P(f"\nCounts (n = {n}): vessels stops {sum(r['vessel'] == 'stop' for r in rows)} · small minuses {sum(r['vessel'] == 'small' for r in rows)} · wins {sum(r['vessel'] == 'win' for r in rows)}; "
      f"bid < 25 k$ in {sum(r['bid'] < 25e3 for r in rows)} trades (pnl of those {sum(r['pnl'] for r in rows if r['bid'] < 25e3):+.2f} $); ask < 25 k$ in {sum(r['ask'] < 25e3 for r in rows)}; "
      f"cap binds at k 0.15 and 2 500 $ in {sum(0.15 * r['ask'] < 2500 for r in rows)} trades, at k 0.10 in {sum(0.10 * r['ask'] < 2500 for r in rows)}, at 500 $ and k 0.15 in {sum(0.15 * r['ask'] < 500 for r in rows)}.")
    P(f"Σ pnl of the 18 on the bot: {sum(r['pnl'] for r in rows):+.2f} $ ({sum(r['pnl'] for r in rows) / 5:+.2f} % of 500 $). Legs for R19 (a pilot of real fills): 18 trades × about 3.2 legs ≈ {18 * 3.2:.0f} (модель); the stored windows hold the book and the tape, not the fills of the bot's own orders.")
    P("\nWhat this does not give: the fills (a paper bot), the depth at the exit legs, a live feed (the book arrives about 10 min late), and n = 18 is below the 30 the TK-989 tables use for any class verdict.")
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:3])
