#!/usr/bin/env python3
"""TK-891 (В-257): the «Сделки» line c5n (data/trades-c5n/index.json, days from 25.11) against the «Бот · база + ночь + перегретая» tab (data/bot/bot-c.json, closed items, $ at the 1 500 $ position):
same set of trades, entry / exit time to the ms, kind, P&L ($ at 3 = page engine $ × 3). МПП / МПУ: «Сделки» counts them AFTER fees and funding (TK-856), the «Бот» tab before (tk855_mock2.path_ext, "no fees"), so
for the same path bot − page = the trade's fees + funding × 3 ≥ 0, equal for МПП and МПУ (±0,02, two-decimal rounding of the bot). stdlib, srv.   python3 bot_vs_page.py [<page /data/pages/ml>]"""
import json
import sys

page = sys.argv[1] if len(sys.argv) > 1 else "/data/pages/ml"
idx = json.load(open(f"{page}/data/trades-c5n/index.json"))
c = {k: i for i, k in enumerate(idx["cols"])}
bot = json.load(open(f"{page}/data/bot/bot-c.json"))
items = [x for x in bot["items"] if x["state"] == "closed"]
lo = min(x["entry"] for x in items)
pg = {(t[c["sym"]], t[c["entry_ms"]]): t for t in idx["trades"] if t[c["entry_ms"]] >= lo}
bt = {(x["sym"], x["entry"]): x for x in items}
bad, shifts = [], []
for k in sorted(set(pg) | set(bt), key=lambda k: k[1]):
    t, x = pg.get(k), bt.get(k)
    if t is None or x is None:
        bad.append((k, "only page" if x is None else "only bot"))
        continue
    d = [n for n, a, b, tol in (("exit_ms", t[c["exit_ms"]], x["exit"], 0), ("kind", t[c["kind"]], x["kind"], None), ("pnl", t[c["pnl"]] * 3, x["usd3"], 0.011)) if (a != b if tol is None else abs(a - b) > tol)]
    sp, su = x["mpp3"] - t[c["mfe"]] * 3, x["mpu3"] - t[c["mae"]] * 3      # the fees + funding of the trade at 3
    if sp < -0.011 or su < -0.011 or abs(sp - su) > 0.02:
        d.append("mpp/mpu shift")
    shifts.append(round((sp + su) / 2, 3))
    if d:
        bad.append((k, d, [t[c["exit_ms"]], t[c["kind"]], round(t[c["pnl"]] * 3, 3), round(t[c["mfe"]] * 3, 3), round(t[c["mae"]] * 3, 3)], [x["exit"], x["kind"], x["usd3"], x["mpp3"], x["mpu3"]]))
print(f"page c5n from the bot's first closed trade vs bot-c.json: page {len(pg)} · bot {len(bt)} · differing {len(bad)} · МПП / МПУ shift (fees + funding, $ at 3) {min(shifts) if shifts else None}…{max(shifts) if shifts else None}")
for b in bad:
    print("  ", b)
