#!/usr/bin/env python3
"""TK-989 prereg § 4: stored-file tables BEFORE the leg pass (trades-p1.jsonl, cap-p1.csv, the stored book windows for the bid at A only; no tape).

  python3 ceil989.py <trades-p1.jsonl> <cap-p1.csv> <bookdir> > tables4.txt

T0 levels per cell × S × year: month % (L1 = fixed size, mean over the months of the year) under E (engine × S / 500, all trades), P (TK-984 primary:
   engine + (book_S − k × book_500) on covered trades), B (covered at the book-line `net`, uncovered at E), rung call under each, «call changes».
T0b B − E gap by VESSEL (stop trades / small-loss trades / win trades; non-stop engine net <= 0 = small loss): n · pp a month; by exit kind; by era;
    stops and small losses n · $ on the E line per year AND per month.
T0c the per-trade B − E gap in bps of the entry notional by era × year × month (S = 500).
T0d ceiling of a better exit at the return (rt legs of a short = a BUY): (i) marketable limit at the trigger = a price cap, taker fee: Σ qty × max(0, fill − trigger);
    (ii) passive at the best fresh bid at A, maker fee, 100 % fill: Σ qty × (fill − bid) + fee difference; each on the engine line; book line: (ii) + xgap_mkt of the rt
    trades, (i) + xgap_mkt = an UPPER bound. Never summed.
"""
import csv
import json
import os
import sys
from collections import defaultdict

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk984"))
PX = 1e8
TAKER, MAKER = 3.5 * 0.9, 1.4 * 0.9
SIZES = (500, 2500)
M25 = ["2025-08", "2025-09", "2025-10", "2025-11", "2025-12"]
M26 = [f"2026-{m:02d}" for m in range(1, 12)]
YEARS = (("2025 Aug–Dec", M25), ("2026 Jan–Nov", M26))
P_TK984 = {("K0N+e", 500): (3.26, 3.25), ("K0N+e", 2500): (2.20, 2.18), ("K5N+e", 500): (3.85, 3.90), ("K5N+e", 2500): (2.87, 2.99)}  # card cross-check


def era(day):
    return "100ms" if day <= "2025-08-12" else ("50ms" if day <= "2026-04-12" else ("step" if day <= "2026-05-11" else "25ms"))


def legs_of(t):
    """market exit legs: (class, lot, ms, fill px, trigger px (rt), qty coins at k = 1)."""
    ent, rt_px, out = {}, {}, []
    for lot, oid, role, typ, ev, ms, px, su, note in t["orders"]:
        if role in ("e1", "e2") and ev == "fill":
            ent[lot] = px
    for lot, oid, role, typ, ev, ms, px, su, note in t["orders"]:
        if role == "rt" and ev in ("place", "reprice"):
            rt_px[lot] = px
        if ev == "fill" and typ != "limit" and role not in ("e1", "e2") and lot in ent:
            cls = "rt" if role == "rt" else ("trail" if note == "trail" else "stop")
            out.append((cls, lot, ms, px, rt_px.get(lot) if cls == "rt" else None, su / 1e6 * PX / ent[lot]))
    return out


def vessel(t):
    return "stop" if t["kind"] == "stop" else ("small" if t["net"] <= 0 else "win")


def main(trades, cap, bookdir):
    import cap984 as C  # noqa: F401  (book_fn)
    cell_of, tr = defaultdict(set), {}
    for ln in open(trades):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        cell_of[key].add(t["cell"])
        tr[key] = t
    capr = {(r["sym"], int(r["sig"]), int(r["size"])): r for r in csv.DictReader(open(cap)) if r["status"] == "ok" and r["size"]}
    meta = {}
    for ln in open(f"{bookdir}/meta.jsonl"):
        m = json.loads(ln)
        meta[(m["sym"], m["sig"])] = m
    acc = defaultdict(float)  # (cell, S, year, what, month) -> value
    cnt = defaultdict(int)
    for key, t in tr.items():
        mo = t["day"][:7]
        if mo not in M25 + M26:
            continue
        yr = 0 if mo in M25 else 1
        legs = legs_of(t)
        cov500 = capr.get((key[0], key[1], 500))
        book_at = None
        if cov500 is not None and any(l[0] == "rt" for l in legs):
            import sim984 as S_  # noqa: F401
            z = np.load(f"{bookdir}/b/{key[0]}-{key[1]}.npz")
            tape = list(zip(z["tt"].tolist(), z["tp"].tolist(), z["tq"].tolist(), z["tbm"].tolist())) if "tt" in z else []
            book_at = C.book_fn(z, tape)
        for S in SIZES:
            k = S / 500
            r = capr.get((key[0], key[1], S))
            e = t["net"] * k
            b = float(r["net"]) if r else e
            p = e + (float(r["net"]) - k * float(cov500["net"])) if (r and cov500) else e
            gap = b - e
            ci = cii = 0.0
            for cls, lot, ms, fill, trig, qty in legs:
                if cls != "rt":
                    continue
                q = qty * k
                if trig is not None:
                    ci += q * max(0.0, fill - trig) / PX
                if book_at is not None:
                    bids, _ = book_at(ms)
                    if bids:
                        bid = bids[0][0]
                        cii += q * (fill - bid) / PX + q / PX * (fill * TAKER - bid * MAKER) / 1e4
            g_mkt = float(r["xgap_mkt"]) if r else 0.0
            for cell in cell_of[key]:
                a = lambda w, v: acc.__setitem__((cell, S, yr, w, mo), acc[(cell, S, yr, w, mo)] + v)  # noqa: E731
                a("E", e), a("P", p), a("B", b), a("n", 1), a("cov", 1 if r else 0)
                v = vessel(t)
                a("gap_" + v, gap), a("n_" + v, 1), a("E_" + v, e)
                a("gap_k_" + t["kind"], gap)
                a("gap_era_" + era(t["day"]), gap)
                if S == 500 and r:
                    a("bps_sum", gap), a("bps_n", 1), a("bps_notional", float(r["ent_usd"]))
                    a("bps_era_" + era(t["day"]), gap), a("bps_era_n_" + era(t["day"]), float(r["ent_usd"]))
                if t["kind"] == "rt":
                    a("Ci", ci), a("Cii", cii), a("Cii_B", cii + g_mkt), a("Ci_Bup", ci + g_mkt), a("n_rt", 1)
    out = []
    P = out.append
    P("TK-989 § 4 stored-file tables (E = engine line; P = TK-984 primary; B = prereg book line; uncovered trades at E in P and B). pp a month = mean over the months of the year of Σ $ / S × 100.")
    for cell in ("K0N+e", "K5N+e"):
        for S in SIZES:
            for yr, (name, months) in enumerate(YEARS):
                g = lambda w: [acc[(cell, S, yr, w, m)] for m in months]  # noqa: E731
                pp = lambda w: 100 * sum(g(w)) / len(months) / S  # noqa: E731
                lev = {x: pp(x) for x in "EPB"}
                call = {x: int(lev[x] // 1) for x in lev}
                diff = len(set(call.values())) > 1
                P(f"\n[{cell} · S {S} $ · {name}] trades {sum(g('n')):.0f} (covered {sum(g('cov')):.0f})")
                P(f"  level % a month: E {lev['E']:+.2f} · P {lev['P']:+.2f} (TK-984 card {P_TK984[(cell, S)][yr]:+.2f}) · B {lev['B']:+.2f}; rung called (floor, 0 = below 1): E {call['E']} · P {call['P']} · B {call['B']}; call changes between E and B: {call['E'] != call['B']}; E→next rung {int(lev['E']) + 1 - lev['E']:+.2f} pp")
                P(f"  B − E gap by vessel, n · pp a month: stop {sum(g('n_stop')):.0f} · {pp('gap_stop'):+.3f}; small-loss {sum(g('n_small')):.0f} · {pp('gap_small'):+.3f}; win {sum(g('n_win')):.0f} · {pp('gap_win'):+.3f}")
                P(f"  E line by vessel $ (per year): stops {sum(g('E_stop')):+.0f} · small losses {sum(g('E_small')):+.0f} · wins {sum(g('E_win')):+.0f}; per month stops {[round(x) for x in g('E_stop')]} small {[round(x) for x in g('E_small')]}")
                P(f"  B − E gap by exit kind of the trade, pp a month: rt {pp('gap_k_rt'):+.3f} · trail {pp('gap_k_trail'):+.3f} · stop {pp('gap_k_stop'):+.3f}")
                P("  B − E gap by era, pp a month: " + " · ".join(f"{e_} {pp('gap_era_' + e_):+.3f}" for e_ in ("100ms", "50ms", "step", "25ms")))
                if S == 500:
                    ns = sum(g("bps_notional"))
                    P(f"  B − E gap in bps of the entry notional (covered trades), per year {1e4 * sum(g('bps_sum')) / ns:+.1f}; by era " + " · ".join(
                        f"{e_} {1e4 * sum(acc[(cell, S, yr, 'bps_era_' + e_, m)] for m in months) / max(1.0, sum(acc[(cell, S, yr, 'bps_era_n_' + e_, m)] for m in months)):+.1f}"
                        for e_ in ("100ms", "50ms", "step", "25ms")) + "; per month " + " ".join(
                        f"{m[2:]}:{1e4 * acc[(cell, S, yr, 'bps_sum', m)] / max(1.0, acc[(cell, S, yr, 'bps_notional', m)]):+.0f}" for m in months))
                nxt = int(lev["E"]) + 1 - lev["E"]
                P(f"  ceiling, rt exits, pp a month (n rt trades {sum(g('n_rt')):.0f}): (i) marketable cap at trigger, engine line {pp('Ci'):+.3f} (book line upper bound {pp('Ci_Bup'):+.3f}); "
                  f"(ii) passive at the bid, 100 % fill, engine line {pp('Cii'):+.3f}, book line {pp('Cii_B'):+.3f}; gap to next rung {nxt:+.2f}; (i) ≥ gap {pp('Ci') >= nxt}; (ii) ≥ gap {pp('Cii') >= nxt}")
    print("\n".join(out))


if __name__ == "__main__":
    main(*sys.argv[1:4])
