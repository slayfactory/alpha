#!/usr/bin/env python3
"""TK-888 report (prereg PS-1174): cells of /data/tk888/batch vs the LINE (= c5n + S1 x1.5) on the rule: longest gap shorter AND dSigma >= 0 in A1 and A2 AND dd <= 1.2 x line's.
  python3 report.py > report.md        (srv; system python3 with numpy)
S1 is recomputed per cell at the cell's own signal minute (causal m3 of tools/p42/tk881/ftab_ctx.py); the c5n control must reproduce the TK-886 flags (gate)."""
import csv, os, sys
import numpy as np
sys.path.insert(0, "/data/tk863/code"); sys.path.insert(0, "/data/tk888/code")
ARGV = sys.argv[:]; sys.argv = [sys.argv[0], "/data/tk886/gate"]
import cells_report as C  # noqa
import t60_report as T  # noqa
import dissect as D  # noqa
import ftab_ctx as FX  # noqa
from lib888 import stats, half, fmt, fdate, D as DAY, START, END, ms

BATCH = "/data/tk888/batch"
CACHE = {w: f"/data/p42-tk621/{w}/cache" for w, *_ in T.WIN}; CACHE["fwd"] = "/data/tk855/bot/cache"
BARS = {}
def m3_of(w, sym, sig_ms):
    path = f"{CACHE[w]}/{sym}.b42"
    if not os.path.exists(path): return float("nan")
    if path not in BARS:
        b = D.Bars.get(path); BARS[path] = (b, FX.ffill(b.c))
    b, cf = BARS[path]
    return FX.feats(b, cf, int(sig_ms) // 60000)["m3"]
def load_cell(cell):
    rows = []
    for w, t0, lo, hi in T.WIN: rows += C.ld(f"{BATCH}/hist/{w}/{cell}", w, t0, lo, hi)
    rows += C.ld(f"{BATCH}/fwd/{cell}", "fwd", T.FWD_T0, T.FWD_LO, C.LAST, drop_forced_after=T.D)
    return rows
def s1(rows, fac=1.5):
    out = []
    for r in rows:
        m3 = m3_of(r["w"], r["sym"], r["sig"])
        f = fac if (m3 == m3 and FX.S1[0] <= m3 <= FX.S1[1]) else 1.0
        out.append(dict(r, pnl=r["pnl"] * f, fac=f, m3=m3))
    return out
def w2_cell(w2):
    """exact: net = net1 x (1-w2)/0.5 + net2 x w2/0.5 on the c5n lots; S1 flags of the c5n trades"""
    out = []
    base = {(r["w"], r["sym"], r["sig"]): r for r in s1(load_cell("c5n"))}
    for w, *_ in T.WIN + [("fwd",)]:
        lots = {}
        for r in csv.DictReader(open(f"{BATCH}/{'fwd' if w=='fwd' else 'hist/'+w}/c5n/short-lots.csv")):
            lots[(r["sym"], int(r["sig_ms"]))] = r
        for k, r in base.items():
            if k[0] != w: continue
            l = lots.get((k[1], k[2]))
            if l is None: out.append(dict(r)); continue
            n1 = float(l["net1"]); n2 = float(l["net2"]) if l["net2"] not in ("", None) else 0.0
            net = (n1 * (1 - w2) / 0.5 + n2 * w2 / 0.5) * T.SCALE
            out.append(dict(r, pnl=net * r["fac"]))
    return out

CELLS = [("c5n", "line (c5n + S1) = control"), ("s20", "s = 2.0 %"), ("s15", "s = 1.5 %"), ("e25", "e = 0.25"), ("e20", "e = 0.20"), ("s20e25", "s = 2.0 + e = 0.25")]
def main():
    cells = {}
    for c, nm in CELLS: cells[c] = s1(load_cell(c))
    cells["w40"] = w2_cell(0.40); cells["w30"] = w2_cell(0.30)
    line = cells["c5n"]
    # gates: control reproduces the line of TK-886 (327 trades, +1363.4)
    ls = stats(line)
    print(f"Gate: control c5n + S1 = {ls['n']} trades Σ {ls['tot']:+.4f} (TK-886 line: 327, +1363.4); w2 = 50 derived check below.\n")
    w50 = w2_cell(0.50); print(f"Gate w2: derived w2 = 50 Σ {sum(r['pnl'] for r in w50):+.6f} vs control Σ {sum(r['pnl'] for r in line):+.6f}\n")
    ref = {h: stats(half(line, h)) for h in ("A1", "A2")}; refall = ls
    print("| cell | n | Σ $ (% margin) | Sharpe | dd $ (% margin) | longest gap d (dates) / mean / p90 | wins n·avg | losses n·avg | stops n·Σ | Σ A1 | Σ A2 | Σ F | ΔΣ A1 | ΔΣ A2 | dd A1 / A2 | rule |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    names = dict(CELLS); names.update(w40="w2 = 40 % (derived)", w30="w2 = 30 % (derived)")
    verdict = {}
    for c in ["c5n", "s20", "s15", "e25", "e20", "s20e25", "w40", "w30"]:
        rows = cells[c]; s = stats(rows); a1 = stats(half(rows, "A1")); a2 = stats(half(rows, "A2"))
        f = [r for r in rows if r["day"] >= "2026-11-25"]; sF = sum(r["pnl"] for r in f)
        d1 = a1["tot"] - ref["A1"]["tot"]; d2 = a2["tot"] - ref["A2"]["tot"]
        ok = s["gmax"] < refall["gmax"] - 1e-9 and d1 >= 0 and d2 >= 0 and s["dd"] <= 1.2 * refall["dd"] + 1e-9
        verdict[c] = (ok, s, d1, d2)
        print(f"| {c} {names[c]} | {s['n']} | {s['tot']:+.1f} ({s['tot']/5:+.0f} %) | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd']/5:.1f} %) | {s['gmax']:.1f} ({s['gwin'][0]}–{s['gwin'][1]}) / {s['gmean']:.1f} / {s['gp90']:.0f} | {s['nw']}·{s['aw']:+.2f} | {s['nl']}·{s['al']:+.2f} | {s['ns']}·{s['ss']:+.1f} | {a1['tot']:+.1f} | {a2['tot']:+.1f} | {sF:+.1f} | {d1:+.1f} | {d2:+.1f} | {a1['dd']:.1f} / {a2['dd']:.1f} | {'**pass**' if ok and c!='c5n' else ('control' if c=='c5n' else 'no')} |")
    print("\nGaps >= 12 d per cell (start–end, days):")
    for c in ["c5n", "s20", "s15", "e25", "e20", "s20e25", "w40", "w30"]:
        s = stats(cells[c]); rows = sorted(cells[c], key=lambda r: r["ext"])
        cum = peak = 0.0; last = START; gl = []
        for r in rows:
            cum += r["pnl"]
            if cum > peak: gl.append((last, r["ext"])); peak = cum; last = r["ext"]
        gl.append((last, END))
        print(f"- {c}: " + "; ".join(f"{fdate(a)}–{fdate(b) if b!=END else 'open'} {(b-a)/DAY:.1f}" for a, b in gl if (b - a) / DAY >= 12))
    # stops by cell
    print("\nStop detail (line vs cells): n stops / Σ, 2-lot stops (|net| > 55 $):")
    for c in ["c5n", "s20", "s15", "e25", "e20", "s20e25"]:
        st = [r for r in cells[c] if r["kind"] == "stop"]
        print(f"- {c}: {len(st)} stops Σ {sum(r['pnl'] for r in st):+.1f}; worst {min((r['pnl'] for r in st), default=0):+.1f}; > 55 $: {sum(abs(r['pnl'])>55 for r in st)}")
    # trade set difference vs line
    kl = {r["key"] for r in line}
    print("\nTrade set vs line (key = window, coin, signal): ")
    for c in ["s20", "s15", "e25", "e20", "s20e25"]:
        k = {r["key"] for r in cells[c]}
        print(f"- {c}: same signals {len(k & kl)}, only in cell {len(k - kl)}, only in line {len(kl - k)}")
    import pickle; pickle.dump({c: [(r['w'], r['sym'], r['sig'], r['ent'], r['ext'], r['kind'], r['pnl'], r['day']) for r in v] for c, v in cells.items()}, open("/data/tk888/cells.pkl", "wb"))
main()
