#!/usr/bin/env python3
"""TK-964 follow-up (coordinator 08.12): (A) skip setup age < 180 min on top of K0 + e 0,25 and K5N + e 0,25 (TK-960 b1 e25 / b3 k5n_e25), list removal,
both years: overlap with the stall setups, removed stops / small / wins vs random removal, owner key metrics per year and month;
(B) the stop model M of rules.py: in-sample AUC vs 5-fold cross-validated AUC with folds by calendar month ((month − 1) mod 5).
  python3 ontop.py <trades.csv> <out md>     (srv; ../tk960/lib.py)"""
import collections, csv, os, sys
sys.path.insert(0, os.environ.get("TK960", "/data/tk960/code"))
sys.argv, _a = sys.argv[:1] + [sys.argv[1], "/data/tk964/out/diff.json", "/dev/null"], sys.argv
os.environ.pop("TK964_PLATEAU", None)
import importlib.util
spec = importlib.util.spec_from_file_location("rules", os.path.join(os.path.dirname(os.path.abspath(__file__)), "rules.py"))
SRC, OUT = _a[1], _a[2]
RU = importlib.util.module_from_spec(spec)
spec.loader.exec_module(RU)  # runs the PS-1244 pass into /dev/null, gives design / fit / auc / ev / km / rmv / boot
L = RU.L
np = RU.np
o = []
P = o.append
P("# TK-964 follow-up — setup age < 180 min on top of e 0,25; stop model cross-validation\n\n"
  "Key metrics: max d · WR % · Sharpe · st× · −× · minuses · stops n·$ · small n·$ · R:R. Removed: stops (exp.) · small (exp.) · wins (exp.), expected = random removal of the same count.\n\n")


def setup_age(root, cell):
    out = {}
    for w, t0, lo, hi in L.C.W25 + L.C.W26:
        b = L.C.ms(t0)
        for r in csv.DictReader(open(f"{root}/run/{w}/{cell}/short-setup.csv")):
            if r["role"] == "age":
                kv = dict(p.split("=", 1) for p in r["reason"].split(";") if "=" in p)
                out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = float(kv["setup_age_min"])
    return out


# stall setups of the base lists (from trades.csv) keyed by window, coin, level, signal
base = collections.defaultdict(dict)
for r in csv.DictReader(open(SRC)):
    base[r["base"]][(r["w"], r["sym"], int(r["level"]), int(r["sig"]))] = (r["stall"] == "1", float(r["setup_age"]))
for b, root, cell in (("K0", "/data/tk960/b1", "e25"), ("K5N", "/data/tk960/b3", "k5n_e25")):
    rows = L.load_cell(root, cell)
    sa = setup_age(root, cell)
    for r in rows:
        r["sa"] = sa[(r["w"], r["sym"], r["level"], r["sig"])]
    skip = [r["sa"] < 180 for r in rows]
    # overlap: base trades with setup age < 180 — how many are stall setups (absent from e 0,25)
    by = collections.Counter()
    for k, (st, a) in base[b].items():
        y = "2025" if k[3] < L.C.ms("2026-01-01") else "2026"
        if a < 180:
            by[(y, "young")] += 1
            by[(y, "young_stall")] += st
        by[(y, "stall")] += st
    P(f"## {b} + e 0,25, then skip setup age < 180 min\n\n")
    for y in ("2025", "2026"):
        P(f"- {y}: on {b} (e 0,30) {by[(y, 'young')]} young-level trades, of them {by[(y, 'young_stall')]} are stall setups (of {by[(y, 'stall')]} stall setups) — "
          f"the e 0,25 lever removes these; on {b} + e 0,25 young-level trades: {sum(1 for r, s in zip(rows, skip) if s and r['y'] == y)}.\n")
    P("\n| line | year | key metrics | removed stops · small · wins (exp.) | enr | ΔΣ $ [90 %] vs e 0,25 |\n|---|---|---|---|---|---|\n")
    for y in ("2025", "2026"):
        m0 = RU.ev(rows, y, [False] * len(rows))
        m1 = RU.ev(rows, y, skip)
        P(f"| {b} + e 0,25 | {y} | {RU.km(m0)} | — | — | — |\n| + skip setup < 180 min | {y} | {RU.km(m1)} | {RU.rmv(m1)} | {m1['enr']:.2f} | {RU.boot(rows, y, [not s for s in skip])} |\n")
    P(f"\n### {b} + e 0,25 → + skip setup < 180 min, months\n\n| year · month | n | max d | WR % | Sharpe | st× | −× | minuses | stops n·$ | small n·$ | R:R |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
    for y in ("2025", "2026"):
        a = L.metrics(rows, y)
        v = L.metrics(rows, y, [not s for s in skip])
        for k in a["mon"]:
            p, q = a["mon"][k], v["mon"][k]
            P(f"| {y}-{k:02d} | {p['n']} → {q['n']} | {p['gap']:.0f} → {q['gap']:.0f} | {p['wr']:.0f} → {q['wr']:.0f} | {p['sh']:.2f} → {q['sh']:.2f} | {p['ss']} → {q['ss']} | "
              f"{p['ms']} → {q['ms']} | {p['mn']} → {q['mn']} | {p['sn']}·{p['st']:+.0f} → {q['sn']}·{q['st']:+.0f} | {p['smn']}·{p['sm']:+.0f} → {q['smn']}·{q['sm']:+.0f} | "
              f"{p['rr']:.2f} → {q['rr']:.2f} |\n")
    P("\n")

# (B) model M: in-sample vs 5-fold by month
P("## Stop model M (logistic, 33 entry properties, L2 λ = 1): AUC in-sample vs 5-fold by month vs the other year\n\n"
  "Folds: calendar month, fold = (month − 1) mod 5; standardisation and clipping refit on the training folds.\n\n| base | year | AUC in-sample | AUC 5-fold by month | AUC on the other year (fit on this year) |\n|---|---|---|---|---|\n")
for b, rows in RU.B.items():
    for y, oy in (("2025", "2026"), ("2026", "2025")):
        ys = [r for r in rows if r["y"] == y]
        yo = [r for r in rows if r["y"] == oy]
        yv = np.array([r["cl"] == "stop" for r in ys], float)
        w = RU.fit(RU.design(ys, ys), yv)
        ins = RU.auc(RU.design(ys, ys) @ w, yv)
        oth = RU.auc(RU.design(yo, ys) @ w, np.array([r["cl"] == "stop" for r in yo], float))
        fold = np.array([(int(r["day"][5:7]) - 1) % 5 for r in ys])
        sc = np.zeros(len(ys))
        for f in range(5):
            tr = [r for r, g in zip(ys, fold) if g != f]
            te = [r for r, g in zip(ys, fold) if g == f]
            wf = RU.fit(RU.design(tr, tr), np.array([r["cl"] == "stop" for r in tr], float))
            sc[fold == f] = RU.design(te, tr) @ wf
        P(f"| {b} | {y} | {ins:.2f} | {RU.auc(sc, yv):.2f} | {oth:.2f} |\n")
open(OUT, "w").write("".join(o))
print("written", OUT)
