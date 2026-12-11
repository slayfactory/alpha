#!/usr/bin/env python3
"""TK-990 gates + coverage over paths-*.jsonl (prereg §§ 1-2): G-touch, G-tape, G-natr, readability. Out: gates.json (printed compact).
  python3 gates.py <out dir>"""
import collections
import glob
import json
import sys


def main(d):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    T = [r for r in rs if r.get("block") == "T"]
    out = {"records": len(rs), "T": len(T), "M": sum(1 for r in rs if r.get("block") == "M"), "other_block": sum(1 for r in rs if r.get("block") == "-")}
    out["unread"] = dict(collections.Counter(r.get("unread") for r in T if r.get("unread")))
    rd = [r for r in T if not r.get("unread")]
    out["readable"], out["cut"] = len(rd), sum(1 for r in rd if r.get("cut"))
    gt = [r for r in rd if r.get("touch_eng") is not None and r.get("t0") is not None]
    dif = [abs(r["t0"] - r["touch_eng"]) for r in gt]
    out["G_touch"] = dict(n=len(gt), eq_ms=sum(1 for x in dif if x == 0) / max(1, len(gt)), le_1s=sum(1 for x in dif if x <= 1000) / max(1, len(gt)),
                          le_10s=sum(1 for x in dif if x <= 10000) / max(1, len(gt)), no_t0=sum(1 for r in rd if r.get("touch_eng") is not None and r.get("t0") is None))
    gp = [r for r in rd if r.get("tape_lo") is not None]
    ins = [r for r in gp if r["tape_lo"] <= r["Pe"] <= r["tape_hi"]]
    off = sorted(max(r["tape_lo"] - r["Pe"], r["Pe"] - r["tape_hi"]) / r["L"] * 1e4 for r in gp if r not in ins)
    out["G_tape"] = dict(n=len(gp), inside=len(ins) / max(1, len(gp)), no_tick_in_second=sum(1 for r in rd if r.get("tape_lo") is None),
                         outside_n=len(off), outside_med_bps=off[len(off) // 2] if off else None, outside_p90_bps=off[int(len(off) * .9)] if off else None)
    t1 = [v["take1"] for r in rd for v in r.get("take_natr", {}).values() if "take1" in v]
    t8 = [v["take8"] for r in rd for v in r.get("take_natr", {}).values() if "take8" in v]
    out["G_natr"] = dict(n=len(t1), take1_in_2pct=sum(1 for x in t1 if .98 <= x <= 1.02) / max(1, len(t1)), take8_in_2pct=sum(1 for x in t8 if 4.9 <= x <= 5.1) / max(1, len(t8)))
    out["cls"] = dict(collections.Counter(r.get("cls") for r in rd if not r.get("cut")))
    out["natr_none_M"] = sum(1 for r in rs if r.get("block") == "M" and r.get("natr") is None)
    json.dump(out, open(f"{d}/gates.json", "w"), indent=1)
    print(json.dumps(out))


if __name__ == "__main__":
    main(sys.argv[1])
