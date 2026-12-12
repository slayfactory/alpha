#!/usr/bin/env python3
"""TK-1024 stage 2 reader: the batch (PS-1373 + amendment 1 PS-1374) -> tables. One reader (`lib.py`), % of the deposit, K0N · K5N lines, 2025 (5 months) · 2026 (11 months to 13.11).

  python3 read.py <out dir>          (srv; PYTHONPATH=/data/tk1024/code; new cells in /data/tk1024/run, stored cells in /data/tk985/p3/run)
Writes <out>/cells-<line>.md (every cell: three lines per period), changed-<pair>-<line>.csv (trade-by-trade changed lists), report.md (sections 1-8), report.json.
Labels are descriptive; no cell is ranked as a winner (В-282). Cuts looked at are counted at the end (`CUTS`).
"""
import csv
import json
import os
import struct
import sys

import numpy as np

import lib as L

NEW, OLD = "/data/tk1024/run", "/data/tk985/p3/run"
OUT = sys.argv[1]
SS = (1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10, 15, 25)
MM = (0.5, 0.75, 1, 1.5, 2, 2.5, 3, 4)
D3, D5 = 32.0, 19.0                                  # liquidation distance, % of the entry price at lev 3 / 5 (isolated, maintenance 1 % assumed: OURS)
CUTS = []


def root_of(cell):
    return NEW if os.path.isdir(f"{NEW}/n1/{cell}") else OLD


def have(cell):
    return os.path.isdir(f"{NEW}/n1/{cell}") or os.path.isdir(f"{OLD}/n1/{cell}")


def get(cell):
    return L.rows(root_of(cell), cell)


def cn(line, s, m, suf=""):
    return L.name(line, s, m) + suf


def both(s, m, suf=""):
    return {ln: get(cn(ln, s, m, suf)) for ln in L.LINES}


def f(x, w=2):
    return L.fmt(x, w)


def stats(rr, per):
    return L.R.metrics(L.sel(rr, per), per)


def nt(t, w=1):
    return f"{t[0]} · {t[1]:+.{w}f}".replace(".", ",")


def label(seq, tol=0.3):
    """descriptive label of a line of Δ values in step order (OURS: tolerance 0,3 pp = below the per-step bar)."""
    if len(seq) < 3:
        return "—"
    mx = max(range(len(seq)), key=lambda i: seq[i])
    if 0 < mx < len(seq) - 1 and seq[mx] - max(seq[0], seq[-1]) > tol:
        return f"peak at step {mx + 1} of {len(seq)}"
    down = max((seq[i] - seq[i + 1] for i in range(len(seq) - 1)), default=0)
    if seq[-1] - seq[0] > tol and down <= tol:
        tail = seq[-3:]
        return "plateau (last 3 steps within 0,3)" if max(tail) - min(tail) <= tol else "rising"
    if max(seq) - min(seq) <= tol:
        return "flat (within 0,3)"
    return "non-monotone"


def cell_row(line, cellname, base):
    c = get(cellname)
    st = {p: stats(c, p) for p in L.PER}
    dl = [L.pp(c, p) - L.pp(base, p) for p in L.PER]
    iv = [L.interval(c, base, p) for p in L.PER]
    d25 = L.R.daily_sum(L.sel(c, "2025"), "2025") - L.R.daily_sum(L.sel(base, "2025"), "2025")
    d26 = L.R.daily_sum(L.sel(c, "2026"), "2026") - L.R.daily_sum(L.sel(base, "2026"), "2026")
    rng = np.random.default_rng(11)
    s16 = (L._draws(d25, rng) + L._draws(d26, rng)) / 16.0
    return dict(name=cellname, st=st, d=dl, iv=iv, d16=((d25.sum() + d26.sum()) / 16.0, float(np.percentile(s16, 5)), float(np.percentile(s16, 95))),
                t5=[L.top_out(c, base, p) for p in L.PER], w5=[L.top_out(c, base, p, worst=True) for p in L.PER], diff=[L.differ(c, base, p) for p in L.PER],
                tail5=[sum(1 for r in L.sel(c, p) if r["pnl"] / 25.0 <= -5.0) for p in L.PER], worst=min((r["pnl"] / 25.0 for r in c), default=0.0))


def write_cells(line, names, base, P):
    P(f"## {line} — every cell, three lines per period (stops n · Σ %, small minuses n · Σ %, wins n · Σ %; tail = trades ≤ −5 %)\n")
    P("| cell | period | trades | перехай d (exit day) | pp a month | Δ vs base | stops | small minuses | wins | tail ≤ −5 % | WR % | R:R | Sharpe | stops / minuses in a row | worst month % | months ≥ 3 % |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    res = {}
    for n in names:
        r = cell_row(line, n, base)
        res[n] = r
        for i, p in enumerate(L.PER):
            m = r["st"][p]
            rr_s = "%.2f" % m["rr"] if m["rr"] else "—"
            sh_s = "%.2f" % m["sharpe"] if m["sharpe"] is not None else "—"
            P(f"| {n} | {p} | {m['n']} | {m['rehigh']} | {m['pp']:+.2f} | {r['d'][i]:+.2f} | {nt(m['stop'])} | {nt(m['small'])} | {nt(m['win'])} | {r['tail5'][i]} | {m['wr']:.1f} | "
              f"{rr_s} | {sh_s} | {m['max_stops_row']} / {m['max_minus_row']} | {m['worst_month']:+.2f} | {m['m3'][0]} of {m['m3'][1]} |")
    return res


def mae_table(names_by_line, P):
    """highest tick between entry and exit (% of the lot-1 entry price) for the cells with S >= 8: liquidation at lev 3 / 5 and stops reached."""
    store = L.T.Store(L.T.ROOT25, L.T.ROOT26, keep=5)
    memo = {}
    out = {}
    for line, names in names_by_line.items():
        for n in names:
            lst = []
            for r in get(n):
                k = (r["sym"], r["ent"], r["ext"])
                if k not in memo:
                    tt, pp, _, _, okd = store.span(r["sym"], r["ent"], r["ext"] + 1)
                    memo[k] = (float(pp.max()) / r["ent_px"] - 1.0) * 100.0 if len(pp) else None
                lst.append((r, memo[k]))
            out[n] = lst
    P("\n## 7. Liquidation and how often the wide stop is reached (cells with S ≥ 8; highest tick between entry and exit, lot-1 entry price; D3 = 32 %, D5 = 19 % OURS)\n")
    P("| cell | stop S % | trades | path missing | max adverse % (worst trade) | trades ≥ D5 (lev 5) | trades ≥ D3 (lev 3) | own stops n (2025 / 2026) | stops per month 25 / 26 | max stops in any 30 days | worst trade % of deposit | at lev 3: worst % of 500 $ margin | label |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for n, lst in out.items():
        s = float(n.split("_s")[1].split("_")[0].replace("p", ".")) if "_s" in n else 2.5
        mx = [m for _, m in lst if m is not None]
        miss = sum(1 for _, m in lst if m is None)
        n5 = sum(1 for _, m in lst if m is not None and m >= D5)
        n3 = sum(1 for _, m in lst if m is not None and m >= D3)
        stops = [r for r, _ in lst if r["kind"] == "stop"]
        c25 = sum(1 for r in stops if r["mo"] < "2026")
        c26 = len(stops) - c25
        days = sorted(L.R.day_of(r["ext"]) for r in stops)
        import datetime as dt
        d0 = [dt.date.fromisoformat(d).toordinal() for d in days]
        m30 = max((sum(1 for y in d0 if x <= y < x + 30) for x in d0), default=0)
        worst = min((r["pnl"] / 25.0 for r, _ in lst), default=0.0)
        lab = ("stop unreachable at lev 5 and lev 3" if s >= D3 else "stop unreachable at lev 5" if s >= D5 else "stop reachable at both")
        P(f"| {n} | {s:g} | {len(lst)} | {miss} | {(max(mx) if mx else float('nan')):.1f} | {n5} | {n3} | {c25} / {c26} | {c25 / 5:.2f} / {c26 / 11:.2f} | {m30} | {worst:+.2f} | {3 * worst:+.1f} | {lab} |")
    CUTS.append(f"liquidation table: {len(out)} cells")
    return out


def changed(c, b, per, thr=-5.0):
    """class matrix of the setups whose outcome differs: (base class, cell class) -> (n, Σ Δ % of the deposit)."""
    cs, bs = {L.skey(r): r for r in L.sel(c, per)}, {L.skey(r): r for r in L.sel(b, per)}
    mat = {}
    rows = []
    for k in set(cs) | set(bs):
        x, y = bs.get(k), cs.get(k)
        sig = lambda r: None if r is None else (r["ext"], round(r["pnl"], 6))  # noqa: E731
        if sig(x) == sig(y):
            continue
        cl = lambda r: "absent" if r is None else ("tail" if r["pnl"] / 25.0 <= thr else "stop" if r["kind"] == "stop" else "win" if r["pnl"] > 0 else "small")  # noqa: E731
        a, z = cl(x), cl(y)
        d = ((y["pnl"] if y else 0.0) - (x["pnl"] if x else 0.0)) / 25.0
        n0, s0 = mat.get((a, z), (0, 0.0))
        mat[(a, z)] = (n0 + 1, s0 + d)
        rows.append((k, x, y, d))
    return mat, rows


def main():
    os.makedirs(OUT, exist_ok=True)
    R_ = []
    P = R_.append
    base = {ln: get(L.BASE[ln]) for ln in L.LINES}
    out = {}
    # ---- cells files
    allnames = {}
    import re
    pool = sorted(set(os.listdir(f"{NEW}/n1")) | {d for d in os.listdir(f"{OLD}/n1") if re.match(r"^(cn|k5)_s\d+p\d_m\d+$", d)})
    for ln in L.LINES:
        names = [d for d in pool if (d.startswith("x_e25_cn") or d.startswith("cn_")) == (ln == "K0N") and (d.startswith("x_e25_cn") or d.startswith("cn_") or d.startswith("k5n_e25") or d.startswith("k5_"))]
        allnames[ln] = names
        lines_ = []
        res = write_cells(ln, names, base[ln], lines_.append)
        open(f"{OUT}/cells-{ln}.md", "w", encoding="utf-8").write("\n".join(lines_) + "\n")
        out[ln] = res
    CUTS.append(f"cells read: {sum(len(v) for v in allnames.values())} (both lines)")

    def D(s, m, suf=""):          # Δ lists of one cell over the four periods
        return [out[ln][cn(ln, s, m, suf)]["d"][i] for ln in L.LINES for i in range(2)]

    # ---- 1 data sheet
    P("# TK-1024 — report (stage 2; PS-1373 + amendment 1 PS-1374)\n")
    P("## 0. Data sheet (RULEBOOK §2)\n")
    log = open("/data/tk1024/run.log").read().splitlines() if os.path.exists("/data/tk1024/run.log") else []
    gate = [x for x in log if "G-off PASS" in x]
    P(f"- Source: engine `alpha-tk999.65dcbf12` (md5 65dcbf12e91cbe5ec988eabd7a69cd90) on the proven tick store; 16 windows y08 … fwd, entries 01.08.2025–13.11.2026; symbols per window as `/data/tk957/code/windows.sh`; 2025 = 5 months, 2026 = 11 months (10,4 divided by 11). Run log: {len(gate)} of 16 windows with G-off PASS (18 stored cells byte-equal; `fwd` as a byte prefix); run lines {log[0][:19] if log else '—'} → {log[-1][:19] if log else '—'}.")
    n_by_w = {}
    for r in get(L.BASE["K0N"]):
        n_by_w[r["w"]] = n_by_w.get(r["w"], 0) + 1
    P(f"- First-come trades of the K0N base per window: " + ", ".join(f"{w} {n_by_w.get(w, 0)}" for w in L.T.WINDOWS) + f"; total {sum(n_by_w.values())} (K5N {len(base['K5N'])}).")
    P("- Raw series looked at: first three trades of three far-take cells (take prices at ×M NATR below the entry, exit kinds) — `kb/task/TK-1024/data/raw-look.txt`.\n")
    P("The frozen graph carries `mng.breakeven {be 1, bm 1}` = breakeven OFF in the base: the sentence «breakeven after a take» of PS-1373 §3 / the card was wrong; the E1 cells `bm 1` are the base itself.\n")
    # ---- 2 lead
    P("## 1. The lead in the one reader (4 periods: K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026; pp a month; base level " + " · ".join(f(L.pp(base[ln], p)) for ln, p in L.PERIODS) + ")\n")
    P("| cell | Δ vs base | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | 90 % interval of Δ per period (7-day block) | Δ 16 months K0N [90 %] | K5N [90 %] | Δ without top 5 setups (mirror: without 5 worst) |")
    P("|---|---|---|---|---|---|---|")
    for lab, s, m in (("far take alone (2,5 %; ×2)", 2.5, 2), ("stop 10 % alone (×1)", 10, 1), ("both (10 %; ×2)", 10, 2), ("both (4 %; ×2)", 4, 2), ("stop 4 % alone", 4, 1), ("both (6 %; ×2)", 6, 2), ("both (8 %; ×2)", 8, 2), ("stop 6 % alone", 6, 1)):
        r = [out[ln][cn(ln, s, m)] for ln in L.LINES]
        dl = D(s, m)
        P(f"| {lab} | {' · '.join(f(x) for x in dl)} | {sum(1 for x in dl if x > 0)} | {' '.join('[' + f(a) + '; ' + f(b) + ']' for ln in r for a, b in ln['iv'])} | "
          f"{f(r[0]['d16'][0])} [{f(r[0]['d16'][1])}; {f(r[0]['d16'][2])}] | {f(r[1]['d16'][0])} [{f(r[1]['d16'][1])}; {f(r[1]['d16'][2])}] | "
          f"{' · '.join(f(x) for ln in r for x in ln['t5'])} (mirror {' · '.join(f(x) for ln in r for x in ln['w5'])}) |")
    # ---- 3 axis lines
    P("\n## 2. Axis lines (Δ pp a month vs base; «by construction» for the S axis: cells differing in S differ only on trades whose adverse move lies between two S values, count of differing setups K0N 2025 / 2026 printed)\n")
    axes = [("far take alone, S 2,5: M", [(2.5, m) for m in (0.5, 0.75, 1, 1.5, 2, 2.5, 3, 4)]), ("stop alone, M 1: S", [(s, 1) for s in (1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10, 15, 25)]),
            ("both, M 2: S", [(s, 2) for s in (1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10, 15, 25) if have(cn("K0N", s, 2))]), ("both, S 10: M", [(10, m) for m in (0.5, 0.75, 1, 1.5, 2, 3, 4)]),
            ("both, S 6: M", [(6, m) for m in (1, 1.5, 2, 3, 4)]), ("both, S 4: M", [(4, m) for m in (1, 1.5, 2, 3, 4)]), ("both, S 15: M", [(15, m) for m in (1, 1.5, 2, 3, 4)])]
    for title, seq in axes:
        seq = [(s, m) for s, m in seq if have(cn("K0N", s, m)) and have(cn("K5N", s, m))]
        P(f"### {title}\n")
        P("| step | Δ K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ16 K0N [90 %] | differing setups vs previous step (K0N 25 / 26) | tail ≤ −5 % (K0N 25 / 26) |")
        P("|---|---|---|---|---|---|")
        prev = None
        for s, m in seq:
            r0 = out["K0N"][cn("K0N", s, m)]
            dl = D(s, m)
            dif = "—"
            if prev is not None:
                c1, c0 = get(cn("K0N", s, m)), get(cn("K0N", *prev))
                dif = " / ".join(str(L.differ(c1, c0, p)) for p in L.PER)
            P(f"| S {s:g} × M {m:g} | {' · '.join(f(x) for x in dl)} | {sum(1 for x in dl if x > 0)} | {f(r0['d16'][0])} [{f(r0['d16'][1])}; {f(r0['d16'][2])}] | {dif} | {r0['tail5'][0]} / {r0['tail5'][1]} |")
            prev = (s, m)
        lbls = []
        for i, nm_ in enumerate(("K0N 2025", "K0N 2026", "K5N 2025", "K5N 2026")):
            lbls.append(f"{nm_}: {label([D(s, m)[i] for s, m in seq])}")
        P(f"\nShape (descriptive, tolerance 0,3 pp — OURS): " + "; ".join(lbls) + "\n")
    # ---- 4 block B
    P("## 3. Block B — which part of the take carries it (F1 / F2 of amendment 1)\n")
    P("| cell (S 2,5) | Δ vs base K0N 2025 · 2026 · K5N 2025 · 2026 | plus in k of 4 (K5N inside K0N: two nested views of 2 years) | Δ without top 5 setups | Δ ≥ 0,8 × Δ(×2) in periods |")
    P("|---|---|---|---|---|")
    d2 = D(2.5, 2)
    brows = {}
    for lab, suf in (("×2 ladder (2; 10)", None), ("near end moved (2; 5)", "_L2x5"), ("far end only (1; 10)", "_L1x10"), ("far end only (1; 15)", "_L1x15"), ("near end (3; 10)", "_L3x10"),
                     ("×2, share in takes 25 %", "_m2q25"), ("×2, share in takes 75 %", "_m2q75"), ("×2, trail 4 / 4", "_m2tr4")):
        if suf is None:
            dl = d2
            t5 = [x for ln in L.LINES for x in out[ln][cn(ln, 2.5, 2)]["t5"]]
        else:
            names_ = {ln: (L.BASE[ln] + suf) if suf.startswith("_L") else (cn(ln, 2.5, 2) + suf[3:]) for ln in L.LINES}
            if not all(n in out[ln] for ln, n in names_.items()):
                continue
            dl = [out[ln][names_[ln]]["d"][i] for ln in L.LINES for i in range(2)]
            t5 = [x for ln in L.LINES for x in out[ln][names_[ln]]["t5"]]
        brows[lab] = dl
        near = sum(1 for a, b in zip(dl, d2) if b > 0 and a >= 0.8 * b)
        P(f"| {lab} | {' · '.join(f(x) for x in dl)} | {sum(1 for x in dl if x > 0)} | {' · '.join(f(x) for x in t5)} | {near} of 4 |")
    fe, ne = brows.get("far end only (1; 10)"), brows.get("near end moved (2; 5)")
    if fe and ne:
        f1_noncont = sum(1 for x in fe if x <= 0) >= 3 and sum(1 for a, b in zip(ne, d2) if b > 0 and a >= 0.8 * b) >= 3
        f1_cont = sum(1 for x in ne if x <= 0) >= 3 and sum(1 for x in fe if x > 0) >= 3
        P(f"\nF1 reading: far-end-only Δ ≤ 0 in {sum(1 for x in fe if x <= 0)} of 4, near-end-only ≥ 0,8 × Δ(×2) in {sum(1 for a, b in zip(ne, d2) if b > 0 and a >= 0.8 * b)} of 4 → "
          + ("«far-take money is the first-take shift, not continuation, at this definition»" if f1_noncont else "«continuation at this definition» (far end carries, near end ≤ 0 in ≥ 3 of 4)" if f1_cont else "neither label fires: mixed") + ".")
    f2 = {n: sum(1 for x in v if x <= 0) for n, v in ((lab, [x for ln in L.LINES for x in out[ln][cn(ln, 2.5, 2)]["t5"]]) for lab in ("far take alone ×2",))}
    P(f"F2 on the far-take-alone cell: Δ without top 5 ≤ 0 in {f2['far take alone ×2']} of 4 → " + ("«rests on ≤ 5 setups»" if f2["far take alone ×2"] >= 2 else "not that label") + " (by construction a lead of large gains always shrinks; the mirror without the 5 worst is printed in § 1).\n")
    # F2 over all new cells
    n_f2 = 0
    lst = []
    for ln in L.LINES:
        for n, r in out[ln].items():
            if sum(1 for x in r["t5"] if x <= 0) >= 2 and any(x > 0 for x in r["d"]):
                lst.append(n)
    P(f"F2 over all {sum(len(v) for v in out.values())} cell readings: «rests on ≤ 5 setups» (Δ w/o top 5 ≤ 0 in ≥ 2 of 2 periods of a line, with Δ > 0 somewhere): {len(lst)} cells (list in `report.json`).\n")
    out["_f2"] = lst
    # ---- 5 D0 changed trades
    P("## 4. D0 — changed trades (K0N; class of the base trade → class of the cell trade; n · Σ Δ % of the deposit; tail = ≤ −5 %; absent = the setup has no trade)\n")
    pairs = [("far take alone", 2.5, 2), ("stop 10 % alone", 10, 1), ("both (10 %; ×2)", 10, 2), ("both (4 %; ×2)", 4, 2), ("both (6 %; ×2)", 6, 2)]
    for lab, s, m in pairs:
        for ln in L.LINES:
            c, b = get(cn(ln, s, m)), base[ln]
            allr = []
            for per in L.PER:
                mat, rows_ = changed(c, b, per)
                allr += [(per, k, x, y, d) for k, x, y, d in rows_]
                if ln == "K0N":
                    P(f"**{lab} · K0N · {per}** — " + "; ".join(f"{a}→{z}: {nt(v)}" for (a, z), v in sorted(mat.items(), key=lambda kv: -abs(kv[1][1]))[:9]) + f"  (changed setups {sum(v[0] for v in mat.values())}, Σ Δ {sum(v[1] for v in mat.values()):+.1f} %)")
            with open(f"{OUT}/changed-{lab.split(' (')[0].replace(' ', '-')}-{s:g}-{m:g}-{ln}.csv", "w", newline="", encoding="utf-8") as fh:
                w = csv.writer(fh)
                w.writerow(["period", "window", "symbol", "entry_day", "base_kind", "base_pct", "cell_kind", "cell_pct", "delta_pct"])
                for per, k, x, y, d in sorted(allr, key=lambda t: -abs(t[4])):
                    w.writerow([per, k[0], k[1], (x or y)["day"], x["kind"] if x else "absent", f"{x['pnl'] / 25:.2f}" if x else "", y["kind"] if y else "absent", f"{y['pnl'] / 25:.2f}" if y else "", f"{d:.2f}"])
            if ln == "K0N":
                P("\nTop 12 changed trades by |Δ| (K0N, both periods): " + "; ".join(f"{k[1]} {(x or y)['day']} {x['kind'] if x else '–'} {x['pnl'] / 25:+.1f} → {y['kind'] if y else '–'} {y['pnl'] / 25:+.1f}" if x and y else f"{k[1]} {(x or y)['day']} {'absent' if not x else x['kind'] + ' ' + format(x['pnl'] / 25, '+.1f')} → {'absent' if not y else y['kind'] + ' ' + format(y['pnl'] / 25, '+.1f')}"
                                                                for per, k, x, y, d in sorted(allr, key=lambda t: -abs(t[4]))[:12]) + "\n")
    CUTS.append("D0 pairs: 5 pairs × 2 lines × 2 periods")
    # ---- 6 mechanism
    P("## 5. The 2026 question — is the gap there, and why (descriptive: every interval of the year gap covers 0 on stored rows, amendment A5)\n")
    P("| cell | Δ2025 − Δ2026 K0N [90 %] | K5N [90 %] | covers 0 |")
    P("|---|---|---|---|")
    gaps = {}
    for lab, s, m in (("far take alone", 2.5, 2), ("stop 10 % alone", 10, 1), ("both (10 %; ×2)", 10, 2), ("both (4 %; ×2)", 4, 2), ("both (6 %; ×2)", 6, 2)):
        g = []
        for ln in L.LINES:
            c, b = get(cn(ln, s, m)), base[ln]
            a = (L.pp(c, "2025") - L.pp(b, "2025")) - (L.pp(c, "2026") - L.pp(b, "2026"))
            lo, hi = L.gap_interval(c, b, c, b)
            g.append((a, lo, hi))
        gaps[lab] = g
        P(f"| {lab} | {f(g[0][0])} [{f(g[0][1])}; {f(g[0][2])}] | {f(g[1][0])} [{f(g[1][1])}; {f(g[1][2])}] | K0N {'yes' if g[0][1] <= 0 <= g[0][2] else 'no'} · K5N {'yes' if g[1][1] <= 0 <= g[1][2] else 'no'} |")
    P("\n**M2 concentration (K0N; Δ pp a month without the best month / best coin / top 5 setups per period):**\n")
    P("| cell | period | Δ | without best month | without best coin | without top 5 | without Nov 2025 |")
    P("|---|---|---|---|---|---|---|")
    for lab, s, m in (("far take alone", 2.5, 2), ("stop 10 % alone", 10, 1), ("both (10 %; ×2)", 10, 2), ("both (4 %; ×2)", 4, 2), ("both (6 %; ×2)", 6, 2), ("both (8 %; ×2)", 8, 2)):
        c, b = get(cn("K0N", s, m)), base["K0N"]
        for per in L.PER:
            cs, bs = L.sel(c, per), L.sel(b, per)
            mo = {}
            co = {}
            for r in cs:
                mo[r["mo"]] = mo.get(r["mo"], 0) + r["pnl"]
                co[r["sym"]] = co.get(r["sym"], 0) + r["pnl"]
            for r in bs:
                mo[r["mo"]] = mo.get(r["mo"], 0) - r["pnl"]
                co[r["sym"]] = co.get(r["sym"], 0) - r["pnl"]
            tot = sum(mo.values())
            mths = L.MONTHS[per]
            bm_ = max(mo.items(), key=lambda kv: kv[1])
            bc = max(co.items(), key=lambda kv: kv[1])
            nov = (tot - mo.get("2025-11", 0)) / 25.0 / (mths - 1) if per == "2025" else None
            P(f"| {lab} | {per} | {f(tot / 25 / mths)} | {f((tot - bm_[1]) / 25 / (mths - 1))} ({bm_[0]} {bm_[1] / 25:+.1f} %) | {f((tot - bc[1]) / 25 / mths)} ({bc[0]} {bc[1] / 25:+.1f} %) | {f(L.top_out(c, b, per))} | {f(nov) if nov is not None else '—'} |")
    # M1 regime
    alt = "/data/tk929/alt.bin"
    if os.path.exists(alt):
        raw = open(alt, "rb").read()
        m0 = struct.unpack_from("<q", raw, 4)[0]
        n = struct.unpack_from("<I", raw, 12)[0]
        I = np.frombuffer(raw, dtype="<i8", count=n, offset=16)
        import datetime as dt

        def mkt(mo):
            y, m_ = int(mo[:4]), int(mo[5:])
            a = int(dt.datetime(y, m_, 1, tzinfo=dt.timezone.utc).timestamp() // 60) - m0
            b = int(dt.datetime(y + (m_ == 12), m_ % 12 + 1, 1, tzinfo=dt.timezone.utc).timestamp() // 60) - m0
            if a < 0 or b >= n:
                return None
            return (float(np.exp((I[b] - I[a]) / 1e9)) - 1) * 100.0
        months = sorted({r["mo"] for r in base["K0N"]})
        P("\n**M1 regime (descriptive; the alt-market month return = the chained median-contract index `P42_ALT`, TK-929; K0N Δ pp of the month, % of the deposit):**\n")
        P("| month | alt market % | base month % | far take alone | stop 10 % alone | both (10 %; ×2) |")
        P("|---|---|---|---|---|---|")
        tab = []
        for mo in months:
            mk = mkt(mo)
            v = []
            for s, m in ((2.5, 1), (2.5, 2), (10, 1), (10, 2)):
                v.append(sum(r["pnl"] for r in get(cn("K0N", s, m)) if r["mo"] == mo) / 25.0)
            tab.append((mo, mk, v))
            P(f"| {mo} | {('—' if mk is None else f'{mk:+.1f}')} | {v[0]:+.2f} | {v[1] - v[0]:+.2f} | {v[2] - v[0]:+.2f} | {v[3] - v[0]:+.2f} |")
        tt = sorted([t for t in tab if t[1] is not None], key=lambda t: t[1])
        if len(tt) >= 6:
            k = len(tt) // 3
            P("\nTerciles of months by the alt-market return (down / mid / up), mean Δ per month: " + "; ".join(
                f"{nm_}: far take {np.mean([t[2][1] - t[2][0] for t in grp]):+.2f}, stop {np.mean([t[2][2] - t[2][0] for t in grp]):+.2f}, both {np.mean([t[2][3] - t[2][0] for t in grp]):+.2f} (n {len(grp)})"
                for nm_, grp in (("down", tt[:k]), ("mid", tt[k:len(tt) - k]), ("up", tt[len(tt) - k:]))) + ". 16 months, a month is one observation: described, not tested.\n")
    # M4 insurance side
    P("**M4 the insurance side (K0N, M 1): the base's stops under each S — where do they end (n of the base stops; ≥ 0 and > −2,5 % = «пересидка» in his two readings):**\n")
    P("| S | base stops | still a stop | ≥ 0 (exit not a stop, pnl > 0) | better than −2,5 % (not a stop) | tail ≤ −5 % | Σ of these trades in the cell % | in the base % |")
    P("|---|---|---|---|---|---|---|---|")
    bk = {L.skey(r): r for r in base["K0N"] if r["kind"] == "stop"}
    for s in (3, 4, 5, 6, 8, 10, 15, 25):
        n_ = cn("K0N", s, 1)
        if not have(n_):
            continue
        cc = {L.skey(r): r for r in get(n_)}
        both_ = [(bk[k], cc[k]) for k in bk if k in cc]
        P(f"| {s:g} | {len(bk)} (matched {len(both_)}) | {sum(1 for _, y in both_ if y['kind'] == 'stop')} | {sum(1 for _, y in both_ if y['kind'] != 'stop' and y['pnl'] > 0)} | "
          f"{sum(1 for _, y in both_ if y['kind'] != 'stop' and y['pnl'] / 25 > -2.5)} | {sum(1 for _, y in both_ if y['pnl'] / 25 <= -5)} | {sum(y['pnl'] for _, y in both_) / 25:+.1f} | {sum(x['pnl'] for x, _ in both_) / 25:+.1f} |")
    # M5 take reach
    P("\n**M5 take reach (K0N, S 2,5; first-come trades; share reaching take k of 8 and the mean takes filled; `takes` column of the engine rows):**\n")
    P("| M | period | trades | ≥ 1 | ≥ 2 | ≥ 4 | ≥ 6 | 8 | mean takes |")
    P("|---|---|---|---|---|---|---|---|---|")
    for m in (1, 1.5, 2, 2.5, 3, 4):
        n_ = cn("K0N", 2.5, m)
        if not have(n_):
            continue
        tk = {}
        for w in L.T.WINDOWS:
            p_ = f"{root_of(n_)}/{w}/{n_}/short-trades.csv"
            if os.path.exists(p_):
                for r in csv.DictReader(open(p_, encoding="utf-8")):
                    tk[(w, r["sym"], int(r["level"]), L.T.ms_of(L.T.WINDOWS[w][0]) + int(r["sig_ms"]))] = int(r["takes"])
        for per in L.PER:
            rr = L.sel(get(n_), per)
            v = [tk.get(L.skey(r), 0) for r in rr]
            P(f"| {m:g} | {per} | {len(v)} | " + " | ".join(f"{100 * sum(1 for x in v if x >= k) / max(1, len(v)):.0f} %" for k in (1, 2, 4, 6, 8)) + f" | {np.mean(v):.2f} |")
    CUTS.append("M1 months 16; M2 6 cells × 2 periods; M4 8 stops; M5 6 ladders")
    P("\nM3: the base has NO breakeven (graph `be 1 bm 1`); the first-take / far-end split is block B above; E1 `bm` cells: see § 6.\nM6: the stuck-exit rule's price is TK-999's count (against its own no-rule cell −1,04 / −1,34 pp in 2026), not repeated.\n")
    # ---- E1
    P("## 6. E1 (breakeven timing, deterministic) — against its base cells\n")
    for ln in L.LINES:
        for s, m in ((2.5, 1), (4, 2), (10, 2)):
            b_ = cn(ln, s, m)
            for bm in (1, 2):
                n_ = b_ + f"_bm{bm}"
                if have(n_):
                    same = all(os.path.exists(f"{NEW}/{w}/{n_}/short-trades.csv") and open(f"{NEW}/{w}/{n_}/short-trades.csv", "rb").read() == open(f"{root_of(b_)}/{w}/{b_}/short-trades.csv", "rb").read() for w in L.T.WINDOWS)
                    P(f"- {n_}: byte-equal to {b_} in all 16 windows: {'yes (inert)' if same else 'NO (differs)'}")
    # ---- 7 liquidation
    mae_names = {ln: [n for n in allnames[ln] if re.match(r"^(cn|k5)_s(8p0|10p0|15p0|25p0)_m\d+$", n)] for ln in L.LINES}
    mae_table({"K0N": mae_names["K0N"], "K5N": mae_names["K5N"]}, P)
    P("\n## 8. Counters\n")
    P("- Cuts looked at: " + "; ".join(CUTS) + ". Trial counter at the start ≤ 162; this batch 78 new cells → ≤ 240; Holm / DSR not printed as a reason for anything (info only).")
    open(f"{OUT}/report.md", "w", encoding="utf-8").write("\n".join(R_) + "\n")
    json.dump({ln: {n: dict(d=r["d"], d16=r["d16"], t5=r["t5"], tail5=r["tail5"], worst=r["worst"]) for n, r in out[ln].items()} for ln in L.LINES} | {"f2": out["_f2"]}, open(f"{OUT}/report.json", "w"))
    print("done", OUT)


if __name__ == "__main__":
    main()
