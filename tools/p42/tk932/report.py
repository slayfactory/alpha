#!/usr/bin/env python3
"""TK-932 (PS-1202) report: python3 report.py <flags.csv> <out.md> [trades-out.csv]

Counts, trade-by-trade microscope, three lines vs expected, skip / exit verdict rules of PS-1202. Times UTC (owner GMT+4 = +4 h).
"""
import collections
import csv
import datetime as dt
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import nested as N  # noqa: E402

T0 = {w: t0 for _, w, t0, *_ in N.windows()}
BASES = [("c5n", "K5N"), ("cn", "K0N")]
YEARS = ["2025", "2026"]


def at(w, m):
    return (dt.datetime.fromisoformat(T0[w]) + dt.timedelta(minutes=int(float(m)))).strftime("%Y-%m-%d %H:%M")


def line(r):
    return "stop" if r["kind"] == "stop" else ("win" if r["usd"] > 0 else "minus")


def f1(x):
    return f"{x:+.1f}".replace(".", ",")


def three(rows, uni):
    """n · Σ $ of big stops / small minuses / wins with the expected n from the universe shares."""
    out = []
    k = len(rows)
    for ln in ("stop", "minus", "win"):
        g = [r for r in rows if line(r) == ln]
        share = sum(1 for r in uni if line(r) == ln) / len(uni) if uni else 0
        out.append(f"{len(g)} (exp {k * share:.1f}) · {f1(sum(r['usd'] for r in g))}")
    return out


def boot_days(rows, key, seed=932, n=2000):
    by = collections.defaultdict(float)
    for r in rows:
        by[r["day"]] += r[key]
    days = sorted(by)
    if len(days) < 2:
        return None
    b = math.ceil(len(days) ** (1 / 3))
    rng = random.Random(seed)
    s = []
    for _ in range(n):
        tot = 0.0
        while_n = 0
        while while_n < len(days):
            i = rng.randrange(len(days))
            for j in range(i, min(i + b, len(days))):
                tot += by[days[j]]
            while_n += b
        s.append(tot)
    s.sort()
    return s[int(0.05 * n)], s[int(0.95 * n) - 1]


def placebo(uni, k, delta, seed=932, n=10000):
    if k == 0 or k > len(uni):
        return float("nan")
    rng = random.Random(seed)
    usd = [r["usd"] for r in uni]
    ge = sum(1 for _ in range(n) if -sum(rng.sample(usd, k)) >= delta - 1e-9)
    return ge / n


def main(inp, out, tout=None):
    rows = list(csv.DictReader(open(inp)))
    for r in rows:
        r["usd"] = float(r["usd"])
    L = []
    P = L.append
    P("## TK-932 tables (PS-1202) — spot закол (pierce + return) of the level: skip / exit")
    P("")
    P("Universe D1 = trades with the matched spot level (SP1 25 bp); D2 = every trade with spot bars (L on the spot price by the 60-min basis). "
      "A = a spot закол (low < L_s − 0,1 NATR, close back ≥ L_s within 5 min) inside W min before the signal; A strict = futures low ≥ L during it; "
      "B = futures закол while spot held; held = spot pierce with no return in 5 min. E1 / E2 = exit at the first spot return ≥ L_s after a pierce (E2 = within 5 min of the pierce).")
    P("")
    P("### Counts (trades with ≥ 1 episode)")
    P("")
    P("| def · base · year | universe | A W60 | A strict W60 | **A after born W60** | B W60 | held W60 | A W240 | A strict W240 | **A after born W240** | B W240 | E1 | E2 |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for D in ("D1", "D2"):
        for cell, nm in BASES:
            for y in YEARS:
                u = [r for r in rows if r["cell"] == cell and r["year"] == y and r.get(f"{D}_Ls")]
                c = lambda f: sum(1 for r in u if r.get(f, "0") not in ("0", ""))  # noqa: E731
                P(f"| {D} · {nm} · {y} | {len(u)} | {c(f'{D}_W60_A')} | {c(f'{D}_W60_Astrict')} | {c(f'{D}_W60_Ab')} | {c(f'{D}_W60_B')} | {c(f'{D}_W60_held')} | "
                  f"{c(f'{D}_W240_A')} | {c(f'{D}_W240_Astrict')} | {c(f'{D}_W240_Ab')} | {c(f'{D}_W240_B')} | {c(f'{D}_E1')} | {c(f'{D}_E2')} |")
    P("")
    # ---- skip
    P("### Skip (pre-signal spot закол): three lines of the flagged trades vs expected from the universe shares; skip Δ = −Σ flagged; placebo P")
    P("")
    P("| def · W · flag · base · year | n flagged / universe | big stops n (exp) · $ | small minuses n (exp) · $ | wins n (exp) · $ | Σ flagged $ | skip Δ $ | placebo P | without top 3 / worst 3 |")
    P("|---|---|---|---|---|---|---|---|---|")
    verdict = {}
    for D in ("D1", "D2"):
        for W in (60, 240):
            for fl in ("A", "Astrict", "Ab", "Abstrict"):
                for cell, nm in BASES:
                    for y in YEARS:
                        u = [r for r in rows if r["cell"] == cell and r["year"] == y and r.get(f"{D}_Ls")]
                        g = [r for r in u if r.get(f"{D}_W{W}_{fl}", "0") not in ("0", "")]
                        s = sum(r["usd"] for r in g)
                        p = placebo(u, len(g), -s)
                        srt = sorted(r["usd"] for r in g)
                        rest = f"{f1(sum(srt[:-3]))} / {f1(sum(srt[3:]))}" if len(srt) > 3 else "–"
                        P(f"| {D} · {W} · {fl} · {nm} · {y} | {len(g)} / {len(u)} | " + " | ".join(three(g, u)) + f" | {f1(s)} | {f1(-s)} | {p:.2f} | {rest} |")
                        verdict[(D, W, fl, cell, y)] = (len(g), s, p)
    P("")
    P("**Skip rule PS-1202 (D1, W 60):** " + "; ".join(
        f"{fl}: " + ("blind (n < 10 in " + ", ".join(f"{nm} {y} n {verdict[('D1', 60, fl, c, y)][0]}" for c, nm in BASES for y in YEARS if verdict[('D1', 60, fl, c, y)][0] < 10) + ")"
                     if any(verdict[('D1', 60, fl, c, y)][0] < 10 for c, _ in BASES for y in YEARS)
                     else ("PASS" if all(verdict[('D1', 60, fl, c, y)][1] < 0 and verdict[('D1', 60, fl, c, y)][2] <= 0.10 for c, _ in BASES for y in YEARS) else "FAIL"))
        for fl in ("A", "Astrict", "Ab", "Abstrict")))
    P("")
    # ---- exit
    P("### Exit (spot закол after the entry): triggered trades, engine $ vs exit $, Δ by line")
    P("")
    P("| def · exit · base · year | n triggered / universe | engine Σ $ | Δ $ (exit − engine) | Δ on big stops n · $ | Δ on small minuses n · $ | Δ on wins n · $ | Δ day-block 90 % |")
    P("|---|---|---|---|---|---|---|---|")
    ev = {}
    for D in ("D1", "D2"):
        for E in ("E1", "E2"):
            for cell, nm in BASES:
                for y in YEARS:
                    u = [r for r in rows if r["cell"] == cell and r["year"] == y and r.get(f"{D}_Ls")]
                    g = [r for r in u if r.get(f"{D}_{E}") == "1"]
                    for r in g:
                        r["_d"] = float(r[f"{D}_{E}_d"])
                    dsum = sum(r["_d"] for r in g)
                    parts = []
                    for ln in ("stop", "minus", "win"):
                        h = [r for r in g if line(r) == ln]
                        parts.append(f"{len(h)} · {f1(sum(r['_d'] for r in h))}")
                    bi = boot_days(g, "_d") if g else None
                    ev[(D, E, cell, y)] = (len(g), dsum, bi)
                    P(f"| {D} · {E} · {nm} · {y} | {len(g)} / {len(u)} | {f1(sum(r['usd'] for r in g))} | {f1(dsum)} | " + " | ".join(parts)
                      + f" | {('[' + f1(bi[0]) + '; ' + f1(bi[1]) + ']') if bi else '–'} |")
    P("")
    res = []
    for E in ("E1", "E2"):
        pos = all(ev[("D1", E, c, y)][1] > 0 for c, _ in BASES for y in YEARS)
        ci = all(ev[("D1", E, "c5n", y)][2] and ev[("D1", E, "c5n", y)][2][0] > 0 for y in YEARS)
        small = [f"{nm} {y} n {ev[('D1', E, c, y)][0]}" for c, nm in BASES for y in YEARS if ev[("D1", E, c, y)][0] < 10]
        res.append(f"{E}: " + ("PASS" if pos and ci else "FAIL") + (f" (Δ > 0 all 4: {'yes' if pos else 'no'}; K5N interval > 0 both years: {'yes' if ci else 'no'})")
                   + (f"; n < 10 — {', '.join(small)}" if small else ""))
    P("**Exit rule PS-1202 (D1):** " + "; ".join(res))
    P("")
    # ---- trade lists
    P("### Trade list — every trade with a pre-signal spot закол of an existing level (after born; D1 and D2, W 240 ⊇ W 60), UTC")
    P("")
    P("| base | coin | signal (UTC) | def | spot закол at (UTC) | min before signal | min after level born | depth bp · NATR | futures low vs L bp | L_s vs L bp | line | $ |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    lst = []
    for D, W in (("D1", 240), ("D2", 240)):
        for r in sorted(rows, key=lambda r: (r["cell"], r["year"], at(r["w"], r["sig_min"]))):
            if r.get(f"{D}_W{W}_Ab", "0") in ("0", ""):
                continue
            P(f"| {dict(BASES)[r['cell']]} | {r['sym']} | {at(r['w'], r['sig_min'])} | {D} | {at(r['w'], r[f'{D}_W{W}_bm'])} | "
              f"{r[f'{D}_W{W}_bago']} | {r[f'{D}_W{W}_bborn']} | {float(r[f'{D}_W{W}_bdepth_bp']):.1f} · {float(r[f'{D}_W{W}_bdepth_natr']):.2f} | {float(r[f'{D}_W{W}_bfut_bp']):+.1f} | "
              f"{float(r[f'{D}_Ls_bp']):+.1f} | {line(r)} | {f1(r['usd'])} |")
            lst.append(dict(kind="A", D=D, W=W, cell=r["cell"], year=r["year"], w=r["w"], sym=r["sym"], sig_min=r["sig_min"], entry_min=r["entry_min"],
                            m=r[f"{D}_W{W}_bm"], m2=r[f"{D}_W{W}_bm2"], Ls=r[f"{D}_Ls"], L=r["L"], line=line(r), usd=r["usd"], sig_utc=at(r["w"], r["sig_min"])))
    P("")
    P("### Trade list — exit trigger E1 (D1), UTC")
    P("")
    P("| base | coin | entry (UTC) | spot return at (UTC) | min after entry | futures close vs L bp at the return | line | engine $ | exit $ | Δ $ |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: (r["cell"], r["year"], at(r["w"], r["sig_min"]))):
        if r.get("D1_E1") != "1":
            continue
        d = float(r["D1_E1_d"])
        P(f"| {dict(BASES)[r['cell']]} | {r['sym']} | {at(r['w'], r['entry_min'])} | {at(r['w'], r['D1_E1_m'])} | {int(r['D1_E1_m']) - int(r['entry_min'])} | "
          f"{float(r['D1_E1_fut_bp']):+.1f} | {line(r)} | {f1(r['usd'])} | {f1(r['usd'] + d)} | {f1(d)} |")
        lst.append(dict(kind="E1", D="D1", W="", cell=r["cell"], year=r["year"], w=r["w"], sym=r["sym"], sig_min=r["sig_min"], entry_min=r["entry_min"],
                        m=r["D1_E1_m"], m2=r["D1_E1_m"], Ls=r["D1_Ls"], L=r["L"], line=line(r), usd=r["usd"], sig_utc=at(r["w"], r["sig_min"])))
    open(out, "w").write("\n".join(L) + "\n")
    if tout:
        with open(tout, "w", newline="") as f:
            wr = csv.DictWriter(f, fieldnames=list(lst[0]))
            wr.writeheader()
            wr.writerows(lst)
    print("ok", len(lst))


if __name__ == "__main__":
    main(*sys.argv[1:])
