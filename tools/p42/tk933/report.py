#!/usr/bin/env python3
"""TK-933 (PS-1204) report: python3 report.py <uni.csv> <ev.csv> <out.md> <books-events.csv>

Counts, three lines vs expected, skip / exit tables with the plateau of 6 cells (δ × R), months, trade lists, verdict rules of PS-1204,
and the book-event list (primary cell, PRE + XT, entries ≥ 28.06.2025, dedup by coin + signal). Times UTC (owner GMT+4 = +4 h).
"""
import collections
import csv
import datetime as dt
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "tk908")))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..")))
import importlib.util  # noqa: E402

_sp = importlib.util.spec_from_file_location("tk932_report", os.path.join(HERE, "..", "tk932", "report.py"))
_R = importlib.util.module_from_spec(_sp)
_sp.loader.exec_module(_R)
boot_days, f1, line, placebo, three = _R.boot_days, _R.f1, _R.line, _R.placebo, _R.three

BASES = [("c5n", "K5N"), ("cn", "K0N")]
YEARS = ["2025", "2026"]
CELLS = [(d, r) for d in ("0.1N", "5bp") for r in ("30", "5", "60")]  # primary first
PRIM = ("0.1N", "30")
DS = ("D1", "D2")
BOOK_START = "2025-06-28"
CAP = 150


def utc(ms):
    return dt.datetime.fromtimestamp(int(ms) / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")


def main(uf, ef, out, bout):
    U = [r for r in csv.DictReader(open(uf))]
    E = list(csv.DictReader(open(ef)))
    for r in U + E:
        r["usd"] = float(r["usd"])
    uni = collections.defaultdict(list)
    for r in U:
        if r["notick"] == "0":
            uni[(r["D"], r["cell"], r["year"])].append(r)
    ev = collections.defaultdict(list)
    for e in E:
        if "d" in e and e["d"] != "":
            e["_d"] = float(e["d"])
        ev[(e["D"], e["delta"], e["R"], e["win"], e["cell"], e["year"])].append(e)
    L = []
    P = L.append
    P("## TK-933 tables (PS-1204) — spot tick закол (pierce L_s − δ, return ≥ L_s within R s): skip / exit")
    P("")
    P("PRE = pierce ≥ t_s − 60 s and return before the entry ms (skip, causal); X60 = return in [entry, t_s + 60 s); XT = return in [entry, engine exit). "
      "Primary cell δ = 0,1 NATR, R = 30 s. Exit at the futures last trade at return + 200 ms, + 1 bp. Money = engine net × 5.")
    P("")
    P("### Counts — trades with ≥ 1 episode (primary cell; universe = trades with spot + futures ticks)")
    P("")
    P("| D · base · year | universe | no tick | PRE | PRE futures broke L | PRE held (no return in R) | X60 | XT |")
    P("|---|---|---|---|---|---|---|---|")
    for D in DS:
        for c, nm in BASES:
            for y in YEARS:
                u = uni[(D, c, y)]
                nt = sum(1 for r in U if r["D"] == D and r["cell"] == c and r["year"] == y and r["notick"] != "0")
                pre = ev[(D, *PRIM, "PRE", c, y)]
                held = sum(1 for e in ev[(D, *PRIM, "PRE", c, y)] if int(e["held_pre"]) > 0)
                P(f"| {D} · {nm} · {y} | {len(u)} | {nt} | {len(pre)} | {sum(1 for e in pre if float(e['fut_bp']) < 0)} | {held} | "
                  f"{len(ev[(D, *PRIM, 'X60', c, y)])} | {len(ev[(D, *PRIM, 'XT', c, y)])} |")
    P("")
    # ---- skip
    P("### Skip (PRE) — primary cell: three lines of the flagged trades vs expected; skip Δ = −Σ flagged; placebo P")
    P("")
    P("| D · base · year | n flagged / universe | big stops n (exp) · $ | small minuses n (exp) · $ | wins n (exp) · $ | Σ flagged $ | skip Δ $ | placebo P | w/o top 3 / worst 3 |")
    P("|---|---|---|---|---|---|---|---|---|")
    sk = {}
    for D in DS:
        for c, nm in BASES:
            for y in YEARS:
                u = uni[(D, c, y)]
                g = ev[(D, *PRIM, "PRE", c, y)]
                s = sum(r["usd"] for r in g)
                p = placebo(u, len(g), -s, seed=933)
                srt = sorted(r["usd"] for r in g)
                rest = f"{f1(sum(srt[:-3]))} / {f1(sum(srt[3:]))}" if len(srt) > 3 else "–"
                sk[(D, c, y)] = (len(g), s, p)
                P(f"| {D} · {nm} · {y} | {len(g)} / {len(u)} | " + " | ".join(three(g, u)) + f" | {f1(s)} | {f1(-s)} | {p:.2f} | {rest} |")
    P("")
    P("### Skip plateau — skip Δ $ (n) per cell")
    P("")
    P("| D · base · year | " + " | ".join(f"δ {d} · R {r} s" for d, r in CELLS) + " |")
    P("|---|" + "---|" * len(CELLS))
    plat = {}
    for D in DS:
        for c, nm in BASES:
            for y in YEARS:
                cells = []
                for d, r in CELLS:
                    g = ev[(D, d, r, "PRE", c, y)]
                    s = -sum(x["usd"] for x in g)
                    plat[(D, d, r, c, y)] = s
                    cells.append(f"{f1(s)} ({len(g)})")
                P(f"| {D} · {nm} · {y} | " + " | ".join(cells) + " |")
    P("")
    vs = []
    for D in DS:
        blind = [f"{nm} {y} n {sk[(D, c, y)][0]}" for c, nm in BASES for y in YEARS if sk[(D, c, y)][0] < 10]
        core = all(sk[(D, c, y)][1] < 0 and sk[(D, c, y)][2] <= 0.10 for c, _ in BASES for y in YEARS)
        pl = all(sum(1 for d, r in CELLS[1:] if plat[(D, d, r, "c5n", y)] > 0) >= 4 for y in YEARS)
        v = ("слепа (" + ", ".join(blind) + "); " if blind else "") + ("PASS" if core and pl and not blind else "FAIL") + \
            f" (Σ < 0 & P ≤ 0,10 all 4: {'yes' if core else 'no'}; plateau ≥ 4/5 on K5N both years: {'yes' if pl else 'no'})"
        vs.append(f"{D}: {v}")
    P("**Skip rule PS-1204:** " + "; ".join(vs))
    P("")
    # ---- exit
    P("### Exit (X60, XT) — primary cell: triggered trades, Δ (exit − engine) by line")
    P("")
    P("| D · win · base · year | n / universe | engine Σ $ | Δ $ | Δ big stops n · $ | Δ small minuses n · $ | Δ wins n · $ | Δ day-block 90 % |")
    P("|---|---|---|---|---|---|---|---|")
    xv = {}
    for D in DS:
        for win in ("X60", "XT"):
            for c, nm in BASES:
                for y in YEARS:
                    u = uni[(D, c, y)]
                    g = ev[(D, *PRIM, win, c, y)]
                    ds = sum(r["_d"] for r in g)
                    parts = []
                    for ln in ("stop", "minus", "win"):
                        h = [r for r in g if line(r) == ln]
                        parts.append(f"{len(h)} · {f1(sum(r['_d'] for r in h))}")
                    bi = boot_days(g, "_d", seed=933) if g else None
                    xv[(D, win, c, y)] = (len(g), ds, bi)
                    P(f"| {D} · {win} · {nm} · {y} | {len(g)} / {len(u)} | {f1(sum(r['usd'] for r in g))} | {f1(ds)} | " + " | ".join(parts)
                      + f" | {('[' + f1(bi[0]) + '; ' + f1(bi[1]) + ']') if bi else '–'} |")
    P("")
    P("### Exit-flagged trades — engine lines vs expected (primary cell): is the flag enriched in big stops / small minuses?")
    P("")
    P("| D · win · base · year | n | big stops n (exp) · engine $ | small minuses n (exp) · engine $ | wins n (exp) · engine $ |")
    P("|---|---|---|---|---|")
    for D in DS:
        for win in ("X60", "XT"):
            for c, nm in BASES:
                for y in YEARS:
                    g = ev[(D, *PRIM, win, c, y)]
                    P(f"| {D} · {win} · {nm} · {y} | {len(g)} | " + " | ".join(three(g, uni[(D, c, y)])) + " |")
    P("")
    P("### PRE reachability — return ≥ 200 ms before the entry ms (a spot feed could see it), primary cell")
    P("")
    P("| D · base · year | PRE n | reachable n · Σ $ | same-burst (< 200 ms) n · Σ $ |")
    P("|---|---|---|---|")
    for D in DS:
        for c, nm in BASES:
            for y in YEARS:
                g = ev[(D, *PRIM, "PRE", c, y)]
                a = [e for e in g if int(e["te"]) - int(e["ts"]) - int(e["tup_rel"]) >= 200]
                b = [e for e in g if e not in a]
                P(f"| {D} · {nm} · {y} | {len(g)} | {len(a)} · {f1(sum(e['usd'] for e in a))} | {len(b)} · {f1(sum(e['usd'] for e in b))} |")
    P("")
    P("### Exit plateau — Δ $ (n) per cell")
    P("")
    P("| D · win · base · year | " + " | ".join(f"δ {d} · R {r} s" for d, r in CELLS) + " |")
    P("|---|" + "---|" * len(CELLS))
    for D in DS:
        for win in ("X60", "XT"):
            for c, nm in BASES:
                for y in YEARS:
                    P(f"| {D} · {win} · {nm} · {y} | " + " | ".join(
                        f"{f1(sum(x['_d'] for x in ev[(D, d, r, win, c, y)]))} ({len(ev[(D, d, r, win, c, y)])})" for d, r in CELLS) + " |")
    P("")
    res = []
    for D in DS:
        for win in ("X60", "XT"):
            pos = all(xv[(D, win, c, y)][1] > 0 for c, _ in BASES for y in YEARS)
            ci = all(xv[(D, win, "c5n", y)][2] and xv[(D, win, "c5n", y)][2][0] > 0 for y in YEARS)
            small = [f"{nm} {y} n {xv[(D, win, c, y)][0]}" for c, nm in BASES for y in YEARS if xv[(D, win, c, y)][0] < 10]
            res.append(f"{D} {win}: " + ("PASS" if pos and ci else "FAIL") + f" (Δ > 0 all 4: {'yes' if pos else 'no'}; K5N interval > 0 both years: {'yes' if ci else 'no'})"
                       + (f"; слепа in {', '.join(small)}" if small else ""))
    P("**Exit rule PS-1204:** " + "; ".join(res))
    P("")
    # ---- months
    P("### Months — primary cell, n · Σ $ of the flagged trades (PRE) and Δ $ (XT), entry month UTC")
    P("")
    P("| D · base · year | month: PRE n · $ | month: XT n · Δ $ |")
    P("|---|---|---|")
    for D in DS:
        for c, nm in BASES:
            for y in YEARS:
                cols = []
                for win, k in (("PRE", "usd"), ("XT", "_d")):
                    m = collections.defaultdict(list)
                    for e in ev[(D, *PRIM, win, c, y)]:
                        m[e["day"][:7]].append(e[k])
                    cols.append(", ".join(f"{mm[5:]}: {len(v)} · {f1(sum(v))}" for mm, v in sorted(m.items())) or "–")
                P(f"| {D} · {nm} · {y} | {cols[0]} | {cols[1]} |")
    P("")
    # ---- trade lists
    for win, title in (("PRE", "skip (PRE)"), ("XT", "exit during the trade (XT; X60 = rows with return ≤ +60 s)")):
        P(f"### Trade list — {title}, primary cell, both D, UTC")
        P("")
        P("| D | base | coin | signal (UTC) | pierce − signal s | return − signal s | pierce → return s | depth bp · NATR | futures min vs L bp | L_s vs L bp | line | $ |"
          + (" exit $ | Δ $ |" if win != "PRE" else ""))
        P("|---|---|---|---|---|---|---|---|---|---|---|---|" + ("---|---|" if win != "PRE" else ""))
        for D in DS:
            g = [e for c, _ in BASES for y in YEARS for e in ev[(D, *PRIM, win, c, y)]]
            for e in sorted(g, key=lambda e: (e["cell"], int(e["ts"]))):
                row = (f"| {D} | {dict(BASES)[e['cell']]} | {e['sym']} | {utc(e['ts'])} | {int(e['tp_rel']) / 1000:+.1f} | {int(e['tup_rel']) / 1000:+.1f} | "
                       f"{int(e['dur']) / 1000:.1f} | {float(e['depth_bp']):.1f} · {float(e['depth_natr']):.2f} | {float(e['fut_bp']):+.1f} | {float(e['Ls_bp']):+.1f} | "
                       f"{line(e)} | {f1(e['usd'])} |")
                if win != "PRE":
                    row += f" {f1(e['usd'] + e['_d'])} | {f1(e['_d'])} |"
                P(row)
        P("")
    open(out, "w").write("\n".join(L) + "\n")
    # ---- book events
    bk, seen = [], set()
    for win in ("PRE", "XT"):
        for D in DS:
            for c, _ in BASES:
                for y in YEARS:
                    for e in ev[(D, *PRIM, win, c, y)]:
                        k = (win, e["sym"], e["ts"])
                        if utc(e["te"])[:10] < BOOK_START or k in seen:
                            continue
                        seen.add(k)
                        bk.append(e)
    if len(bk) > CAP:
        keep = [e for e in bk if e["win"] == "PRE" or line(e) == "stop"]
        rest = [e for e in bk if e not in keep]
        keep += random.Random(933).sample(rest, max(CAP - len(keep), 0))
        bk = keep
    with open(bout, "w", newline="") as f:
        cols = ["win", "D", "cell", "year", "w", "sym", "sig_min", "ts", "te", "tw", "Ls", "L", "kind", "usd", "depth_bp", "fut_bp"]
        wr = csv.DictWriter(f, fieldnames=cols + ["line", "sig_utc"], extrasaction="ignore")
        wr.writeheader()
        for e in sorted(bk, key=lambda e: (e["sym"], int(e["ts"]))):
            wr.writerow(dict(e, line=line(e), sig_utc=utc(e["ts"])[:16]))
    print("report ok; book events", len(bk))


if __name__ == "__main__":
    main(*sys.argv[1:])
