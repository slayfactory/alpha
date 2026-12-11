#!/usr/bin/env python3
"""TK-990 § 6 + § 10 item 1: class x vessel table (traded fc = 1 breakouts per line: wins / small minuses / stops, n and pp a month, T25 / T26), the four pictures per 100,
how often (fat per month, traded or not and why). Writes class_vessel_month.csv (n per class x outcome x month x line).
  python3 report.py <out dir> <T_bps>"""
import collections
import csv
import datetime as dt
import glob
import json
import sys

SUB = {"T": ("2025-07-01", "2026-11-13"), "T25": ("2025-07-01", "2025-12-31"), "T26": ("2026-01-01", "2026-11-13")}


def months(a, b):
    return ((dt.date.fromisoformat(b) - dt.date.fromisoformat(a)).days + 1) / 30.4375


def outcome(m):
    return "win" if m["cl"] == "win" else "stop" if m["cl"] == "stop" else "small_minus"


def pic(r):
    """the four pictures (flags over the exclusive classes)"""
    out = []
    if r["cls"] == "A":
        out.append("P1")
    if r.get("adv_far"):
        out.append("P2")
    if r["cls"] == "B":
        out.append("P3")
    if r["cls"] == "D" and r["sub"] == "D2" or (r["cls"] == "C" and "C_re" in r["sub"]):
        out.append("P4")
    return out


def main(d, tb):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    R = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut")]
    print("outcome kinds (cl):", dict(collections.Counter(m["cl"] for r in R for m in r["money"].values())))
    # class x vessel
    rows = []
    for line in ("K0N", "K5N"):
        for sub, (a, b) in SUB.items():
            mo = months(a, b)
            T = [(r, r["money"][line]) for r in R if line in r["money"] and r["money"][line]["fc"] == 1 and a <= r["day"] <= b]
            for cls in ("A", "B", "C", "D"):
                x = [(r, m) for r, m in T if r["cls"] == cls]
                cell = {"line": line, "sub": sub, "cls": cls, "n": len(x)}
                for o in ("win", "small_minus", "stop"):
                    y = [m for r, m in x if outcome(m) == o]
                    cell[o] = f"{len(y)} / {sum(m['pnl'] for m in y) / 2500 / mo * 100:+.2f}"
                rows.append(cell)
    print("class x vessel (fc=1, n / pp a month):")
    for c in rows:
        if c["sub"] == "T":
            print(" ", c["line"], c["cls"], "n", c["n"], "win", c["win"], "small-", c["small_minus"], "stop", c["stop"])
    for c in rows:
        if c["sub"] != "T" and c["line"] == "K0N":
            print(" ", c["sub"], c["cls"], "n", c["n"], "win", c["win"], "small-", c["small_minus"], "stop", c["stop"])
    # monthly csv
    cnt = collections.Counter()
    for r in R:
        for ln, m in r["money"].items():
            if m["fc"] == 1:
                cnt[(ln, r["mo"], r["cls"], outcome(m))] += 1
    with open(f"{d}/class_vessel_month.csv", "w", newline="") as fh:
        w = csv.writer(fh); w.writerow(["line", "month", "class", "outcome", "n"])
        for k, v in sorted(cnt.items()):
            w.writerow(list(k) + [v])
    # four pictures per 100 of readable (all, and traded K0N fc=1)
    N = len(R)
    pc = collections.Counter(p for r in R for p in pic(r))
    print(f"four pictures per 100 readable (n={N}):", {k: round(v / N * 100, 1) for k, v in sorted(pc.items())}, "n", dict(pc))
    adv = collections.Counter(("C+adv" if r["cls"] == "C" else "D1+adv" if r["sub"] == "D1" else r["cls"] + "+adv") for r in R if r.get("adv_far"))
    print("P2 split:", dict(adv), " A_near:", sum(1 for r in R if r.get("a_near")), "of A", sum(1 for r in R if r["cls"] == "A"))
    for p in ("P1", "P2", "P3", "P4"):
        tr = [r["money"]["K0N"] for r in R if p in pic(r) and "K0N" in r["money"] and r["money"]["K0N"]["fc"] == 1]
        print(" ", p, "K0N fc=1 traded", len(tr), dict(collections.Counter(outcome(m) for m in tr)), "mean net bps", round(sum(m["net_bps"] for m in tr) / max(1, len(tr)), 1))
    # how often
    B = [r for r in R if r.get("tc") is not None and r.get("mfe_b")]
    fat = [r for r in B if r["mfe_b"]["60"] >= tb]
    mon = collections.Counter(r["mo"] for r in fat)
    allm = sorted({r["mo"] for r in R})
    print("fat per month (n months with data %d): >=1: %d, >=3: %d, >=5: %d; per month mean %.1f" % (len(allm), sum(1 for m in allm if mon[m] >= 1), sum(1 for m in allm if mon[m] >= 3), sum(1 for m in allm if mon[m] >= 5), len(fat) / len(allm)))
    per = collections.Counter()
    for r in fat:
        if r["po"]:
            per["not traded (P_O)"] += 1
        else:
            fc = [m["fc"] for m in r["money"].values()]
            per["traded fc=1" if 1 in fc else "traded busy fc=0"] += 1
    print("fat 96 by what we did:", dict(per), " of all confirmed:", dict(collections.Counter("P_O" if r["po"] else "P_L" for r in B)))
    print("per 100 confirmed breaks: fat %.1f (P_L %.1f, P_O %.1f)" % (len(fat) / len(B) * 100, sum(1 for r in fat if not r["po"]) / max(1, sum(1 for r in B if not r["po"])) * 100, sum(1 for r in fat if r["po"]) / max(1, sum(1 for r in B if r["po"])) * 100))
    # fat traded: result
    ft = [(r, r["money"]["K0N"]) for r in fat if "K0N" in r["money"] and r["money"]["K0N"]["fc"] == 1]
    print("fat traded K0N fc=1 n", len(ft), dict(collections.Counter(outcome(m) for _, m in ft)), "mean net bps", round(sum(m["net_bps"] for _, m in ft) / max(1, len(ft)), 1))


if __name__ == "__main__":
    main(sys.argv[1], float(sys.argv[2]))
