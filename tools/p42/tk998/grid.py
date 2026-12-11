#!/usr/bin/env python3
"""TK-998: stop combinations on the STORED engine cells — hard stop {2,5 4 10 %} x stalled exit {off, A, B, C} x take {m1, m2}, + price-alone twins + descriptive pack D1-D3.
Pre-registration: Chronicle PS-1367 (`kb/task/TK-998/prereg.md`). Stored trades + stored 1-s tape only, NO engine run (the tape covers every trade to entry + 600 s).

  TK991_TICKFIX=/data/tk991/entry_sec.json python3 grid.py /data/tk985/p3/run /data/tk991/tape75 <out.json>      (srv; /data/tk985/code-s1b-a3 and /data/tk991/code on the path)

Stalled exit = a market exit of lot 1 (the only open lot while the level is untouched) at the end of a 1-s bar, fill = first trade after the boundary + 4 ms (tape `xp`), engine fees (`ev_cf.FT`), + C bps a market leg.
A cell's stored first-come trades are kept as stored unless the rule fires while the stored trade is still open. Money = % of the deposit (stored pnl x5 / 25), position = deposit.
"""
from __future__ import annotations

import collections
import datetime as dt
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk985/code-s1b-a3")
sys.path.insert(0, "/data/tk991/code")
import ev_cf as C  # noqa: E402
import ev_tape as T  # noqa: E402
import lib as K  # noqa: E402

MONTHS = {"2025": 5.0, "2026": 11.0}                     # calendar months of the stored surfaces (Aug-Dec 2025, Jan 1 - Nov 13 2026) as part3.md
LAST_DAY = "2026-11-13"                                   # isolation: nothing entered after 13.11.2026 (n1 / fwd windows have no tape)
STOPS = ("2p5", "4p0", "10p0")
TAKES = ("1", "2")
VARS = ("off", "A", "B", "C", "TA", "TB", "TC")
TOT = 5e8
MFE_BPS = 10.0
AGAINST = 0.005
CBPS = 1.0
UTC = dt.timezone.utc


def cell_name(line: str, s: str, m: str) -> str:
    if s == "2p5" and m == "1":
        return "x_e25_cn" if line == "K0N" else "k5n_e25"
    return f"{'cn' if line == 'K0N' else 'k5'}_s{s}_m{m}"


def day_of(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, UTC).date().isoformat()


def lot1(r: dict):
    """(size_e6, ent_px) of lot 0 from the order log."""
    for o in r["orders"]:
        if o[0] == 0 and o[1] == "e1" and o[2] == "fill":
            return o[5], float(o[4])
    return None


def lot_cash(e: float, px: float, size: float) -> float:
    u = size / 1e6
    return -C.FT * u + (e - px) / e * u - C.FT * u * px / e


def fire_bar(t: K.Trade, r: dict, var: str):
    """(bar b, decision ms) or None. State bars i0 .. b; alive = decision second < the stored exit of the cell."""
    ent = r["ent_px"] / 1e8
    lo, last = t.px["lo"], t.px["last"]
    n = len(lo)
    i0, ke = t.i0, t.ke
    if i0 >= n - 1:
        return None
    tch = np.flatnonzero(lo[i0:] <= t.L)
    touch = i0 + int(tch[0]) if len(tch) else n          # first bar whose low touched the level
    lim = min(touch, n - 1, max(i0, int((r["ext"] // 1000) - t.b0)))   # last usable bar b (b + 1 must exist, decision before the stored exit)

    def ok_alive(b: int) -> bool:
        return (t.b0 + b + 1) * 1000 < r["ext"]

    if var in ("A", "B"):
        b = ke + (300 if var == "A" else 600)
        if b >= lim or b < i0 or not ok_alive(b):
            return None
        mfe = (ent - float(lo[i0:b + 1].min())) / ent * 1e4
        return (b, (t.b0 + b + 1) * 1000) if mfe < MFE_BPS else None
    if var in ("TA", "TB"):
        b0 = ke + (300 if var == "TA" else 600)
        for b in range(max(b0, i0), lim):
            if not ok_alive(b):
                return None
            if last[b] >= ent:
                return b, (t.b0 + b + 1) * 1000
        return None
    start = ke + 300 if var == "C" else i0
    for b in range(max(start, i0), lim):
        if not ok_alive(b):
            return None
        if last[b] >= ent * (1.0 + AGAINST):
            return b, (t.b0 + b + 1) * 1000
    return None


def apply(t: K.Trade, r: dict, var: str, cbps: float):
    """outcome of one stored trade under `var`: dict(pnl %, ext ms, fired)."""
    base = r["pnl"] / 25.0
    out = dict(pnl=base, ext=r["ext"], ent=r["ent"], kind=r["kind"], cl=r["cl"], ocl=r["cl"], fired=False, mo=r["mo"], sym=r["sym"], day=r["day"])
    if var == "off" or t is None:
        return out
    fb = fire_bar(t, r, var)
    l1 = lot1(r)
    if fb is None or l1 is None:
        return out
    b, _ = fb
    xp, xt = t.z["xp"], t.z["xt"]
    if b + 1 < len(xp) and xp[b + 1] > 0:
        px, ms = float(xp[b + 1]), int(xt[b + 1])
    else:
        px, ms = float(t.z["last"][-1]), int(t.b0 * 1000 + len(t.z["last"]) * 1000)
    size, e = l1
    cash = 5.0 * lot_cash(e, px, size)
    frac = min(1.0, max(0.0, (ms - r["ent"]) / max(1, r["ext"] - r["ent"])))
    fund = r["fund"] * frac
    pnl = (cash + fund) / 25.0 - 0.01 * cbps * (size * 1.0 / TOT)
    out.update(pnl=pnl, ext=ms, fired=True, kind="stalled", cl="win" if pnl > 0 else "small")
    return out


def d3_n(sl: dict, sk: str) -> int:
    return len(sl[sk]["1"])


def longest_run(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def metrics(rows: list, period: str) -> dict:
    n = len(rows)
    out = dict(n=n)
    for c in ("stop", "small", "win"):
        sel = [x for x in rows if x["cl"] == c]
        out[c] = (len(sel), sum(x["pnl"] for x in sel))
    tail = [x for x in rows if x["pnl"] < -2.5]
    out["tail"] = (len(tail), sum(x["pnl"] for x in tail))
    tot = sum(x["pnl"] for x in rows)
    out["sum"] = tot
    out["pp"] = tot / MONTHS[period]
    losses = [x for x in rows if x["pnl"] <= 0]
    wins = [x for x in rows if x["pnl"] > 0]
    out["wr"] = 100.0 * len(wins) / n if n else 0.0
    out["rr"] = (np.mean([x["pnl"] for x in wins]) / abs(np.mean([x["pnl"] for x in losses]))) if wins and losses else None
    ordx = sorted(rows, key=lambda x: x["ext"])
    out["max_stops_row"] = longest_run([x["cl"] == "stop" for x in ordx])
    out["max_minus_row"] = longest_run([x["pnl"] <= 0 for x in ordx])
    # daily curve by exit day, over the calendar days of the period
    days = sorted({x["day"] for x in rows} | {day_of(x["ext"]) for x in rows})
    if days:
        d0, d1 = dt.date.fromisoformat(days[0]), dt.date.fromisoformat(days[-1])
        span = (d1 - d0).days + 1
        daily = np.zeros(span)
        for x in rows:
            daily[(dt.date.fromisoformat(day_of(x["ext"])) - d0).days] += x["pnl"]
        cum = np.cumsum(daily)
        hi, last_hi, gap = 0.0, -1, 0
        for i, v in enumerate(cum):
            if v > hi + 1e-12:
                gap = max(gap, i - last_hi)
                hi, last_hi = v, i
        gap = max(gap, span - 1 - last_hi)
        out["rehigh"] = gap
        sd = daily.std(ddof=1) if span > 1 else 0.0
        out["sharpe"] = float(daily.mean() / sd * np.sqrt(365)) if sd > 0 else None
    out["months"] = {}
    for mo in sorted({x["mo"] for x in rows}):
        sel = [x for x in rows if x["mo"] == mo]
        out["months"][mo] = {c: (sum(1 for x in sel if x["cl"] == c), sum(x["pnl"] for x in sel if x["cl"] == c)) for c in ("stop", "small", "win")}
        out["months"][mo]["tail"] = (sum(1 for x in sel if x["pnl"] < -2.5), sum(x["pnl"] for x in sel if x["pnl"] < -2.5))
        out["months"][mo]["sum"] = sum(x["pnl"] for x in sel)
    return out


def account_rule(rows: list) -> list:
    """after the 2nd hard stop (exit time, UTC calendar month) no new entries until the month ends."""
    stops = sorted(x["ext"] for x in rows if x["cl"] == "stop")
    t2 = {}
    cnt = collections.Counter()
    for ms in stops:
        m = day_of(ms)[:7]
        cnt[m] += 1
        if cnt[m] == 2:
            t2[m] = ms
    return [x for x in rows if not (day_of(x["ent"])[:7] in t2 and x["ent"] >= t2[day_of(x["ent"])[:7]])]


def main(root: str, tape: str, outp: str):
    trades = {}
    for t in K.load_trades(root, tape):
        trades.setdefault(t.id, t)
    res = dict(gates={}, cells={}, d1={}, d3={})
    cache = {}
    g1 = []
    # ---- grid
    for line in ("K0N", "K5N"):
        for s in STOPS:
            for m in TAKES:
                cn = cell_name(line, s, m)
                allrows = [r for r in T.load_cell(root, cn) if r["day"] <= LAST_DAY]
                rows = [r for r in allrows if r["fc"]]
                cache[(line, s, m)] = rows
                if (s, m) == ("2p5", "1"):
                    for r in rows:
                        if r["kind"] == "stop" and lot1(r) and not any(o[0] != 0 and o[2] == "fill" for o in r["orders"]):
                            fl = [o for o in r["orders"] if o[1] == "stop" and o[2] == "fill" and o[0] == 0]
                            if fl:
                                size, e = lot1(r)
                                g1.append(abs(5.0 * lot_cash(e, float(fl[-1][4]), size) + r["fund"] - r["pnl"]))
                for var in VARS:
                    for cb in (1.0, 5.0):
                        if cb == 5.0 and var in ("off",):
                            continue
                        outs = [apply(trades.get(f"{r['sym']}-{r['sig']}"), r, var, cb) for r in rows]
                        for per in ("2025", "2026"):
                            sel = [o for o in outs if (o["mo"] < "2026") == (per == "2025")]
                            if cb == 5.0:
                                res["cells"].setdefault(f"{line}|{s}|{m}|{var}|{per}", {})["pp_c5"] = sum(o["pnl"] for o in sel) / MONTHS[per]
                                continue
                            mt = metrics(sel, per)
                            ar = account_rule(sel)
                            mt["acct_sum"], mt["acct_pp"], mt["acct_n"] = sum(o["pnl"] for o in ar), sum(o["pnl"] for o in ar) / MONTHS[per], len(ar)
                            fired = [o for o in sel if o["fired"]]
                            mt["fires"] = len(fired)
                            mt["fires_orig"] = {c: sum(1 for o in fired if o["ocl"] == c) for c in ("stop", "small", "win")}
                            # robustness (added after the first read, descriptive): freed slots refilled — first-come re-run on ALL stored rows of the cell with the modified exits; rows that were not first-come keep their stored outcome
                            mod = {(o["sym"], o["ent"]): o for o in outs}
                            busy, rf = -1, []
                            for r in allrows:
                                o = mod.get((r["sym"], r["ent"])) or dict(pnl=r["pnl"] / 25.0, ext=r["ext"], ent=r["ent"], mo=r["mo"])
                                if r["ent"] >= busy:
                                    busy = o["ext"]
                                    if (r["mo"] < "2026") == (per == "2025"):
                                        rf.append(o)
                            mt["refill_pp"], mt["refill_n"] = sum(o["pnl"] for o in rf) / MONTHS[per], len(rf)
                            mt["no_tape"] = sum(1 for r in rows if (r["mo"] < "2026") == (per == "2025") and f"{r['sym']}-{r['sig']}" not in trades)
                            res["cells"].setdefault(f"{line}|{s}|{m}|{var}|{per}", {}).update(mt)
    res["gates"]["G1_stop_cash_max_abs_err"] = max(g1) if g1 else None
    res["gates"]["G1_n"] = len(g1)
    # ---- D1: how often a wide stop is reached (path of the 10 % cell)
    for line in ("K0N", "K5N"):
        rows = sorted(cache[(line, "10p0", "1")], key=lambda r: r["ent"])
        for per in ("2025", "2026"):
            sel = [r for r in rows if (r["mo"] < "2026") == (per == "2025")]
            recs = []
            for r in sel:
                t = trades.get(f"{r['sym']}-{r['sig']}")
                if t is None:
                    recs.append(dict(r=r, mae=None, cov=False))
                    continue
                ent = r["ent_px"] / 1e8
                hi = t.px["hi"]
                xe = min(len(hi) - 1, int(r["ext"] // 1000 - t.b0))
                mae = (float(hi[t.i0:xe + 1].max()) / ent - 1.0) * 100.0 if xe >= t.i0 else 0.0
                recs.append(dict(r=r, mae=mae, cov=(t.b0 + len(hi)) * 1000 >= r["ext"]))
            d1 = {}
            for x in (2.5, 4.0, 6.0, 10.0):
                reach = [(c["mae"] is not None and c["mae"] >= x) or (c["r"]["kind"] == "stop" and x <= 10.0) for c in recs]
                by_mo = collections.Counter(c["r"]["mo"] for c, f in zip(recs, reach) if f)
                tot_mo = collections.Counter(c["r"]["mo"] for c in recs)
                ts = [c["r"]["ent"] for c, f in zip(recs, reach) if f]
                w30 = 0
                for i, a in enumerate(ts):
                    w30 = max(w30, sum(1 for b in ts[i:] if b < a + 30 * 86_400_000))
                d1[str(x)] = dict(n=sum(reach), of=len(recs), by_month=dict(by_mo), trades_by_month=dict(tot_mo), worst_month=(max(by_mo.items(), key=lambda kv: kv[1]) if by_mo else None),
                                  max_row=longest_run(reach), max_30d=w30, list=[(c["r"]["sym"], c["r"]["day"], round(c["mae"], 2) if c["mae"] is not None else None, c["r"]["kind"], round(c["r"]["pnl"] / 25.0, 2)) for c, f in zip(recs, reach) if f])
            d1["uncovered"] = sum(1 for c in recs if not c["cov"] and c["mae"] is not None)
            d1["no_tape"] = sum(1 for c in recs if c["mae"] is None)
            res["d1"][f"{line}|{per}"] = d1
    # ---- D3: stop slippage + largest rises over the stored tape
    life = {str(s): {} for s in (2.5, 4.0, 10.0)}                  # exit (ms) of every stored trade in the cell whose hard stop is s: the stop exists only while the trade is open
    for line in ("K0N", "K5N"):
        for sk, sv in (("2.5", "2p5"), ("4.0", "4p0"), ("10.0", "10p0")):
            for r in T.load_cell(root, cell_name(line, sv, "1")):
                if r["day"] <= LAST_DAY:
                    kk = f"{r['sym']}-{r['sig']}"
                    life[sk][kk] = max(life[sk].get(kk, 0), r["ext"])
    sl = {str(s): {k: [] for k in ("1", "5", "30", "mx30")} for s in (2.5, 4.0, 10.0)}
    cens = {str(s): 0 for s in (2.5, 4.0, 10.0)}
    r1, r5 = [], []
    for t in trades.values():
        hi, lo, last = t.px["hi"], t.px["lo"], t.px["last"]
        ent = t.ent_px / 1e8
        n = len(hi)
        day = day_of((t.b0 + 1) * 1000 + 0)
        occ = (hi / np.maximum(lo, 1e-30) - 1.0)
        k = int(np.argmax(occ))
        r1.append((float(occ[k]) * 100, t.sym, day_of((t.b0 + k) * 1000), k))
        w = 5
        if n >= w:
            mn = np.minimum.reduce([lo[i:n - w + 1 + i] for i in range(w)])
            rise = hi[w - 1:] / np.maximum(mn, 1e-30) - 1.0
            k5 = int(np.argmax(rise))
            r5.append((float(rise[k5]) * 100, t.sym, day_of((t.b0 + k5 + w - 1) * 1000), k5))
        for s in (2.5, 4.0, 10.0):
            lvl = ent * (1.0 + s / 100.0)
            ext = life[str(s)].get(t.id)
            if ext is None:
                continue
            xe = min(n - 1, int(ext // 1000 - t.b0))
            idx = np.flatnonzero(hi[t.i0:xe + 1] >= lvl)
            if len(idx) == 0:
                continue
            b = t.i0 + int(idx[0])
            if b + 30 > n - 1:
                cens[str(s)] += 1
                continue
            for kk in (1, 5, 30):
                sl[str(s)][str(kk)].append(((float(last[b + kk]) / lvl - 1.0) * 100, t.sym, day_of((t.b0 + b) * 1000)))
            sl[str(s)]["mx30"].append(((float(hi[b:b + 31].max()) / lvl - 1.0) * 100, t.sym, day_of((t.b0 + b) * 1000)))
    d3 = {}
    for s, dd in sl.items():
        d3[s] = dict(censored=cens[s], n=len(dd["1"]))
        for kk, v in dd.items():
            vals = sorted(v, key=lambda x: -x[0])
            d3[s][kk] = dict(median=float(np.median([x[0] for x in v])) if v else None, worst5=[round(x[0], 3) for x in vals[:5]], worst=(vals[0][1], vals[0][2], round(vals[0][0], 3)) if vals else None)
    eng = {}                                                        # realized slippage of the engine's own stop fills: fill price vs the stop price in force (short: above = worse), % of the price
    for sk, sv in (("2.5", "2p5"), ("4.0", "4p0"), ("10.0", "10p0")):
        seen = {}
        for line in ("K0N", "K5N"):
            for r in T.load_cell(root, cell_name(line, sv, "1")):
                if r["day"] > LAST_DAY or r["kind"] != "stop":
                    continue
                places = {}
                for o in sorted(r["orders"], key=lambda o: o[3]):
                    if o[1] == "stop" and o[2] in ("place", "reprice"):
                        places[o[0]] = o[4]
                    elif o[1] == "stop" and o[2] == "fill" and o[0] in places and places[o[0]] > 0:
                        seen[(r["sym"], r["sig"], o[0])] = ((o[4] / places[o[0]] - 1.0) * 100, r["sym"], r["day"])
        vals = sorted(seen.values(), key=lambda x: -x[0])
        eng[sk] = dict(n=len(vals), median=float(np.median([x[0] for x in vals])) if vals else None, worst5=[round(x[0], 3) for x in vals[:5]], worst=(vals[0][1], vals[0][2], round(vals[0][0], 3)) if vals else None,
                       beyond_tape=sum(1 for _ in vals) - d3_n(sl, sk))
    r1.sort(reverse=True)
    r5.sort(reverse=True)
    d3["rise_1s_top5"] = [(round(x[0], 2), x[1], x[2]) for x in r1[:5]]
    d3["rise_5s_top5"] = [(round(x[0], 2), x[1], x[2]) for x in r5[:5]]
    d3["engine_fill"] = eng
    d3["tape_trades"] = len(trades)
    res["d3"] = d3
    json.dump(res, open(outp, "w"), default=str)
    print("G1", res["gates"])
    for per in ("2025", "2026"):
        for line in ("K0N", "K5N"):
            for s in STOPS:
                for m in TAKES:
                    c = res["cells"][f"{line}|{s}|{m}|off|{per}"]
                    print(line, per, s, m, "off", f"pp {c['pp']:+.2f} n {c['n']} stops {c['stop'][0]}·{c['stop'][1]:+.1f} small {c['small'][0]}·{c['small'][1]:+.1f} wins {c['win'][0]}·{c['win'][1]:+.1f} wr {c['wr']:.1f} rr {c['rr']:.2f} sharpe {c['sharpe']:.2f} rehigh {c['rehigh']} stopsrow {c['max_stops_row']} minrow {c['max_minus_row']} notape {c['no_tape']}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
