#!/usr/bin/env python3
"""TK-990 critic round 2 (d, a, c): printed with the thresholds, before any feature — the fat set's concentration (days, coins, top-3-day share), classes per 100
against the barrier base, fat by class, the § 5 denominators. Fat = MFE_b60 >= T_bps (PS-1362 value, passed in).
  python3 fatset.py <out dir> <T_bps>"""
import collections
import datetime as dt
import glob
import json
import sys


def main(d, tb):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    R = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut")]
    B = [r for r in R if r.get("tc") is not None and r.get("mfe_b")]
    fat = [r for r in B if r["mfe_b"]["60"] >= tb]
    out = {"readable": len(R), "confirmed": len(B), "D_never_broke": len(R) - len(B), "fat": len(fat), "not_fat_confirmed": len(B) - len(fat), "fat_PL": sum(1 for r in fat if not r["po"]), "fat_PO": sum(1 for r in fat if r["po"])}
    day = lambda r: dt.datetime.fromtimestamp(r["tc"] / 1000, dt.timezone.utc).date().isoformat()
    dd = collections.Counter(day(r) for r in fat)
    cc = collections.Counter(r["sym"] for r in fat)
    out["fat_days"], out["fat_coins"] = len(dd), len(cc)
    out["fat_top3_days"] = dd.most_common(3)
    out["fat_top3_day_share"] = round(sum(v for _, v in dd.most_common(3)) / len(fat), 3)
    out["fat_top3_coins"] = cc.most_common(3)
    out["fat_top3_coin_share"] = round(sum(v for _, v in cc.most_common(3)) / len(fat), 3)
    out["fat_months"] = dict(sorted(collections.Counter(r["mo"] for r in fat).items()))
    cls = collections.Counter(r["cls"] for r in R)
    out["classes_per_100_of_readable"] = {k: round(v / len(R) * 100, 1) for k, v in sorted(cls.items())}
    out["classes_n"] = dict(sorted(cls.items()))
    out["AB_per_100_of_confirmed"] = round(sum(1 for r in B if r["cls"] in "AB") / len(B) * 100, 1)
    out["C_per_100_of_confirmed"] = round(sum(1 for r in B if r["cls"] == "C") / len(B) * 100, 1)
    out["barrier_base_A_B_per_100"] = round(0.30 / 2.15 * 100, 1)       # driftless path from +c: P(far (2 NATR on = 1.85 NATR above +c) before fail (0.30 NATR down to -c)) = 0.30 / 2.15 (critic round 2)
    out["fat_by_class"] = dict(collections.Counter(r["cls"] for r in fat))
    out["fat_share_by_class_pct"] = {k: round(sum(1 for r in fat if r["cls"] == k) / max(1, sum(1 for r in B if r["cls"] == k)) * 100, 1) for k in "ABC"}
    out["C_plus_n"] = sum(1 for r in B if r["cls"] == "C" and "C+" in r["sub"])
    out["C_re_n"] = sum(1 for r in B if r["cls"] == "C" and "C_re" in r["sub"])
    out["E_n"] = cls.get("E", 0)
    json.dump(out, open(f"{d}/fatset.json", "w"), indent=1)
    for k, v in out.items():
        print(k, json.dumps(v, separators=(",", ":")))


if __name__ == "__main__":
    main(sys.argv[1], float(sys.argv[2]))
