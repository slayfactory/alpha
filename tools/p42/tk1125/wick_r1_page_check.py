#!/usr/bin/env python3
"""TK-1125 R1: the centre and the rung the PAGE serves for a sample of fills of the layer wk-r1, against the stored values of the run (stdlib only; the page's own decode of lib/bars.ts decodeCentre / lib/bands.ts decodePlacements repeated).
For each sampled fill: the served trade file `data/runs/wk-r1/trades/<i>.json` -> the knot of the centre at the placement print (the time of the fill's ladder `bd.pt[bd.fp]`) must equal the stored `centre` of the fill (the index row's `lvl` and the run's fills csv `centre`) to half a quantum of the file (tick / 32),
and the level of the fill's rung (side `bd.fs`, multiple `bd.fm`) in that ladder must equal the stored entry price `level` (within 1e-6 tick). The fill is found in the csv by (symbol, entry ms).
usage: python wick_r1_page_check.py <base url, e.g. http://5.231.25.224:8090> <layer-run/fills.csv.gz> [n=20] [seed=7] [out.md]"""
import csv
import gzip
import json
import random
import sys
import urllib.request


def get(url):
    for k in range(4):                                                          # the link from the PC drops now and then
        try:
            return json.loads(urllib.request.urlopen(url, timeout=60).read().decode("utf-8"))
        except OSError:
            if k == 3:
                raise


def main(base, fills_csv, n=20, seed=7, out=None):
    rows = {}
    for r in csv.DictReader(gzip.open(fills_csv, "rt", encoding="utf-8")):
        rows.setdefault((r["sym"], int(r["t_in"])), []).append(r)                      # two fills of a coin may enter on the same ms (two rungs): told apart by the entry price
    idx = get(f"{base}/data/runs/wk-r1/trades/index.json")
    cols = idx["cols"]
    ci = {c: k for k, c in enumerate(cols)}
    trades = idx["trades"]
    rnd = random.Random(seed)
    sample = rnd.sample(range(len(trades)), n)
    lines = [f"# wk-r1 as served by {base}: {n} fills of {len(trades)} (seed {seed}); stored = the run's fills csv; page = decode of the served trade file", "",
             "| fill | coin | entry ms | stored centre | page centre at the placement print | |Δ| in quanta | stored level | page level of the rung | knots | ladders | ok |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    bad = 0
    for k in sample:
        t = trades[k]
        i, sym, entry = t[ci["i"]], t[ci["sym"]], t[ci["entry_ms"]]
        stored = min(rows[(sym, entry)], key=lambda r: abs(float(r["p_in"]) - t[ci["entry_px"]]))
        d = get(f"{base}/data/runs/wk-r1/trades/{i}.json")
        ctr, bd = d["ctr"], d["bd"]
        assert "t" in ctr and bd["k"] == "P", "the file is not on the event format"
        u = ctr["u"]
        val, tm, v, tt = 0, ctr["t0"], [], []
        for dc, dt in zip(ctr["c"], ctr["t"]):
            val += dc
            tm += dt
            v.append(val * u)
            tt.append(tm)
        pt, s = [], bd["t0"]
        for x in bd["pt"]:
            s += x
            pt.append(s)
        nr = bd["nr"]
        sd, m = bd["fs"], bd["fm"]
        key = next(q for q in range(nr) if abs(bd["m"][q] - m) < 1e-9) + (0 if sd > 0 else nr)
        fp = bd["fp"]
        lvl = bd["lv"][fp * 2 * nr + key] * bd["tk"]
        tp = pt[fp]
        pos = [q for q, x in enumerate(tt) if x == tp]
        cen = v[pos[0]] if pos else float("nan")
        sc, sl = float(stored["centre"]), float(stored["level"])
        ok = bool(pos) and abs(cen - sc) <= u / 2 * (1 + 1e-9) + 1e-9 * abs(sc) and abs(lvl - sl) <= 1e-6 * bd["tk"] and abs(float(t[ci["lvl"]]) - sc) <= 1e-12 * abs(sc) and abs(t[ci["entry_px"]] - sl) <= 1e-12 * abs(sl)
        bad += not ok
        lines.append(f"| {i} | {sym} | {entry} | {sc:.10g} | {cen:.10g} | {abs(cen - sc) / u:.3f} | {sl:.10g} | {lvl:.10g} | {len(tt)} | {bd['n']} | {'yes' if ok else 'NO'} |")
    lines += ["", f"**{n - bad} of {n} equal** (centre within half a quantum, level exact; the index row's `lvl` / `entry_px` equal the csv too)."]
    text = "\n".join(lines) + "\n"
    print(text)
    if out:
        open(out, "w", encoding="utf-8").write(text)
    return bad


if __name__ == "__main__":
    a = sys.argv
    sys.exit(1 if main(a[1], a[2], int(a[3]) if len(a) > 3 else 20, int(a[4]) if len(a) > 4 else 7, a[5] if len(a) > 5 else None) else 0)
