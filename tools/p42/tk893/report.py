#!/usr/bin/env python3
"""TK-893 (В-257, PS-1175): every TK-886 passer re-run alone on the new base K5N + the floating-stop cells + the stack line.

  /data/tk592/venv/bin/python report.py /data/tk886/gate /data/tk893/batch [/data/tk893/out/equity.csv] > report.md      (srv; GATE_ROOT has hist/<w>/c5n, fwd/c5n and ftab_<w>.csv;
                                                                                                                              BATCH_ROOT has hist/<w>/<cell>, fwd/<cell> of cells-batch.txt)

Reference K5N = engine cell c5n of the TK-886 gate (= n0 of the batch, byte-equal). Derived cells (filters, size) are static replays on the K5N trade list (p = 3 never binds, `fu` closes the level of a skipped candidate,
TK-878 / TK-879); engine cells (e 0,25, w2, floating stops) come from the batch. Rule (PS-1175): ΔΣ > 0 vs K5N in A1 AND A2 and dd of the half <= 1.2 x K5N's. Money = engine net x 5 (500 $ margin, lev 5, p = 3).
"""
import csv
import importlib.util
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ARGV = sys.argv[:]
spec = importlib.util.spec_from_file_location("r886", os.path.join(HERE, "..", "tk886", "report.py"))
R = importlib.util.module_from_spec(spec)
sys.argv = ARGV[:2]  # tk886 report reads argv[1] = GATE, argv[2] = BATCH, argv[3] = EQ at import
if len(ARGV) > 2:
    sys.argv.append(ARGV[2])
spec.loader.exec_module(R)
sys.argv = ARGV
C, L, T = R.C, R.L, R.T
BATCH = ARGV[2] if len(ARGV) > 2 else "/data/tk893/batch"
EQ = ARGV[3] if len(ARGV) > 3 else ""
R.SEED = 893
SIZE = 1.5
HALVES = ("ALL", "A1", "A2", "F", "DEC")
MONTHS = ["2026-%02d" % m for m in range(1, 13)]
DAY = T.DAY


def gap_info(rows, h="ALL"):
    """longest days between new closed-trade highs with the dates (GMT+4 dd.mm): [(last_hi, new_hi)] by exit time, the last gap runs to the end of the window."""
    s, e = R.HALF[h]
    rows = sorted(R.pick(rows, h), key=lambda r: r["ext"])
    cum = peak = 0.0
    last = T.ms(s)
    gaps = []
    for r in rows:
        cum += r["pnl"]
        if cum > peak:
            gaps.append((last, r["ext"]))
            peak, last = cum, r["ext"]
    gaps.append((last, T.ms(e) + DAY))
    g = max(gaps, key=lambda x: x[1] - x[0])

    def f(ms):
        import datetime as dt
        return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%d.%m")
    return (g[1] - g[0]) / DAY, f(g[0]), f(g[1])


def monthly(rows):
    out = {m: 0.0 for m in MONTHS}
    for r in rows:
        out[r["day"][:7]] += r["pnl"]
    return out


HEAD = ("| cell | n | Σ $ | % margin | Sharpe | dd $ (% margin) | longest days to new high (dates) / mean / p90 | wins n·avg | losses n·avg | stops n·Σ | Σ A1 | Σ A2 | Σ F | Σ Dec | ΔΣ A1 | ΔΣ A2 | dd A1 / A2 | rule |\n"
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")


def row(name, rows, ref, rule=True):
    a = {h: R.st(rows, h) for h in HALVES}
    d = {h: R.tot(rows, h) - R.tot(ref, h) for h in HALVES}
    r1 = {h: R.st(ref, h) for h in ("A1", "A2")}
    ok = d["A1"] > 0 and d["A2"] > 0 and a["A1"]["dd"] <= 1.2 * r1["A1"]["dd"] + 1e-9 and a["A2"]["dd"] <= 1.2 * r1["A2"]["dd"] + 1e-9
    s = a["ALL"]
    gm, g0, g1 = gap_info(rows)
    line = (f"| {name} | {s['n']} | {s['tot']:+.1f} | {s['tot'] / 5:+.1f} % | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {gm:.0f} ({g0}–{g1}) / {s['gmean']:.1f} / {s['gp90']:.0f} | {s['win']}·{s['aw']:+.2f} | "
            f"{s['nl']}·{s['al']:+.2f} | {s['ns']}·{s['ss']:+.1f} | {a['A1']['tot']:+.1f} | {a['A2']['tot']:+.1f} | {a['F']['tot']:+.1f} | {a['DEC']['tot']:+.1f} | {d['A1']:+.1f} | {d['A2']:+.1f} | "
            f"{a['A1']['dd']:.1f} / {a['A2']['dd']:.1f} | {'**yes**' if ok else 'no'} |")
    return line, ok, d, a


def sized(rows, flag):
    return [dict(r, pnl=r["pnl"] * (SIZE if flag(r) else 1.0), fac=SIZE if flag(r) else 1.0) for r in rows]


def by_key(rows):
    return {r["key"]: r for r in rows}


def mech(name, n0, cell):
    """trade-by-trade against n0 (the same entries): stops of n0 (kind == stop) and winners of n0 — what the cell does to them."""
    a, b = by_key(n0), by_key(cell)
    miss = [k for k in a if k not in b]
    new = [k for k in b if k not in a]
    stops = [k for k in a if a[k]["kind"] == "stop" and k in b]
    wins = [k for k in a if a[k]["pnl"] > 0 and k in b]
    los = [k for k in a if a[k]["pnl"] <= 0 and a[k]["kind"] != "stop" and k in b]
    d = lambda k: b[k]["pnl"] - a[k]["pnl"]  # noqa: E731
    eps = 1e-6
    s_up = [k for k in stops if d(k) > eps]
    s_eq = [k for k in stops if abs(d(k)) <= eps]
    s_dn = [k for k in stops if d(k) < -eps]
    w_dn = [k for k in wins if d(k) < -eps]
    w_up = [k for k in wins if d(k) > eps]
    l_ch = [k for k in los if abs(d(k)) > eps]
    ns_stop = [k for k in b if k in a and a[k]["kind"] != "stop" and b[k]["kind"] == "stop"]
    kinds = {}
    for k in a:
        if k in b and a[k]["kind"] != b[k]["kind"]:
            kinds[(a[k]["kind"], b[k]["kind"])] = kinds.get((a[k]["kind"], b[k]["kind"]), 0) + 1
    ks = ", ".join(f"{x}→{y} {n}" for (x, y), n in sorted(kinds.items(), key=lambda z: -z[1])[:5])
    return (f"| {name} | {len(stops)} · smaller loss {len(s_up)} ({sum(d(k) for k in s_up):+.1f}) · same {len(s_eq)} · bigger loss {len(s_dn)} ({sum(d(k) for k in s_dn):+.1f}) | "
            f"{len(wins)} · reduced {len(w_dn)} ({sum(d(k) for k in w_dn):+.1f}) · raised {len(w_up)} ({sum(d(k) for k in w_up):+.1f}) · same {len(wins) - len(w_dn) - len(w_up)} | "
            f"{len(los)} · changed {len(l_ch)} ({sum(d(k) for k in l_ch):+.1f}) | {len(ns_stop)} ({sum(d(k) for k in ns_stop):+.1f}) | {ks or '–'} | {len(miss)} / {len(new)} |")


MHEAD = ("| cell | n0 stops · what the cell does | n0 winners (pnl > 0) · what the cell does | n0 non-stop losers · changed | n0 non-stops turned into stops (Δ$) | exit-kind changes (top 5) | trades only in n0 / only in cell |\n"
         "|---|---|---|---|---|---|---|")


def main():
    k5_m, k5_w = L.cell_rows("c5n")  # K5N 01.01–04.12 rows + the m01 warm-up rows 12.12–31.12.2025
    for rs in (k5_m, k5_w):
        R.flags(rs)
    L.add_flags(k5_m, k5_w)
    for r in k5_m:
        r["rep"] = not r["first_30"]
    ref = R.mk(k5_m)
    N = len(ref)
    out = []
    P = out.append
    # ------------------------------------------------------------- base + gates
    s0 = R.st(ref, "ALL")
    gm, g0, g1 = gap_info(ref)
    P("## K5N (reference)\n")
    P(HEAD)
    P(row("**K5N** (engine c5n)", ref, ref)[0])
    P("")
    P(f"K5N: {N} trades (TK-886: 327), Σ {s0['tot']:+.1f}, Sharpe {s0['sharpe']:.2f}, dd {s0['dd']:.1f}, longest gap {gm:.1f} d ({g0}–{g1}); dd A1 / A2 {R.st(ref, 'A1')['dd']:.1f} / {R.st(ref, 'A2')['dd']:.1f} → rule limits {1.2 * R.st(ref, 'A1')['dd']:.1f} / {1.2 * R.st(ref, 'A2')['dd']:.1f}.\n")
    n_flag = (sum(r["s1"] == 1 for r in ref), sum(r["rep"] for r in ref), sum(r["s2"] == 1 for r in ref), sum(r["s3"] == 1 for r in ref))
    P(f"Flag counts on K5N: S1 {n_flag[0]} , R30 repeat {n_flag[1]} (TK-884 «R» on the same list: 82, 19 shared with S1), S2 {n_flag[2]}, S3 {n_flag[3]}.\n")
    # ------------------------------------------------------------- derived cells
    cells = []  # (name, kind, rows)
    cells.append(("H1 hot & NATR30 ≤ 3 (subset of K5N's skip)", "filter", R.mk(k5_m, skip=lambda r: r["h3"] == 1 and r["natr30"] <= 3)))
    cells.append(("H2$ hot-$ (l685_qv ≥ 1,0) & NATR30 ≤ 3", "filter", R.mk(k5_m, skip=lambda r: r["l685_qv"] >= 1.0 and r["natr30"] <= 3)))
    cells.append(("C4 = N1 + fu (q1)", "filter", R.mk(k5_m, skip=lambda r: r["q1"] == 1)))
    cells.append(("TK-866 H3 passive coin (NATR30 ≤ 3 & R²24h ≥ 0,0115)", "filter", R.mk(k5_m, skip=lambda r: r["natr30"] <= 3 and r["r2_24h"] >= 0.0115)))
    cells.append(("level active > 2 h (act_h)", "filter", R.mk(k5_m, skip=lambda r: r["act_h"] > 2.0)))
    cells.append(("H9 n_mem ≥ 3", "filter", R.mk(k5_m, skip=lambda r: r["n_mem"] >= 3)))
    feats = [r for r in csv.DictReader(open(f"{R.INP}/features.csv"))]
    cut6 = R.q([R.num(r["rng_ratio"]) for r in feats], 80)
    cells.append((f"H6 rng_ratio ≥ {cut6:.2f} (top 20 % of K0)", "filter", R.mk(k5_m, skip=lambda r: r["rng_ratio"] >= cut6)))
    cells.append(("H5 NATR30 ≤ 3 & qv24 < 50 M$", "filter", R.mk(k5_m, skip=lambda r: r["natr30"] <= 3 and r["qv24"] < 50e6)))
    cells.append(("H3 cut 1,0 (l685_n ≥ 1,0)", "filter", R.mk(k5_m, skip=lambda r: r["l685_n"] >= 1.0)))
    cells.append(("H3 cut 1,5 (l685_n ≥ 1,5)", "filter", R.mk(k5_m, skip=lambda r: r["l685_n"] >= 1.5)))
    cells.append(("S1 3-day rise 13,5…33,8 % ×1,5", "size", R.mk(k5_m, size=lambda r: r["s1"] == 1)))
    cells.append(("S2 3-day range ≥ 83,4 % ×1,5", "size", R.mk(k5_m, size=lambda r: r["s2"] == 1)))
    cells.append(("S3 calm coin (TK-866 H4) ×1,5", "size", R.mk(k5_m, size=lambda r: r["s3"] == 1)))
    cells.append(("R30 repeat coin (≤ 30 d, own list) ×1,5", "size", R.mk(k5_m, size=lambda r: r["rep"])))
    # ------------------------------------------------------------- engine cells
    eng = [("n0", "K5N again in the batch"), ("e25", "e = 0,25"), ("w40", "w2 = 40"), ("w30", "w2 = 30"),
           ("sn15", "(a1) NATR stop from the fill, k = 1,5"), ("sn2", "(a1) NATR stop from the fill, k = 2"), ("sn3", "(a1) NATR stop from the fill, k = 3"), ("sn4", "(a1) NATR stop from the fill, k = 4"),
           ("sl1", "(a2) rubber stop from the level, k = 1"), ("sl2", "(a2) rubber stop from the level, k = 2"), ("sl3", "(a2) rubber stop from the level, k = 3"),
           ("b05", "(b1) moving stop: arm 0,5 NATR, follow 2 NATR (base trail intact)"), ("b10", "(b1) moving stop: arm 1,0 NATR, follow 2 NATR (base trail intact)"),
           ("t05x10", "(b2) trail arm 0,5 / follow 1,0 NATR"), ("t05x15", "(b2) trail arm 0,5 / follow 1,5 NATR"), ("t10x15", "(b2) trail arm 1,0 / follow 1,5 NATR"),
           ("l2s", "(c) lot-2-only stop 2,0 % (engine key)")]
    erows = {}
    for c, nm in eng:
        try:
            erows[c] = R.load_at(BATCH, c)
        except Exception as e:  # noqa: BLE001  (cell missing in the batch)
            P(f"(cell {c} not loaded: {e})")
            continue
        if c != "n0":
            cells.append((nm, "engine", erows[c]))
    if "n0" in erows:
        P(f"Batch cell n0 vs K5N (gate c5n): n {len(erows['n0'])} vs {N}, Σ {R.tot(erows['n0']):+.6f} vs {R.tot(ref):+.6f}.\n")
    # ------------------------------------------------------------- stack line
    fk = by_key(ref)
    flag_s1 = {k: v["s1"] == 1 for k, v in fk.items()}
    flag_r = {k: v["rep"] for k, v in fk.items()}
    L0 = ref
    L1 = sized(ref, lambda r: flag_s1[r["key"]])
    stack = [("L0 K5N", L0), ("L1 = K5N + S1", L1)]
    ctrl = sized(ref, lambda r: flag_s1[r["key"]] or flag_r[r["key"]])
    if "w30" in erows:
        w30 = [dict(r, **{"s1": fk[r["key"]]["s1"], "rep": fk[r["key"]]["rep"]}) for r in erows["w30"] if r["key"] in fk]
        L2 = sized(w30, lambda r: r["s1"] == 1)
        L3 = sized(w30, lambda r: r["s1"] == 1 or r["rep"])
        stack += [("L2 = L1 + w2 30", L2), ("L3 = L2 + R30", L3)]
    cells.append(("K5N + S1 + R30 (no w2; TK-884 «R» control)", "stack", ctrl))
    for nm, rows in stack[1:]:
        cells.append((f"STACK {nm}", "stack", rows))
    # ------------------------------------------------------------- table 1
    P("## Cells vs K5N (ALL = 01.01–04.12; ΔΣ vs K5N per half; rule = both halves ΔΣ > 0 and dd of the half ≤ 1,2 × K5N's)\n")
    P(HEAD)
    res = {}
    for name, kind, rows in cells:
        line_, ok, d, a = row(name, rows, ref)
        res[name] = (ok, d, kind, a)
        P(line_)
    P("")
    # ------------------------------------------------------------- stack steps
    if len(stack) == 4:
        P("## Stack line, increments in order (ΔΣ of each step vs the previous step; dd and longest gap of the line; monthly Σ by entry month)\n")
        P("| step | n | Σ $ | % margin | Sharpe | dd $ (% margin) | longest gap d (dates) / mean / p90 | step ΔΣ ALL | step ΔΣ A1 | step ΔΣ A2 | Σ A1 | Σ A2 | dd A1 / A2 | rule vs K5N |")
        P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        prev = None
        for nm, rows in stack:
            a = {h: R.st(rows, h) for h in HALVES}
            s = a["ALL"]
            gm, g0, g1 = gap_info(rows)
            if prev is None:
                steps = ("–", "–", "–")
            else:
                steps = tuple(f"{R.tot(rows, h) - R.tot(prev, h):+.1f}" for h in ("ALL", "A1", "A2"))
            ok = row(nm, rows, ref)[1]
            P(f"| {nm} | {s['n']} | {s['tot']:+.1f} | {s['tot'] / 5:+.1f} % | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {gm:.0f} ({g0}–{g1}) / {s['gmean']:.1f} / {s['gp90']:.0f} | {steps[0]} | {steps[1]} | {steps[2]} | "
              f"{a['A1']['tot']:+.1f} | {a['A2']['tot']:+.1f} | {a['A1']['dd']:.1f} / {a['A2']['dd']:.1f} | {'**yes**' if ok else 'no'} |")
            prev = rows
        P("")
        P("### Monthly Σ $ (entry month; 500 $ margin, lev 5, p = 3; December = 01.12–04.12)\n")
        P("| line | " + " | ".join(m[5:] + ".26" for m in MONTHS) + " | Σ |")
        P("|---|" + "---|" * (len(MONTHS) + 1))
        for nm, rows in stack:
            mo = monthly(rows)
            P(f"| {nm} | " + " | ".join(f"{mo[m]:+.1f}" for m in MONTHS) + f" | {sum(mo.values()):+.1f} |")
        P("")
        P("Win months (Σ > 0) of 12 and the worst month: " + "; ".join(f"{nm}: {sum(v > 0 for k, v in monthly(rows).items() if k != '2026-12')} of 11 full months > 0, worst {min(v for k, v in monthly(rows).items() if k != '2026-12'):+.1f}" for nm, rows in stack) + "\n")
    # ------------------------------------------------------------- monthly Σ of every passing cell
    P("## Monthly Σ $ of K5N and of every cell that passes the rule\n")
    P("| cell | " + " | ".join(m[5:] + ".26" for m in MONTHS) + " | Σ |")
    P("|---|" + "---|" * (len(MONTHS) + 1))
    mo = monthly(ref)
    P("| K5N | " + " | ".join(f"{mo[m]:+.1f}" for m in MONTHS) + f" | {sum(mo.values()):+.1f} |")
    for name, kind, rows in cells:
        if res[name][0]:
            mo = monthly(rows)
            P(f"| {name} | " + " | ".join(f"{mo[m]:+.1f}" for m in MONTHS) + f" | {sum(mo.values()):+.1f} |")
    P("")
    # ------------------------------------------------------------- yardstick
    P("## Filters: stop enrichment on K5N (cut vs random removal)\n")
    P(R.YHEAD.replace("K0N", "K5N"))
    for name, kind, rows in cells:
        if kind == "filter":
            P(R.yard(name, ref, rows))
    P("")
    # ------------------------------------------------------------- floating-stop mechanism
    if "n0" in erows:
        P("## Mechanism of the engine cells against n0 (same entries, trade by trade; a stop of n0 = kind stop; «turned into stops» = n0 non-stops that end as kind stop in the cell)\n")
        P(MHEAD)
        for name, kind, rows in cells:
            if kind == "engine":
                P(mech(name, erows["n0"], rows))
        P("")
        P("### Exit kinds of the floating-stop cells (n · Σ $)\n")
        kinds = ["stop", "trail", "rt", "takes", "tu", "nt"]
        P("| cell | " + " | ".join(kinds) + " | other |\n|---|" + "---|" * (len(kinds) + 1))
        for nm, rows in [("n0 (K5N)", erows["n0"])] + [(n, rr) for n, k, rr in cells if k == "engine" and (n.startswith("(a") or n.startswith("(b") or n.startswith("(c"))]:
            cnt = {k: [0, 0.0] for k in kinds + ["other"]}
            for r in rows:
                k = r["kind"] if r["kind"] in kinds else "other"
                cnt[k][0] += 1
                cnt[k][1] += r["pnl"]
            P(f"| {nm} | " + " | ".join(f"{cnt[k][0]}·{cnt[k][1]:+.1f}" for k in kinds + ["other"]) + " |")
        P("")
    # ------------------------------------------------------------- CI of passing cells
    P("## Day-block 95 % CI of ΔΣ (circular blocks ⌈n^{1/3}⌉ days, 10 000 draws, seed 893) for cells that pass the rule\n")
    P("| cell | A1 ΔΣ [CI] | A2 ΔΣ [CI] |\n|---|---|---|")
    for name, kind, rows in cells:
        if res[name][0]:
            ci = []
            for h in ("A1", "A2"):
                lo, hi = R.boot_ci(R.day_delta(rows, ref, h))
                ci.append(f"{res[name][1][h]:+.1f} [{lo:+.1f}; {hi:+.1f}]")
            P(f"| {name} | {ci[0]} | {ci[1]} |")
    P("")
    # ------------------------------------------------------------- p = 1
    P("## One position at a time (п. 44, p = 1; the stack line at p = 1 uses the S1 / R30 flags of the p = 3 K5N list)\n")
    P("| cell | n | Σ $ | Sharpe | dd $ |\n|---|---|---|---|---|")
    d1 = {}
    for c, nm in (("d0", "K5N p=1"), ("de25", "e 0,25 p=1"), ("dw40", "w2 40 p=1"), ("dw30", "w2 30 p=1")):
        try:
            rr = R.load_at(BATCH, c)
            d1[c] = rr
            s = R.st(rr, "ALL")
            P(f"| {nm} | {s['n']} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} |")
        except Exception as e:  # noqa: BLE001
            P(f"| {nm} | not loaded: {e} | | | |")
    if "d0" in d1:
        kk = {r["key"]: r for r in k5_m}
        base1 = [dict(r, rep=kk[r["key"]]["rep"] if r["key"] in kk else False, s1=kk[r["key"]]["s1"] if r["key"] in kk else 0) for r in d1["d0"]]
        for nm, fl in (("K5N + S1 p=1", lambda r: r["s1"] == 1), ("K5N + S1 + R30 p=1", lambda r: r["s1"] == 1 or r["rep"])):
            rr = sized(base1, fl)
            s = R.st(rr, "ALL")
            P(f"| {nm} | {s['n']} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} |")
        if "dw30" in d1:
            w1 = [dict(r, rep=kk[r["key"]]["rep"] if r["key"] in kk else False, s1=kk[r["key"]]["s1"] if r["key"] in kk else 0) for r in d1["dw30"]]
            s = R.st(sized(w1, lambda r: r["s1"] == 1 or r["rep"]), "ALL")
            P(f"| L3 stack p=1 | {s['n']} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} |")
    P("")
    if EQ and len(stack) == 4:
        with open(EQ, "w", newline="") as f:
            wr = csv.writer(f)
            wr.writerow(["day"] + [nm.split(" ")[0] for nm, _ in stack])
            s0_, e0_ = R.HALF["ALL"]
            cols = [C.daily(rows, s0_, e0_) for _, rows in stack]
            for i in range(len(cols[0])):
                wr.writerow([i] + [f"{c[i]:.4f}" for c in cols])
    print("\n".join(out))


if __name__ == "__main__":
    main()
