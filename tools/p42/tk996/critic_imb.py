#!/usr/bin/env python3
"""TK-996 critic probe (11.12.2026): does the order book see ANYTHING on these trades with a definition that is not a «resting bids, fire against fill» snapshot?
The plain book feature with no threshold to tune — the bid / ask imbalance at the touch: bid notional within 10 bps under the best bid against ask notional within 10 bps over the best ask.

  /data/tk943/venv/bin/python critic_imb.py <eval2.json> <rows.json of critic_count.py> <out.json> [workers=2]        (srv; stores as `run.py`)

IMB  = bid10(fire) > ask10(fire)                                    («the bids at the touch are heavier than the asks at the exit second»)
DIMB = bid10 / (bid10 + ask10) at the fire > the same at the fill    («the book leaned to the bids since our fill»)
Populations: the valid pairs of P258 and S60 of the executor's eval2.json (same fill / fire moments, same validity). Self-check: bid10 must equal the executor's stored D_T at both moments.
The kernel is the executor's `bookcond.kernel` with ONE added sum (the ask band), patched in at run time; nothing else differs. Found on seen data, 4 cells (2 flags x 2 populations): a description, not a gate.
"""
from __future__ import annotations

import collections
import json
import os
import sys
import tempfile
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = open(os.path.join(HERE, "bookcond.py"), encoding="utf-8").read()
OLD = "        out[ti, 5] = 1.0\n"
NEW = ("        da = 0.0\n        if ba >= 0:\n            hik = int(math.floor(1.001 * (ba + base) + 1e-9)) - base\n            for k in range(ba, min(hik, nK - 1) + 1):\n"
       "                da += float(k + base) * float(qa[k])\n        out[ti, 5] = da\n")
assert OLD in SRC
TMP = tempfile.mkdtemp(prefix="tk996c_")
open(os.path.join(TMP, "bookcond_imb.py"), "w", encoding="utf-8").write(SRC.replace(OLD, NEW))
sys.path.insert(0, TMP)
sys.path.insert(0, HERE)
import bookcond_imb as B  # noqa: E402
import critic_count as CC  # noqa: E402

STORES = ("/data/tk956/setstore", "/data/tk996/store", "/data/tk996/storeB")
CLS = ("stop", "small", "win")


def work(job):
    (sym, day), pairs = job
    p = next((f"{s}/{sym}/{day}.t956" for s in STORES if os.path.exists(f"{s}/{sym}/{day}.t956")), None)
    if p is None:
        return []
    st = B.Store(p)
    out = []
    for pr in pairs:
        lo, hi = B.band_abs(pr["L"], st.tick)
        o = st.book([pr["fill_ms"], pr["fire_ms"]], [lo, lo], [hi, hi])
        out.append(dict(id=pr["id"], pop=pr["pop"], bid=[float(o[0, 4]), float(o[1, 4])], ask=[float(o[0, 5] * st.depth_scale()), float(o[1, 5] * st.depth_scale())]))
    return out


def cnt(rows):
    c = collections.Counter(r["cl"] for r in rows)
    n = len(rows)
    return f"{n:3d} = {c['win']}·{c['small']}·{c['stop']} N {100 * c['stop'] / n if n else 0:4.1f}"


def main(evalp: str, rowsp: str, outp: str, workers: str = "2"):
    ev = [r for r in json.load(open(evalp)) if r.get("valid") and r["pop"] in ("P258", "S60")]
    g = collections.defaultdict(list)
    for r in ev:
        g[(r["sym"], r["day"])].append(r)
    res = {}
    with Pool(int(workers), maxtasksperchild=1) as pool:
        for o in pool.imap_unordered(work, sorted(g.items())):
            for x in o:
                res[(x["id"], x["pop"])] = x
    money = json.load(open(rowsp))
    mon = {pop: {r["id"]: r for r in money[pop]} for pop in ("P258", "S60")}
    bad = 0
    rows = []
    for r in ev:
        x = res.get((r["id"], r["pop"]))
        if x is None:
            continue
        if any(abs(x["bid"][i] - r["dt"][i]) > 1e-6 * max(1.0, abs(r["dt"][i])) for i in (0, 1)):
            bad += 1
        b0, b1, a0, a1 = x["bid"][0], x["bid"][1], x["ask"][0], x["ask"][1]
        m = mon[r["pop"]].get(r["id"], {})
        rows.append(dict(id=r["id"], pop=r["pop"], cl=r["cl"], part=r["part"], mo=r["mo"], line=m.get("line", ""), flow=bool(r["flow"]), IMB=bool(b1 > a1),
                         DIMB=bool(b1 + a1 > 0 and b0 + a0 > 0 and b1 / (b1 + a1) > b0 / (b0 + a0)), imb1=b1 / (b1 + a1) if b1 + a1 > 0 else None,
                         **{k: m.get(k, 0.0) for k in ("no", "re", "ride", "sec")}))
    print(f"pairs {len(ev)} read {len(rows)}; bid10 differs from the executor's D_T on {bad} pairs")
    for pop, keys in (("P258", ("no", "re")), ("S60", ("no", "ride", "sec"))):
        P = [r for r in rows if r["pop"] == pop]
        print(f"\n== {pop}: valid {cnt(P)}; by year " + CC.yearcnt(P))
        sels = []
        for f in ("IMB", "DIMB"):
            sels += [(f"{f} true", [r for r in P if r[f]]), (f"{f} false", [r for r in P if not r[f]])]
        sels += [("IMB and selling", [r for r in P if r["IMB"] and r["flow"]]), ("DIMB and selling", [r for r in P if r["DIMB"] and r["flow"]])]
        for nm, sel in sels:
            print(f"{nm:18s} | {cnt(sel)} | {CC.yearcnt(sel)}")
        for key in keys:
            print(f"-- money, {key}: n = w·s·st N | stops Σ % | small Σ % | wins Σ % | pp a month (2025 / 2026 / K5N + e) | months")
            for nm, sel in sels:
                print(f"{nm:18s} | {CC.lines(sel, key)}")
    json.dump(rows, open(outp, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:5])
