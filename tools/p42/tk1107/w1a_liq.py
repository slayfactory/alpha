#!/usr/bin/env python3
"""TK-1107 Wave 1A: the vendor liquidation prints joined to (a) ST-C5 — liquidation prints as an exit only for the 10 % stop's tail (the ten coin-days: the 9 hard stops of the stop-10 % cell + RIVERUSDT 10.12)
and (b) the liquidation half of W-17 — «do not take the +4R profit of the held far part while long liquidations run».
Stored data only: the vendor hour files `/data/liq-vendor/all/<day>_<hh>.parquet` (sym, side, trade_time, event_time, recv_ms, qty, avg_px, notional; side BUY = a short was liquidated, SELL = a long);
the tick store for the price path (isolation line moved to 11.12.2026 00:00 for the used-up days); the TK-1024 list of the 54 trades that the 10 % stop changes (`changed-stop-10-%-alone-10-1-K0N.csv`:
base and cell outcome per trade; the 10 % cell itself is not stored, so a trade's cell outcome is that file's `cell_pct`), the TK-1036 base rows, the far-part pass `farpass.json`.
Time known at the decision = `event_time` (E) of the print (the feed's own stamp), never `trade_time`. Money = % of the deposit.
  srv: PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_liq.py <farpass.json> <changed.csv> <out dir>
"""
import csv
import json
import os
import sys

os.environ.setdefault("P42_TICKS25", "/data/tk1055/r/tk904w/ticks")      # the 2025 tick store moved here; the old default /data/tk904/w/ticks is gone from srv (read at import of ev_tape, so set it first)

import numpy as np
import pyarrow.compute as pc
import pyarrow.parquet as pq

import collect as COL
import ev_tape as T
import lib as L
import w1a_common as C

ROOT1 = "/data/tk1036/batch1/run"
MIX = "/data/tk1036/unseen/mix"
LIQ = "/data/liq-vendor/all"
MIN, HOUR = 60_000, 3_600_000
XS = (2.5, 4.0, 5.0, 6.0, 8.0)
CACHE = {}


def hour_file(h_ms):
    d = T.day_str(h_ms)
    return f"{LIQ}/{d}_{(h_ms // HOUR) % 24:02d}.parquet"


def liq(sym, t0, t1):
    """prints of `sym` with event_time in [t0, t1): arrays (event_time, side_is_buy, notional); also the number of hour files missing / empty in the span."""
    ev, buy, nt = [], [], []
    miss = empty = 0
    for h in range(t0 // HOUR, (t1 - 1) // HOUR + 1):
        p = hour_file(h * HOUR)
        if not os.path.exists(p):
            miss += 1
            continue
        k = (p, sym)
        if k not in CACHE:
            tb = pq.read_table(p, columns=["sym", "side", "event_time", "notional"])
            CACHE[(p, None)] = tb.num_rows
            sel = tb.filter(pc.equal(tb["sym"], sym))
            CACHE[k] = (sel["event_time"].to_numpy(), np.array([s == "BUY" for s in sel["side"].to_pylist()], bool), sel["notional"].to_numpy())
        if CACHE[(p, None)] == 0:
            empty += 1
        e, b, n = CACHE[k]
        m = (e >= t0) & (e < t1)
        ev.append(e[m])
        buy.append(b[m])
        nt.append(n[m])
    if ev:
        return np.concatenate(ev), np.concatenate(buy), np.concatenate(nt), miss, empty
    return np.zeros(0, np.int64), np.zeros(0, bool), np.zeros(0), miss, empty


def main(farjson, changed, outd):
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    T.LAST_MS = T.ms_of("2026-12-11")
    out = []
    P = out.append
    seen = L.rows(ROOT1, C.BASE)
    un = [r for r in T.load_cell(MIX, C.BASE, windows=("n1", "fwd")) if "2026-11-14" <= r["day"] <= "2026-12-10" and r["fc"]]
    by = {}
    for r in seen + un:
        by.setdefault((r["sym"], r["day"]), []).append(r)
    ch = list(csv.DictReader(open(changed, encoding="utf-8")))
    trades = []
    ch = [c for c in ch if c["cell_kind"] != "absent"]          # 12 base trades the 10 % cell lost (position still open): not stops, left out
    for c in ch:
        cand = by.get((c["symbol"], c["entry_day"]), [])
        if not cand:
            continue
        r = min(cand, key=lambda r: abs(r["pnl"] / 25.0 - float(c["base_pct"])))
        trades.append(dict(r=r, base_pct=float(c["base_pct"]), cell_pct=float(c["cell_pct"]), cell_kind=c["cell_kind"], base_kind=c["base_kind"], src="TK-1024 csv"))
    riv = [r for r in un if r["sym"] == "RIVERUSDT" and r["day"] == "2026-12-10"]
    if riv:
        r = riv[0]
        trades.append(dict(r=r, base_pct=r["pnl"] / 25.0, cell_pct=-10.15, cell_kind="stop", base_kind=r["kind"], src="card TK-1107 / TK-1002 (RIVERUSDT -10.15 % in the 10 % line; cell rows not stored)"))
    # path + liquidation per trade
    for t in trades:
        r = t["r"]
        e = r["ent_px"]
        a = r["ent"]
        tt, pp, okd = COL.path(r["period"], r["sym"], a, a + 24 * HOUR)
        t["n_ticks"] = len(tt)
        if not len(tt):
            print(f"ERROR: no tick path for {r['sym']} {r['day']} (2025 rows not read if the day is 2025); P42_TICKS25={os.environ.get('P42_TICKS25')}", flush=True)
            sys.exit(2)
        tx = {}
        for X in XS + (10.0,):
            i = int(np.argmax(pp >= e * (1 + X / 100.0))) if len(pp) and (pp >= e * (1 + X / 100.0)).any() else -1
            tx[X] = int(tt[i]) if i >= 0 else None
        t["tx"] = tx
        jb = min(int(np.searchsorted(tt, r["ext"], "left")), len(tt) - 1) if len(tt) else 0
        t["adv_base"] = 100.0 * (pp[jb] / e - 1) if len(tt) else float("nan")
        t["pp_path"] = (tt, pp)
        end = tx[10.0] or (a + 24 * HOUR)
        t["end"] = end
        # a recovered trade ends (model) when the price is back at the fill after the 2.5 % level; a tail trade ends at the 10 % stop
        if tx[2.5] is not None and len(tt):
            i25 = int(np.searchsorted(tt, tx[2.5], "left"))
            back = np.nonzero(pp[i25:] <= e)[0]
            t["t_back"] = int(tt[i25 + back[0]]) if len(back) else None
        else:
            t["t_back"] = None
        ev, buy, nt, miss, empty = liq(r["sym"], a, end + 1)
        t["liq"] = (ev, buy, nt)
        t["miss"], t["empty"] = miss, empty
    tail = [t for t in trades if t["cell_kind"] == "stop"]
    P("# TK-1107 Wave 1A — ST-C5 (liquidation prints as an exit for the 10 % stop's tail) and W-17 (liquidation half)\n")
    P("Seen data (the 9 hard stops of the stop-10 % cell on 16 months) and RIVERUSDT 10.12 (the 27 days, seen, used up). Vendor prints known at E (event_time). Money in % of the deposit; "
      "pp a month = Σ / 16 over the 16 seen months. Labels: **m** measured on stored rows, **mod** model (loss at an earlier exit scaled from the trade's own base loss).\n")
    P(f"The stop-10 % cell turns the 42 base stops into {len(ch)} stored outcomes (TK-1024 file; 12 more changed rows are trades the cell lost and are left out); matched to stored base rows {len(trades) - len(riv)}; tail (cell kind stop) {len(tail)} = 9 + RIVERUSDT {len(riv)}. "
      f"Σ of the tail's cell outcomes: {sum(t['cell_pct'] for t in tail if not t['r']['day'] > '2026-11-13'):+.2f} pp (16 months, 9 trades).\n")
    P("## 1. The ten coin-days (m)\n")
    rows = []
    for t in sorted(tail, key=lambda t: t["r"]["ent"]):
        r = t["r"]
        ev, buy, nt = t["liq"]
        b = np.nonzero(buy)[0]
        s_ = np.nonzero(~buy)[0]
        tx = t["tx"]
        rel = lambda v: "—" if v is None else f"{(v - r['ent']) / 60000:.1f}"      # noqa: E731
        first_b = f"{(ev[b[0]] - r['ent']) / 60000:.1f}" if len(b) else "—"
        before_stop = f"{(tx[10.0] - ev[b[0]]) / 60000:.1f}" if len(b) and tx[10.0] else "—"
        rows.append([f"{r['sym']} {r['day']}{' (27 days)' if r['day'] > '2026-11-13' else ''}", f"{t['cell_pct']:+.2f}", f"{t['base_pct']:+.2f}", rel(tx[2.5]), rel(tx[5.0]), rel(tx[6.0]), rel(tx[10.0]),
                     f"{len(b)} · {nt[b].sum():,.0f}", f"{len(s_)} · {nt[s_].sum():,.0f}", first_b, before_stop, f"{t['miss']} / {t['empty']}"])
    P(C.md_table(["trade", "10 % cell pp", "base pp", "min to −2.5 %", "to −5 %", "to −6 %", "to −10 % (the stop)", "BUY prints n · $ (shorts liquidated) entry→stop", "SELL prints n · $", "first BUY print, min after entry",
                  "first BUY print, min before the stop", "hour files missing / empty in the span"], rows))
    nb = sum(1 for t in tail if t["liq"][1].any())
    P(f"\nTail trades with at least one BUY print between the entry and the stop: **{nb} of {len(tail)}** (m); hour files missing in their spans: {sum(t['miss'] for t in tail)}, empty: {sum(t['empty'] for t in tail)}.\n")
    P("## 2. The rule on the changed stops: at the moment the price is X % above the fill, exit if a BUY print has been seen since the entry; against the price twin (exit at X % on every trade that gets there) (mod)\n")
    P("Δ per trade = (pp of an exit at the first print ≥ t_X + 4 ms) − (the 10 % cell's own outcome); the exit loss = the trade's base loss × (adverse at the exit + 0.12) / (adverse at the base exit + 0.12) (the base loss is the same trade's 2.5 % stop). "
      "The cell outcomes of the recovered trades are the TK-1024 file's `cell_pct` (their cell rows are not stored): no re-timing of later entries.\n")
    rows = []
    det = {}
    for X in XS:
        flagged, twin = [], []
        for t in trades:
            r = t["r"]
            tX = t["tx"][X]
            if tX is None:
                continue
            if t["cell_kind"] != "stop" and t["t_back"] is not None and tX >= t["t_back"]:
                continue                 # a recovered trade is back at its fill before the price gets X % above it: the exit at X never happens (model end of the trade)
            tt, pp = t["pp_path"]
            j = min(int(np.searchsorted(tt, tX + 4, "left")), len(tt) - 1)
            adv = 100.0 * (pp[j] / r["ent_px"] - 1)
            pct_exit = t["base_pct"] * (adv + 0.12) / (t["adv_base"] + 0.12) if t["adv_base"] + 0.12 > 0.5 else t["base_pct"]
            d = pct_exit - t["cell_pct"]
            ev, buy, nt = t["liq"]
            fl = bool(((ev <= tX) & buy).any())
            twin.append((t, d))
            if fl:
                flagged.append((t, d))
        det[X] = (flagged, twin)
        is_tail = lambda t: t in tail      # noqa: E731
        n_ft = sum(1 for t, d in flagged if is_tail(t))
        n_tt = sum(1 for t, d in twin if is_tail(t))
        s16 = lambda xs_, f: sum(d for t, d in xs_ if f(t) and t["r"]["day"] <= "2026-11-13") / 16.0  # noqa: E731
        rows.append([f"{X:g} %", f"{len(twin)} ({n_tt} tail)", f"{s16(twin, lambda t: True):+.2f}", f"{s16(twin, is_tail):+.2f}", f"{s16(twin, lambda t: not is_tail(t)):+.2f}",
                     f"{len(flagged)} ({n_ft} tail)", f"{s16(flagged, lambda t: True):+.2f}", f"{s16(flagged, is_tail):+.2f}", f"{s16(flagged, lambda t: not is_tail(t)):+.2f}"])
    P(C.md_table(["X: adverse move", "price twin: trades that reach X (of them tail)", "twin Σ pp a month", "of it tail trades", "of it recovered trades", "flagged by a BUY print (of them tail)", "flagged Σ pp a month", "of it tail", "of it recovered"], rows))
    bound = {X: sum((t["base_pct"] * (X + 0.12) / (t["adv_base"] + 0.12) - t["cell_pct"]) for t in tail if t["r"]["day"] <= "2026-11-13") / 16.0 for X in XS}
    P("\nThe plan's «bound 3.14» is the whole tail at an exit at zero loss. The most a rule that acts only after the trade is X % adverse can save on the 9 tail trades "
      "(exit at X on all of them, none flagged wrongly): " + "; ".join(f"X {X:g} % **{v:+.2f}**" for X, v in bound.items()) + " pp a month (mod; the critic's ≈ 1.73 at 2.5 %, here the 9 trades' own base losses scale it).\n")
    P("### 2.1 The flagged set at X = 2.5 and 6 %: who is flagged (m / mod)\n")
    for X in (2.5, 6.0):
        fl, tw = det[X]
        P(f"X {X:g} %: flagged {len(fl)} of {len(tw)} trades that reach X; tail flagged {sum(1 for t, d in fl if t in tail)} of {sum(1 for t, d in tw if t in tail)}; recovered flagged {sum(1 for t, d in fl if t not in tail)} of "
          f"{sum(1 for t, d in tw if t not in tail)}. Flag rate tail {100 * sum(1 for t, d in fl if t in tail) / max(sum(1 for t, d in tw if t in tail), 1):.0f} % against recovered "
          f"{100 * sum(1 for t, d in fl if t not in tail) / max(sum(1 for t, d in tw if t not in tail), 1):.0f} %.\n")
    # ---------- W-17 liquidation half -----------
    P("## 3. W-17 liquidation half — do not take the +4R profit of the far part while long liquidations run (mod, seen)\n")
    far = json.load(open(farjson))
    FR = {(x["w"], x["sym"], x["level"], x["sig"]): x for x in far if not x["u"] and not x.get("none")}
    base_all, base = C.base_keys(C.ROOT55)
    lots = C.lot2_flags(C.ROOT55, "p10k4")
    h0, _ = C.cell_delta(C.ROOT55, "p10h0", base_all, base)
    d4, _ = C.cell_delta(C.ROOT55, "p10k4", base_all, base)
    mo = {L.skey(r): r["mo"] for r in base}
    keys = [k for k in mo if k in FR and FR[k]["V"]["ap4"][0] == "take"]
    rows_k = []
    keys_all = len(keys)
    for k in keys:
        x = FR[k]
        t4 = x["V"]["ap4"][2]
        ev, buy, nt, miss, empty = liq(k[1], t4 - 10 * MIN, t4 + 1)
        sell = float(nt[~buy][ev[~buy] <= t4].sum()) if len(ev) else 0.0
        buyn = float(nt[buy].sum()) if len(ev) else 0.0
        fpk = 0.05 + 0.05 * lots.get(k, 1)
        rows_k.append(dict(k=k, mo=mo[k], sell=sell, buy=buyn, fall=-x.get("fall10_k4", 0.0), hold_gain=fpk * (x["V"]["aph0"][1] - x["V"]["ap4"][1]), eng=h0[k] - d4[k], miss=miss))
    rows_k_all = rows_k
    rows_k = [r for r in rows_k if r["miss"] == 0]
    P(f"Take keys of the +4R far part (model labels, 16 months): {keys_all}; **covered** (every vendor hour file of the 10 minutes before the touch exists): {len(rows_k)}; the SELL-side (long liquidations) notional of the coin in the 10 minutes before the touch is read from the vendor hours "
      f"(hour files missing for {sum(1 for r in rows_k_all if r['miss'])} keys: left out). Δ of «hold instead of take» = far share × (the no-take end − the take) per key (mod); the engine rows beside = p10h0 − p10k4 per key (m).\n")
    rows = []
    for L_ in (1_000, 10_000, 100_000):
        fl = [r for r in rows_k if r["sell"] >= L_]
        n_ = len(fl)
        th = np.sort([r["fall"] for r in rows_k])[::-1][max(n_ - 1, 0)] if n_ else 1e9
        tw = [r for r in rows_k if r["fall"] >= th]
        a25 = sum(r["eng"] for r in fl if r["mo"] < "2026")
        a26 = sum(r["eng"] for r in fl if r["mo"] >= "2026")
        b25 = sum(r["eng"] for r in tw if r["mo"] < "2026")
        b26 = sum(r["eng"] for r in tw if r["mo"] >= "2026")
        rows.append([f"SELL ≥ ${L_:,}", n_, f"{sum(r['eng'] for r in fl) / 16:+.2f} / {a25 / 5:+.2f} / {a26 / 11:+.2f}", f"{sum(r['hold_gain'] for r in fl) / 16:+.2f}", f"fall in the last 10 min ≥ {th:.2f} %", len(tw),
                     f"{sum(r['eng'] for r in tw) / 16:+.2f} / {b25 / 5:+.2f} / {b26 / 11:+.2f}"])
    P(C.md_table(["flag (liquidation run before the touch)", "keys flagged", "hold instead of take, engine rows: pp a month pooled / 2025 / 2026", "same, model", "price twin (same count)", "twin keys", "twin: engine rows pp a month"], rows))
    allh = sum(r["eng"] for r in rows_k) / 16
    P(f"\nPlain: hold on every take key (no take = p10h0 for these keys) {allh:+.2f} pp a month; hindsight bound (hold only where holding wins) "
      f"{sum(max(r['eng'], 0.0) for r in rows_k) / 16:+.2f} (m). Months of the flagged keys (SELL ≥ $10 000): "
      + ", ".join(sorted({r['mo'] for r in rows_k if r['sell'] >= 10_000})) + ".\n")
    open(f"{outd}/liq.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("written", f"{outd}/liq.md")


if __name__ == "__main__":
    main(*sys.argv[1:4])
