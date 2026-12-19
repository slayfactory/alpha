#!/usr/bin/env python3
"""TK-1125 per-coin run (PS-1423 / L-1021): glue only. Reshapes the outputs of `alpha-wick percoin fit` and `alpha-wick equity` (every number comes from them) into the per-coin
markdown tables and `equity-<test>.csv`. No statistic is computed here; a metric the walker's rows do not carry is printed `n/a`.
usage: percoin_report.py V TEST_LABEL FITDIR EQDIR OUTDIR     (V = P | X; FITDIR = run/V/fit; EQDIR = run/V/eq with A/equity.json and G/equity.json)
"""
import csv, json, sys, os

V, TM, FIT, EQ, OUT = sys.argv[1:6]
os.makedirs(OUT, exist_ok=True)
CELL = {"S": ("A", "stk-rgk0.25-offw")}
for o in ["L1", "L2", "L3", "L4", "D1", "D2", "D3", "D4", "B1", "B2"]:
    CELL[o] = ("G", o)
for i, o in enumerate(["C1", "C2", "C3", "C4", "C5", "C6"]):
    CELL[o] = ("A", "stk-rgk0.25-offw-scut%d-f%s" % (1 + i // 3, ["0.25", "0.5", "0.75"][i % 3]))
CELL["off"] = CELL["S"]


def load(d):
    p = os.path.join(EQ, d, "equity.json")
    return json.load(open(p, encoding="utf-8")) if os.path.exists(p) else None


EQJ = {"A": load("A"), "G": load("G")}


def coin(opt, label, sym):
    """the equity record of a coin for an option in a part: None when the option has no stored cell (N1)."""
    if opt not in CELL:
        return None
    w, cname = CELL[opt]
    doc = EQJ[w]
    if not doc:
        return None
    for p in doc["parts"]:
        if p["label"] == label:
            for c in p["cells"].get(cname, {}).get("coins", []):
                if c["sym"] == sym:
                    return c
    return None


def f(x, nd=2):
    return "n/a" if x is None else (("%." + str(nd) + "f") % x)


rows = list(csv.DictReader(open(os.path.join(FIT, "coin-table-%s.csv" % TM), encoding="utf-8")))
picks = {r["sym"]: r for r in csv.DictReader(open(os.path.join(FIT, "picks-%s.csv" % TM), encoding="utf-8"))}
labels = open(os.path.join(FIT, "labels-%s.md" % TM), encoding="utf-8").read()
cstar = None
for line in labels.splitlines():
    if "c* =" in line:
        cstar = line.split("c* =")[1].split(":")[0].strip()
md = []
md.append("### Per coin of R, test month %s (%% of the coin's capital; the mean over the 8 parts of the coin's own S / pick, no mean over coins)\n" % TM)
md.append("| coin | pick | label | parts that hold / worse (of 8) | affected fills | S dd % | pick dd % | S net % | pick net % | AP | AP label | c* label |")
md.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
for r in rows:
    md.append("| %s | %s | %s | %s / %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (r["sym"], r["pick"], r["label"], r["parts_hold"], r["parts_worse"], r["n_aff_test"], r["S_dd_pct_mean"], r["pick_dd_pct_mean"], r["S_net_pct_mean"], r["pick_net_pct_mean"], r["AP"], r["AP_label"], r["cstar_label"]))
md.append("")
md.append("### Metric set of S and of the pick, part r3-ph0 (phase +0), %% of the coin's capital (dollars last)\n")
md.append("| coin | cell | trades | net % | gross profit % | gross loss % | max dd % (realised) | MTM dd % | Sharpe | best % | worst % | max losses in a row | win % | MFE med / worst % | MAE med / worst % | forced closes | net $ |")
md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for r in rows:
    for opt in ("S", r["pick"]):
        c = coin(opt, "r3-ph0", r["sym"])
        name = "S" if opt == "S" else "pick " + opt
        if c is None:
            md.append("| %s | %s | n/a (no stored equity of this cell: N1 is re-walked in the records, its series is not stored) |" % (r["sym"], name) + " |" * 14)
            continue
        md.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s / %s | %s / %s | %s | %s |" % (
            r["sym"], name, c["n"], f(c.get("net_pct")), f(c.get("gross_profit_pct")), f(c.get("gross_loss_pct")), f(c.get("max_dd_pct")), f(c.get("dd_mtm_pct")), f(c.get("sharpe")),
            f(c.get("best_pct")), f(c.get("worst_pct")), c.get("max_loss_run"), f(c.get("win_pct"), 1), f(c.get("mfe_med")), f(c.get("mfe_max")), f(c.get("mae_med")), f(c.get("mae_worst")), c.get("forced_n"), f(c.get("usd"))))
open(os.path.join(OUT, "tables-%s.md" % TM), "w", encoding="utf-8").write("\n".join(md) + "\n")

# equity-<test>.csv: per coin and base (phase +0): S, PC (the coin's pick, off for a coin outside R), c* at every exit, % of the coin's capital (realised equity at the exits of the walker's rows; the stored walks carry no marked series)
out = open(os.path.join(OUT, "equity-%s.csv" % TM), "w", newline="", encoding="utf-8")
w = csv.writer(out)
w.writerow(["coin", "base", "t_ms", "eq_S", "eq_PC", "eq_cstar"])
pick_of = {r["sym"]: r["pick"] for r in rows}
syms = set()
doc = EQJ["A"]
if doc:
    for p in doc["parts"]:
        for c in p["cells"].get("stk-rgk0.25-offw", {}).get("coins", []):
            if c.get("n", 0):
                syms.add(c["sym"])
for sym in sorted(syms):
    for label in ("r3-ph0", "r2-ph0"):
        base = label.split("-")[0]
        ser = {}
        for key, opt in (("S", "S"), ("PC", pick_of.get(sym, "off")), ("C", cstar if cstar and cstar != "off" else "off")):
            c = coin(opt, label, sym)
            ser[key] = None if c is None else list(zip(c.get("t", []), c.get("y", [])))
        ts = sorted({t for s in ser.values() if s for t, _ in s})
        cur = {k: 0.0 for k in ser}
        idx = {k: 0 for k in ser}
        for t in ts:
            for k, s in ser.items():
                if s is None:
                    continue
                while idx[k] < len(s) and s[idx[k]][0] <= t:
                    cur[k] = s[idx[k]][1]
                    idx[k] += 1
            w.writerow([sym, base, int(t)] + [("" if ser[k] is None else "%.6f" % cur[k]) for k in ("S", "PC", "C")])
out.close()
print("wrote", os.path.join(OUT, "tables-%s.md" % TM), os.path.join(OUT, "equity-%s.csv" % TM), len(syms), "coins")
