# Glue: reads the page's stored stick table and funding rows, a critic's check; no engine, page or later run is built on it
import sys; Q = sys.argv[1]
src = open("/data/tk1125/bol-critic/a7.py").read().split("BIN = ")[0].replace("sys.argv[1]", "Q"); exec(src)
LO = {"fj": 0, "od": 1}[Q]; S_ = []
for r in table("/data/tk1125/build-or-leave/out/sticks.tsv"):
    t = int(r["t_ms"])
    if int(r["range"]) != LO or not lo < t // DAY <= hi: continue
    s, p = s24(r["sym"], t), s24(r["sym"], t - DAY); f = lambda k: float(r[k]) if r[k] not in ("", "-", "NaN", "nan") else None
    S_.append(dict(sym=r["sym"], t=t, up=r["sd"] == "-1", size=abs(float(r["tip"]) / float(r["ref"]) - 1) * 100, s=s, d=None if None in (s, p) else s - p, g60=f("g60"), g240=f("g240"), past=f("past_tip"), b4=f("beyond4"), oi=f("oi_hold")))
cd = collections.Counter(); BIN = [(-1e9, -5), (-5, -3), (-3, -1), (-1, -.3), (-.3, 0), (0, .1), (.1, 1), (1, 1e9)]
syms = {l.split("\t")[1] for l in open(f"{O}/list/days.tsv")} - {"sym", "LYNUSDT"}
for y in syms:
    for d in range(lo + 1, hi + 1):
        s = s24(y, d * DAY)
        if s is not None: cd[next(i for i, (a, c) in enumerate(BIN) if a < s <= c)] += 1
med = lambda v: sorted(v)[len(v) // 2] if v else float("nan")
print(Q, "sticks to the last day of the lots", len(S_), "without funding", sum(x["s"] is None for x in S_))
for i, (a, c) in enumerate(BIN):
    for up in (True, False):
        v = [x for x in S_ if x["up"] == up and x["s"] is not None and a < x["s"] <= c]; n = len(v) or 1; z = sorted(x["size"] for x in v)
        print(f"  sum24 {a:g} .. {c:g} {'rise' if up else 'fall'} {len(v):5d} sticks {len({x['sym'] for x in v}):3d} coins, {cd[i]:6d} coin-days, a day {len(v) / max(1, cd[i]):.2f}, of 10 %+ a day {sum(x > 10 for x in z) / max(1, cd[i]):.3f}; size med {med(z):.1f} p90 {z[int(.9 * n)] if z else 0:.1f}, 10 %+ {100 * sum(x > 10 for x in z) / n:.1f} %, 15 %+ {100 * sum(x > 15 for x in z) / n:.1f} %; g60 {med([x['g60'] for x in v if x['g60'] is not None]):.2f} past tip {100 * sum(x['past'] == 1 for x in v) / n:.0f} %; breakouts {100 * sum((x['b4'] or 0) > 0 for x in v) / n:.0f} %, OI up over it {100 * sum((x['oi'] or 0) > 0 for x in v) / n:.0f} %")
b = lambda up, br: [x for x in S_ if x["up"] == up and x["b4"] is not None and (x["b4"] > 0) == br]
for br in (True, False): print("  ", "breakout" if br else "inside", *(f"{'rise' if up else 'fall'} n {len(b(up, br))} g60 {med([x['g60'] for x in b(up, br) if x['g60'] is not None]):.3f} g240 {med([x['g240'] for x in b(up, br) if x['g240'] is not None]):.3f} OI up {100 * sum((x['oi'] or 0) > 0 for x in b(up, br)) / len(b(up, br)):.0f} %" for up in (True, False)))
