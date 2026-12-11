#!/usr/bin/env python3
"""TK-992 step 3b: S2 facts (counts only) + the 70 fat of TK-990 one by one, from count.json and TK-990 paths. Run on srv: python3 report2.py"""
import json, collections
D = json.load(open("/data/tk992/out/count.json"))
rows = [r for r in D["rows"] if "bad" not in r]
paths = {}
for i in (0, 1):
    for l in open(f"/data/tk990/out/paths-{i}.jsonl"):
        r = json.loads(l)
        paths[(r["w"], r["sym"], r["sig"])] = r
FAT = 670.0


def stratum(r):
    if r["depth"] is None:
        return "NA"
    return "S1" if r["depth"] <= r["tol"] else ("S2a" if r["depth_bps"] <= 5 else "S2b")


for line in ("K0N", "K5N"):
    rr = [r for r in rows if r["line"] == line]
    print(f"\n=== {line}: Return exits {len(rr)}; reach >= {FAT:.0f} bps beyond L within 60 min AFTER our exit (of 100), by stratum and year")
    for s in ("S1", "S2a", "S2b", "all"):
        for yr in ("2025", "2026", "all"):
            x = [r for r in rr if (s == "all" or stratum(r) == s) and (yr == "all" or r["yr"] == yr) and r["post60_bps"] is not None]
            k = sum(1 for r in x if r["post60_bps"] >= FAT)
            print(f"  {s:4s} {yr:4s} n {len(x):4d}  fat-after-exit {k:3d}  = {100*k/max(1,len(x)):.1f} of 100   (base: 9.8 of 100 confirmed breaks)")
    # eligible (engine) among those
    el = [r for r in rr if stratum(r) == "S1" and r["gap5"] is not None]
    print("  engine-eligible S1a (later signal >= exit + 5 min):", len(el), "; fat-after-exit among them:", sum(1 for r in el if (r["post60_bps"] or 0) >= FAT))
    # the fat of TK-990 one by one (P_L, this line traded, fc = 1)
    fat = []
    for r in rr:
        pr = paths.get((r["w"], r["sym"], r["sig_abs"]))
        if pr and pr.get("block") == "T" and pr.get("cls") != "D" and (pr.get("mfe_b") or {}).get("60", 0) >= FAT:
            fat.append((r, pr))
    # fat traded by this line but NOT exited by Return (other kinds): counted from paths
    allfat = [pr for pr in paths.values() if pr.get("block") == "T" and pr.get("cls") != "D" and (pr.get("mfe_b") or {}).get("60", 0) >= FAT and (pr.get("money", {}).get(line) or {}).get("fc") == 1]
    kinds = collections.Counter((pr["money"][line]["kind"]) for pr in allfat)
    print(f"  fat traded by {line} (TK-990 block T, fc = 1): {len(allfat)}; exit kinds {dict(kinds)}; of them Return exits in windows y08 … n1: {len(fat)}")
    c = collections.Counter(stratum(r) + ("a" if (stratum(r) == 'S1' and r['gap5'] is not None) else "") for r, _ in fat)
    print("  those Return-exit fat by stratum:", dict(c), "; later signal >= 5 min:", sum(1 for r, _ in fat if r["gap5"] is not None))
    if line == "K0N":
        print("  one by one (sym w mo | stratum | depth_bps at exit | hold s | exit→far? mfe_b60 | later signal gap s):")
        for r, pr in sorted(fat, key=lambda t: -t[1]["mfe_b"]["60"]):
            print(f"   {r['sym']:12s} {r['w']} {r['mo']} | {stratum(r):3s} | {r['depth_bps'] if r['depth_bps'] is None else round(r['depth_bps'],1)} | {(r['ext']-r['ent'])//1000} | {pr['mfe_b']['60']:.0f} | {None if r['gap'] is None else r['gap']//1000}")
