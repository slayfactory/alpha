#!/usr/bin/env python3
"""TK-1029 «Long retests (owner 12.12)»: descriptive count on kb/task/TK-1029/retests.csv (615 base trades, no engine run).

Duration (a) = t_leave - t_in (s): band entry -> first leave (held: the 0,3 % turn down from the running peak; failed: the first tick above L x 1,005).
Depth (b)    = peak_vs_level_pct (retest peak vs the level L, %); by construction held < +0,5, failed >= ~+0,44 (the class is cut at the band top).
Only n and means of price windows (no medians, no P&L). Usage: python -I longretest.py [retests.csv]  (pure csv, no pandas)
"""
import csv
import sys
from collections import Counter

PATH = sys.argv[1] if len(sys.argv) > 1 else "kb/task/TK-1029/retests.csv"
rows = [r for r in csv.DictReader(open(PATH)) if r["cls"] in ("held", "failed")]
for r in rows:
    r["dur"] = (int(r["t_leave"]) - int(r["t_in"])) / 1000.0
    r["depth"] = float(r["peak_vs_level_pct"])
    r["open"] = int(r["t_in"]) < int(r["ext"])  # retest started while our trade was still open
    for c in ("r4_max", "r24_max", "r24_min", "post24_min"):
        r[c] = float(r[c])

DUR = [("0-1 s", 0, 1), ("1-5 s", 1, 5), ("5-15 s", 5, 15), ("15-60 s", 15, 60), (">=60 s", 60, 1e9)]
DEP = [("< -0,2", -9, -0.2), ("-0,2..-0,1", -0.2, -0.1), ("-0,1..0", -0.1, 0.0), ("0..+0,2", 0.0, 0.2), ("+0,2..+0,44", 0.2, 0.44), (">= +0,44", 0.44, 9)]


def mean(v):
    return sum(v) / len(v) if v else float("nan")


def fx(x):
    return "-" if x != x else f"{x:+.2f}".replace(".", ",")


def table(title, key, bins):
    print(f"\n{title}")
    print("| bin | n held | n failed | share failed | held: r24_min mean % | held: post24_min mean % | failed: r4_max mean % | failed: r24_max mean % | held rt/trail/stop | failed rt/trail/stop |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for name, lo, hi in bins + [("all", -1e9, 1e9)]:
        S = [r for r in rows if lo <= r[key] < hi]
        H = [r for r in S if r["cls"] == "held"]
        F = [r for r in S if r["cls"] == "failed"]
        kh, kf = Counter(r["kind"] for r in H), Counter(r["kind"] for r in F)
        share = f"{100.0 * len(F) / len(S):.1f} %".replace(".", ",") if S else "-"
        print(f"| {name} | {len(H)} | {len(F)} | {share} | {fx(mean([r['r24_min'] for r in H]))} | {fx(mean([r['post24_min'] for r in H]))} | "
              f"{fx(mean([r['r4_max'] for r in F]))} | {fx(mean([r['r24_max'] for r in F]))} | {kh['rt']}/{kh['trail']}/{kh['stop']} | {kf['rt']}/{kf['trail']}/{kf['stop']} |")


table("(a) time in the retest band, band entry -> first leave", "dur", DUR)
table("(b) depth: retest peak vs the level (peak_vs_level_pct, %)", "depth", DEP)

print("\nControl: run-up after the retest peak, all held vs all failed (mean %, n)")
for c in ("held", "failed"):
    S = [r for r in rows if r["cls"] == c]
    print(f"{c}: n {len(S)}, dur mean {mean([r['dur'] for r in S]):.1f} s, r4_max mean {fx(mean([r['r4_max'] for r in S]))}, r24_max mean {fx(mean([r['r24_max'] for r in S]))}, "
          f"r24_min mean {fx(mean([r['r24_min'] for r in S]))}")
print("by period (held/failed):", {p: (sum(1 for r in rows if r["period"] == p and r["cls"] == "held"), sum(1 for r in rows if r["period"] == p and r["cls"] == "failed")) for p in sorted({r["period"] for r in rows})})
print("retest while our trade open (held/failed):", sum(1 for r in rows if r["open"] and r["cls"] == "held"), sum(1 for r in rows if r["open"] and r["cls"] == "failed"))

print("\nCutoff T: exit at T s after band entry if the price is still in the band")
for label, sub in (("all 367", rows), ("retest while open (keep) 72", [r for r in rows if r["open"]]), ("retest after our exit (add) 295", [r for r in rows if not r["open"]])):
    nh, nf = sum(1 for r in sub if r["cls"] == "held"), sum(1 for r in sub if r["cls"] == "failed")
    print(f"\n{label}: held {nh}, failed {nf}")
    print("| T | held lost (dur > T) | failed caught (dur > T) | failed not caught (dur <= T) | share failed among still in band | caught failed r4_max mean % | lost held r4_max mean % |")
    print("|---|---|---|---|---|---|---|")
    for T in (0.0, 1, 2, 5, 10, 15, 30, 58, 60):
        H = [r for r in sub if r["cls"] == "held" and r["dur"] > T]
        F = [r for r in sub if r["cls"] == "failed" and r["dur"] > T]
        sh = f"{100.0 * len(F) / (len(F) + len(H)):.1f} %".replace(".", ",") if (F or H) else "-"
        print(f"| {T:g} s | {len(H)} of {nh} | {len(F)} of {nf} | {nf - len(F)} | {sh} | {fx(mean([r['r4_max'] for r in F]))} | {fx(mean([r['r4_max'] for r in H]))} |")

print("\nTails (a group result = the list + the mean without its top 3):")
for c in ("held", "failed"):
    v = sorted((r["r4_max"] for r in rows if r["cls"] == c), reverse=True)
    print(f"{c} r4_max: n {len(v)}, mean {fx(mean(v))}, without top 3 {fx(mean(v[3:]))}, top 5 {[round(x, 1) for x in v[:5]]}")
v = sorted((r["r4_max"] for r in rows if r["cls"] == "failed"), reverse=True)
print("failed r4_max all 33:", [round(x, 1) for x in v])
big = [r for r in rows if r["dur"] >= 60]
print("dur >= 60 s by period (held/failed):", {p: (sum(1 for r in big if r["period"] == p and r["cls"] == "held"), sum(1 for r in big if r["period"] == p and r["cls"] == "failed")) for p in sorted({r["period"] for r in rows})})
print("dur >= 60 s failed:", [(r["sym"], r["period"], round(r["dur"]), r["kind"], r["open"], r["r4_max"]) for r in big if r["cls"] == "failed"])
print("failed with retest while open:", [(r["sym"], round(r["dur"], 1), r["kind"], r["r4_max"]) for r in rows if r["cls"] == "failed" and r["open"]])
print("held dur >= 60 s: r4_max mean", fx(mean([r["r4_max"] for r in big if r["cls"] == "held"])), "r24_max mean", fx(mean([r["r24_max"] for r in big if r["cls"] == "held"])))

print("\nExtra reading (c), not asked: minutes from the break to the band entry (t_in - t_break), n held / n failed / share failed")
for r in rows:
    r["lag"] = (int(r["t_in"]) - int(r["t_break"])) / 60000.0
for name, lo, hi in [("<1 min", 0, 1), ("1-5 min", 1, 5), ("5-15 min", 5, 15), ("15-30 min", 15, 30), (">=30 min", 30, 1e9)]:
    S = [r for r in rows if lo <= r["lag"] < hi]
    nh, nf = sum(1 for r in S if r["cls"] == "held"), sum(1 for r in S if r["cls"] == "failed")
    print(f"| {name} | {nh} | {nf} | {100.0 * nf / len(S) if S else 0:.1f} % |")
print("APRUSDT 2025 lag min:", [round(r["lag"], 1) for r in rows if r["sym"] == "APRUSDT" and r["period"] == "2025"])
for c in ("held", "failed"):
    n20 = sum(1 for r in rows if r["cls"] == c and r["r4_max"] >= 20)
    print(f"{c}: r4_max >= 20 %: {n20} of {sum(1 for r in rows if r['cls'] == c)}")

print("\nAPRUSDT 08.11.2025 (R3):")
for r in rows:
    if r["sym"] == "APRUSDT" and r["period"] == "2025":
        print(f"cls {r['cls']}, dur {r['dur']:.1f} s, depth {r['depth']:+.3f} %, kind {r['kind']}, retest while open {r['open']}, r4_max {r['r4_max']}, r24_max {r['r24_max']}")
        for name, lo, hi in DUR:
            if lo <= r["dur"] < hi:
                print("duration bin", name)
        for name, lo, hi in DEP:
            if lo <= r["depth"] < hi:
                print("depth bin", name)
