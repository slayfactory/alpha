#!/usr/bin/env python3
"""TK-989 prereg section 4: the ceiling and the gap split from STORED files only (trades-p1.jsonl + cap-p1.csv); no tape, no book.

  python3 ceil989.py <trades-p1.jsonl> <cap-p1.csv> > ceiling.txt

(a) gap split of the book line vs the engine (cap-p1 xgap_mkt / xgap_bb) by trade kind (rt / trail / stop), cell, year, S: $ and pp a month.
(b) ceiling of a limit exit at the return to the level: every rt exit leg filled at the engine's own rt trigger price (the standing rt price at
    its fill: the last place / reprice of the lot's rt order) at the maker fee, zero give-ups: C1 = Σ qty × (fill px − trigger px) + the fee
    difference; C1+ = the positive-gap legs only; C2 = C1 + xgap_mkt of the rt trades (book line).
(c) the same for ALL market exits (stop / trail / rt) as context.
Months: 2025 Aug–Dec (5), 2026 Jan–Nov (11) as TK-984; month % = Σ $ of the month / S, mean over the months of the year (L1, fixed size).
"""
import csv
import json
import sys
from collections import defaultdict

PX = 1e8
TAKER, MAKER = 3.5 * 0.9, 1.4 * 0.9
SIZES = (500, 2500)
LEVEL = {  # TK-984 card, primary line (engine + size cost), month % mean per year: (cell, S) -> (2025 Aug–Dec, 2026 Jan–Nov)
    ("K0N+e", 500): (3.26, 3.25), ("K0N+e", 2500): (2.20, 2.18),
    ("K5N+e", 500): (3.85, 3.90), ("K5N+e", 2500): (2.87, 2.99),
}
M25 = ["2025-08", "2025-09", "2025-10", "2025-11", "2025-12"]
M26 = [f"2026-{m:02d}" for m in range(1, 12)]
YEARS = (("2025 Aug–Dec", M25), ("2026 Jan–Nov", M26))


def legs_of(t):
    """-> list of (class, lot, fill_px, trig_px, qty_per_k_coins) for every market exit leg of a trade."""
    ent = {}
    for lot, oid, role, typ, ev, ms, px, su, note in t["orders"]:
        if role in ("e1", "e2") and ev == "fill":
            ent[lot] = px
    rt_px = {}
    out = []
    for lot, oid, role, typ, ev, ms, px, su, note in t["orders"]:
        if role == "rt" and ev in ("place", "reprice"):
            rt_px[lot] = px
        if ev == "fill" and typ != "limit" and role not in ("e1", "e2") and lot in ent:
            cls = "rt" if role == "rt" else ("trail" if note == "trail" else "stop")
            qty = su / 1e6 * PX / ent[lot]  # coins at k = 1
            out.append((cls, lot, px, rt_px.get(lot) if cls == "rt" else None, qty))
    return out


def main(trades, cap):
    cell_of, tr = defaultdict(set), {}
    for ln in open(trades):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        cell_of[key].add(t["cell"])
        tr[key] = t
    capr = {}
    for r in csv.DictReader(open(cap)):
        if r["status"] == "ok" and r["size"]:
            capr[(r["sym"], int(r["sig"]), int(r["size"]))] = r
    rows = defaultdict(lambda: defaultdict(float))  # (cell, S, year, what) -> month -> $
    cnt = defaultdict(int)
    for key, t in tr.items():
        mo = t["day"][:7]
        if mo not in M25 + M26:
            continue
        legs = legs_of(t)
        for S in SIZES:
            k = S / 500
            c1 = c1p = ctx = 0.0
            for cls, lot, fill, trig, qty in legs:
                if cls == "rt" and trig is not None:
                    q = qty * k
                    price = q * (fill - trig) / PX
                    fee = q / PX * (fill * TAKER - trig * MAKER) / 1e4
                    c1 += price + fee
                    c1p += max(price, 0.0) + fee
            r = capr.get((key[0], key[1], S))
            g_mkt = float(r["xgap_mkt"]) if r else 0.0
            g_bb = float(r["xgap_bb"]) if r else 0.0
            for cell in cell_of[key]:
                yr = 0 if mo in M25 else 1
                R = rows[(cell, S, yr)]
                R[("C1", mo)] += c1
                R[("C1+", mo)] += c1p
                if t["kind"] == "rt":
                    R[("C2", mo)] += c1 + g_mkt
                    R[("gap_rt_mkt", mo)] += g_mkt
                    R[("gap_rt_bb", mo)] += g_bb
                    cnt[(cell, S, yr, "rt")] += 1
                else:
                    R[("C2", mo)] += c1
                    R[("gap_" + t["kind"] + "_mkt", mo)] += g_mkt
                    R[("gap_" + t["kind"] + "_bb", mo)] += g_bb
                    cnt[(cell, S, yr, t["kind"])] += 1
                R[("gap_all", mo)] += g_mkt + g_bb
                R[("cov", mo)] += 1 if r else 0
                R[("n", mo)] += 1
    print("TK-989 ceiling + gap split (stored files only). pp a month = mean over the months of the year of (Σ $ of the month / S) × 100.")
    for (cell, S) in sorted({(c, s) for c, s, _ in rows}):
        for yr, (name, months) in enumerate(YEARS):
            R = rows[(cell, S, yr)]
            pp = lambda w: 100 * sum(R[(w, m)] for m in months) / len(months) / S  # noqa: E731
            n = sum(R[("n", m)] for m in months)
            cv = sum(R[("cov", m)] for m in months)
            lev = LEVEL[(cell, S)][yr]
            nxt = int(lev) + 1
            print(f"\n{cell} · S = {S} $ · {name} · trades {n:.0f} (book-covered {cv:.0f}; rt {cnt[(cell, S, yr, 'rt')]}, trail {cnt[(cell, S, yr, 'trail')]}, stop {cnt[(cell, S, yr, 'stop')]})")
            print(f"  level (TK-984 primary) {lev:+.2f} % → next rung {nxt}, gap {nxt - lev:+.2f} pp a month")
            print(f"  gap book − engine, pp a month, market exits (xgap_mkt) / take buy-back (xgap_bb): rt {pp('gap_rt_mkt'):+.3f} / {pp('gap_rt_bb'):+.3f} · "
                  f"trail {pp('gap_trail_mkt'):+.3f} / {pp('gap_trail_bb'):+.3f} · stop {pp('gap_stop_mkt'):+.3f} / {pp('gap_stop_bb'):+.3f} · all {pp('gap_all'):+.3f}")
            print(f"  ceiling limit exit at the return (rt legs at the trigger price, maker, no give-ups), pp a month: engine line C1 {pp('C1'):+.3f} (positive-gap legs only {pp('C1+'):+.3f}); "
                  f"book line C2 {pp('C2'):+.3f}")
            print(f"  C1 ≥ gap: {pp('C1') >= nxt - lev}; C2 ≥ gap: {pp('C2') >= nxt - lev}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
