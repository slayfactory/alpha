#!/usr/bin/env python3
"""TK-904: the TK-903 lever matrix (bases K0 / K0N / K5 / K5N × В-259 levers) on 2025 — the confirmation half, prereg PS-1178 (Chronicle L-758).
The lever code is tools/p42/tk903/matrix.py itself (imported; only the year-specific parts are replaced here: windows, halves, the act_h source, the frozen score factor c).

  python3 matrix25.py union <run root> <out.csv>                         union of the base + w2 30 trades → input of tk894_fetch.py / tk894_oi.py
  python3 matrix25.py table <run root> <oi.csv> <prem feat.csv> <out dir> <matrix-new.md of TK-903> <matrix-h14.md of TK-905> <png dir>
     → <out dir>/matrix-2025.md (the TK-903 table on 2025 + monthly Σ + 2025 vs 2026 with the PS-1178 verdict per row), equity-2025.csv, png tk904-<base>.png

act_h = (signal minute − from_ms of the first `level` row of short-setup.csv) / 1 h (= the TK-880a age table: 42 of 42 m03 trades equal).
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; H1 = entry 01.01–30.06.2025, H2 = 01.07–31.12.2025.
"""
import csv
import datetime as dt
import os
import re
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk903"))
ARGV = sys.argv[:]
sys.argv = [ARGV[0]]
import matrix as M  # noqa: E402

sys.argv = ARGV
C, T = M.C, M.T
WIN = [("y01", "2024-12-12", "2025-01-01", "2025-01-31"), ("y02", "2025-01-12", "2025-02-01", "2025-02-28"), ("y03", "2025-02-09", "2025-03-01", "2025-03-31"),
       ("y04", "2025-03-12", "2025-04-01", "2025-04-30"), ("y05", "2025-04-11", "2025-05-01", "2025-05-31"), ("y06", "2025-05-12", "2025-06-01", "2025-06-30"),
       ("y07", "2025-06-11", "2025-07-01", "2025-07-31"), ("y08", "2025-07-12", "2025-08-01", "2025-08-31"), ("y09", "2025-08-12", "2025-09-01", "2025-09-30"),
       ("y10", "2025-09-11", "2025-10-01", "2025-10-31"), ("y11", "2025-10-12", "2025-11-01", "2025-11-30"), ("y12", "2025-11-11", "2025-12-01", "2025-12-31")]
M.START, M.END = "2025-01-01", "2025-12-31"
H1_END = "2025-06-30"
M.WINS = [w for w, *_ in WIN]
M.CN.update({"K0": 0.8836, "K0N": 0.8922, "K5": 0.8875, "K5N": 0.8986})  # frozen: TK-903 matrix-new (2026 A1), PS-1178
BASE_CELLS = ["c0", "cn", "c5", "c5n"]
P5 = "P5 premium ×1,5 p60 < −25,78 / ×0,5 −5,86…−0,22"
P5_FAC = {"K0": 1.0000, "K0N": 1.0042, "K5": 0.9977, "K5N": 1.0000}  # frozen: TK-905 matrix-h14 budget factors (2026 A1), PS-1180
T0 = {w: t0 for w, t0, *_ in WIN}


def p5(rows, prem, b, cnt):
    """PS-1179 / PS-1180: ×1,5 when p60 < −25,78, ×0,5 when −5,86 ≤ p60 < −0,22, × the frozen budget factor; undefined p60 → ×1."""
    out = []
    for r in rows:
        v = prem.get((r["sym"], r["sig"] + ms(T0[r["w"]])), float("nan"))
        sz = 1.5 if v < -25.78 else 0.5 if -5.86 <= v < -0.22 else 1.0
        cnt["up" if sz == 1.5 else "dn" if sz == 0.5 else "nan" if v != v else "one"] += 1
        out.append(dict(r, pnl=r["pnl"] * sz * P5_FAC[b], fac=sz * P5_FAC[b]))
    return out


def ms(day):
    return T.ms(day)


def load(root, cell):
    if not all(os.path.exists(f"{root}/hist/{w}/{cell}/short-trades.csv") for w, *_ in WIN):
        return None
    main = []
    for w, t0, lo, hi in WIN:
        rows = C.ld(f"{root}/hist/{w}/{cell}", w, t0, lo, hi)
        fund = {}
        for r in csv.DictReader(open(f"{root}/hist/{w}/{cell}/short-trades.csv")):
            fund[(r["sym"], int(r["sig_ms"]))] = float(r["funding"]) * T.SCALE
        for r in rows:
            r["fund"] = fund[(r["sym"], r["sig"])]
        main += rows
    warm = C.ld(f"{root}/hist/y01/{cell}", "y01", "2024-12-12", "2024-12-12", "2024-12-31")
    last = {}
    for r in sorted(warm + main, key=lambda r: r["ent"]):
        p = last.get(r["sym"])
        r["rep"] = p is not None and (r["ent"] - p) / T.DAY <= 30
        last[r["sym"]] = r["ent"]
    for r in main:
        r["h2"] = "A1" if r["day"] <= H1_END else "A2"
    return main


def tables(root):
    ft, ctx, act = {}, {}, {}
    for w, t0, *_ in WIN:
        for r in csv.DictReader(open(f"{root}/ftab_{w}.csv")):
            ft[(w, r["sym"], int(r["sig_ms"]))] = r
        for r in csv.DictReader(open(f"{root}/ctx_{w}.csv")):
            ctx[(w, r["sym"], int(r["sig_ms"]))] = r
        base = ms(t0)
        for cell in BASE_CELLS + [c + "w" for c in BASE_CELLS]:
            lv = {}
            for r in csv.DictReader(open(f"{root}/hist/{w}/{cell}/short-setup.csv")):
                if r["role"] == "level":
                    lv.setdefault((r["sym"], r["sig_ms"]), int(r["from_ms"]))
            for r in csv.DictReader(open(f"{root}/hist/{w}/{cell}/short-trades.csv")):
                k = (r["sym"], base + int(r["entry_ms"]))
                f = lv.get((r["sym"], r["sig_ms"]))
                v = (int(r["sig_ms"]) // 60000 * 60000 - f) / 3.6e6 if f is not None else float("nan")
                assert k not in act or act[k] == v or (act[k] != act[k] and v != v), (k, act[k], v)
                act[k] = v
    return ft, ctx, act


def stat(rows):
    s = C.stats(rows, M.START, M.END)
    g, g0, g1 = M.gap(rows)
    wins = [r["pnl"] for r in rows if r["pnl"] > 0]
    loss = [r["pnl"] for r in rows if r["pnl"] <= 0 and r["kind"] != "stop"]
    stops = [r["pnl"] for r in rows if r["kind"] == "stop"]
    a1 = sum(r["pnl"] for r in rows if r["h2"] == "A1")
    a2 = sum(r["pnl"] for r in rows if r["h2"] == "A2")
    d1 = C.stats([r for r in rows if r["h2"] == "A1"], M.START, H1_END)["dd"]
    d2 = C.stats([r for r in rows if r["h2"] == "A2"], "2025-07-01", M.END)["dd"]
    return dict(n=len(rows), tot=s["tot"], sharpe=s["sharpe"], dd=s["dd"], gap=g, g0=g0, g1=g1, nw=len(wins), sw=sum(wins), nl=len(loss), sl=sum(loss), ns=len(stops), ss=sum(stops), a1=a1, a2=a2,
                dd1=d1, dd2=d2)


M.load, M.stat = load, stat


def rows_md(path):
    """(base label, lever) -> dict(n, tot, sharpe, dd, d) from a TK-903 / TK-905 matrix table (P5 rows keyed as P5)."""
    out = {}
    num = lambda s: float(s.split()[0].replace("+", ""))  # noqa: E731
    for ln in open(path, encoding="utf-8"):
        c = [x.strip() for x in ln.strip().strip("|").split("|")]
        if len(c) < 14 or not re.match(r"K\d", c[0]):
            continue
        lev = P5 if c[1].startswith("P5") else c[1]
        out[(c[0].split()[0], lev)] = dict(n=int(c[2]), tot=num(c[3]), sharpe=float(c[4]), dd=num(c[5]), d=None if c[12].startswith("–") else num(c[12]))
    return out


def ref2026(path, p5path):
    out = {k: v for k, v in rows_md(path).items() if k[1] != P5}
    out.update({k: v for k, v in rows_md(p5path).items() if k[1] == P5})
    return out


def union(root, out):
    u = {}
    for cell in BASE_CELLS + [c + "w" for c in BASE_CELLS]:
        rows = load(root, cell)
        for r in rows:
            k = (r["sym"], r["ent"])
            u[k] = [r["sym"], r["key"][2] + ms(dict((w, t0) for w, t0, *_ in WIN)[r["w"]]), r["ent"], max(r["ext"], u.get(k, [0, 0, 0, 0])[3])]
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_ms", "entry_ms", "exit_ms"])
        for v in sorted(u.values(), key=lambda x: x[1]):
            w.writerow(v)
    print(f"union {len(u)} trades -> {out}")


def verdict(b, nm, s, s0, ref, nbase):
    """PS-1178 read rule; s = 2025 stat of the row, s0 = 2025 stat of the base none, ref = the 2026 row."""
    if nbase < 100:
        return "не читается (мало сделок)"
    if ref is None:
        return "нет строки 2026"
    bad = []
    if nm != "none" and not s["tot"] - s0["tot"] > 0:
        bad.append("ΔΣ ≤ 0")
    if not s["tot"] > 0:
        bad.append("Σ ≤ 0")
    if not s["sharpe"] >= 0.5 * ref["sharpe"]:
        bad.append(f"Sharpe < {0.5 * ref['sharpe']:.2f}")
    if not s["dd"] <= 1.5 * ref["dd"] + 1e-9:
        bad.append(f"dd > {1.5 * ref['dd']:.1f}")
    return "подтверждено" if not bad else "не подтверждено (" + ", ".join(bad) + ")"


def monthly(rows):
    v = {f"2025-{m:02d}": 0.0 for m in range(1, 13)}
    for r in rows:
        v[r["day"][:7]] += r["pnl"]
    return v


def pngs(Mx, outdir):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.dates as mdates
    import matplotlib.pyplot as plt
    days = [dt.date(2025, 1, 1) + dt.timedelta(days=i) for i in range(len(C.daily([], M.START, M.END)))]
    cols = ["#1f77b4", "#ff7f0e", "#2ca02c", "#d62728", "#9467bd", "#8c564b", "#e377c2", "#7f7f7f", "#bcbd22", "#17becf", "#003f5c", "#f4a6a6"]
    files = []
    for b, cell, desc in M.BASES:
        if b not in Mx:
            continue
        fig, ax = plt.subplots(figsize=(13, 7.5), dpi=110)
        for i, (nm, rows) in enumerate(Mx[b]):
            if rows is None:
                continue
            e = M.equity(rows)
            ax.plot(days, e, color="black" if nm == "none" else cols[i % len(cols)], lw=2.6 if nm == "none" else 1.3,
                    label=f"{nm}: {e[-1]:+.0f} %  (simple {sum(r['pnl'] for r in rows) / 5:+.0f} %)")
        ax.plot(days, M.equity(Mx[b][0][1], False), color="black", lw=1.2, ls="--", label="none, without reinvestment")
        ax.set_title(f"{b} ({desc}) — levers on 2025 (confirmation half, keys frozen on 2026), 100 % reinvest by day, 500 $ margin, lev 5 (TK-904)")
        ax.set_ylabel("account, % of the starting 500 $ margin")
        sec = ax.secondary_yaxis("right", functions=(lambda p: 500 * (1 + p / 100), lambda u: (u / 500 - 1) * 100))
        sec.set_ylabel("account, $")
        ax.xaxis.set_major_formatter(mdates.DateFormatter("%d.%m"))
        ax.grid(alpha=0.3)
        ax.legend(loc="upper left", fontsize=8.5)
        fig.tight_layout()
        fn = f"{outdir}/tk904-{b}.png"
        fig.savefig(fn)
        plt.close(fig)
        files.append(fn)
    return files


def table(root, oip, premp, outdir, refp, refp5, pngdir):
    os.makedirs(outdir, exist_ok=True)
    ft, ctx, act = tables(root)
    oi = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(oip))}
    miss = {k: set() for k in ("ctx", "ftab", "oi", "act_h", "w30 entries ≠ base")}
    Mx, P1 = M.levers(root, ft, ctx, act, oi, miss)
    prem = {(r["sym"], int(r["sig_ms"])): (float(r["p60"]) if r["p60"] not in ("", "nan") else float("nan")) for r in csv.DictReader(open(premp))}
    p5cnt = {}
    for b in Mx:
        p5cnt[b] = {"up": 0, "dn": 0, "one": 0, "nan": 0}
        Mx[b].append((P5, p5(Mx[b][0][1], prem, b, p5cnt[b])))
    R = ref2026(refp, refp5)
    o = [f"## 2025 (TK-904, prereg PS-1178): {root}\n", M.HEAD.replace("A1 Σ $ | A2 Σ $", "H1 Σ $ | H2 Σ $")]
    for b, _, desc in M.BASES:
        ref = Mx[b][0][1]
        for nm, rows in Mx[b]:
            o.append(M.line(f"{b} ({desc})", nm, rows, ref))
    o.append("\nThe rule column of the table above is the 2026 PS-1175 rule applied to 2025 halves (reference only); the 2025 verdict is the PS-1178 column below.\n")
    o.append("### 2025 vs 2026 (PS-1178 read rule)\n")
    o.append("| base | lever | trades 2025 / 2026 | Σ $ 2025 / 2026 | ΔΣ vs base 2025 / 2026 | Sharpe 2025 / 2026 | dd $ 2025 / 2026 | longest gap d 2025 | verdict 2025 |\n|---|---|---|---|---|---|---|---|---|")
    for b, _, _ in M.BASES:
        s0 = stat(Mx[b][0][1])
        for nm, rows in Mx[b]:
            if rows is None:
                o.append(f"| {b} | {nm} | – | not run | | | | | |")
                continue
            s, ref = stat(rows), R.get((b, nm))
            d = "–" if nm == "none" else f"{s['tot'] - s0['tot']:+.1f} / {ref['d']:+.1f}" if ref and ref["d"] is not None else f"{s['tot'] - s0['tot']:+.1f} / –"
            r26 = ref or dict(n=0, tot=float("nan"), sharpe=float("nan"), dd=float("nan"))
            o.append(f"| {b} | {nm} | {s['n']} / {r26['n']} | {s['tot']:+.1f} / {r26['tot']:+.1f} | {d} | {s['sharpe']:.2f} / {r26['sharpe']:.2f} | {s['dd']:.1f} / {r26['dd']:.1f} | "
                     f"{s['gap']:.0f} ({s['g0']}–{s['g1']}) | {verdict(b, nm, s, s0, ref, s0['n'])} |")
    o.append("\n### Monthly Σ $ 2025\n")
    o.append("| base | lever | " + " | ".join(f"{m:02d}" for m in range(1, 13)) + " |\n|---|---|" + "---|" * 12)
    for b, _, _ in M.BASES:
        for nm, rows in Mx[b]:
            if rows is not None:
                o.append(f"| {b} | {nm} | " + " | ".join(f"{v:+.0f}" for v in monthly(rows).values()) + " |")
    o.append("\n### Bases: trades per month, p = 1 (п. 44), funding\n")
    o.append("| base | trades by month 01…12 | p = 1 trades · Σ $ · Sharpe · dd $ · gap d | funding Σ $ (2025 settles funding) |\n|---|---|---|---|")
    for b, _, _ in M.BASES:
        rows = Mx[b][0][1]
        cnt = {f"2025-{m:02d}": 0 for m in range(1, 13)}
        for r in rows:
            cnt[r["day"][:7]] += 1
        p = stat(P1[b]) if P1.get(b) else None
        ps = f"{p['n']} · {p['tot']:+.1f} · {p['sharpe']:.2f} · {p['dd']:.1f} · {p['gap']:.0f}" if p else "–"
        o.append(f"| {b} | {' '.join(str(v) for v in cnt.values())} | {ps} | {sum(r['fund'] for r in rows):+.2f} |")
    o.append("\nFlags undefined (lever sign does not fire): " + ", ".join(f"{k} {len(v)}" for k, v in miss.items()) + " trade keys (over all bases).")
    o.append("P5 sizes 2025 (×1,5 / ×0,5 / ×1 defined / p60 undefined): " + ", ".join(f"{b} {c['up']} / {c['dn']} / {c['one']} / {c['nan']}" for b, c in p5cnt.items())
             + "; budget factor frozen (2026 A1): " + ", ".join(f"{b} {v:.4f}" for b, v in P5_FAC.items()) + ".")
    o.append("Score neutral factor c frozen from 2026 A1 (TK-903): " + ", ".join(f"{b} {v:.4f}" for b, v in M.CN.items()) + ".\n")
    open(f"{outdir}/matrix-2025.md", "w").write("\n".join(o) + "\n")
    print("\n".join(o))
    with open(f"{outdir}/equity-2025.csv", "w", newline="") as f:
        w = csv.writer(f)
        hdr, colsv = ["day"], []
        for b in Mx:
            for nm, rows in Mx[b]:
                if rows is not None:
                    hdr.append(f"{b} | {nm}")
                    colsv.append(M.equity(rows))
        w.writerow(hdr)
        for i in range(len(colsv[0])):
            w.writerow([(dt.date(2025, 1, 1) + dt.timedelta(days=i)).isoformat()] + [f"{c[i]:.4f}" for c in colsv])
    print("png:", " ".join(pngs(Mx, pngdir)))


if __name__ == "__main__":
    if ARGV[1] == "union":
        union(ARGV[2], ARGV[3])
    elif ARGV[1] == "table":
        table(*ARGV[2:9])
    else:
        sys.exit(__doc__)
