#!/usr/bin/env python3
"""TK-1026 report: MFE / MAE tables from the csv files of `collect.py` (no tick reads here). Means and counts only, no medians; decimal comma.

Units: MAE / MFE / end return = price move in % of the lot-0 entry fill (short: MAE = max move UP, MFE = max move DOWN, both >= 0; end return = (e - last price) / e, + = our favour);
P&L = % of the deposit at position = deposit, no leverage, net of fee / slip / funding (engine fill line), as the TK-1024 reader. Own life = [entry, exit] of the base trade; 24 h / 4 h = raw window after entry, no stop, no take.
Period split as TK-1024: 2025 = entries 01.08-31.12.2025, 2026 = 01.01-13.11.2026; pooled = 16 months (extra column).

  python report.py <dir with trades.csv, null.csv, wide.csv> > report.md
"""
import csv
import math
import random
import sys
from datetime import datetime, timezone

THR = (2.5, 4, 6, 8, 10, 15, 20, 30)   # the task: 2,5 / 4 / 6 / 8 / 10 / 15; 20 and 30 added to show the far tail
WIDE = (4, 5, 6, 8, 10, 15, 25)
HEAD = (4, 6, 8, 10)          # the stops named in the task; 5, 15, 25 are extra rows


def fnum(x, w=2, sign=False):
    if x is None or (isinstance(x, float) and math.isnan(x)):
        return "—"
    return (f"{x:+.{w}f}" if sign else f"{x:.{w}f}").replace(".", ",")


def mean(v):
    return sum(v) / len(v) if v else None


def pct(n, d):
    return f"{n} ({fnum(100.0 * n / d, 1)} %)" if d else "—"


def load(p):
    out = []
    for r in csv.DictReader(open(p, encoding="utf-8")):
        for k, v in r.items():
            if v == "":
                r[k] = None
            elif k not in ("period", "w", "sym", "mo", "kind"):
                try:
                    r[k] = float(v)
                except ValueError:
                    pass
        out.append(r)
    return out


def add(r, wn):
    """MAE / MFE / end of the window wn (life, h24, h4) in % of entry and in log; None when the window has no ticks or is not full."""
    e = r["e8"]
    if r.get(f"{wn}_pmax") is None or (wn != "life" and not r.get(f"{wn}_full", 1)) or (wn == "life" and r.get("life_full") == 0):
        r[f"{wn}_mae"] = None
        return
    mx, mn, pe = r[f"{wn}_pmax"], r[f"{wn}_pmin"], r[f"{wn}_pend"]
    r[f"{wn}_mae"] = max(0.0, (mx - e) / e * 100.0)
    r[f"{wn}_mfe"] = max(0.0, (e - mn) / e * 100.0)
    r[f"{wn}_lmae"] = max(0.0, math.log(mx / e) * 100.0)
    r[f"{wn}_lmfe"] = max(0.0, -math.log(mn / e) * 100.0)
    r[f"{wn}_end"] = (e - pe) / e * 100.0


def sel(rr, per, wn):
    return [r for r in rr if (per == "pooled" or r["period"] == per) and r.get(f"{wn}_mae") is not None]


def block_ci(rows, wn, tkey, stat, draws=2000, seed=1026):
    """90 % interval (5 / 95 percentiles) of stat(rows) resampled in 7-day blocks of the entry time (as the TK-1024 reader)."""
    blocks = {}
    for r in rows:
        blocks.setdefault(int(r[tkey] // (7 * 86_400_000)), []).append(r)
    ks = sorted(blocks)
    rng = random.Random(seed)
    v = []
    for _ in range(draws):
        s = []
        for _k in ks:
            s.extend(blocks[ks[rng.randrange(len(ks))]])
        v.append(stat(s))
    v.sort()
    return v[int(0.05 * draws)], v[int(0.95 * draws) - 1]


def ratio(wn, pre=""):
    return lambda s: mean([r[f"{wn}_{pre}mfe"] for r in s]) / mean([r[f"{wn}_{pre}mae"] for r in s])


def ex_top(s, wn, side, k=3):
    v = sorted((r[f"{wn}_{side}"] for r in s), reverse=True)[k:]
    return mean(v)


def date_of(ms):
    return datetime.fromtimestamp(ms / 1000, timezone.utc).strftime("%Y-%m-%d %H:%M")


def main(d):
    tr, nu, wd = load(f"{d}/trades.csv"), load(f"{d}/null.csv"), load(f"{d}/wide.csv")
    for r in tr:
        for wn in ("life", "h24", "h4"):
            add(r, wn)
    for r in nu:
        for wn in ("h24", "h4"):
            add(r, wn)
    for r in wd:
        for wn in ("life", "h24"):
            if r.get("matched"):
                add(r, wn)
            else:
                r[f"{wn}_mae"] = None
    P = ("2025", "2026", "pooled")
    o = []
    w = o.append

    # data sheet
    w("# TK-1026 — MFE / MAE (МПП / МПУ) of the TK-1024 base trades (measured, seen data; descriptive count, no engine run)\n")
    w("Source: engine rows have no high / low after entry → the price path is the proven tick store read by `ev_tape.Store.span` (days ≥ 14.11.2026 never opened; no store verify, no zip check). "
      "Base = cell `x_e25_cn` (stop 2,5 %, M 1), first-come rows of the TK-1024 reader, entries 01.08.2025–13.11.2026, short only. "
      "Units: MAE / MFE / end return = price move in % of the lot-0 entry fill (MAE = max move UP from entry, MFE = max move DOWN, both ≥ 0, a tick at the entry price counts as 0); "
      "P&L = % of the deposit at position = deposit, no leverage, net of fee 1,4 / 3,5 bps VIP 3, slip 1 bp, funding (engine fill line). "
      "Windows: own life = entry … exit of the base trade (stops at 2,5 %, take ladder M 1 — censored by the exit rule); raw 24 h and 4 h after entry with NO stop and NO take (the coin's own movement). "
      "Pairs `2025 · 2026`; pooled = 16 months, an extra column.\n")
    for per in P:
        n = len([r for r in tr if per == "pooled" or r["period"] == per])
        w(f"- {per}: {n} trades; complete windows life {len(sel(tr, per, 'life'))} · 24 h {len(sel(tr, per, 'h24'))} · 4 h {len(sel(tr, per, 'h4'))} "
          f"(dropped = a day file missing or the window crosses the 14.11.2026 isolation line); random-time twin draws {len(sel(nu, per, 'h24'))}.")
    stops = [r for r in tr if r["kind"] == "stop"]
    bad_s = [r for r in stops if r.get("life_mae") is not None and r["life_mae"] < 2.45]
    bad_n = [r for r in tr if r["kind"] != "stop" and r.get("life_mae") is not None and r["life_mae"] >= 2.55]
    w(f"- Source check (the engine stop is at 2,5 % of the lot-0 fill): stops with own-life MAE < 2,45 %: {len(bad_s)} of {len(stops)}; non-stop trades with own-life MAE ≥ 2,55 %: {len(bad_n)} of {len(tr) - len(stops)}.\n")

    # A. means
    w("## A. Means: how far trades go into minus (MAE) and into plus (MFE)\n")
    w("mean MFE / mean MAE < 1 = the minus side is wider than the plus side. «log» = the same in 100 × ln(price / entry): a symmetric random walk gives equal log means, a simple-% MAE is mechanically a little larger than a simple-% MFE at the same log move. "
      "«MAE > MFE» = trades whose MAE exceeds their MFE (count). Twin = the same coin, random moments of the same calendar month (3 draws per trade, seed 1026), a short entered at a random tick: what the coin does by itself.\n")
    w("| period | window | n | mean MAE % | mean MFE % | mean MFE / mean MAE [90 %, 7-day blocks] | log mean MAE | log mean MFE | log MFE / MAE [90 %] | MAE > MFE n (%) | mean MAE · MFE without the top 3 of each |")
    w("|---|---|---|---|---|---|---|---|---|---|---|")
    for per in P:
        for src, tkey, wn, lab in ((tr, "ent", "life", "own life (exit rule on)"), (tr, "ent", "h24", "raw 24 h (headline)"), (tr, "ent", "h4", "raw 4 h (side)"),
                                   (nu, "a", "h24", "twin raw 24 h"), (nu, "a", "h4", "twin raw 4 h")):
            s = sel(src, per, wn)
            ma, mf = mean([r[f"{wn}_mae"] for r in s]), mean([r[f"{wn}_mfe"] for r in s])
            la, lf = mean([r[f"{wn}_lmae"] for r in s]), mean([r[f"{wn}_lmfe"] for r in s])
            gt = sum(1 for r in s if r[f"{wn}_mae"] > r[f"{wn}_mfe"])
            c1 = block_ci(s, wn, tkey, ratio(wn))
            c2 = block_ci(s, wn, tkey, ratio(wn, "l"))
            w(f"| {per} | {lab} | {len(s)} | {fnum(ma)} | {fnum(mf)} | {fnum(mf / ma)} [{fnum(c1[0])}; {fnum(c1[1])}] | {fnum(la)} | {fnum(lf)} | {fnum(lf / la)} [{fnum(c2[0])}; {fnum(c2[1])}] | {pct(gt, len(s))} | "
              f"{fnum(ex_top(s, wn, 'mae'))} · {fnum(ex_top(s, wn, 'mfe'))} |")
    w("")

    # B. tails
    w("## B. Tail shares: trades with MAE ≥ X and MFE ≥ X (n of the window, % of the window)\n")
    for per in P:
        w(f"**{per}** (n life / 24 h / 4 h / twin 24 h = {len(sel(tr, per, 'life'))} / {len(sel(tr, per, 'h24'))} / {len(sel(tr, per, 'h4'))} / {len(sel(nu, per, 'h24'))})\n")
        w("| X % | life MAE | life MFE | 24 h MAE | 24 h MFE | 4 h MAE | 4 h MFE | twin 24 h MAE | twin 24 h MFE |")
        w("|---|---|---|---|---|---|---|---|---|")
        sets = [(sel(tr, per, "life"), "life"), (sel(tr, per, "h24"), "h24"), (sel(tr, per, "h4"), "h4"), (sel(nu, per, "h24"), "h24")]
        for x in THR:
            cells = []
            for s, wn in sets:
                cells.append(pct(sum(1 for r in s if r[f"{wn}_mae"] >= x), len(s)))
                cells.append(pct(sum(1 for r in s if r[f"{wn}_mfe"] >= x), len(s)))
            w(f"| {fnum(x, 1 if x == 2.5 else 0)} | " + " | ".join(cells) + " |")
        w("")

    # C. what a wider stop buys
    w("## C. What a wider stop buys: MAE against how the trade ends\n")
    w("C1. Means of MAE and MFE by the sign of the end. Own life: end = the base trade's P&L (% of the deposit); raw 24 h: end = price move at the 24 h mark (% of entry, + = our favour). Wins n·mean / losses n·mean are counts and means of that window, never a median.\n")
    w("| period | window | end ≥ 0: n · mean MAE · mean MFE | end < 0: n · mean MAE · mean MFE | mean end of the ≥ 0 group · of the < 0 group |")
    w("|---|---|---|---|---|")
    for per in P:
        for wn, lab, key in (("life", "own life, end = P&L %", "pnl_pct"), ("h24", "raw 24 h, end = move at 24 h %", "h24_end")):
            s = sel(tr, per, wn)
            g1 = [r for r in s if r[key] >= 0]
            g0 = [r for r in s if r[key] < 0]
            w(f"| {per} | {lab} | {len(g1)} · {fnum(mean([r[f'{wn}_mae'] for r in g1]))} · {fnum(mean([r[f'{wn}_mfe'] for r in g1]))} | {len(g0)} · {fnum(mean([r[f'{wn}_mae'] for r in g0]))} · {fnum(mean([r[f'{wn}_mfe'] for r in g0]))} | {fnum(mean([r[key] for r in g1]), 2, True)} · {fnum(mean([r[key] for r in g0]), 2, True)} |")
    w("")
    w("C2. Recovery: of the trades whose raw 24 h MAE reached X, how many end ≥ 0 at the 24 h mark (these are the trades a stop at X would have cut that later come back) and what the group ends at on average. "
      "«All base trades» = every base trade (many exit early on the round trip / take ladder; their later raw path is not a position we hold); «base stops» = the trades that ended on the 2,5 % stop (the population a wider stop acts on).\n")
    w("| period | group | X % | n (MAE ≥ X) | end ≥ 0 at 24 h n (%) | end < 0 n (%) | mean end % | mean MFE % |")
    w("|---|---|---|---|---|---|---|---|")
    for per in P:
        for lab, flt in (("all base trades", lambda r: True), ("base stops", lambda r: r["kind"] == "stop")):
            s = [r for r in sel(tr, per, "h24") if flt(r)]
            for x in THR:
                g = [r for r in s if r["h24_mae"] >= x]
                up = sum(1 for r in g if r["h24_end"] >= 0)
                w(f"| {per} | {lab} | {fnum(x, 1 if x == 2.5 else 0)} | {len(g)} | {pct(up, len(g))} | {pct(len(g) - up, len(g))} | {fnum(mean([r['h24_end'] for r in g]), 2, True)} | {fnum(mean([r['h24_mfe'] for r in g]))} |")
    w("")

    # D. worst
    w("## D. Worst 5 MAE (symbol, entry UTC)\n")
    w("| period | window | symbol | entry UTC | MAE % | MFE % | base kind | base P&L % of deposit | 24 h end % |")
    w("|---|---|---|---|---|---|---|---|---|")
    for per in ("2025", "2026"):
        for wn in ("h24", "life"):
            s = sorted(sel(tr, per, wn), key=lambda r: -r[f"{wn}_mae"])[:5]
            for r in s:
                w(f"| {per} | {'raw 24 h' if wn == 'h24' else 'own life'} | {r['sym']} | {date_of(r['ent'])} | {fnum(r[f'{wn}_mae'])} | {fnum(r[f'{wn}_mfe'])} | {r['kind']} | {fnum(r['pnl_pct'], 2, True)} | {fnum(r.get('h24_end'), 2, True)} |")
    w("")

    # E. saved vs crossed
    w("## E. A wider stop on the 2,5 % stops: saved vs crossed (engine rows of the stop-alone cells `cn_s<S>_m1`, M 1 = the base take ladder)\n")
    w("Population = the base trades that ended on the 2,5 % stop (n per period below). For each S the matched trade of the stop-alone cell (same window / coin / level / signal) is read: "
      "**saved** = its own-life MAE is in [2,5; S), the stop at S did not fire; **crossed** = MAE ≥ S, the stop at S fired. End result = the matched trade's engine P&L, % of the deposit; «raw 24 h» = the move at the 24 h mark with no exit rule, % of entry. "
      "Σ = sum over the group; «base» = what the same setups made in the base cell. Rows S 4 / 6 / 8 / 10 are the task's; 5 / 15 / 25 extra («до бесконечности»).\n")
    w("| period | S % | base stops n | matched n | SAVED n | saved P&L mean % · Σ % | saved ≥ 0 n | saved raw 24 h end mean % | saved base P&L Σ % | CROSSED n | crossed avg loss % (P&L mean) · Σ % | crossed own-life MAE mean % | crossed raw 24 h end mean % | Σ saved + crossed % | base Σ same setups % |")
    w("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for per in P:
        for S in WIDE:
            g = [r for r in wd if r["S"] == S and (per == "pooled" or r["period"] == per)]
            m = [r for r in g if r.get("matched") and r.get("life_mae") is not None]
            sv = [r for r in m if r["life_mae"] < S - 0.01 and r["kind"] != "stop"]
            cr = [r for r in m if r["kind"] == "stop"]
            oth = len(m) - len(sv) - len(cr)
            lab = fnum(S, 0) if S in HEAD else f"{fnum(S, 0)} (extra)"
            w(f"| {per} | {lab} | {len(g)} | {len(m)} | {len(sv)} | {fnum(mean([r['pnl_pct'] for r in sv]), 2, True)} · {fnum(sum(r['pnl_pct'] for r in sv), 2, True)} | {sum(1 for r in sv if r['pnl_pct'] >= 0)} | "
              f"{fnum(mean([r['h24_end'] for r in sv if r.get('h24_mae') is not None]), 2, True)} | {fnum(sum(r['base_pnl_pct'] for r in sv), 2, True)} | {len(cr)} | "
              f"{fnum(mean([r['pnl_pct'] for r in cr]), 2, True)} · {fnum(sum(r['pnl_pct'] for r in cr), 2, True)} | {fnum(mean([r['life_mae'] for r in cr]))} | "
              f"{fnum(mean([r['h24_end'] for r in cr if r.get('h24_mae') is not None]), 2, True)} | {fnum(sum(r['pnl_pct'] for r in sv + cr), 2, True)} | {fnum(sum(r['base_pnl_pct'] for r in m), 2, True)} |"
              + (f" other {oth}" if oth else ""))
    w("")
    w("E2. The same split by the raw path alone (no exit rule; MAE of the 24 h window of the base stops, in [2,5; S) vs ≥ S), counts and the move at 24 h:\n")
    w("| period | S % | base stops (24 h complete) | MAE24 in [2,5; S) n | their 24 h end ≥ 0 n · mean end % | MAE24 ≥ S n | their 24 h end mean % |")
    w("|---|---|---|---|---|---|---|")
    for per in P:
        s = [r for r in sel(tr, per, "h24") if r["kind"] == "stop"]
        for S in WIDE:
            a = [r for r in s if r["h24_mae"] < S]
            b = [r for r in s if r["h24_mae"] >= S]
            lab = fnum(S, 0) if S in HEAD else f"{fnum(S, 0)} (extra)"
            w(f"| {per} | {lab} | {len(s)} | {len(a)} | {sum(1 for r in a if r['h24_end'] >= 0)} · {fnum(mean([r['h24_end'] for r in a]), 2, True)} | {len(b)} | {fnum(mean([r['h24_end'] for r in b]), 2, True)} |")
    w("")
    print("\n".join(o))


if __name__ == "__main__":
    main(sys.argv[1])
