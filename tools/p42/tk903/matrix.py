#!/usr/bin/env python3
"""TK-903: the lever matrix (owner 06.12, В-259) — bases K0 / K0N / K5 / K5N × levers, one table + one yearly equity png per base.

  python3 matrix.py <out dir> <name>=<gate root>:<tables dir>:<oi.csv> [<name>=…]      (srv, venv python with numpy + matplotlib)
    gate root  = hist/<w>/<cell>, fwd/<cell> for the cells of cells-a.txt (c0 c0w c0l c0p cn … c5np; a missing cell → that lever is «–»)
    tables dir = ftab_<w>.csv / ctx_<w>.csv overriding the TK-878 / TK-881 candidate tables for those windows (empty string = none)
    oi.csv     = tk894_oi.py output over the union of the base trades (d24h, lvl7 at the signal)
  The first <name> gets the png files and the equity csv; every name gets its table.

Levers (A lever changes only the size of a trade the base takes, В-259; O3 skip is the exception and is shown apart):
  engine cells — w2 30 (<b>w), l2s 2,0 % (<b>l), p = 1 reference (<b>p);
  static on the base list (p = 3 never binds, `fu` closes the level, TK-878 / TK-879) — S1 ×1,5 (TK-881 ctx s1), R30 ×1,5 (own list: a trade of the coin in the 30 d before, TK-882),
  L3 = w2 30 cell × 1,5 when S1 or R30 (TK-893), O3 skip (d24h < 0 & lvl7 < 0 dropped) / O3 ×1,5 (d24h ≥ 0) / O3 both (TK-894),
  score (TK-896, signs S1 R30 OIup OIdn quiet old; size ×1,5 at ≥ +1, ×1 at 0, ×0,75 at −1, ×0,5 at ≤ −2): raw, neutral (× 1 / mean size over A1 of that base), raw on the w2 30 cell.
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; A1 = entry 01.01–30.06, A2 = 01.07–04.12 (forward included); equity: daily compounding 100 % (account × (1 + day P&L / 500)).
"""
import csv
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk863"))
ARGV = sys.argv[:]
sys.argv = [ARGV[0], "/nonexistent"]
import cells_report as C  # noqa: E402

sys.argv = ARGV
T = C.T
DAY = T.DAY
START, END = "2026-01-01", "2026-12-04"
WINS = [w for w, *_ in T.WIN] + ["fwd"]
BASES = [("K0", "c0", "none"), ("K0N", "cn", "night"), ("K5", "c5", "overheated"), ("K5N", "c5n", "night + overheated")]
SEL = ("S1", "R30", "OIup", "OIdn", "quiet", "old")
CN = {}  # frozen score-neutral factors (TK-904: the 2026 A1 values on 2025); empty = computed from this run's A1
SIGN = {"S1": 1, "R30": 1, "OIup": 1, "OIdn": -1, "quiet": -1, "old": -1}


def num(x):
    try:
        return float(x) if x not in ("", None) else float("nan")
    except ValueError:
        return float("nan")


def tables(tdir):
    ft, ctx = {}, {}
    for w in WINS:
        fp = f"{tdir}/ftab_{w}.csv" if tdir and os.path.exists(f"{tdir}/ftab_{w}.csv") else f"/data/tk878/batch/ftab_{w}.csv"
        cp = f"{tdir}/ctx_{w}.csv" if tdir and os.path.exists(f"{tdir}/ctx_{w}.csv") else f"/data/tk881/ctx/ctx_{w}.csv"
        for r in csv.DictReader(open(fp)):
            ft[(w, r["sym"], int(r["sig_ms"]))] = r
        for r in csv.DictReader(open(cp)):
            ctx[(w, r["sym"], int(r["sig_ms"]))] = r
    feat = {(r["sym"], int(r["entry_ms"])): r["i"] for r in csv.DictReader(open("/data/tk886/in/features.csv"))}
    age = {r["i"]: num(r["act_h"]) for r in csv.DictReader(open("/data/tk886/in/age.csv"))}
    act = {k: age.get(i, float("nan")) for k, i in feat.items()}
    return ft, ctx, act


def load(root, cell):
    C.ROOT = root
    if not all(os.path.exists(f"{root}/{d}/{cell}/short-trades.csv") for d in ["fwd"] + [f"hist/{w}" for w, *_ in T.WIN]):
        return None
    main = C.load_cell(cell)
    warm = C.ld(f"{root}/hist/m01/{cell}", "m01", "2025-12-12", "2025-12-12", "2025-12-31")
    last = {}
    for r in sorted(warm + main, key=lambda r: r["ent"]):
        p = last.get(r["sym"])
        r["rep"] = p is not None and (r["ent"] - p) / DAY <= 30
        last[r["sym"]] = r["ent"]
    for r in main:
        r["h2"] = "A1" if r["day"] <= "2026-06-30" else "A2"
    return main


def flag(rows, ft, ctx, act, oi, miss):
    for r in rows:
        k = r["key"]
        c, f, o = ctx.get(k), ft.get(k), oi.get((r["sym"], r["ent"]))
        for nm, have in (("ctx", c), ("ftab", f), ("oi", o)):
            if have is None:
                miss[nm].add(k)
        r["s1"] = bool(c) and c.get("s1", "") == "1"
        r["natr30"] = num(f.get("natr30")) if f else float("nan")
        r["act_h"] = act.get((r["sym"], r["ent"]), float("nan"))
        if r["act_h"] != r["act_h"]:
            miss["act_h"].add(k)
        d24, l7 = (num(o["d24h"]), num(o["lvl7"])) if o else (float("nan"), float("nan"))
        r["d24h"], r["lvl7"] = d24, l7
        fl = {"S1": r["s1"], "R30": r["rep"], "OIup": d24 >= 0, "OIdn": d24 < 0 and l7 < 0, "quiet": r["natr30"] <= 3, "old": r["act_h"] > 2.0}
        r["score"] = sum(SIGN[n] * bool(fl[n]) for n in SEL)
        r["size"] = 1.5 if r["score"] >= 1 else 1.0 if r["score"] == 0 else 0.75 if r["score"] == -1 else 0.5
        r["oiup"], r["oidn"] = fl["OIup"], fl["OIdn"]
    return rows


def sized(rows, fac, skip=None):
    return [dict(r, pnl=r["pnl"] * fac(r), fac=fac(r)) for r in rows if not (skip and skip(r))]


def levers(root, ft, ctx, act, oi, miss):
    """{base: [(lever, rows | None)]} + {base: p=1 rows}."""
    out, p1 = {}, {}
    for b, cell, _ in BASES:
        base = load(root, cell)
        if base is None:
            continue
        flag(base, ft, ctx, act, oi, miss)
        w30, l2s = load(root, cell + "w"), load(root, cell + "l")
        p1[b] = load(root, cell + "p")
        if w30 is not None:
            fb = {r["key"]: r for r in base}
            odd = {r["key"] for r in w30} ^ set(fb)
            if odd:
                miss["w30 entries ≠ base"] |= odd
            for r in w30:
                for n in ("s1", "rep", "score", "size", "oiup", "oidn"):
                    r[n] = fb[r["key"]][n] if r["key"] in fb else {"s1": False, "rep": False, "score": 0, "size": 1.0, "oiup": False, "oidn": False}[n]
        c_n = CN[b] if b in CN else 1.0 / np.mean([r["size"] for r in base if r["h2"] == "A1"])
        L = [("none", base),
             ("S1 ×1,5", sized(base, lambda r: 1.5 if r["s1"] else 1.0)),
             ("w2 30", w30),
             ("R30 ×1,5", sized(base, lambda r: 1.5 if r["rep"] else 1.0)),
             ("L3 = w2 30 + S1 / R30 ×1,5", sized(w30, lambda r: 1.5 if (r["s1"] or r["rep"]) else 1.0) if w30 else None),
             ("O3 skip part (OI down)", sized(base, lambda r: 1.0, skip=lambda r: r["oidn"])),
             ("O3 ×1,5 part (OI up)", sized(base, lambda r: 1.5 if r["oiup"] else 1.0)),
             ("O3 both", sized(base, lambda r: 1.5 if r["oiup"] else 1.0, skip=lambda r: r["oidn"])),
             ("score neutral", sized(base, lambda r: r["size"] * c_n)),
             ("score raw", sized(base, lambda r: r["size"])),
             ("score raw + w2 30", sized(w30, lambda r: r["size"]) if w30 else None),
             ("l2s 2,0 %", l2s)]
        out[b] = L
    return out, p1


def gap(rows):
    rs = sorted(rows, key=lambda r: r["ext"])
    cum = peak = 0.0
    last = T.ms(START)
    best = (0, last, last)
    for r in rs:
        cum += r["pnl"]
        if cum > peak:
            if r["ext"] - last > best[0]:
                best = (r["ext"] - last, last, r["ext"])
            peak, last = cum, r["ext"]
    e = T.ms(END) + DAY
    if e - last > best[0]:
        best = (e - last, last, e)
    f = lambda t: T.day_of(t)[8:10] + "." + T.day_of(t)[5:7]  # noqa: E731
    return best[0] / DAY, f(best[1]), f(min(best[2], e - 1))


def stat(rows):
    s = C.stats(rows, START, END)
    g, g0, g1 = gap(rows)
    wins = [r["pnl"] for r in rows if r["pnl"] > 0]
    loss = [r["pnl"] for r in rows if r["pnl"] <= 0 and r["kind"] != "stop"]
    stops = [r["pnl"] for r in rows if r["kind"] == "stop"]
    a1 = sum(r["pnl"] for r in rows if r["h2"] == "A1")
    a2 = sum(r["pnl"] for r in rows if r["h2"] == "A2")
    d1 = C.stats([r for r in rows if r["h2"] == "A1"], START, "2026-06-30")["dd"]
    d2 = C.stats([r for r in rows if r["h2"] == "A2"], "2026-07-01", END)["dd"]
    return dict(n=len(rows), tot=s["tot"], sharpe=s["sharpe"], dd=s["dd"], gap=g, g0=g0, g1=g1, nw=len(wins), sw=sum(wins), nl=len(loss), sl=sum(loss), ns=len(stops), ss=sum(stops), a1=a1, a2=a2,
                dd1=d1, dd2=d2)


HEAD = ("| base | lever | trades | Σ $ (% of 500 $) | Sharpe | dd $ (%) | longest gap d (dates) | wins n · Σ $ · avg | non-stop losses n · Σ $ · avg | stops n · Σ $ · avg | A1 Σ $ | A2 Σ $ | ΔΣ vs base none (A1 / A2) | dd A1 / A2 $ | rule |\n"
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")


def line(b, nm, rows, ref):
    if rows is None:
        return f"| {b} | {nm} | – | not run | | | | | | | | | | | |"
    s, r0 = stat(rows), stat(ref)
    avg = lambda n, x: f"{x / n:+.2f}" if n else "–"  # noqa: E731
    d = "–" if rows is ref else f"{s['tot'] - r0['tot']:+.1f} ({s['a1'] - r0['a1']:+.1f} / {s['a2'] - r0['a2']:+.1f})"
    ok = "–" if rows is ref else ("yes" if s["a1"] > r0["a1"] and s["a2"] > r0["a2"] and s["dd1"] <= 1.2 * r0["dd1"] + 1e-9 and s["dd2"] <= 1.2 * r0["dd2"] + 1e-9 else "no")
    return (f"| {b} | {nm} | {s['n']} | {s['tot']:+.1f} ({s['tot'] / 5:+.1f} %) | {s['sharpe']:.2f} | {s['dd']:.1f} ({s['dd'] / 5:.1f} %) | {s['gap']:.0f} ({s['g0']}–{s['g1']}) | "
            f"{s['nw']} · {s['sw']:+.1f} · {avg(s['nw'], s['sw'])} | {s['nl']} · {s['sl']:+.1f} · {avg(s['nl'], s['sl'])} | {s['ns']} · {s['ss']:+.1f} · {avg(s['ns'], s['ss'])} | {s['a1']:+.1f} | {s['a2']:+.1f} | {d} | {s['dd1']:.1f} / {s['dd2']:.1f} | {ok} |")


def equity(rows, compound=True):
    v = C.daily(rows, START, END)
    if not compound:
        return np.cumsum(v) / 500 * 100
    acc, out = 500.0, []
    for x in v:
        acc *= 1 + x / 500
        out.append(acc)
    return (np.array(out) / 500 - 1) * 100


def pngs(M, outdir, tag):
    import datetime as dt

    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.dates as mdates
    import matplotlib.pyplot as plt
    days = [dt.date(2026, 1, 1) + dt.timedelta(days=i) for i in range(len(C.daily([], START, END)))]
    cols = ["#1f77b4", "#ff7f0e", "#2ca02c", "#d62728", "#9467bd", "#8c564b", "#e377c2", "#7f7f7f", "#bcbd22", "#17becf", "#003f5c", "#f4a6a6"]
    files = []
    for b, cell, desc in BASES:
        if b not in M:
            continue
        fig, ax = plt.subplots(figsize=(13, 7.5), dpi=110)
        for i, (nm, rows) in enumerate(M[b]):
            if rows is None:
                continue
            e = equity(rows)
            lw = 2.6 if nm == "none" else 1.3
            ax.plot(days, e, color="black" if nm == "none" else cols[i % len(cols)], lw=lw, label=f"{nm}: {e[-1]:+.0f} %  (simple {sum(r['pnl'] for r in rows) / 5:+.0f} %)")
        ax.plot(days, equity(M[b][0][1], False), color="black", lw=1.2, ls="--", label="none, without reinvestment")
        ax.set_title(f"{b} ({desc}) — levers, 01.01–04.12.2026, 100 % reinvest by day, 500 $ margin, lev 5 (fixed data, TK-903)")
        ax.set_ylabel("account, % of the starting 500 $ margin")
        sec = ax.secondary_yaxis("right", functions=(lambda p: 500 * (1 + p / 100), lambda u: (u / 500 - 1) * 100))
        sec.set_ylabel("account, $")
        ax.xaxis.set_major_formatter(mdates.DateFormatter("%d.%m"))
        ax.grid(alpha=0.3)
        ax.legend(loc="upper left", fontsize=8.5)
        fig.tight_layout()
        fn = f"{outdir}/tk903-{b}{tag}.png"
        fig.savefig(fn)
        plt.close(fig)
        files.append(fn)
    return files


def main():
    outdir = ARGV[1]
    os.makedirs(outdir, exist_ok=True)
    first = True
    for spec in ARGV[2:]:
        name, rest = spec.split("=", 1)
        root, tdir, oip = rest.split(":")
        ft, ctx, act = tables(tdir)
        oi = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(oip))}
        miss = {k: set() for k in ("ctx", "ftab", "oi", "act_h", "w30 entries ≠ base")}
        M, P1 = levers(root, ft, ctx, act, oi, miss)
        o = [f"## {name}: {root}\n", HEAD]
        for b, _, desc in BASES:
            if b not in M:
                continue
            ref = M[b][0][1]
            for nm, rows in M[b]:
                o.append(line(f"{b} ({desc})", nm, rows, ref))
        o.append("\nOne position at a time (п. 44, p = 1, base none):\n")
        o.append("| base | trades | Σ $ | Sharpe | dd $ | longest gap d |\n|---|---|---|---|---|---|")
        for b, _, _ in BASES:
            if P1.get(b):
                s = stat(P1[b])
                o.append(f"| {b} | {s['n']} | {s['tot']:+.1f} | {s['sharpe']:.2f} | {s['dd']:.1f} | {s['gap']:.0f} |")
        o.append("\nFlags undefined (lever sign does not fire): " + ", ".join(f"{k} {len(v)}" for k, v in miss.items()) + " trade keys (over all bases).")
        sc = {b: 1.0 / np.mean([r["size"] for r in M[b][0][1] if r["h2"] == "A1"]) for b in M}
        o.append("Score neutral factor c (1 / mean size over A1): " + ", ".join(f"{b} {v:.4f}" for b, v in sc.items()) + ".\n")
        open(f"{outdir}/matrix-{name}.md", "w").write("\n".join(o) + "\n")
        print("\n".join(o))
        if first:
            files = pngs(M, outdir, "")
            with open(f"{outdir}/equity-{name}.csv", "w", newline="") as f:
                w = csv.writer(f)
                hdr, colsv = ["day"], []
                for b in M:
                    for nm, rows in M[b]:
                        if rows is not None:
                            hdr.append(f"{b} | {nm}")
                            colsv.append(equity(rows))
                w.writerow(hdr)
                for i in range(len(colsv[0])):
                    w.writerow([i] + [f"{c[i]:.4f}" for c in colsv])
            print("png:", " ".join(files))
            first = False


if __name__ == "__main__":
    main()
