#!/usr/bin/env python3
"""TK-953 critic: read /data/tk953c (cells 3, 7…10, add-on 1x) on the TK-953 population and months — trade lines per year and month,
the add-on lot by its own exit (stops / small / wins n · $), same-margin base x1.5, months of the add-on lot.

  python3 cmp.py <root /data/tk953c> <join.csv> <xe.csv> <outfile>
"""
import csv
import datetime as dt
import sys

sys.path.insert(0, "/data/tk951/code")
import metrics as M  # noqa: E402

T0 = {"y07": "2025-06-11", "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11",
      "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
      "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}
X = 5.0


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def main(root, join, xe, outf):
    J = list(csv.DictReader(open(join)))
    P = {(r["sym"], int(r["t"])): r for r in J}
    by_w = {}
    for k, r in P.items():
        by_w.setdefault(r["w"], set()).add(k)
    inm = lambda k, y: P[k]["day"][:4] == y and (y == "2026" or P[k]["day"][:7] >= "2025-08")  # noqa: E731
    rows = {}
    for r in csv.DictReader(open(xe)):
        rows.setdefault(int(r["cell"]), set()).add((r["sym"], int(r["sig_ms"])))

    def load(v):
        out = {}
        for w, keys in by_w.items():
            b0 = ms(T0[w])
            d = f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}"
            lots = {}
            try:
                for r in csv.DictReader(open(f"{d}/short-x2.csv")):
                    lots[(r["sym"], b0 + int(r["sig_ms"]))] = dict(l3=r["lot3"] == "1", k3=r["kind3"], n3=X * float(r["net3"]), t3=b0 + int(r["entry3_ms"]))
            except FileNotFoundError:
                pass
            for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if k in keys:
                    net = X * float(r["net"])
                    e = dict(t=b0 + int(r["entry_ms"]), pnl=net, out="stop" if r["kind"] == "stop" else ("win" if net > 0 else "loss"))
                    e.update(lots.get(k, {}))
                    out[k] = e
        return out

    rep = []
    say = lambda s: (print(s), rep.append(s))  # noqa: E731
    base = load("c5n")
    for y in ("2025", "2026"):
        tr = sorted([e for k, e in base.items() if inm(k, y)], key=lambda e: e["t"])
        L, c = M.lines(tr), M.curve(tr)
        say(f"base {y}: n {L['n']} st {L['stop'][0]}·{L['stop'][1]:+.2f} sm {L['small'][0]}·{L['small'][1]:+.2f} w {L['win'][0]}·{L['win'][1]:+.2f} Σ {L['sum']:+.2f} "
            f"hi {c[0]} gap {c[1]:.1f} dd {c[2]:.1f} ({100 * c[2] / 500:.0f} %) | x1.5 {1.5 * L['sum']:+.0f}")
    for c_ in (3, 10, 7, 8, 9):
        v = f"a100c{c_}"
        t = load(v)
        for y in ("2025", "2026"):
            tr = sorted([e for k, e in t.items() if inm(k, y)], key=lambda e: e["t"])
            L, cv = M.lines(tr), M.curve(tr)
            d = {"stop": [0, 0.0], "small": [0, 0.0], "win": [0, 0.0]}
            mo = {}
            for e in tr:
                if not e.get("l3"):
                    continue
                kk = "stop" if e["k3"] == "stop" else ("win" if e["n3"] > 0 else "small")
                d[kk][0] += 1
                d[kk][1] += e["n3"]
                m = M.month(e["t3"])
                mo.setdefault(m, [0, 0.0, 0, 0.0, 0, 0.0])
                i = {"stop": 0, "small": 2, "win": 4}[kk]
                mo[m][i] += 1
                mo[m][i + 1] += e["n3"]
            nrow = len([k for k in rows.get(c_, ()) if k in P and inm(k, y)])
            say(f"{v} {y}: rows {nrow} · trade st {L['stop'][0]}·{L['stop'][1]:+.0f} sm {L['small'][0]}·{L['small'][1]:+.0f} w {L['win'][0]}·{L['win'][1]:+.0f} Σ {L['sum']:+.2f} "
                f"hi {cv[0]} gap {cv[1]:.1f} dd {cv[2]:.1f} ({100 * cv[2] / 750:.0f} % of 750) | add-on n {sum(x[0] for x in d.values())} st {d['stop'][0]}·{d['stop'][1]:+.0f} "
                f"sm {d['small'][0]}·{d['small'][1]:+.0f} w {d['win'][0]}·{d['win'][1]:+.0f} Σ {sum(x[1] for x in d.values()):+.2f}")
            say("   months (add-on lot: st n·$ / sm n·$ / w n·$ / Σ): " + " | ".join(
                f"{m[2:]} {a[0]}·{a[1]:+.0f} / {a[2]}·{a[3]:+.0f} / {a[4]}·{a[5]:+.0f} / {a[1] + a[3] + a[5]:+.0f}" for m, a in sorted(mo.items())))
    open(outf, "w").write("\n".join(rep) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
