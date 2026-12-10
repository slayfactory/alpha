#!/usr/bin/env python3
"""TK-984 part A tables (prereg PS-1334): engine p 1 / p 2 vs the stored p 3 post-hoc first-come (TK-983), L1 and L3, per year and month;
vessels; replacement trades trade by trade.

  nice -n 19 python3 tables_a.py <part-A root, e.g. /data/tk984/a> > tables-a.txt      (srv, stdlib)

Money: pnl = engine net × 5 (2 500 $ notional = one position on the whole deposit). p 1: weight 1; p 2: ½ deposit per position (weight ½);
p 3 post-hoc: first-come drop of overlapping trades (TK-983 rule). Metrics and loader = tools/p42/tk983/slots_check.py.
Amendment 2 (PS-1339, В-266): p 1 / p 2 exist only for the windows actually run (y08…y12 + 2026); p 3 rows = the stored TK-960 cells
(byte-equal to this batch's p 3 by the run gate); «2025 Jan–Jul» = stored p 3 rows + the TK-904 p = 1 evidence, no engine re-run possible.
"""
import collections
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk983"))
import slots_check as SC  # noqa: E402

CELLS = [("K0N+e", "x_e25_cn", "/data/tk960/b2"), ("K5N+e", "k5n_e25", "/data/tk960/b3")]
PERIODS = (("2025 Jan–Jul", "2025-01-01", "2025-08-01", True), ("2025 Aug–Dec", "2025-08-01", "2026-01-01", False),
           ("2026 Jan–Nov", "2026-01-01", "2026-12-01", False))
TK904 = {"K0N+e": "TK-904 evidence (older base K0N, no e 0,25, whole 2025): p 1 +597,6 $ vs p 3 +744,5 $",
         "K5N+e": "TK-904 evidence (older base K5N, no e 0,25, whole 2025): p 1 +360,8 $ vs p 3 +346,9 $"}


def load(root, cell):
    """SC.load over the windows that exist for this cell (2025 y01…y07 cannot be re-run, В-266)."""
    keep = SC.C.W25
    SC.C.W25 = [x for x in keep if os.path.isdir(f"{root}/run/{x[0]}/{cell}")]
    try:
        return SC.load(root, cell)
    finally:
        SC.C.W25 = keep


def months_line(m):
    return "; ".join(f"{k} {v:+.2f}" for k, v in m["months"].items())


def vessels_block(name, y, lo, hi, r3, r1, post):
    ms_ = sorted({r["mo"] for r in r3 + r1 if lo <= r["day"] < hi})
    print(f"\n== vessels {name} {y}: month | ⅓ = p 3 all trades (Σ/7 500) | p1 = engine one place (Σ/2 500) | post = p 3 first-come (Σ/2 500)")
    tot = {"⅓": [], "p1": [], "post": []}
    for m in ms_ + ["MEAN/MONTH"]:
        if m == "MEAN/MONTH":
            k = len(ms_)
            vs = {}
            for lab, v in tot.items():
                vs[lab] = {c: (sum(x[c][0] for x in v) / k, sum(x[c][1] for x in v) / k) for c in ("stop", "small", "win")}
                vs[lab].update(n=sum(x["n"] for x in v) / k, net=sum(x["net"] for x in v) / k)
        else:
            vs = {"⅓": SC.vessels([r for r in r3 if r["mo"] == m], 7500), "p1": SC.vessels([r for r in r1 if r["mo"] == m], 2500),
                  "post": SC.vessels([r for r in post if r["mo"] == m], 2500)}
            for lab in tot:
                tot[lab].append(vs[lab])
        print(f"  {m} | " + " | ".join(
            f"{lab}: n {v['n']:.1f} st {v['stop'][0]:.1f}·{v['stop'][1]:+.2f} sm {v['small'][0]:.1f}·{v['small'][1]:+.2f} w {v['win'][0]:.1f}·{v['win'][1]:+.2f} net {v['net']:+.2f}"
            for lab, v in vs.items()))


def main(root):
    for name, cell, stored in CELLS:
        r3, rej3, _ = SC.load(stored, cell)
        r1, rej1, _ = load(root, cell + "_p1")
        r2, rej2, _ = load(root, cell + "_p2")
        post, _ = SC.first_come(r3)
        print(f"\n######## {name}: rows p3 {len(r3)} p1 {len(r1)} p2 {len(r2)}; rejections [consumed,busy,coin_pause,global_pause,cap,no_outcome] "
              f"p3 {rej3} p1 {rej1} p2 {rej2}")
        for y, lo, hi, stored_only in PERIODS:
            f = lambda rs: [r for r in rs if lo <= r["day"] < hi]  # noqa: E731
            print(f"\n== {name} {y}")
            if stored_only:
                print(f"  no engine re-run possible (В-266): stored p 3 rows only; {TK904[name]}")
                for lab, wr in (("p 3 post-hoc first-come", [(r, 1.0) for r in f(post)]), ("p 3 all trades (⅓ deposit)", [(r, 1 / 3) for r in f(r3)])):
                    for L in (1, 3):
                        m = SC.metrics(wr, L, lo, hi)
                        print(f"  {lab:28s} L{L}: {SC.fmt(m)}")
                        print(f"  {'':28s}     months: {months_line(m)}")
                continue
            for lab, wr in (("p 3 post-hoc first-come", [(r, 1.0) for r in f(post)]), ("p 1 engine (whole deposit)", [(r, 1.0) for r in f(r1)]),
                            ("p 2 engine (½ deposit each)", [(r, 0.5) for r in f(r2)])):
                for L in (1, 3):
                    m = SC.metrics(wr, L, lo, hi)
                    print(f"  {lab:28s} L{L}: {SC.fmt(m)}")
                    print(f"  {'':28s}     months: {months_line(m)}")
            k1 = {(r["sym"], r["ent"]): r for r in f(r1)}
            kp = {(r["sym"], r["ent"]): r for r in f(post)}
            new = [k1[k] for k in k1 if k not in kp]
            lost = [kp[k] for k in kp if k not in k1]
            for lab, xs in (("in p 1, not in post-hoc (replacement)", new), ("in post-hoc, not in p 1", lost)):
                c = collections.Counter(r["cl"] for r in xs)
                print(f"  {lab}: n {len(xs)} Σ {sum(r['pnl'] for r in xs):+.2f} $ (stops {c['stop']}, small {c['small']}, wins {c['win']})")
                for r in sorted(xs, key=lambda r: r["ent"]):
                    same = [p for p in f(r3) if p["sym"] == r["sym"] and abs(p["ent"] - r["ent"]) < 3_600_000 and p is not r]
                    print(f"     {r['day']} {r['sym']:14s} {r['cl']:5s} {r['pnl']:+8.2f} $  hold {(r['ext'] - r['ent']) / 60000:.1f} min"
                          f"  p3 trades of the coin within 1 h: {len(same)}")
            vessels_block(name, y, lo, hi, f(r3), f(r1), f(post))


if __name__ == "__main__":
    main(sys.argv[1])
