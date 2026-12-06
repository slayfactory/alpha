#!/usr/bin/env python3
"""TK-919 stage 0 (coordinator / owner 06.12): what the trades after a real loss on a coin ARE — same level re-broken or a new setup; by gap; first-next vs all within 7 d.

  python3 stage0.py <tk917 out dir> <g25 root> <g26 root> <out.md>

Level price / birth of every base trade from the engine `short-setup.csv` (role `level`, key sym, level, sig_ms) of its window; entry price from `short-trades.csv`.
All trades are shorts (P42_SIDES=short). RL = stop or pnl ≤ −10 $ (TK-917).
"""
import collections
import csv
import datetime as dt
import os
import sys

DAY = 86400000
H = 3600000
BASES = {"K0": "c0", "K5N": "c5n", "K0N": "cn"}
SAME_BPS = 50.0     # «same level» = level price within 50 bps of the stopped trade's level price


def f1(x):
    return f"{x:+.1f}".replace(".", ",").replace("-", "−")


def ddmm(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%d.%m.%y %H:%M")


def lines(xs):
    """three lines of the strategy: wins, small minuses (non-stop pnl ≤ 0), big stops — n (% of trades) · $; Σ."""
    w = [x for x in xs if x["pnl"] > 0]
    m = [x for x in xs if x["pnl"] <= 0 and x["kind"] != "stop"]
    s = [x for x in xs if x["kind"] == "stop"]
    n = max(len(xs), 1)
    return (f"{len(xs)} tr · W {len(w)} ({len(w) / n * 100:.0f} %) {f1(sum(x['pnl'] for x in w))} · m {len(m)} ({len(m) / n * 100:.0f} %) {f1(sum(x['pnl'] for x in m))} · "
            f"S {len(s)} ({len(s) / n * 100:.1f} %) {f1(sum(x['pnl'] for x in s))} · Σ {f1(sum(x['pnl'] for x in xs))}")


def wdir(year, w, g25, g26):
    if year == "2025":
        return f"{g25}/hist/{w}"
    return f"{g26}/fwd" if w == "fwd" else f"{g26}/hist/{w}"


def main():
    d17, g25, g26, outp = sys.argv[1:5]
    rows = collections.defaultdict(list)
    for y in ("2025", "2026"):
        for r in csv.DictReader(open(f"{d17}/rows-{y}.csv")):
            if r["cell"] != "none":
                continue
            x = dict(year=r["year"], base=r["base"], w=r["w"], sym=r["sym"], sig=int(r["sig"]), sig_abs=int(r["sig_abs"]), ent=int(r["ent"]), ext=int(r["ext"]),
                     kind=r["kind"], pnl=float(r["pnl"]))
            x["rl"] = x["kind"] == "stop" or x["pnl"] <= -10
            rows[x["base"]].append(x)
    cache = {}
    miss = collections.Counter()
    for b, rs in rows.items():
        for r in rs:
            d = f"{wdir(r['year'], r['w'], g25, g26)}/{BASES[b]}"
            if d not in cache:
                tr, st = {}, {}
                for t in csv.DictReader(open(f"{d}/short-trades.csv")):
                    tr[(t["sym"], int(t["sig_ms"]))] = (t["level"], int(t["entry_px_e8"]))
                for s in csv.DictReader(open(f"{d}/short-setup.csv")):
                    if s["role"] == "level":
                        st[(s["sym"], s["level"], int(s["sig_ms"]))] = (int(s["px_e8"]), int(s["from_ms"]))
                cache[d] = (tr, st)
            tr, st = cache[d]
            t = tr.get((r["sym"], r["sig"]))
            if t is None:
                miss[(b, "trade")] += 1
                r["lvl"] = r["epx"] = r["born"] = None
                continue
            s = st.get((r["sym"], t[0], r["sig"]))
            r["epx"] = t[1]
            if s is None:
                miss[(b, "setup")] += 1
                r["lvl"] = r["born"] = None
            else:
                r["lvl"] = s[0]
                r["born"] = s[1] + (r["sig_abs"] - r["sig"])      # window-relative ms → absolute
    o = [f"# TK-919 stage 0 — what the trades after a real loss on a coin are (K0, K5N; K0N context)\n",
         f"Same level = level price within {SAME_BPS:.0f} bps of the stopped trade's level price (all trades short: a lower level = the coin broke lower). "
         f"Missing joins: {dict(miss) if miss else 'none'}.\n"]
    W = o.append
    for b in ("K0", "K5N", "K0N"):
        rs = sorted(rows[b], key=lambda r: r["ent"])
        byc = collections.defaultdict(list)
        for r in rs:
            byc[r["sym"]].append(r)
        # pairs: every trade after an RL on the same coin (entry > RL exit), up to the next RL inclusive
        after7, first = [], []
        for sym, cr in byc.items():
            for i, a in enumerate(cr):
                if not a["rl"]:
                    continue
                k = 0
                for x in cr[i + 1:]:
                    if x["ent"] <= a["ext"]:
                        continue
                    k += 1
                    g = x["ent"] - a["ext"]
                    if k == 1:
                        first.append((a, x, k))
                    if g <= 7 * DAY:
                        after7.append((a, x, k))
        # ordinary comparison: first next trade after a NON-RL trade
        firstn = []
        for sym, cr in byc.items():
            for i, a in enumerate(cr):
                if a["rl"]:
                    continue
                for x in cr[i + 1:]:
                    if x["ent"] > a["ext"]:
                        firstn.append((a, x, 1))
                        break

        def rel(a, x):
            if a["lvl"] is None or x["lvl"] is None:
                return None
            return (x["lvl"] - a["lvl"]) / a["lvl"] * 1e4

        def cls(a, x):
            d = rel(a, x)
            if d is None:
                return "?"
            return "same" if abs(d) <= SAME_BPS else "lower" if d < 0 else "higher"

        def summ(ps):
            return lines([x for _, x, _ in ps])
        W(f"\n## {b}\n")
        W("Lines: W = wins n (% of trades) $, m = small minuses (non-stop, pnl ≤ 0) n (%) $, S = big stops n (%) $.\n")
        W("### Strategy cost lines by year (all base trades)\n")
        for y in ("2025", "2026"):
            W(f"- {y}: " + lines([r for r in rs if r["year"] == y]))
        W("- both: " + lines(rs))
        fid = {id(x) for _, x, _ in first}
        W("\n### First next trade after an RL vs all other base trades (same three lines)\n")
        W("| year | first next after RL (H20 set) | all other trades of the base | first next, gap < 7 d | first next, gap ≥ 7 d |\n|---|---|---|---|---|")
        for y in ("2025", "2026", "both"):
            yy = lambda x: y == "both" or x["year"] == y  # noqa: E731
            W(f"| {y} | {lines([x for _, x, _ in first if yy(x)])} | {lines([r for r in rs if yy(r) and id(r) not in fid])} "
              f"| {lines([x for a, x, _ in first if yy(x) and x['ent'] - a['ext'] < 7 * DAY])} | {lines([x for a, x, _ in first if yy(x) and x['ent'] - a['ext'] >= 7 * DAY])} |")
        W("")
        W("### First next trade after an RL vs first next trade after a non-RL trade, by gap (n · RL · stops · wins · Σ $)\n")
        W("| gap since exit | after RL (H20 set) | after a non-RL trade (ordinary) |\n|---|---|---|")
        for lo, hi, nm in ((0, 1, "< 1 d"), (1, 7, "1–7 d"), (7, 30, "7–30 d"), (30, 10 ** 6, "> 30 d"), (0, 10 ** 6, "all")):
            f = lambda ps: [p for p in ps if lo * DAY <= p[1]["ent"] - p[0]["ext"] < hi * DAY]  # noqa: E731
            W(f"| {nm} | {summ(f(first))} | {summ(f(firstn))} |")
        for y in ("2025", "2026"):
            fy = [p for p in first if p[1]["year"] == y]
            W(f"\n{y}: first next after RL " + summ(fy) + "; of them < 7 d " + summ([p for p in fy if p[1]["ent"] - p[0]["ext"] < 7 * DAY]) + ".")
        W("\n### Level of the next trade vs the stopped level (first next trade; n · RL · stops · wins · Σ $)\n")
        W("| relation | < 7 d | ≥ 7 d | all |\n|---|---|---|---|")
        for c in ("same", "lower", "higher", "?"):
            sel = [p for p in first if cls(p[0], p[1]) == c]
            W(f"| {c} | {summ([p for p in sel if p[1]['ent'] - p[0]['ext'] < 7 * DAY])} | {summ([p for p in sel if p[1]['ent'] - p[0]['ext'] >= 7 * DAY])} | {summ(sel)} |")
        bornb = [p for p in first if p[1]["born"] is not None and p[1]["born"] <= p[0]["ext"]]
        W(f"\nNext trade's level born before the stop exit (a level that already existed): {summ(bornb)}; born after: {summ([p for p in first if p[1]['born'] is not None and p[1]['born'] > p[0]['ext']])}.")
        W(f"\n### All trades within 7 d after an RL on the coin (1st, 2nd, … after it) — {summ(after7)}\n")
        for k in (1, 2, 3):
            sel = [p for p in after7 if (p[2] == k if k < 3 else p[2] >= 3)]
            W(f"- {'1st' if k == 1 else '2nd' if k == 2 else '3rd +'}: {summ(sel)}")
        def born_s(a, x):
            if x["born"] is None:
                return "?"
            return "before RL exit" if x["born"] <= a["ext"] else f"+{(x['born'] - a['ext']) / H:.0f} h"
        W("\n| coin | RL exit · $ · kind | RL level | # after | entry | gap h | level | Δ level bps | relation | level born | $ | exit |")
        W("|---|---|---|---|---|---|---|---|---|---|---|---|")
        for a, x, k in sorted(after7, key=lambda p: p[1]["ent"]):
            d = rel(a, x)
            W(f"| {a['sym'][:-4]} | {ddmm(a['ext'])} · {f1(a['pnl'])} · {a['kind']} | {a['lvl'] / 1e8 if a['lvl'] else '?'} | {k} | {ddmm(x['ent'])} | {(x['ent'] - a['ext']) / H:.1f} "
              f"| {x['lvl'] / 1e8 if x['lvl'] else '?'} | {'?' if d is None else f'{d:+.0f}'.replace('-', '−')} | {cls(a, x)} "
              f"| {born_s(a, x)} "
              f"| {f1(x['pnl'])} | {x['kind']} |")
    open(outp, "w").write("\n".join(o) + "\n")
    print("\n".join(o))


if __name__ == "__main__":
    main()
