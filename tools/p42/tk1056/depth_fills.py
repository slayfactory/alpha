#!/usr/bin/env python3
"""TK-1056 v3: the re-sell fills of `fills_rows.csv` (depth.py) — fill time split, placement-latency lines, flat-at-fill share, money per fill with a 7-day block bootstrap.
A description of price paths on stored rows and stored ticks (no engine cell, no P&L of the engine): money per fill is a MODEL line (first passage of a fixed stop / take pair, 60-minute close for the open ones, minus the round trip).

Fill lines (depth.py `fills`): touch = the first print strictly above the anchor; through2 = strictly above anchor x (1 + 2 bps); lat1 / lat5 = touch rule but the order exists from 1 s / 5 s after the break print.
Pairs (s above the fill, t below): P1 (1.0 %, 1.0 %), P2 (0.5 %, 1.0 %), P3 (1.0 %, 2.0 %), P4 (0.5 %, 2.0 %). Driftless take-first share = s / (s + t) = 50 / 33 / 33 / 20 %.
Money per fill, bps of the position = take: + t, stop: - s, open: the 60-minute close of the short, each less the round trip 6 bps (Bybit VIP 3 maker 1.4 + taker 3.5 + 1 slip, rounded up; model).

  python depth_fills.py <fills_rows.csv> <out.md>     (stdlib + numpy; one process)
"""
import csv
import sys

import numpy as np

SRC, OUT = sys.argv[1], sys.argv[2]
RT = 6.0
PAIRS = (("P1", "1.0_1.0", 1.0, 1.0), ("P2", "0.5_1.0", 0.5, 1.0), ("P3", "1.0_2.0", 1.0, 2.0), ("P4", "0.5_2.0", 0.5, 2.0))
ANCH = ("p0", "p0.1", "p0.3", "p0.5", "p0.75", "n0.5", "n1")
ALAB = {"p0": "A0 level", "p0.1": "A1 10 bps", "p0.3": "A2 30 bps", "p0.5": "A3 50 bps", "p0.75": "A4 75 bps", "n0.5": "N1 0.5 NATR", "n1": "N2 1.0 NATR"}
LINES = ("touch", "through2", "lat1", "lat5")
rng = np.random.default_rng(1056)


def load():
    R = []
    for r in csv.DictReader(open(SRC, encoding="utf-8")):
        d = dict(kind=r["kind"], sym=r["sym"], ent=int(r["ent"]), b=r["b"], tb=int(r["tb"]), anchor=r["anchor"], line=r["line"], filled=int(r["filled"]))
        d["ext"] = int(r["base_ext"]) if r["base_ext"] else None
        d["blk"] = d["ent"] // (7 * 86_400_000)
        if d["filled"]:
            d["tfill"] = float(r["tfill"])
            d["dep"] = float(r["dep"])
            d["term"] = float(r["term"])
            for _, k, _, _ in PAIRS:
                d["o" + k] = r["o" + k]
        R.append(d)
    return R


def money(f, k, s, t):
    o = f["o" + k]
    return (t * 100.0 if o == "take" else -s * 100.0 if o == "stop" else f["term"] * 100.0) - RT


def boot(vals, blks):
    """mean and 90 % band of a 7-day block bootstrap (1000 draws)"""
    if len(vals) < 10:
        return "—"
    ub = sorted(set(blks))
    ix = {b: i for i, b in enumerate(ub)}
    n, sm = np.zeros(len(ub)), np.zeros(len(ub))
    for v, b in zip(vals, blks):
        n[ix[b]] += 1
        sm[ix[b]] += v
    out = []
    for _ in range(1000):
        s = rng.integers(0, len(ub), len(ub))
        out.append(sm[s].sum() / n[s].sum())
    return f"{sm.sum() / n.sum():+.1f} [{np.percentile(out, 5):+.1f}, {np.percentile(out, 95):+.1f}]"


def tf(F, k):
    st = sum(1 for f in F if f["o" + k] == "stop")
    tk = sum(1 for f in F if f["o" + k] == "take")
    op = len(F) - st - tk
    return (f"{100 * tk / (st + tk):.0f} % ({tk}/{st + tk}; {op} open)" if st + tk else "—")


def main():
    R = load()
    o = ["# TK-1056 v3: fills by line, fill time, flat-at-fill (a description of price paths after a 1.0 % / 2 NATR break; model money line; stored rows and ticks, no engine cell)\n",
         "Lines: touch = first print strictly above the anchor; through2 = above the anchor + 2 bps; lat1 / lat5 = touch rule, order exists from 1 s / 5 s after the break print. Pairs P1 (s 1 %, t 1 %), P2 (0.5, 1), P3 (1, 2), P4 (0.5, 2); driftless take-first 50 / 33 / 33 / 20 %. Money per fill: bps of the position, take + t, stop − s, open = the 60-minute close, less 6 bps round trip (model). Band = 90 % of a 7-day block bootstrap.\n"]

    def sel(kind, b, anchor, line, filled_only=True):
        return [x for x in R if x["kind"] == kind and x["b"] == b and x["anchor"] == anchor and x["line"] == line and (x["filled"] or not filled_only)]

    # F1 fill rate and time
    o.append("## F1. Fill rate and fill time after the break print (touch line; b = 1.0 %, W = 60): share of the breaks that fill, and when\n")
    o.append("| anchor | group | breaks | filled | fills ≤ 1 s | fills ≤ 5 s | fills > 5 s | fill time p50 s |\n|---|---|---|---|---|---|---|---|")
    for a in ANCH[:5]:
        for kind in ("real", "twin"):
            A = sel(kind, "1.0", a, "touch", False)
            F = [x for x in A if x["filled"]]
            if not A:
                continue
            tt = [x["tfill"] for x in F]
            o.append(f"| {ALAB[a]} | {kind} | {len(A)} | {len(F)} ({100 * len(F) / len(A):.0f} %) | {sum(1 for v in tt if v <= 1)} ({100 * sum(1 for v in tt if v <= 1) / max(len(tt), 1):.0f} %) | {sum(1 for v in tt if v <= 5)} ({100 * sum(1 for v in tt if v <= 5) / max(len(tt), 1):.0f} %) | {sum(1 for v in tt if v > 5)} | {np.percentile(tt, 50) if tt else float('nan'):.1f} |")
    o.append("")
    # F2 lines
    o.append("## F2. By fill line (real, b = 1.0 %): fills, P1 / P2 take-first share (win rate of the resolved; open apart), money per fill P1 (bps, model) with the band, and the twin's P1 take-first\n")
    o.append("| anchor | line | breaks | filled | P1 take-first | P2 take-first | P3 take-first | P4 take-first | money P1 bps | money P2 / P3 / P4 bps (means) | twin P1 take-first |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for a in ANCH[:5]:
        for ln in LINES:
            A = sel("real", "1.0", a, ln, False)
            F = [x for x in A if x["filled"]]
            T = sel("twin", "1.0", a, ln)
            if not F:
                o.append(f"| {ALAB[a]} | {ln} | {len(A)} | 0 | — | — | — | — | — | — | — |")
                continue
            mv = [money(f, "1.0_1.0", 1.0, 1.0) for f in F]
            mp = " / ".join("%+.1f" % np.mean([money(f, k, s_, t_) for f in F]) for _, k, s_, t_ in PAIRS[1:])
            o.append(f"| {ALAB[a]} | {ln} | {len(A)} | {len(F)} | {tf(F, '1.0_1.0')} | {tf(F, '0.5_1.0')} | {tf(F, '1.0_2.0')} | {tf(F, '0.5_2.0')} | {boot(mv, [f['blk'] for f in F])} | {mp} | {tf(T, '1.0_1.0')} |")
    o.append("")
    # F3 split by fill time
    o.append("## F3. The fill-time split (touch line, real, b = 1.0 %): fills ≤ 5 s after the break print (the wick) against > 5 s; take-first shares and money per fill P1\n")
    o.append("| anchor | split | fills | P1 take-first | P2 take-first | P3 take-first | P4 take-first | money P1 bps | 60-min close of the short, mean % |\n|---|---|---|---|---|---|---|---|---|")
    for a in ANCH[:5]:
        F = sel("real", "1.0", a, "touch")
        for nm, g in (("≤ 5 s", [f for f in F if f["tfill"] <= 5]), ("> 5 s", [f for f in F if f["tfill"] > 5])):
            if not g:
                o.append(f"| {ALAB[a]} | {nm} | 0 | — | — | — | — | — | — |")
                continue
            mv = [money(f, "1.0_1.0", 1.0, 1.0) for f in g]
            o.append(f"| {ALAB[a]} | {nm} | {len(g)} | {tf(g, '1.0_1.0')} | {tf(g, '0.5_1.0')} | {tf(g, '1.0_2.0')} | {tf(g, '0.5_2.0')} | {boot(mv, [f['blk'] for f in g])} | {np.mean([f['term'] for f in g]):+.2f} |")
    o.append("\nTwin, same split (touch line, P1 take-first, fills):\n")
    o.append("| anchor | ≤ 5 s | > 5 s |\n|---|---|---|")
    for a in ANCH[:5]:
        F = sel("twin", "1.0", a, "touch")
        g1, g2 = [f for f in F if f["tfill"] <= 5], [f for f in F if f["tfill"] > 5]
        o.append(f"| {ALAB[a]} | {len(g1)}: {tf(g1, '1.0_1.0')} | {len(g2)}: {tf(g2, '1.0_1.0')} |")
    o.append("")
    # F4 flat at fill
    o.append("## F4. Flat at the fill (the engine is one position, first-come): share of fills that fall AFTER the base trade has closed (break print + fill time ≥ the base exit); real, b = 1.0 %\n")
    o.append("| anchor | line | fills | flat at the fill | open: base still in the trade | fills ≤ 5 s that are flat |\n|---|---|---|---|---|---|")
    for a in ANCH[:5]:
        for ln in ("touch", "lat1"):
            F = sel("real", "1.0", a, ln)
            if not F:
                continue
            flat = [f for f in F if f["tb"] + f["tfill"] * 1000 >= f["ext"]]
            fast = [f for f in F if f["tfill"] <= 5]
            ff = [f for f in fast if f["tb"] + f["tfill"] * 1000 >= f["ext"]]
            o.append(f"| {ALAB[a]} | {ln} | {len(F)} | {len(flat)} ({100 * len(flat) / len(F):.0f} %) | {len(F) - len(flat)} | {len(ff)} of {len(fast)} |")
    br = {}
    for x in R:
        if x["kind"] == "real" and x["b"] == "1.0" and x["anchor"] == "p0" and x["line"] == "touch":
            br[(x["sym"], x["ent"])] = x
    gap = [(x["ext"] - x["tb"]) / 60000.0 for x in br.values()]
    o.append(f"\nBase trade exit against the break print (real breaks {len(br)}): the base trade is already closed when the break print arrives in {sum(1 for g in gap if g <= 0)} breaks ({100 * sum(1 for g in gap if g <= 0) / len(gap):.0f} %); minutes from the break print to the base exit p25 / p50 / p75: {np.percentile(gap, 25):.1f} / {np.percentile(gap, 50):.1f} / {np.percentile(gap, 75):.1f}.\n")
    # F5 2N
    o.append("## F5. Side family: the 2 NATR break (real and twin, touch line, P1): fills, ≤ 5 s share, P1 take-first, money per fill\n")
    o.append("| anchor | group | breaks | filled | ≤ 5 s | P1 take-first | money P1 bps |\n|---|---|---|---|---|---|---|")
    for a in ANCH:
        for kind in ("real", "twin"):
            A = sel(kind, "2N", a, "touch", False)
            F = [x for x in A if x["filled"]]
            if not A:
                continue
            mv = [money(f, "1.0_1.0", 1.0, 1.0) for f in F]
            o.append(f"| {ALAB[a]} | {kind} | {len(A)} | {len(F)} | {sum(1 for f in F if f['tfill'] <= 5)} | {tf(F, '1.0_1.0') if F else '—'} | {boot(mv, [f['blk'] for f in F]) if F else '—'} |")
    # F6 month by month: the metric of the wins vessel and the money line, negative months against a constant-edge null, heterogeneity (critic FIX 8)
    o.append("\n## F6. Month by month (real, b = 1.0 %, P1; months with ≥ 10 fills; entry month of the setup): the monthly money per fill, the count of negative months against what a CONSTANT edge would give by sampling alone, and a heterogeneity test (the spread of the monthly means against the spread sampling alone gives)\n")
    o.append("Null: every month's fills are centred on the pooled mean and resampled within the month (2000 draws): same within-month spread, no month-to-month difference. «negative months, null» = the mean count of months below zero under that null (and the share of draws with at least the observed count); «heterogeneity p» = the share of draws whose sum of n_m × (monthly mean − pooled mean)² is at least the observed.\n")
    o.append("| anchor | line | months read | fills | pooled mean bps | negative months (observed) | negative months, null mean [share of draws ≥ observed] | worst month bps | best month share of the sum of monthly means | win rate (P1 take-first) months ≥ 50 % | heterogeneity p |\n|---|---|---|---|---|---|---|---|---|---|---|")
    import datetime as dt
    for a in ANCH[:5]:
        for ln in ("touch", "lat1"):
            F = sel("real", "1.0", a, ln)
            by = {}
            for f in F:
                mo = dt.datetime.fromtimestamp(f["ent"] / 1000, dt.timezone.utc).strftime("%Y-%m")
                by.setdefault(mo, []).append(f)
            by = {m: v for m, v in by.items() if len(v) >= 10}
            if len(by) < 6:
                continue
            vals = {m: np.array([money(f, "1.0_1.0", 1.0, 1.0) for f in v]) for m, v in by.items()}
            wins = {m: (sum(1 for f in v if f["o1.0_1.0"] == "take"), sum(1 for f in v if f["o1.0_1.0"] in ("take", "stop"))) for m, v in by.items()}
            allv = np.concatenate(list(vals.values()))
            g = allv.mean()
            mm = {m: v.mean() for m, v in vals.items()}
            neg = sum(1 for v in mm.values() if v < 0)
            V = sum(len(vals[m]) * (mm[m] - g) ** 2 for m in vals)
            cn, ch, nn = [], 0, 0
            for _ in range(2000):
                ms = []
                Vs = 0.0
                for m, v in vals.items():
                    r_ = rng.choice(v - mm[m] + g, size=len(v), replace=True)
                    ms.append(r_.mean())
                    Vs += len(v) * (r_.mean() - g) ** 2
                cn.append(sum(1 for x in ms if x < 0))
                ch += Vs >= V
            pos = [v for v in mm.values() if v > 0]
            share = f"{100 * max(pos) / sum(pos):.0f} %" if pos else "—"
            o.append(f"| {ALAB[a]} | {ln} | {len(by)} | {len(allv)} | {g:+.1f} | {neg} | {np.mean(cn):.1f} [{100 * np.mean([c >= neg for c in cn]):.0f} %] | {min(mm.values()):+.0f} ({min(mm, key=mm.get)}) | {share} | {sum(1 for m in wins if wins[m][1] and wins[m][0] / wins[m][1] >= 0.5)} of {len(wins)} | {ch / 2000:.2f} |")
    o.append("\nThe null column moves with the pooled mean: a constant +7 bps edge gives about 6 negative months of 15 by sampling alone, a constant −12 bps about 11; a count of negative months is read against its own null column, never against a fixed number.\n")
    open(OUT, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print(f"wrote {OUT}: {len(R)} fill records")


if __name__ == "__main__":
    main()
