#!/usr/bin/env python3
"""TK-1125 turbo-critic count: the tables of critic_breathing.py (glue: percentiles and shares of the stored rows).
    python3 critic_breathing_tables.py <dir with lots.tsv positions.tsv grid.tsv> > tables.md
"""
import collections
import csv
import sys

import numpy as np

NS = (0.5, 1, 2, 5, 10, 30, 60, 120, 300)
XS = ("0.1", "0.2", "0.3", "0.5", "0.75", "1.0", "1.5", "2.0", "3.0", "5.0", "7.5", "10.0", "15.0", "20.0", "30.0")


def rd(p):
    with open(p, newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def pc(v, qs):
    return [float(np.percentile(v, q)) if len(v) else float("nan") for q in qs]


def fm(v, d=1):
    return "  ".join(f"{x:.{d}f}" for x in v)


def rclass(r):
    return ("1", "2", "3+")[min(int(r["rung"]), 2)]


def main(d):
    lots, poss, grid = rd(f"{d}/lots.tsv"), rd(f"{d}/positions.tsv"), rd(f"{d}/grid.tsv")
    for r in lots:
        r["dt"], r["dep"], r["net"] = float(r["dt_ext_s"]), float(r["depth_pct"]), float(r["net_usd"])
        r["wl"] = "win" if r["net"] > 0 else "loss"
        r["side"] = "long" if r["sd"] == "1" else "short"
    books = sorted({r["book"] for r in lots})
    print("# TK-1125 impulse breathing: tables of the critic count (lots pooled over the 4 phases unless said)\n")
    print(open(f"{d}/check.txt").read())

    print("\n## T1. Per lot: time from the fill to the adverse extreme (s) and its depth (% of entry), up to the book's own exit")
    print("| book | rung | side | OFF | n | dt med / p75 / p90 / p95 s | depth med / p90 / p95 % | hold med s |\n|---|---|---|---|---|---|---|---|")
    for b in books:
        for rc in ("all", "1", "2", "3+"):
            for sd in ("all", "long", "short"):
                for wl in ("all", "win", "loss"):
                    if rc == "all" and sd != "all" and wl != "all":
                        continue
                    s = [r for r in lots if r["book"] == b and rc in ("all", rclass(r)) and sd in ("all", r["side"]) and wl in ("all", r["wl"])]
                    if not s:
                        continue
                    print(f"| {b} | {rc} | {sd} | {wl} | {len(s)} | {fm(pc([r['dt'] for r in s], (50, 75, 90, 95)))} | {fm(pc([r['dep'] for r in s], (50, 90, 95)), 2)} | {pc([float(r['hold_s']) for r in s], (50,))[0]:.0f} |")

    print("\n## T1b. Phase 0 alone (one book, no pooling): the same line for all lots")
    for b in books:
        s = [r for r in lots if r["book"] == b and r["phase"] == "0"]
        print(f"- {b} p0: n {len(s)}, dt {fm(pc([r['dt'] for r in s], (50, 75, 90, 95)))} s, depth {fm(pc([r['dep'] for r in s], (50, 90, 95)), 2)} %")

    print("\n## T2. Sweeps: rungs filled at one ms share one extreme; the lots of the position's LAST fill event; the position from its last fill")
    print("| book | lots | lots in a sweep of 2+ rungs (same ms) | lots NOT of the last fill event | positions | positions with 1 fill event | fill events per position mean | lots per position mean |\n|---|---|---|---|---|---|---|---|")
    for b in books:
        s = [r for r in lots if r["book"] == b]
        p = [r for r in poss if r["book"] == b]
        print(f"| {b} | {len(s)} | {100 * np.mean([int(r['sweep_n']) > 1 for r in s]):.1f} % | {100 * np.mean([r['last_sweep'] == '0' for r in s]):.1f} % | {len(p)} | {100 * np.mean([r['n_sweeps'] == '1' for r in p]):.1f} % |"
              f" {np.mean([int(r['n_sweeps']) for r in p]):.2f} | {np.mean([int(r['n_lots']) for r in p]):.2f} |")
    print("\n| book | unit | OFF | n | dt med / p75 / p90 / p95 s | depth beyond the reference med / p90 / p95 % |\n|---|---|---|---|---|---|")
    for b in books:
        for wl in ("all", "win", "loss"):
            s = [r for r in lots if r["book"] == b and r["last_sweep"] == "1" and wl in ("all", r["wl"])]
            print(f"| {b} | lots of the last fill event (ref = own fill) | {wl} | {len(s)} | {fm(pc([r['dt'] for r in s], (50, 75, 90, 95)))} | {fm(pc([r['dep'] for r in s], (50, 90, 95)), 2)} |")
            s = [r for r in lots if r["book"] == b and r["last_sweep"] == "0" and wl in ("all", r["wl"])]
            print(f"| {b} | lots of an EARLIER fill event (a deeper rung filled later) | {wl} | {len(s)} | {fm(pc([r['dt'] for r in s], (50, 75, 90, 95)))} | {fm(pc([r['dep'] for r in s], (50, 90, 95)), 2)} |")
            p = [r for r in poss if r["book"] == b and wl in ("all", "win" if float(r["net_usd"]) > 0 else "loss")]
            print(f"| {b} | position, from its last fill (ref = that fill's deepest rung) | {wl} | {len(p)} | {fm(pc([float(r['dt_ext_from_last_s']) for r in p], (50, 75, 90, 95)))} |"
                  f" {fm(pc([float(r['over_last_pct']) for r in p], (50, 90, 95)), 2)} |")

    print("\n## T3. The curve a grace window cuts: share of units whose adverse extreme comes LATER than N s after the fill (%)")
    print("| book | unit | n | " + " | ".join(f">{n}s" for n in NS) + " |\n|---|---|---|" + "---|" * len(NS))
    for b in books:
        s = [r for r in lots if r["book"] == b]
        rows = [("lots, extreme up to the exit", [r["dt"] for r in s]),
                ("lots that go adverse at all (depth > 0)", [r["dt"] for r in s if r["dep"] > 0]),
                ("lots, OFF-profitable lots", [r["dt"] for r in s if r["wl"] == "win"]),
                ("lots, OFF losers", [r["dt"] for r in s if r["wl"] == "loss"]),
                ("lots of the last fill event", [r["dt"] for r in s if r["last_sweep"] == "1"]),
                ("positions, from the last fill", [float(r["dt_ext_from_last_s"]) for r in poss if r["book"] == b]),
                ("lots: end of the adverse run, no new extreme for 5 s", [float(r["tq5"]) for r in s]),
                ("lots: end of the adverse run, no new extreme for 30 s", [float(r["tq30"]) for r in s]),
                ("lots: end of the adverse run, no new extreme for 60 s", [float(r["tq60"]) for r in s])]
        for name, v in rows:
            v = np.array(v)
            print(f"| {b} | {name} | {len(v)} | " + " | ".join(f"{100 * np.mean(v > n):.1f}" for n in NS) + " |")
    print("\nDepth at the end of the first adverse run (no new extreme for q s), % of entry, and its share of the lot's whole adverse depth:")
    for b in books:
        s = [r for r in lots if r["book"] == b and r["dep"] > 0]
        for q in ("5", "30", "60"):
            dq = np.array([float(r["dq" + q]) for r in s])
            dd = np.array([r["dep"] for r in s])
            print(f"- {b} q={q}s: run length med / p75 / p90 / p95 {fm(pc([float(r['tq' + q]) for r in s], (50, 75, 90, 95)))} s; run depth med / p90 / p95 {fm(pc(dq, (50, 90, 95)), 2)} %;"
                  f" the run holds the whole depth in {100 * np.mean(dq >= dd - 1e-9):.1f} % of lots; mean share of the depth {100 * np.mean(dq / dd):.1f} %")
    print("\nFirst underwater excursion (from the first adverse print to the first print back at the fill price):")
    for b in books:
        s = [r for r in lots if r["book"] == b]
        tb = np.array([float(r["t_back"]) for r in s])
        ok = tb >= 0
        print(f"- {b}: never adverse {100 * np.mean(tb == -1):.1f} %, never back before the exit {100 * np.mean(tb == -2):.1f} %, back: {100 * np.mean(ok):.1f} % with time med / p75 / p90 / p95 {fm(pc(tb[ok], (50, 75, 90, 95)))} s,"
              f" depth of that excursion med / p90 / p95 {fm(pc([float(r['d_back']) for r, o in zip(s, ok) if o], (50, 90, 95)), 2)} %")

    print("\n## T4. Time to FIRST reach X % against the fill (lots that reach it), and who they are in OFF")
    print("| book | X % | lots reaching X | % of lots | t med / p75 / p90 s | within 1 s | within 5 s | within 60 s | OFF-profitable lots among them | their OFF net $ per phase | their mean OFF net % of the lot |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for b in books:
        s = [r for r in lots if r["book"] == b]
        for x in XS:
            h = [r for r in s if r["th" + x] != ""]
            if not h:
                continue
            t = np.array([float(r["th" + x]) for r in h])
            print(f"| {b} | {x} | {len(h)} | {100 * len(h) / len(s):.1f} | {fm(pc(t, (50, 75, 90)))} | {100 * np.mean(t <= 1):.1f} % | {100 * np.mean(t <= 5):.1f} % | {100 * np.mean(t <= 60):.1f} % |"
                  f" {100 * np.mean([r['wl'] == 'win' for r in h]):.1f} % | {sum(r['net'] for r in h) / 4:.0f} | {np.mean([float(r['net_bps']) for r in h]) / 100:.2f} |")

    print("\n## T5. Dominance: is the late / deep extreme a few coins or one month")
    for b in books:
        s = [r for r in lots if r["book"] == b]
        d90 = np.percentile([r["dep"] for r in s], 90)
        for name, sel in (("extreme later than 60 s", [r for r in s if r["dt"] > 60]), (f"depth above the p90 ({d90:.2f} %)", [r for r in s if r["dep"] > d90])):
            c = collections.Counter(r["coin"] for r in sel).most_common(5)
            m = collections.Counter(r["job"] for r in sel)
            ma = collections.Counter(r["job"] for r in s)
            print(f"- {b}, {name}: {len(sel)} lots of {len(s)}, {len({r['coin'] for r in sel})} coins of {len({r['coin'] for r in s})}; top 5 coins {', '.join(f'{k} {100 * v / len(sel):.1f} %' for k, v in c)};"
                  f" months {', '.join(f'{k} {100 * m[k] / len(sel):.1f} % (all lots {100 * ma[k] / len(s):.1f} %)' for k in sorted(ma))}")
        for j in sorted({r["job"] for r in s}):
            q = [r for r in s if r["job"] == j]
            print(f"  - {b} {j}: n {len(q)}, dt {fm(pc([r['dt'] for r in q], (50, 75, 90, 95)))} s, depth {fm(pc([r['dep'] for r in q], (50, 90, 95)), 2)} %")
        cs = collections.defaultdict(list)
        for r in s:
            cs[r["coin"]].append(r["dt"])
        med = [np.median(v) for v in cs.values() if len(v) >= 40]
        print(f"  - {b} per coin (coins with 40+ lots, {len(med)}): the coin's median dt, min / p25 / med / p75 / max over coins {fm(pc(med, (0, 25, 50, 75, 100)))} s")

    print("\n## T6. «Импульсные»: lots by the speed of the move INTO the fill (price change over the 5 s before the fill, toward the level, % of entry; our cut, a label)")
    print("| book | move in 5 s | n | OFF win rate | OFF net $ per phase | dt med / p75 / p90 / p95 s | depth med / p90 / p95 % | adverse run (q 5 s) med / p90 s | first reach 0.5 %: share, med s |\n|---|---|---|---|---|---|---|---|---|")
    cuts = ((-1e9, 0.1, "< 0.1"), (0.1, 0.3, "0.1 - 0.3"), (0.3, 1.0, "0.3 - 1"), (1.0, 1e9, ">= 1"))
    for b in books:
        s = [r for r in lots if r["book"] == b and r["mv5"] != "nan"]
        for lo, hi, name in cuts:
            q = [r for r in s if lo <= float(r["mv5"]) < hi]
            if not q:
                continue
            h = [float(r["th0.5"]) for r in q if r["th0.5"] != ""]
            print(f"| {b} | {name} | {len(q)} | {100 * np.mean([r['wl'] == 'win' for r in q]):.1f} % | {sum(r['net'] for r in q) / 4:.0f} | {fm(pc([r['dt'] for r in q], (50, 75, 90, 95)))} |"
                  f" {fm(pc([r['dep'] for r in q], (50, 90, 95)), 2)} | {fm(pc([float(r['tq5']) for r in q], (50, 90)))} | {100 * len(h) / len(q):.1f} %, {np.median(h) if h else float('nan'):.1f} |")

    print("\n## T7. A stop X % armed after a grace window G, frozen entries (mean of the 4 phases, 500 $ lots): stopped lots, of them OFF-profitable lots, false stops (the stop exit is worse than the book's exit) n / $,"
          " true stops n / $, net change $; `pos_last_rung` also drops the later rungs of a stopped position (`not entered`)")
    agg = collections.defaultdict(lambda: np.zeros(9))
    for r in grid:
        a = agg[(r["book"], r["variant"], float(r["G_s"]), float(r["X_pct"]))]
        a[:7] += np.array([float(r[k]) for k in ("n_stopped", "n_stopped_off_profitable", "n_false", "usd_false", "n_true", "usd_true", "n_not_entered")]) / 4
        a[7] = min(a[7], float(r["worst_lot_bps"]))
        a[8] += float(r["tail_usd_below_1000bps"]) / 4
    nb = collections.Counter()
    for r in lots:
        nb[r["book"]] += 0.25
    offnet, offtail, offworst = collections.Counter(), collections.Counter(), collections.Counter()
    for r in lots:
        offnet[r["book"]] += r["net"] / 4
        nb_ = float(r["net_bps"])
        offworst[r["book"]] = min(offworst[r["book"]], nb_)
        if nb_ < -1000:
            offtail[r["book"]] += r["net"] / 4
    with open(f"{d}/grid-agg.tsv", "w") as f:
        f.write("book\tvariant\tG_s\tX_pct\tlots_per_phase\toff_net_usd\tn_stopped\tn_stopped_off_profitable\tn_false\tusd_false\tn_true\tusd_true\tn_not_entered\tnet_change_usd\tworst_lot_pct\ttail_usd_below_10pct\n")
        for (b, v, g, x), a in sorted(agg.items()):
            f.write(f"{b}\t{v}\t{g}\t{x}\t{nb[b]:.1f}\t{offnet[b]:.0f}\t{a[0]:.1f}\t{a[1]:.1f}\t{a[2]:.1f}\t{a[3]:.0f}\t{a[4]:.1f}\t{a[5]:.0f}\t{a[6]:.1f}\t{a[3] + a[5]:.0f}\t{a[7] / 100:.1f}\t{a[8]:.0f}\n")
    gs, xs = (0.0, 1.0, 5.0, 10.0, 30.0, 60.0, 300.0), (0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 30.0)
    for b in books:
        print(f"\n### {b}: {nb[b]:.0f} lots per phase, OFF net {offnet[b]:.0f} $ per phase; OFF worst lot {offworst[b] / 100:.1f} %, OFF lots below -10 %: {offtail[b]:.0f} $ per phase")
        for v in ("lot_own_fill", "lot_wick_extreme", "pos_last_rung"):
            print(f"\n`{v}` — cell = net change $ (stopped lots: false n / true n; OFF-profitable lots stopped)\n\n| G \\ X | " + " | ".join(f"{x} %" for x in xs) + " |\n|---|" + "---|" * len(xs))
            for g in gs:
                row = []
                for x in xs:
                    a = agg.get((b, v, g, x))
                    row.append("-" if a is None else f"{a[3] + a[5]:+.0f} ({a[2]:.0f} / {a[4]:.0f}; {a[1]:.0f})")
                print(f"| {g:g} s | " + " | ".join(row) + " |")
            if v != "pos_last_rung":
                print(f"\n`{v}` — the loss tail left: $ per phase in final lots below -10 % (worst final lot %)\n\n| G \\ X | " + " | ".join(f"{x} %" for x in xs) + " |\n|---|" + "---|" * len(xs))
                for g in gs:
                    row = []
                    for x in xs:
                        a = agg.get((b, v, g, x))
                        row.append("-" if a is None else f"{a[8]:.0f} ({a[7] / 100:.1f})")
                    print(f"| {g:g} s | " + " | ".join(row) + " |")


if __name__ == "__main__":
    main(sys.argv[1])
