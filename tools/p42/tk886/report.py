#!/usr/bin/env python3
"""TK-886 (В-256): every 05.12 hypothesis re-run on the new base K0N = В-254 + В-255 + night skip 00:00-03:59 GMT+4 (engine key `fa=s0004 fu=1`, cell `cn` of the gate run).

  python3 report.py <GATE_ROOT> <BATCH_ROOT> [equity.csv] > report.md        (srv; venv python with numpy; GATE_ROOT has hist/<w>/{c0,cn,c5,c5n}, fwd/..., ftab_<w>.csv links;
                                                                             BATCH_ROOT has hist/<w>/<cell>, fwd/<cell> of cells-batch.txt)

Cells: engine cells (BATCH) and derived cells (K0N trade list with a skip mask / a size factor; the engine equals the static replay because p = 3 never binds and `fu` closes the level of a skipped candidate, TK-878 / TK-879).
Rule (PS written before the batch): ΔΣ > 0 vs K0N in A1 = entry days 01.01-30.06 AND A2 = 01.07-24.11, and the max drawdown of the half <= 1.2 x K0N's. F = 25.11-04.12 and December = 01.12-04.12 are observations.
Money = engine net x 5 (500 $ margin, lev 5, p = 3); % of margin = $ / 5.
"""
import csv
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
sys.path.insert(0, os.path.join(HERE, "..", "tk882"))
ARGV = sys.argv[:]
import cells_report as C  # noqa: E402  (ROOT = argv[1] = GATE_ROOT)
import lib882 as L  # noqa: E402

T = C.T
GATE = C.ROOT
BATCH = ARGV[2] if len(ARGV) > 2 else "/data/tk886/batch"
EQ = ARGV[3] if len(ARGV) > 3 else ""
HALF = dict(C.HALF)
HALF["DEC"] = ("2026-12-01", "2026-12-04")
SIZE = 1.5
SEED = 886
INP = "/data/tk886/in"
WINS = [w for w, *_ in T.WIN] + ["fwd"]


def num(x):
    try:
        return float(x) if x not in ("", None) else float("nan")
    except ValueError:
        return float("nan")


def load_at(root, cell):
    rows = []
    for w, t0, lo, hi in T.WIN:
        rows += C.ld(f"{root}/hist/{w}/{cell}", w, t0, lo, hi)
    rows += C.ld(f"{root}/fwd/{cell}", "fwd", T.FWD_T0, T.FWD_LO, C.LAST, drop_forced_after=T.D)
    return rows


def pick(rows, h):
    if h == "DEC":
        return [r for r in rows if r["day"] >= "2026-12-01"]
    return [r for r in rows if h == "ALL" or r["half"] == h]


def st(rows, h):
    s, e = HALF[h]
    return C.stats(pick(rows, h), s, e)


def tot(rows, h="ALL"):
    return sum(r["pnl"] for r in pick(rows, h))


def hyper_sf(k, N, K, n):
    """P(X >= k): N trades, K stops among them, n removed at random."""
    if k <= 0:
        return 1.0
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(K, n) + 1) if 0 <= n - i <= N - K) / math.comb(N, n)


def boot_ci(delta, B=10000):
    n = len(delta)
    if n < 2:
        return float("nan"), float("nan")
    b = max(1, math.ceil(n ** (1 / 3)))
    k = math.ceil(n / b)
    rng = np.random.default_rng(SEED)
    idx = (rng.integers(0, n, size=(B, k))[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = delta[idx.reshape(B, -1)[:, :n]].sum(axis=1)
    return tuple(np.percentile(sums, [2.5, 97.5]))


def day_delta(a, b, h):
    s, e = HALF[h]
    return C.daily(pick(a, h), s, e) - C.daily(pick(b, h), s, e)


# ---------------------------------------------------------------- flags
def flags(rows):
    ft = C.ftab_rows()  # GATE/ftab_<w>.csv = TK-878 tables (natr30 q1 h3 qv24 qv60 l685_n l685_qv nc24 ...)
    ctx = {}
    for w in WINS:
        for r in csv.DictReader(open(f"/data/tk881/ctx/ctx_{w}.csv")):
            ctx[(w, r["sym"], int(r["sig_ms"]))] = r
    ra = {}
    for w in WINS:
        for r in csv.DictReader(open(f"/data/tk879/batch/ftab_{w}.csv")):
            ra[(w, r["sym"], int(r["sig_ms"]))] = r.get("ra4", "")
    feat = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(f"{INP}/features.csv"))}
    age = {int(r["i"]): r for r in csv.DictReader(open(f"{INP}/age.csv"))}
    burst = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(f"{INP}/burst_feat.csv"))}
    wall = {(r["sym"], int(r["ent_ms"])): r for r in csv.DictReader(open(f"{INP}/tk875_trade_table.csv"))}
    t866 = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(f"{INP}/tk866_trades_table.csv"))}
    for r in rows:
        k = r["key"]
        f, c = ft.get(k, {}), ctx.get(k, {})
        for n in ("natr30", "q1", "h3", "qv24", "qv60", "l685_n", "l685_qv", "nc24"):
            r[n] = num(f.get(n))
        for n in ("m3", "rg3"):
            r[n] = num(c.get(n))
        for n in ("s1", "s2", "s3"):
            r[n] = int(c.get(n, "") == "1")
        r["ra4"] = num(ra.get(k, ""))
        fe = feat.get((r["sym"], r["ent"]), {})
        r["has_feat"] = bool(fe)
        for n in ("rng_ratio", "n_mem", "mps24", "mps60"):
            r[n] = num(fe.get(n))
        a = age.get(int(fe["i"]), {}) if fe else {}
        r["act_h"] = num(a.get("act_h"))
        b = burst.get((r["sym"], r["ent"]), {})
        r["has_burst"] = bool(b) and b.get("tape", "") not in ("", "0", "False")
        for n, v in b.items():
            if n.startswith("ns_W") or n == "rate_sell":
                r[n] = num(v)
        r["r2_24h"] = num(t866.get((r["sym"], r["ent"]), {}).get("r2_24h"))
        w_ = wall.get((r["sym"], r["ent"]), {})
        r["wall"] = int(w_.get("wall", "0") == "1") if w_ else 0
    return rows


def burst_fired(r, W, K, Z="0.6"):
    """TK-872 pace = seller-aggressor prints in the last W s inside the Z % zone / (W x the coin's sell rate per s); fired = pace >= K (NaN = not fired)."""
    n, d = r.get(f"ns_W{W}_Z{Z}", float("nan")), W * r.get("rate_sell", float("nan"))
    if n != n or d != d:
        return False
    return (n / d if d else (float("inf") if n else float("nan"))) >= K


def mk(rows, skip=None, size=None):
    out = []
    for r in rows:
        if skip and skip(r):
            continue
        f = SIZE if (size and size(r)) else 1.0
        out.append(dict(r, pnl=r["pnl"] * f, fac=f))
    return out


def q(vals, p):
    v = sorted(x for x in vals if x == x)
    return v[min(len(v) - 1, max(0, int(round(p / 100 * (len(v) - 1)))))]


def fmt_row(name, rows, ref, rule=True):
    a = {h: st(rows, h) for h in ("ALL", "A1", "A2", "F", "DEC")}
    d = {h: tot(rows, h) - tot(ref, h) for h in ("ALL", "A1", "A2", "F", "DEC")}
    r1 = {h: st(ref, h) for h in ("A1", "A2")}
    ok = d["A1"] > 0 and d["A2"] > 0 and a["A1"]["dd"] <= 1.2 * r1["A1"]["dd"] + 1e-9 and a["A2"]["dd"] <= 1.2 * r1["A2"]["dd"] + 1e-9
    s = a["ALL"]
    return (f"| {name} | {s['n']} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {s['gmax']:.0f} / {s['gmean']:.1f} / {s['gp90']:.0f} | {s['win']}·{s['aw']:+.2f} | {s['nl']}·{s['al']:+.2f} | "
            f"{s['ns']}·{s['ss']:+.1f} | {a['A1']['tot']:+.1f} | {a['A2']['tot']:+.1f} | {a['F']['tot']:+.1f} | {a['DEC']['tot']:+.1f} | {d['A1']:+.1f} | {d['A2']:+.1f} | "
            f"{a['A1']['dd']:.1f} / {a['A2']['dd']:.1f} | {'**yes**' if ok else 'no'} |"), ok, d, a


HEAD = ("| cell | n | Σ $ | Sharpe | dd $ (% margin) | days to new high max / mean / p90 | wins n·avg | losses n·avg | stops n·Σ | Σ A1 | Σ A2 | Σ F | Σ Dec | ΔΣ A1 | ΔΣ A2 | dd A1 / A2 | rule |\n"
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")


def yard(name, ref, rows):
    """filter yardstick: cut n, stops cut k of K, enrichment, P, excess over random removal (Δ + n_cut × mean per trade of the reference), non-stop removed."""
    keep = {r["key"] for r in rows}
    cut = [r for r in ref if r["key"] not in keep]
    N, K = len(ref), sum(r["kind"] == "stop" for r in ref)
    n, k = len(cut), sum(r["kind"] == "stop" for r in cut)
    mean = tot(ref) / N
    delta = tot(rows) - tot(ref)
    ns = [r for r in cut if r["kind"] != "stop"]
    enr = (k / K) / (n / N) if n and K else float("nan")
    p = hyper_sf(k, N, K, n) if n else float("nan")
    sub = {}
    for h in ("A1", "A2"):
        rh = pick(ref, h)
        ch = [r for r in rh if r["key"] not in keep]
        Kh = sum(r["kind"] == "stop" for r in rh)
        sub[h] = (len(ch), sum(r["kind"] == "stop" for r in ch), Kh)
    return (f"| {name} | {n} ({n / N * 100:.1f} %) | {k} of {K} ({k / K * 100:.0f} %) | {enr:.2f}× | {p:.3f} | A1 {sub['A1'][1]}/{sub['A1'][2]} · A2 {sub['A2'][1]}/{sub['A2'][2]} | "
            f"{len(ns)} · {sum(r['pnl'] for r in ns):+.1f} · {(sum(r['pnl'] for r in ns) / len(ns) if ns else 0):+.2f} | {delta + n * mean:+.1f} |")


YHEAD = ("| filter | cut n (% of K0N) | stops cut k of K | enrichment | P(X ≥ k) | by half stops cut / stops | non-stop removed n · Σ $ · mean | excess over random removal $ |\n"
         "|---|---|---|---|---|---|---|---|")


def main():
    k0n_m, k0n_w = L.cell_rows("cn")  # K0N, with warm-up rows
    k0_m = C.load_cell("c0")
    c5n = C.load_cell("c5n")
    for rs in (k0n_m, k0n_w, k0_m, c5n):
        flags(rs)
    L.add_flags(k0n_m, k0n_w)
    for r in k0n_m:
        r["rep"] = not r["first_30"]
    ref = mk(k0n_m)
    N = len(ref)
    out = []
    P = out.append
    # ---- bases
    a0, ak = st(k0_m, "ALL"), st(ref, "ALL")
    P("## Bases\n")
    P(HEAD)
    P(fmt_row("K0 (before the night skip)", k0_m, ref)[0])
    P(fmt_row("**K0N** (reference)", ref, ref)[0])
    P("")
    # ---- gate checks on the derived machinery
    der = mk(k0n_m, skip=lambda r: r["h3"] == 1)
    P("Flag counts on K0 (436 rows) vs the original cards: h3 = 1 (76), q1 = 1 (74), ra4 = 1 (53), wall (42), act_h > 2 (69), burst W5K3 fired (105 of 431), n_mem ≥ 3 (10): "
      f"{sum(r['h3'] == 1 for r in k0_m)}, {sum(r['q1'] == 1 for r in k0_m)}, {sum(r['ra4'] == 1 for r in k0_m)}, {sum(r['wall'] == 1 for r in k0_m)}, {sum(r['act_h'] > 2.0 for r in k0_m)}, "
      f"{sum(r['has_burst'] and burst_fired(r, 5, 3) for r in k0_m)} of {sum(r['has_burst'] for r in k0_m)}, {sum(r['n_mem'] >= 3 for r in k0_m)}; rows with static features {sum(r['has_feat'] for r in k0_m)}.")
    P(f"Derived K0N − h3 = {len(der)} trades Σ {tot(der):+.6f} vs engine c5n {len(c5n)} Σ {tot(c5n):+.6f} (diff {tot(der) - tot(c5n):+.6f}).\n")
    # ---- filter / size cells derived on K0N
    cells = []  # (name, kind, rows)
    cells.append(("K5N = H3 hot skip + night (engine c5n)", "filter", c5n))
    cells.append(("H1 hot & NATR30 ≤ 3", "filter", mk(k0n_m, skip=lambda r: r["h3"] == 1 and r["natr30"] <= 3)))
    cells.append(("H2$ hot-$ (l685_qv ≥ 1,0) & NATR30 ≤ 3", "filter", mk(k0n_m, skip=lambda r: r["l685_qv"] >= 1.0 and r["natr30"] <= 3)))
    cells.append(("C4 = N1 + fu (q1)", "filter", mk(k0n_m, skip=lambda r: r["q1"] == 1)))
    cells.append(("ra4 + fu (ret15 ≤ −4 %)", "filter", mk(k0n_m, skip=lambda r: r["ra4"] == 1)))
    cells.append(("TK-866 H3 passive coin (NATR30 ≤ 3 & R²24h ≥ 0,0115)", "filter", mk(k0n_m, skip=lambda r: r["natr30"] <= 3 and r["r2_24h"] >= 0.0115)))
    cells.append(("TK-869 H2 thin quiet (NATR30 ≤ 3 & nc24 ≤ 300 000)", "filter", mk(k0n_m, skip=lambda r: r["natr30"] <= 3 and r["nc24"] <= 300000)))
    cells.append(("H10 wall (R_W ≥ 2)", "filter", mk(k0n_m, skip=lambda r: r["wall"] == 1)))
    cells.append(("level active > 2 h (act_h)", "filter", mk(k0n_m, skip=lambda r: r["act_h"] > 2.0)))
    cells.append(("H9 n_mem ≥ 3", "filter", mk(k0n_m, skip=lambda r: r["n_mem"] >= 3)))
    cells.append(("H6 rng_ratio top 20 %", "filter", mk(k0n_m, skip=lambda r, c=None: False)))  # replaced below once the cut is known
    cells.append(("H3 cut 1,0 (l685_n ≥ 1,0)", "filter", mk(k0n_m, skip=lambda r: r["l685_n"] >= 1.0)))
    cells.append(("H3 cut 1,5 (l685_n ≥ 1,5)", "filter", mk(k0n_m, skip=lambda r: r["l685_n"] >= 1.5)))
    for hi in (50e6, 100e6, 200e6):
        cells.append((f"H5 NATR30 ≤ 3 & qv24 < {hi / 1e6:.0f} M$", "filter", mk(k0n_m, skip=lambda r, hi=hi: r["natr30"] <= 3 and r["qv24"] < hi)))
    for W, Kk in ((5, 3), (3, 3), (10, 3), (5, 2), (5, 5)):
        cells.append((f"H2 burst W{W}K{Kk} Z0,6 (skip not fired)", "filter", mk(k0n_m, skip=lambda r, W=W, Kk=Kk: r["has_burst"] and not burst_fired(r, W, Kk))))
    # H6 cut value from the 436 K0 features
    feats = [r for r in csv.DictReader(open(f"{INP}/features.csv"))]
    cut6 = q([num(r["rng_ratio"]) for r in feats], 80)
    i6 = [i for i, c in enumerate(cells) if c[0].startswith("H6 ")][0]
    cells[i6] = (f"H6 rng_ratio ≥ {cut6:.2f} (top 20 % of K0)", "filter", mk(k0n_m, skip=lambda r: r["rng_ratio"] >= cut6))
    for met in ("qv24", "qv60", "mps24"):
        vals = [num(r[met]) for r in feats]
        for x in (10, 20, 30, 40, 50):
            cv = q(vals, x)
            cells.append((f"H12 skip lowest {x} % of {met} (< {cv:.4g})", "filter", mk(k0n_m, skip=lambda r, cv=cv, met=met: r[met] < cv)))
    # size cells
    cells.append(("S1 3-day rise 13,5…33,8 % ×1,5", "size", mk(k0n_m, size=lambda r: r["s1"] == 1)))
    cells.append(("S2 3-day range ≥ 83,4 % ×1,5", "size", mk(k0n_m, size=lambda r: r["s2"] == 1)))
    cells.append(("S3 calm coin (TK-866 H4) ×1,5", "size", mk(k0n_m, size=lambda r: r["s3"] == 1)))
    cells.append(("R30 repeat coin (≤ 30 d) ×1,5", "size", mk(k0n_m, size=lambda r: r["rep"])))
    # candidate reference: K0N + K5 + S1 (the TK-884 line minus the night, which is in the base)
    c5d = {r["key"]: r for r in c5n}
    line = [dict(r, pnl=r["pnl"] * (SIZE if r["s1"] == 1 else 1.0)) for r in mk(k0n_m, skip=lambda r: r["h3"] == 1)]
    # engine cells of the batch
    eng = [("n0", "K0N again in the batch (= gate cn)"), ("e25", "e = 0,25"), ("e35", "e = 0,35"), ("v2", "slope V2"), ("v11", "slope V11"), ("nb1", "n_bounce 1 (lz 0, other book)"),
           ("t02", "no-touch timer 2 min"), ("t05", "timer 5 min"), ("t10", "timer 10 min"), ("t20", "timer 20 min"), ("m1", "H1 maker return exit rm 1"), ("m2", "H1 maker return exit rm 2"),
           ("b0", "H7 breakeven bm 0"), ("b2", "H7 breakeven bm 2"), ("b3", "H7 breakeven bm 3"), ("w40", "w2 = 40"), ("w30", "w2 = 30")]
    erows = {}
    for c, nm in eng:
        try:
            erows[c] = load_at(BATCH, c)
        except Exception as e:  # cell missing in the batch
            P(f"(cell {c} not loaded: {e})")
            continue
        if c != "n0":
            cells.append((nm, "engine", erows[c]))
    if "n0" in erows:
        P(f"Batch cell n0 vs gate cn: n {len(erows['n0'])} vs {len(ref)}, Σ {tot(erows['n0']):+.6f} vs {tot(ref):+.6f}.\n")
    cells.append(("**K0N + K5 + S1 (candidate: TK-884 line minus night)**", "line", line))
    # ---- table 1: all cells vs K0N
    P("## Cells vs K0N (ALL = 01.01–04.12; ΔΣ vs K0N per half; rule = both halves ΔΣ > 0 and dd of the half ≤ 1,2 × K0N's)\n")
    P(HEAD)
    res = {}
    for name, kind, rows in cells:
        line_, ok, d, a = fmt_row(name, rows, ref)
        res[name] = (ok, d, kind)
        P(line_)
    P("")
    # ---- yardstick for filters
    P("## Filters: stop enrichment on K0N (cut vs random removal)\n")
    P(YHEAD)
    for name, kind, rows in cells:
        if kind == "filter":
            P(yard(name, ref, rows))
    P("")
    # ---- day-block CI of the passing / candidate cells
    P("## Day-block 95 % CI of ΔΣ (circular blocks ⌈n^{1/3}⌉ days, 10 000 draws, seed 886) for cells that pass the rule\n")
    P("| cell | A1 ΔΣ [CI] | A2 ΔΣ [CI] |\n|---|---|---|")
    for name, kind, rows in cells:
        if res[name][0]:
            ci = []
            for h in ("A1", "A2"):
                lo, hi = boot_ci(day_delta(rows, ref, h))
                ci.append(f"{res[name][1][h]:+.1f} [{lo:+.1f}; {hi:+.1f}]")
            P(f"| {name} | {ci[0]} | {ci[1]} |")
    P("")
    # ---- sweep family summaries
    P("## Families (post-hoc sweeps, count of cells with ΔΣ > 0 in both halves)\n")
    for fam in ("H12", "H5", "H2 burst", "H3 cut"):
        names = [n for n, *_ in cells if n.startswith(fam)]
        both = [n for n in names if res[n][1]["A1"] > 0 and res[n][1]["A2"] > 0]
        P(f"- {fam}: {len(both)} of {len(names)} cells ΔΣ > 0 in A1 and A2" + (": " + "; ".join(both) if both else ""))
    P("")
    # ---- December separately for the reference line
    P("## December (01.12–04.12) Σ $ per cell is in the table (Σ Dec); F = 25.11–04.12 (observation only).\n")
    # ---- p = 1 references of the batch
    P("## One position at a time (п. 44, p = 1)\n")
    P("| cell | n | Σ $ | Sharpe | dd $ |\n|---|---|---|---|---|")
    for c, nm in (("d0", "K0N p=1"), ("de25", "e 0,25 p=1"), ("dw40", "w2 40 p=1")):
        try:
            rr = load_at(BATCH, c)
            s = st(rr, "ALL")
            P(f"| {nm} | {s['n']} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} |")
        except Exception as e:
            P(f"| {nm} | not loaded: {e} | | | |")
    P("")
    if EQ:
        with open(EQ, "w", newline="") as f:
            wr = csv.writer(f)
            wr.writerow(["day", "K0N", "line"])
            s0, e0 = HALF["ALL"]
            for i, (a, b) in enumerate(zip(C.daily(ref, s0, e0), C.daily(line, s0, e0))):
                wr.writerow([i, f"{a:.4f}", f"{b:.4f}"])
    print("\n".join(out))


if __name__ == "__main__":
    main()
