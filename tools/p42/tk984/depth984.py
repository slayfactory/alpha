#!/usr/bin/env python3
"""TK-984 amendment 5 (PS-1350): size per coin by its book depth — s_i = min(S, k × D_i), D_i = bid $ within 1 % of mid at entry.

  nice -n 19 python3 depth984.py <trades-p1.jsonl> <cap-p1.csv> <bookdir> > depth.txt        (srv; numpy)

Money per trade = the PS-1345 primary: engine × s / 500 + (book(s) − book(500) × s / 500) on the same captured book (sim984 rules);
uncovered trades: D = the coin's median covered D of the year (else the year median), net = s × r(s), r = the amendment-1 extrapolated
primary return per $ at the ladder sizes, linear in log size (s < 500 → r(500)). Deposit = S (idle part earns 0).
k* per cell and S = best mean month % in 2025 Aug–Dec; 2026 = check. Δ vs the flat line at the same S with MDE = 2,8 × sd(Δ month) / √n.
"""
import collections
import json
import math
import os
import statistics as st
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cap984 as C  # noqa: E402
import sim984 as S  # noqa: E402
import tables_b as TB  # noqa: E402

DEPOSITS = (2_500, 5_000, 10_000, 25_000, 50_000)
KS = (0.02, 0.05, 0.10)


def size_of(dep, k, cap):
    return min(cap, k * dep)


def r_interp(r_at, s):
    """r_at = {ladder size: return per $}; linear in log size between ladder points, flat below 500 and above the top."""
    xs = sorted(r_at)
    if s <= xs[0]:
        return r_at[xs[0]]
    if s >= xs[-1]:
        return r_at[xs[-1]]
    for a, b in zip(xs, xs[1:]):
        if a <= s <= b:
            w = (math.log(s) - math.log(a)) / (math.log(b) - math.log(a))
            return r_at[a] + w * (r_at[b] - r_at[a])
    raise AssertionError(s)


def mde(d):
    return 2.8 * st.stdev(d) / math.sqrt(len(d)) if len(d) > 1 else float("nan")


class Replay:
    """book(s) of one covered trade at any position s, cached (sim984 on the captured book; funding × k as cap984)."""

    def __init__(self, raw, bookdir):
        self.raw, self.bookdir, self.cache, self.ctx = raw, bookdir, {}, {}

    def __call__(self, key, s):
        if (key, s) in self.cache:
            return self.cache[(key, s)]
        if key not in self.ctx:
            t = self.raw[key]
            z = np.load(f"{self.bookdir}/b/{t['sym']}-{t['sig']}.npz")
            tape = list(zip(z["tt"].tolist(), z["tp"].tolist(), z["tq"].tolist(), z["tbm"].tolist())) if "tt" in z else []
            self.ctx = {key: (S.parse(t["orders"]), C.book_fn(z, tape), tape, t["funding"])}  # one trade at a time (memory)
        lots, book_at, tape, fund = self.ctx[key]
        k = s / 500
        r = S.simulate(lots, book_at, tape, k)
        self.cache[(key, s)] = r["gross"] - r["fees"] + fund * k
        return self.cache[(key, s)]


def cell_nets(ts, rep):
    """{(D, k): {id(t): (s, net)}} for one cell (all trades of the periods)."""
    ex = TB.extrapolate(ts)
    dmed = collections.defaultdict(list)
    for t in ts:
        if t["cov"] and t["rows"][500]["dep1_usd"] == t["rows"][500]["dep1_usd"]:
            dmed[(TB.year_of(t), t["sym"])].append(t["rows"][500]["dep1_usd"])
            dmed[(TB.year_of(t), None)].append(t["rows"][500]["dep1_usd"])
    out = {}
    for t in sorted(ts, key=lambda t: (t["sym"], t["sig"])):
        dep = t["rows"][500]["dep1_usd"] if t["cov"] else float("nan")
        if dep != dep:  # uncovered (or no book side at entry): the coin's median covered D of the year, else the year median
            dep = st.median(dmed.get((TB.year_of(t), t["sym"])) or dmed[(TB.year_of(t), None)])
        if not t["cov"]:
            r_at = {L: (t["eng"] * L / 500 + ex[id(t)][L][0] - ex[id(t)][500][0] * L / 500) / L for L in TB.SIZES}
        for D in DEPOSITS:
            for k in KS:
                s = size_of(dep, k, D)
                if t["cov"]:
                    net = t["eng"] * s / 500 + rep((t["sym"], t["sig"]), s) - t["rows"][500]["net"] * s / 500
                else:
                    net = s * r_interp(r_at, s)
                out.setdefault((D, k), {})[id(t)] = (s, net, s >= D - 1e-9)
    flat = {D: {id(t): t["eng"] * D / 500 + ex[id(t)][D][0] - ex[id(t)][500][0] * D / 500 for t in ts} for D in DEPOSITS}
    return out, flat


def months(m, ms_):
    return [m["months"].get(x, 0.0) for x in ms_]


def main(trades_path, cap_path, bookdir):
    ts, _ = TB.load(trades_path, cap_path)
    ts = [t for t in ts if TB.year_of(t)]
    raw = {}
    for ln in open(trades_path):
        t = json.loads(ln)
        raw[(t["sym"], t["sig"])] = t
    rep = Replay(raw, bookdir)
    print(f"amendment 5 (PS-1350): k tried {len(KS)} {KS} × deposits {DEPOSITS} × cells {TB.CELLS}; k* = best mean month % on 2025 Aug–Dec, 2026 = check")
    for name in TB.CELLS:
        tc = [t for t in ts if t["cell"] == name]
        nets, flat = cell_nets(tc, rep)
        print(f"\n################ {name}: trades {len(tc)} (covered {sum(t['cov'] for t in tc)})")
        for D in DEPOSITS:
            res = {}
            for y, lo, hi in TB.YEARS:
                ty = [t for t in tc if lo <= t["day"] < hi]
                ms_ = sorted({t["mo"] for t in ty})
                mf = TB.metrics([(t, flat[D][id(t)]) for t in ty], D, lo, hi)
                for k in KS:
                    m = TB.metrics([(t, nets[(D, k)][id(t)][1]) for t in ty], D, lo, hi)
                    sz = [nets[(D, k)][id(t)][0] for t in ty]
                    capped = sum(nets[(D, k)][id(t)][2] for t in ty)
                    d = [a - b for a, b in zip(months(m, ms_), months(mf, ms_))]
                    res[(y, k)] = (m, mf, st.mean(sz), capped / len(ty), st.mean(d), mde(d))
            kstar = max(KS, key=lambda k: res[("2025", k)][0]["mean_mo"])
            print(f"\n== {name} deposit {D:,} $: k* = {kstar} (chosen on 2025 Aug–Dec)")
            for y, *_ in TB.YEARS:
                for k in KS:
                    m, mf, msz, cap, dm, md = res[(y, k)]
                    tag = "k*" if k == kstar else "  "
                    print(f"  {y} {tag} k {k:.2f}: mean size {msz:,.0f} $ (at cap {100 * cap:.0f} %) | {TB.fmt(m)}")
                    print(f"  {'':12s}  months: {TB.months_summary(m['months'])}")
                    print(f"  {'':12s}  vs flat {D:,} $ ({mf['mean_mo']:+.2f} % = {mf['usd_mo']:+,.0f} $/mo): Δ {dm:+.2f} pp/month, MDE {md:.2f}"
                          + (" — beyond MDE" if abs(dm) > md else " — within MDE"))
            m26 = res[("2026", kstar)]
            best_flat = {"K0N+e": 59, "K5N+e": 107}[name]
            ok = m26[0]["usd_mo"] > best_flat and m26[4] > m26[5]
            print(f"  rule (2026 check, k*): {m26[0]['usd_mo']:+,.0f} $/mo vs the flat best grid point +{best_flat} $; Δ {m26[4]:+.2f} vs MDE {m26[5]:.2f} → "
                  + ("holds more money" if ok else "not shown"))


if __name__ == "__main__":
    main(*sys.argv[1:4])
