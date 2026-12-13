#!/usr/bin/env python3
"""TK-1045 ceiling count (descriptive, NO strategy run, no lever P&L): how many of the 615 TK-1024 base trades each exit lever can touch.

H-407 (BTC turns up off a low, cover open shorts): per trade, the first BTC minute close at which BTC has made a drop >= D bps (high -> low since the entry
reference minute) and then closes >= X bps above that low, while the trade is still open (the engine decision moment = minute close, the exit arrives +4 ms).
   Twin by price alone: the coin's own minute close >= Y bps above its own low since entry (the same trade age, no BTC).
H-383 (hold the last part while the 1-h close stays below SMA20 once at +kR): per trade, on the RAW coin path (no stop, no take, 24 h cap from the lot-0
   fill): reaches +kR (R = the base stop 2,5 % of the lot-0 fill) before an insurance stop S would fire; the 1-h SMA20 state at the first bar close after the touch;
   own-life reach (what the base's exits leave open); hindsight 24 h trough as the size bound.
Only exposure counts by the base's own class (stop / small / win) are printed; nothing here reads what a lever would earn.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python ceiling.py <trades.csv> <out dir>      (one process, systemd-run; ticks via ev_tape.Store)
The trades file = kb/task/TK-1026/data/trades.csv (615 rows; ent = lot-0 fill ms, ext = last exit ms, e8 = lot-0 fill price x1e8, kind, pnl_pct = % of the deposit).
"""
import csv
import json
import os
import sys

import numpy as np

import ev_tape as T

LAT = 4
MIN = 60_000
HOUR = 3_600_000
H24 = 24 * HOUR
R_PCT = 2.5                                    # R = the base stop distance, % of the lot-0 fill
STORES = {"2025": T.Store(T.ROOT25, T.ROOT26), "2026": T.Store(T.ROOT26, T.ROOT25)}
D_GRID = (0, 30, 60, 100)                      # BTC drop since entry, bps (0 = plain bounce off the low since entry)
X_GRID = (5, 10, 20, 30)                       # BTC bounce off the low, bps
Y_GRID = (30, 60, 100)                         # twin: the coin's own bounce off its low since entry, bps
K_GRID = (3, 4, 6)                             # +kR touch (R = 2,5 %)
S_GRID = (2.5, 6.0, 10.0, None)                # insurance stop on the raw path, % above the lot-0 fill (None = no stop)
LIQ_DIRS = ("/data/liq-vendor/all", "/data/tk931/liq/all", "/data/tk1037/liq/all")


def cls(r):
    return "stop" if r["kind"] == "stop" else ("win" if r["pnl"] > 0 else "small")


def liq_hour_have(ms):
    name = T.dt.datetime.fromtimestamp(ms / 1000, T.dt.timezone.utc).strftime("%Y-%m-%d_%H") + ".parquet"
    return any(os.path.exists(os.path.join(d, name)) for d in LIQ_DIRS)


def btc_liq_usd(fire_ms, window_ms=10 * MIN):
    """BTCUSDT liquidation notional (USD) with event_time in [fire - window, fire]; None if an hour file of the window is missing."""
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    tot = 0.0
    for h in sorted({(fire_ms - window_ms) // HOUR, fire_ms // HOUR}):
        name = T.dt.datetime.fromtimestamp(h * HOUR / 1000, T.dt.timezone.utc).strftime("%Y-%m-%d_%H") + ".parquet"
        path = next((os.path.join(d, name) for d in LIQ_DIRS if os.path.exists(os.path.join(d, name))), None)
        if path is None:
            return None
        tb = pq.read_table(path, columns=["sym", "event_time", "notional"])
        tb = tb.filter(pc.equal(tb["sym"], "BTCUSDT"))
        for et, nt in zip(tb["event_time"].to_pylist(), tb["notional"].to_pylist()):
            if fire_ms - window_ms <= et <= fire_ms:
                tot += nt
    return tot


def btc_down_state(c, ref_min, ext, D, near_bps=5):
    """Opposite direction: is BTC, at the last minute close before the base exit `ext`, >= D bps below its high since the entry reference and within `near_bps` of its low since then?"""
    if len(c) < 2 or c[0] <= 0:
        return None
    M = L = int(c[0])
    Hb = M
    last = None
    for i in range(1, len(c)):
        close_ms = (ref_min + i + 1) * MIN
        if close_ms > ext:
            break
        ci = int(c[i])
        if ci <= 0:
            continue
        M = max(M, ci)
        if ci < L:
            L, Hb = ci, M
        last = (ci, L, Hb)
    if last is None:
        return None
    ci, L, Hb = last
    return bool((Hb - L) * 10_000 >= Hb * D and (ci - L) * 10_000 <= L * near_bps)


def bounce_fire(c, ref_min, ext, ent, D, X, lo_bps=None):
    """c = minute closes starting at minute `ref_min` (the last closed minute before the entry minute). Returns the decision ms of the first fire while open, else None.
    State: M running max close, L running low, Hb = running max at the moment L was set. Fire: close >= L*(1+X/1e4) and (Hb-L)/Hb >= D/1e4."""
    if len(c) < 2 or c[0] <= 0:
        return None
    M = L = Hb = int(c[0])
    for i in range(1, len(c)):
        close_ms = (ref_min + i + 1) * MIN
        if close_ms + LAT >= ext:
            return None
        ci = int(c[i])
        if ci <= 0:
            continue
        M = max(M, ci)
        if ci < L:
            L, Hb = ci, M
            continue
        if ci * 10_000 >= L * (10_000 + X) and (Hb - L) * 10_000 >= Hb * D:
            return close_ms
    return None


def minute_closes_from_ticks(t, p, a_min, n):
    """closes of minutes a_min .. a_min+n-1 from tick arrays (carry forward; 0 before the first print)."""
    b = (a_min + np.arange(n + 1, dtype=np.int64)) * MIN
    ix = np.searchsorted(t, b, "left")
    c = np.zeros(n, np.int64)
    cur = 0
    for k in range(n):
        if ix[k + 1] > ix[k]:
            cur = int(p[ix[k + 1] - 1])
        c[k] = cur
    return c


def hour_closes(t, p, j0, n):
    """last print before the end of each UTC hour bar j0 .. j0+n-1 (carry forward; 0 before the first print)."""
    b = (j0 + np.arange(n + 1, dtype=np.int64)) * HOUR
    ix = np.searchsorted(t, b, "left")
    c = np.zeros(n, np.int64)
    cur = 0
    for k in range(n):
        if ix[k + 1] > ix[k]:
            cur = int(p[ix[k + 1] - 1])
        c[k] = cur
    return c


def main(trades_csv, out):
    os.makedirs(out, exist_ok=True)
    rows = []
    for r in csv.DictReader(open(trades_csv)):
        rows.append(dict(per=r["period"], sym=r["sym"], mo=r["mo"], ent=int(r["ent"]), ext=int(r["ext"]), kind=r["kind"], pnl=float(r["pnl_pct"]), e8=int(r["e8"]),
                         h24_pmin=int(r["h24_pmin"]) if r["h24_pmin"] else 0, life_pmin=int(r["life_pmin"]) if r["life_pmin"] else 0, h24_full=int(r["h24_full"])))
    for r in rows:
        r["cl"] = cls(r)
    cache = {}
    # ---------------- H-407: BTC trigger and the coin's own-price twin
    b407 = {(D, X): [] for D in D_GRID for X in X_GRID}
    twin = {Y: [] for Y in Y_GRID}
    btc_ok_n = 0
    liq_cov = {}
    opp = {D: [] for D in (30, 60)}
    liq30 = {}
    for k, r in enumerate(rows):
        st = STORES[r["per"]]
        ref = r["ent"] // MIN - 1
        m0, c, ok = T.btc_minutes(st, ref * MIN, r["ext"] + MIN, cache)
        good = bool(len(ok) and ok.all())
        btc_ok_n += good
        r["btc_ok"] = good
        for (D, X) in b407:
            f = bounce_fire(c, m0, r["ext"], r["ent"], D, X) if good else None
            b407[(D, X)].append(f)
            if f is not None and (D, X) == (60, 10):
                liq_cov[k] = liq_hour_have(f) and liq_hour_have(f - HOUR)
        for D in opp:
            opp[D].append(btc_down_state(c, m0, r["ext"], D) if good else None)
        f30 = b407[(30, 10)][-1]
        if f30 is not None:
            liq30[k] = btc_liq_usd(f30)
        tt, pp, _v, _b, okd = st.span(r["sym"], r["ent"] - 2 * MIN, r["ext"] + 1)
        for Y in Y_GRID:
            f = None
            if len(tt):
                n = r["ext"] // MIN - ref + 1
                cm = minute_closes_from_ticks(tt, pp, ref, n)
                f = bounce_fire(cm, ref, r["ext"], r["ent"], 0, Y)
            twin[Y].append(f)
    # ---------------- H-383: raw path 24 h, +kR touch, insurance stop, 1-h SMA20 state, own-life reach
    h383 = []
    for k, r in enumerate(rows):
        st = STORES[r["per"]]
        a = r["ent"]
        tt, pp, _v, _b, okd = st.span(r["sym"], a - 21 * HOUR, a + H24)
        rec = dict(k=k, full=int(all(okd.get(d, False) for d in range(a // T.DAY_MS, (a + H24 - 1) // T.DAY_MS + 1))))
        e = r["e8"]
        i0 = int(np.searchsorted(tt, a, "left"))
        # coin history: hours before the entry hour with at least one print
        pre = tt[:i0]
        rec["pre_hours"] = int(len(np.unique(pre // HOUR))) if len(pre) else 0
        pl, tl = pp[i0:], tt[i0:]
        rec["trough_pct"] = float((1 - pl.min() / e) * 100) if len(pl) else 0.0
        for Sx in S_GRID:
            up = e * (1 + Sx / 100) if Sx else None
            t_stop = int(tl[np.argmax(pl >= up)]) if (up is not None and len(pl) and (pl >= up).any()) else None
            for kk in K_GRID:
                lo = e * (1 - kk * R_PCT / 100)
                hit = (pl <= lo) if len(pl) else np.zeros(0, bool)
                t6 = int(tl[np.argmax(hit)]) if hit.any() else None
                reach = t6 is not None and (t_stop is None or t6 < t_stop)
                key = f"S{Sx}_k{kk}"
                rec[key] = int(reach)
                if reach and Sx is None:           # SMA state once per k (no stop): first bar close after the touch
                    j6 = t6 // HOUR
                    j0 = j6 - 20
                    cl = hour_closes(tt, pp, j0, 21 + 24)
                    sma = np.array([cl[i - 19:i + 1].mean() if i >= 19 and (cl[i - 19:i + 1] > 0).all() else 0 for i in range(len(cl))])
                    jj = 20                           # index of bar j6 in cl
                    state = None
                    exit_h = None
                    for i in range(jj, len(cl)):
                        close_ms = (j0 + i + 1) * HOUR
                        if close_ms > a + H24:
                            break
                        if sma[i] == 0:
                            state = state or "nohist"
                            continue
                        above = cl[i] >= sma[i]
                        if state is None:
                            state = "exit_at_first" if above else "hold_on"
                        if above:
                            exit_h = (close_ms - t6) / HOUR
                            break
                    rec[f"sma_state_k{kk}"] = state or "none"
                    rec[f"sma_exit_h_k{kk}"] = exit_h
                    rec[f"t6_h_k{kk}"] = (t6 - a) / HOUR
        # own life (what the base exits leave open): MFE in life
        rec["life_mfe_pct"] = float((1 - r["life_pmin"] / e) * 100) if r["life_pmin"] else 0.0
        h383.append(rec)
    json.dump(dict(rows=rows, b407={f"{D}_{X}": v for (D, X), v in b407.items()}, twin={str(Y): v for Y, v in twin.items()}, h383=h383, liq_cov={str(k): v for k, v in liq_cov.items()}, btc_ok_n=btc_ok_n),
              open(os.path.join(out, "ceiling_raw.json"), "w"), default=str)
    report(rows, b407, twin, h383, liq_cov, btc_ok_n, out, opp, liq30)


def pct(a, b):
    return f"{100 * a / b:.0f}" if b else "-"


def report(rows, b407, twin, h383, liq_cov, btc_ok_n, out, opp, liq30):
    L = []
    P = L.append
    n_cl = {c: sum(1 for r in rows if r["cl"] == c) for c in ("stop", "small", "win")}
    avg = {c: np.mean([r["pnl"] for r in rows if r["cl"] == c]) for c in n_cl}
    months = 470 / 30.4
    P(f"# TK-1045 ceiling count (descriptive; seen data; no lever P&L)\n")
    P(f"Base 615 trades: stops {n_cl['stop']} (avg {avg['stop']:.3f} %), small minuses {n_cl['small']} (avg {avg['small']:.3f} %), wins {n_cl['win']} (avg {avg['win']:.3f} %); months {months:.2f}. BTC minute data complete for {btc_ok_n} of {len(rows)} trades.\n")
    life = np.array([(r["ext"] - r["ent"]) / 1000 for r in rows])
    for c in n_cl:
        lc = np.array([(r["ext"] - r["ent"]) / 1000 for r in rows if r["cl"] == c])
        P(f"- life {c}: median {np.median(lc):.0f} s, share > 60 s {100 * (lc > 60).mean():.0f} % (n {len(lc)}), share > 600 s {100 * (lc > 600).mean():.0f} %")
    P("")
    P("## H-407: trades the BTC trigger fires on while open (n of class; stops / small minuses / wins; 2025 | 2026 of all)\n")
    P("| D bps (drop since entry) | X bps (bounce off the low) | fires n | stops fired / 42 | small minuses / 239 | wins / 334 | median age at fire s | stop ceiling pp a month (n_stops × avg stop / months) | win cost pp a month (n_wins × avg win / months) | 2025 | 2026 |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    for (D, X), v in b407.items():
        idx = [i for i, f in enumerate(v) if f is not None]
        c = {k: sum(1 for i in idx if rows[i]["cl"] == k) for k in n_cl}
        age = np.median([(v[i] - rows[i]["ent"]) / 1000 for i in idx]) if idx else float("nan")
        y25 = sum(1 for i in idx if rows[i]["per"] == "2025")
        y26 = len(idx) - y25
        sc = c["stop"] * -avg["stop"] / months
        wc = c["win"] * avg["win"] / months
        P(f"| {D} | {X} | {len(idx)} | {c['stop']} | {c['small']} | {c['win']} | {age:.0f} | {sc:.2f} | {wc:.2f} | {y25} | {y26} |")
    P("")
    P("Twin by price alone (the coin's own minute close >= Y bps above its own low since entry; no BTC):\n")
    P("| Y bps | fires n | stops fired / 42 | small minuses | wins | median age s |")
    P("|---|---|---|---|---|---|")
    for Y, v in twin.items():
        idx = [i for i, f in enumerate(v) if f is not None]
        c = {k: sum(1 for i in idx if rows[i]["cl"] == k) for k in n_cl}
        age = np.median([(v[i] - rows[i]["ent"]) / 1000 for i in idx]) if idx else float("nan")
        P(f"| {Y} | {len(idx)} | {c['stop']} | {c['small']} | {c['win']} | {age:.0f} |")
    idx60 = [i for i, f in enumerate(b407[(60, 10)]) if f is not None]
    P(f"\nLiquidation hour files (union of the three roots) present for the fire hour and the hour before at cell D 60 / X 10: {sum(liq_cov.values())} of {len(idx60)} fires.\n")
    P("Opposite direction (hold, not cover): base exits that happen while BTC is >= D bps below its high since the entry reference AND within 5 bps of its low since then (BTC still making lows), by the base's exit kind:\n")
    P("| D bps | trades in state | rt exits | trail exits | stops | small minuses | small wins/wins |")
    P("|---|---|---|---|---|---|---|")
    for D, v in opp.items():
        idx = [i for i, x in enumerate(v) if x]
        kd = lambda kind: sum(1 for i in idx if rows[i]["kind"] == kind)
        P(f"| {D} | {len(idx)} | {kd('rt')} | {kd('trail')} | {kd('stop')} | {sum(1 for i in idx if rows[i]['cl'] == 'small')} | {sum(1 for i in idx if rows[i]['cl'] == 'win')} |")
    lv = [x for x in liq30.values() if x is not None]
    P(f"\nLiquidation context at the fires of D 30 / X 10 ({len(liq30)} fires): BTC liquidation notional in the 10 min before the fire — hour file missing for {sum(1 for x in liq30.values() if x is None)}; of {len(lv)} covered: >= $1 M {sum(1 for x in lv if x >= 1e6)}, >= $5 M {sum(1 for x in lv if x >= 5e6)}, >= $20 M {sum(1 for x in lv if x >= 2e7)}, median ${np.median(lv) if lv else float('nan'):,.0f}.\n")
    P("## H-383: raw 24 h coin path from the lot-0 fill (R = 2,5 %), reach +kR before an insurance stop S; per year n | n of 614 complete windows\n")
    P("| S % (None = no stop) | k (+kR) | price % | reach n (2025 · 2026) | share of complete windows % | of which the base's own life reaches it |")
    P("|---|---|---|---|---|---|")
    full = [h for h in h383 if h["full"]]
    for Sx in S_GRID:
        for kk in K_GRID:
            key = f"S{Sx}_k{kk}"
            yy = {y: sum(h[key] for h in full if rows[h["k"]]["per"] == y) for y in ("2025", "2026")}
            n = sum(yy.values())
            own = sum(1 for h in full if h[key] and h["life_mfe_pct"] >= kk * R_PCT)
            P(f"| {Sx} | {kk} | {kk * R_PCT:.1f} | {n} ({yy['2025']} · {yy['2026']}) | {pct(n, len(full))} | {own} |")
    P("")
    P(f"Own life of the base: MFE >= 6 %: {sum(1 for h in h383 if h['life_mfe_pct'] >= 6)}, >= 7,5 %: {sum(1 for h in h383 if h['life_mfe_pct'] >= 7.5)}, >= 10 %: {sum(1 for h in h383 if h['life_mfe_pct'] >= 10)}, >= 15 %: {sum(1 for h in h383 if h['life_mfe_pct'] >= 15)} of {len(h383)}.\n")
    P("SMA20 state at the first 1-h bar close after the touch (no stop, S None), and hours from the touch to the first close >= SMA20:\n")
    P("| k | reach n | hold ON | exit at the first close | no history (< 20 bars) | exits by SMA inside the 24 h cap n | median hours touch -> exit | touch age median h |")
    P("|---|---|---|---|---|---|---|---|")
    for kk in K_GRID:
        hh = [h for h in full if h[f"S{None}_k{kk}"]]
        stt = [h.get(f"sma_state_k{kk}") for h in hh]
        ex = [h[f"sma_exit_h_k{kk}"] for h in hh if h.get(f"sma_exit_h_k{kk}") is not None]
        ta = [h[f"t6_h_k{kk}"] for h in hh if h.get(f"t6_h_k{kk}") is not None]
        P(f"| {kk} | {len(hh)} | {stt.count('hold_on')} | {stt.count('exit_at_first')} | {stt.count('nohist')} | {len(ex)} | {np.median(ex) if ex else float('nan'):.1f} | {np.median(ta) if ta else float('nan'):.1f} |")
    P("")
    P("Hindsight size bound (24 h trough from the lot-0 fill, % of price) for trades that reach +6R with no stop: mean / sum, and the same for all 614 windows (always-fires beside it):\n")
    r6 = [h for h in full if h[f"S{None}_k6"]]
    P(f"- reach +6R: n {len(r6)}, mean trough {np.mean([h['trough_pct'] for h in r6]) if r6 else float('nan'):.1f} %, sum {sum(h['trough_pct'] for h in r6):.0f} %; all windows: n {len(full)}, mean trough {np.mean([h['trough_pct'] for h in full]):.1f} %, sum {sum(h['trough_pct'] for h in full):.0f} % (sum of % of price over trades, not pp of the deposit; hindsight, never an estimate)")
    P(f"- coin history < 20 hourly bars before the entry: {sum(1 for h in h383 if h['pre_hours'] < 20)} of {len(h383)} trades (the SMA20 warm-up would be short)")
    open(os.path.join(out, "ceiling.md"), "w").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
