#!/usr/bin/env python3
"""TK-984 part B: every covered base trade replayed at the size ladder on the captured book + tape (sim984 rules).

  nice -n 19 python3 cap984.py <trades.jsonl> <bookdir> <out.csv>          (srv; numpy)

One row per (trade key, size): size_usd (position = both lots), net / gross / fees / funding $, filled entry $, flags, take qty filled
share, entry vwap vs the engine entry (bps), liquidity of the coin at entry (bid $ within 1 % of the mid, spread bps), the engine net
× size / 500 (same trade); the decomposition net_m (engine fills at this size = engine × k) → net_e (+ book entry) → net_et
(+ book takes) → net (+ book exits). Size 500 = the identity gate I2; `mirror` columns = gate I1 (engine fills through this accounting).
Trades: one per (sym, sig) — a trade of both cells is replayed once (identical order logs asserted).
"""
import csv
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sim984 as S  # noqa: E402

SIZES = (500, 2_500, 5_000, 10_000, 25_000, 50_000, 100_000, 250_000)
ROLES = {"e1", "e2", "stop", "rt"} | {f"take{i}" for i in range(1, 9)}


def book_fn(z, tape):
    caps = {int(t): i for i, t in enumerate(z["cap_t"])}
    ob, oa = z["cap_off_b"], z["cap_off_a"]
    cache = {}

    def book_at(T):
        if T in cache:
            return cache[T]
        i = caps[T]
        bids = list(zip(z["bp"][ob[i]:ob[i + 1]].tolist(), z["bq"][ob[i]:ob[i + 1]].tolist()))
        asks = list(zip(z["ap"][oa[i]:oa[i + 1]].tolist(), z["aq"][oa[i]:oa[i + 1]].tolist()))
        cache[T] = S.freshen(bids, asks, tape, int(z["cap_tb"][i]), T)
        return cache[T]

    return book_at


def liq(bids, asks):
    if not bids or not asks:
        return float("nan"), float("nan")
    mid = (bids[0][0] + asks[0][0]) / 2
    dep = sum(p / S.PX * q / S.QX for p, q in bids if p >= mid * 0.99)
    return dep, (asks[0][0] - bids[0][0]) / mid * 1e4


def main(src, bookdir, dst):
    meta = {}
    for ln in open(f"{bookdir}/meta.jsonl"):
        m = json.loads(ln)
        meta[(m["sym"], m["sig"])] = m
    seen = {}
    for ln in open(src):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        if key in seen:
            assert seen[key]["orders"] == t["orders"] and seen[key]["net"] == t["net"], key
            continue
        seen[key] = t
    cols = ["sym", "sig", "day", "kind", "status", "size", "net", "gross", "fees", "funding", "ent_usd", "exh_ent", "exh_exit", "take_q", "take_fill",
            "ent_slip_bps", "eng_net", "net_m", "net_e", "net_et", "mirror_dg", "mirror_df", "dep1_usd", "spread_bps", "exit_slip_bps", "xspread_bps", "net_xa", "xgap_mkt", "xgap_bb"]
    n_ok = 0
    with open(dst, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(cols)
        for key, t in sorted(seen.items(), key=lambda kv: kv[1]["ent"]):
            roles = {o[2] for o in t["orders"]}
            assert roles <= ROLES, (key, roles - ROLES)
            lots = S.parse(t["orders"])
            g, fe = S.engine_mirror(lots)
            dg, df = g - t["gross"], fe - t["fees"]
            m = meta.get(key)
            st = "nodata" if t["day"] < "2025-06-28" else (m or {}).get("status", "missing")
            base = [t["sym"], t["sig"], t["day"], t["kind"], st]
            if st != "ok":
                w.writerow(base + [0] + [""] * 14 + [f"{dg:.3e}", f"{df:.3e}", "", "", "", "", "", "", ""])
                continue
            z = np.load(f"{bookdir}/b/{t['sym']}-{t['sig']}.npz")
            tape = list(zip(z["tt"].tolist(), z["tp"].tolist(), z["tq"].tolist(), z["tbm"].tolist())) if "tt" in z else []
            book_at = book_fn(z, tape)
            dep, spr = liq(*book_at(t["ent"]))
            # diagnostic for I2: the widest fresh spread at the engine's market exit ms (stale asks after a sweep, prereg «not added»)
            xs = [liq(*book_at(ms))[1] for ms in sorted({m for L in lots.values() for m, *_ in L.mkt})]
            xspr = max((x for x in xs if x == x), default=float("nan"))
            n_ok += 1
            for size in SIZES:
                k = size / 500
                fund = t["funding"] * k
                steps = [S.simulate(lots, book_at, tape, k, *fl) for fl in ((False, False, False), (True, False, False), (True, True, False))]
                nm, ne, net_ = (x["gross"] - x["fees"] + fund for x in steps)
                r = S.simulate(lots, book_at, tape, k)
                net = r["gross"] - r["fees"] + fund
                ra = S.simulate(lots, book_at, tape, k, exit_anchor=True)  # amendment 3: exit-anchored line
                net_xa = ra["gross"] - ra["fees"] + fund
                e1 = lots[min(lots)]
                vw0 = next(x[3] for x in r["legs"] if x[0] == "ent")
                slip = (e1.ent_px - vw0) / e1.ent_px * 1e4  # + = our sell is worse than the engine's
                w.writerow(base + [size, f"{net:.6f}", f"{r['gross']:.6f}", f"{r['fees']:.6f}", f"{fund:.6f}", f"{r['ent_usd']:.2f}", int(r["exh_ent"]),
                                   int(r["exh_exit"]), f"{r['take_q']:.6g}", f"{r['take_fill']:.6g}", f"{slip:.3f}", f"{t['net'] * k:.6f}", f"{nm:.6f}", f"{ne:.6f}", f"{net_:.6f}",
                                   f"{dg:.3e}", f"{df:.3e}", f"{dep:.0f}", f"{spr:.3f}",
                                   f"{r['xslip_w'] / r['xslip_q']:.3f}" if r["xslip_q"] > 0 else "", f"{xspr:.3f}", f"{net_xa:.6f}", f"{r['xgap_mkt']:.6f}", f"{r['xgap_bb']:.6f}"])
    print(f"{len(seen)} trades, {n_ok} replayed -> {dst}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
