#!/usr/bin/env python3
"""TK-951 extras (descriptive, after the prereg verdicts): (1) the model looks against the base trade of the SAME setups (c5n both lots, x1 one stake at the
base moment); (2) the fixed-delay cells 101…140 as a causal rule over ALL setups («enter d s after the base entry»), per year, pick 2025 → 2026 and back;
(3) the gate diff list (x1 vs k5n1).   python3 extra.py <batch root> <join.csv> <fires.pkl> <outdir>"""
import json
import pickle
import sys

sys.path.insert(0, "/data/tk951/code")
sys.path.insert(0, "/data/tk943/code")
import analyze as A  # noqa: E402
import metrics as M  # noqa: E402
import csv  # noqa: E402


def main(root, join, fires_pkl, outdir):
    J = list(csv.DictReader(open(join)))
    P = {(r["sym"], int(r["t"])): r for r in J}
    by_w = {}
    for k, r in P.items():
        by_w.setdefault(r["w"], set()).add(k)
    cache = {}

    def load(v):
        if v in cache:
            return cache[v]
        out = {}
        for w, keys in by_w.items():
            b0 = A.ms(A.T0[w])
            for r in csv.DictReader(open(f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{v}/short-trades.csv")):
                k = (r["sym"], b0 + int(r["sig_ms"]))
                if k in keys:
                    net = A.X * float(r["net"])
                    out[k] = dict(t=b0 + int(r["entry_ms"]), pnl=net, out="stop" if r["kind"] == "stop" else ("win" if net > 0 else "loss"),
                                  exit=b0 + int(r["exit_ms"]), px=int(r["entry_px_e8"]) / 1e8, kind=r["kind"], sym=r["sym"])
        cache[v] = out
        return out

    rep = []
    say = lambda s: (print(s), rep.append(s))  # noqa: E731
    yr = lambda k: P[k]["day"][:4]  # noqa: E731
    mo = lambda k: P[k]["day"][:7]  # noqa: E731

    def L(tr):
        tr = sorted(tr, key=lambda e: e["t"])
        d = M.lines(tr)
        c = M.curve(tr)
        return (f"n {d['n']} · st {d['stop'][0]} ({d['stop'][1]:+.0f}) · sm {d['small'][0]} ({d['small'][1]:+.0f}) · w {d['win'][0]} ({d['win'][1]:+.0f}) · "
                f"Σ {d['sum']:+.0f} · hi {c[0]} · gap {c[1]:.0f} d · dd {c[2]:.0f}"), d["sum"]

    base, x1, k1 = load("c5n"), load("k5n1"), load("x1")
    cells = json.load(open(f"{root}/x/cells.json"))["cells"]
    F = dict(pickle.load(open(fires_pkl, "rb")))
    mm = {3: set(F[("a", "w2")]["W"]["months"]), 4: set(F[("a", "pt2")]["W"]["months"])}
    say("== (1) model looks vs the base trade of the SAME setups (setups where the look traded) ==")
    for c in (3, 4):
        t = load(f"x{c}")
        for y in ("2025", "2026"):
            ks = [k for k in t if yr(k) == y and mo(k) in mm[c]]
            say(f"{cells[str(c)]['name']} {y}: look {L([t[k] for k in ks])[0]}")
            say(f"    base c5n same setups {L([base[k] for k in ks if k in base])[0]}")
            say(f"    one stake at base moment (x1) same setups {L([k1[k] for k in ks if k in k1])[0]}")
    say("== (2) fixed delay after the base entry, ALL setups (cells 101…140; no trade if the base trade already exited) ==")
    allk = {y: [k for k in P if yr(k) == y] for y in ("2025", "2026")}
    S = {}
    for c in list(range(101, 141)) + [1]:
        t = load(f"x{c}")
        S[c] = {y: L([t[k] for k in allk[y] if k in t]) for y in allk}
    for y in allk:
        say(f"base c5n {y}: {L([base[k] for k in allk[y] if k in base])[0]}")
        say(f"x1 one stake at base moment {y}: {S[1][y][0]}")
    for pick, chk in (("2025", "2026"), ("2026", "2025")):
        rk = sorted(range(101, 141), key=lambda c: -S[c][pick][1])
        say(f"-- rank on {pick} -> {chk}")
        for c in rk[:5]:
            say(f"  {cells[str(c)]['name']}: {pick} {S[c][pick][0]} | {chk} {S[c][chk][0]} (rank there {sorted(range(101, 141), key=lambda c2: -S[c2][chk][1]).index(c) + 1})")
    say("all delay cells Σ 2025 / 2026: " + " | ".join(f"{cells[str(c)]['name'].split(' d ')[1]} {S[c]['2025'][1]:+.0f}/{S[c]['2026'][1]:+.0f}" for c in range(101, 141)))
    say("== (3) gate diffs x1 vs k5n1 (population) ==")
    for k in sorted(x1):
        a, b = k1.get(k), x1[k]
        if a is None or (a["t"], a["exit"], a["kind"], round(a["pnl"], 6), a["px"]) != (b["t"], b["exit"], b["kind"], round(b["pnl"], 6), b["px"]):
            say(f"  {k[0]} {P[k]['day']}: k5n1 {b['px']} {b['kind']} {b['pnl']:+.2f} $ | x1 {a and a['px']} {a and a['kind']} {a and round(a['pnl'], 2)} $ | "
                f"same entry/exit ms {a is not None and (a['t'], a['exit']) == (b['t'], b['exit'])}")
    open(f"{outdir}/extra.txt", "w").write("\n".join(rep) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
