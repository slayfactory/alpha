#!/usr/bin/env python3
"""TK-953 critic: the add-on lot of a100c<cell> split by the fire's place — inside the base-trade frame window (fire ≤ sig + 59.5 s: every setup has
frames there) vs after it (frames exist there only in setups that later reached L: the TK-943 touch-fill window). Per year: n, stops / small / wins n·$, Σ.
Also: setups with no touch, their base trades lasting beyond sig + 59.5 s (where a live model would also look but the test has no frames)."""
import csv, datetime as dt, sys
T0 = {"y07": "2025-06-11", "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11",
      "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
ms = lambda d: int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
root, join, xe, cell = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
J = list(csv.DictReader(open(join)))
P = {(r["sym"], int(r["t"])): r for r in J}
inm = lambda k, y: P[k]["day"][:4] == y and (y == "2026" or P[k]["day"][:7] >= "2025-08")
F = {(r["sym"], int(r["sig_ms"])): int(r["t_ms"]) for r in csv.DictReader(open(xe)) if r["cell"] == cell}
L3, B = {}, {}
for w in T0:
    b0 = ms(T0[w]); yd = "y25" if w.startswith("y") else "y26"
    for r in csv.DictReader(open(f"{root}/{yd}/{w}/a100c{cell}/short-x2.csv")):
        k = (r["sym"], b0 + int(r["sig_ms"]))
        if k in P and P[k]["w"] == w and r["lot3"] == "1":
            L3[k] = (r["kind3"], 5 * float(r["net3"]))
    for r in csv.DictReader(open(f"{root}/{yd}/{w}/c5n/short-trades.csv")):
        k = (r["sym"], b0 + int(r["sig_ms"]))
        if k in P and P[k]["w"] == w:
            B[k] = (b0 + int(r["exit_ms"]), r["kind"], 5 * float(r["net"]))
for y in ("2025", "2026"):
    for nm, sel in (("inside sig+59.5 s", lambda d: d <= 59_500), ("after (touch-window only)", lambda d: d > 59_500)):
        ks = [k for k in L3 if inm(k, y) and k in F and sel(F[k] - k[1])]
        d = {"stop": [0, 0.0], "small": [0, 0.0], "win": [0, 0.0]}
        for k in ks:
            kd, n = L3[k]; c = "stop" if kd == "stop" else ("win" if n > 0 else "small"); d[c][0] += 1; d[c][1] += n
        print(f"{y} add-on {nm}: n {len(ks)} · st {d['stop'][0]}·{d['stop'][1]:+.0f} sm {d['small'][0]}·{d['small'][1]:+.0f} w {d['win'][0]}·{d['win'][1]:+.0f} Σ {sum(v[1] for v in d.values()):+.0f}"
              f" · touch setups {sum(P[k]['t_fill'] == '1' for k in ks)}")
    nt = [k for k in B if inm(k, y) and P[k]["t_fill"] != "1"]
    lng = [k for k in nt if B[k][0] > k[1] + 59_500]
    st = [k for k in lng if B[k][1] == "stop"]
    print(f"{y} no-touch setups {len(nt)} (fires there {sum(k in F for k in nt)}); base trade open past sig+59.5 s {len(lng)}; of them base stops {len(st)} · {sum(B[k][2] for k in st):+.0f} $"
          f" · all base stops {sum(1 for k in B if inm(k, y) and B[k][1] == 'stop')} of which no-touch {sum(1 for k in nt if B[k][1] == 'stop')}")
