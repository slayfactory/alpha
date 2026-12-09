#!/usr/bin/env python3
"""TK-975 Fable critic, third pass: capital model A (tie-break, slot reuse, size cost) and the order-book walk sample. Read-only.
  python3 critic975e.py <d/bars> <v2b/ev> <walk.jsonl>"""
import contextlib, io, json, os, sys
import numpy as np
sys.path.insert(0, "/data/tk-975/code/tools/p42/tk975")
_a, sys.argv = sys.argv, sys.argv[:3]
with contextlib.redirect_stdout(io.StringIO()):
    import dcap
sys.argv = _a
SIZES = [500, 1000, 2000, 5000, 10000, 20000, 50000]


def sim(t0, t1, nt, tie, gap=0, cost=None, dep=0.0):
    """one position at a time, 100 % equity. tie: key for equal t0. gap: ms the slot stays busy after t1. cost(size $) → bps."""
    o = sorted(range(len(t0)), key=lambda i: (t0[i], tie(i)))
    eq, busy, taken, ties = 1.0, -1, 0, 0
    last_t = None
    for i in o:
        if last_t == t0[i]:
            ties += 1
        last_t = t0[i]
        if t0[i] < busy:
            continue
        c = cost(eq * dep) if cost else 0.0
        eq *= 1 + (nt[i] - c) / 1e4
        busy = t1[i] + gap
        taken += 1
    return eq, taken, ties


def main(sb, st, wj):
    with contextlib.redirect_stdout(io.StringIO()):
        b, t = dcap.bars(sb), dcap.ticks(st)
    R = [json.loads(x) for x in open(wj)]
    ent = [(r, r["entry"]) for r in R if "entry" in r and "walk" in r["entry"] and abs(r["entry"].get("last_vs_mid_bps", 0)) <= 25]
    w = np.array([1.0 if r["kind"] == 2 else 562 / 120 for r, _ in ent])
    print("## walk sample: entry books", len(ent), "stops among them", sum(r["kind"] == 2 for r, _ in ent))
    tab = {}
    for s in SIZES:
        v = np.array([min(e["walk"][str(s)] if e["walk"][str(s)] is not None else 1e9, 300) for _, e in ent])
        tab[s] = float((v * w).sum() / w.sum())
        print(f"  {s}: mean as reported {v.mean():.2f} · reweighted to the 603 trades {tab[s]:.2f} · stop trades {v[w == 1].mean():.2f} others {v[w > 1].mean():.2f}")
    # stale book: the last print is beyond the best quote on the taker side
    beyond = [r["d"] * e["last_vs_mid_bps"] > e["spread_bps"] / 2 + 0.5 for r, e in ent if "last_vs_mid_bps" in e]
    lv = np.array([r["d"] * e["last_vs_mid_bps"] for r, e in ent if "last_vs_mid_bps" in e])
    age = np.array([e["last_age_ms"] for r, e in ent if "last_age_ms" in e])
    print(f"  last print beyond the best taker-side quote by > 0,5 bps: {np.mean(beyond) * 100:.0f} % · signed (print − mid) toward the trade side: mean {lv.mean():+.2f} median {np.median(lv):+.2f} p90 {np.percentile(lv, 90):+.2f} · last print age median {np.median(age):.0f} ms")
    v2 = np.array([min(e["walk"]["5000"] or 1e9, 300) for _, e in ent if "last_vs_mid_bps" in e])
    bm = np.array(beyond)
    print(f"  walk 5 k$ where the book is behind the prints {v2[bm].mean():.2f} (n {int(bm.sum())}) vs in line {v2[~bm].mean():.2f} (n {int((~bm).sum())})")
    stp = [r["stop"] for r in R if "stop" in r and "walk" in r["stop"] and abs(r["stop"].get("last_vs_mid_bps", 0)) <= 25]
    stab = {s: float(np.mean([min(e["walk"][str(s)] if e["walk"][str(s)] is not None else 1e9, 300) for e in stp])) for s in SIZES}

    def cost(size, mult=1.0):
        xs = np.log(SIZES)
        e = np.interp(np.log(max(size, 500)), xs, [tab[s] - tab[500] for s in SIZES])
        s_ = np.interp(np.log(max(size, 500)), xs, [stab[s] - stab[500] for s in SIZES])
        if size > 50000:
            e, s_ = e * size / 50000, s_ * size / 50000
        return mult * (e + 0.78 * e + 0.07 * s_)

    print("  cost per trade (entry + time exit as entry + stop share), bps:", {s: round(cost(s), 1) for s in SIZES})
    for name, (t0, t1, nt), gap in (("2025 bars", b, 60_000), ("2026 ticks", t, 0)):
        print(f"\n## {name}: n {len(t0)} mean {nt.mean():+.2f}")
        for nm, tie in (("as coded (earliest exit first)", lambda i: t1[i]), ("worst trade first", lambda i: nt[i]), ("best trade first", lambda i: -nt[i]),
                        ("input order", lambda i: i)):
            eq, tk, ties = sim(t0, t1, nt, tie)
            print(f"  tie {nm}: equity ×{eq:.3f} taken {tk} (trades sharing an entry time with the previous one: {ties})")
        eq, tk, _ = sim(t0, t1, nt, lambda i: i, gap=gap)
        print(f"  slot busy until the end of the exit minute (+{gap} ms): ×{eq:.3f} taken {tk}")
        for dep in (500, 2000, 5000, 10000, 20000, 50000):
            eq, tk, _ = sim(t0, t1, nt, lambda i: i, gap=gap, cost=cost, dep=dep)
            eq2, _, _ = sim(t0, t1, nt, lambda i: i, gap=gap, cost=lambda s: cost(s, 0.5), dep=dep)
            n_m = (t1.max() - t0.min()) / 86_400_000 / 30.44
            print(f"  start deposit {dep} $ with the book cost: ×{eq:.3f} ({(eq ** (1 / n_m) - 1) * 100:+.2f} % a month) → end {dep * eq:,.0f} $ · half the cost ×{eq2:.3f}")


main(*sys.argv[1:4])
