#!/usr/bin/env python3
"""TK-1111 engine checks: the cells of `breakout tick --variants` for (A) the RULE picks of sweep 1 with their twins and (B) the E + delta cells.

usage: cells1111.py <specs dir> <RULE_K0N.txt of xselect> <titration tsv of the R5 blocks of the picks (xnull --titrate)> <out dir>
  <specs dir>   kb/task/TK-1110/specs (r0_ref_cells.txt holds the K0N base line `x_e25_cn`)
  <RULE_K0N.txt> `alpha breakout xselect` report of the RULE panel; the picks of its four procedures total / monthsup x expanding / reversed (blocks 1, 2, 5, 6)
  <titration>   TSV of `alpha breakout xnull --titrate <r5> --filter "s=.. n_tp=.. rf=.. t_low=.. t_high=.."` over the exit cores of the picks (the price-alone twin is chosen from it)
Out: <out>/cells.txt (`name line`, the engine's cell file), <out>/xe_cols.txt (the fire columns for `xgrid --xe-cols`, cell xx=k = the k-th name),
     <out>/cells.json (name -> group, purpose, keys).
Groups: rule (pick with `xx=k`), twin_none (the same exit core without the rule), twin_price (the best price-alone column of the block at that core by the
sum of the 16 buckets), ed (the E + delta cells of the turbo-critic's step 1c, exit keys only at the base portfolio).
A pick's engine cell carries the keys the report prints (the corner of its box, the portfolio keys included), as `tools/p42/tk1110/pickcells.py` does."""
import csv
import json
import os
import re
import sys

PICK = re.compile(r"^pick of fold (\d+) \(test (\d{4}-\d{2})\): (\S+)#(\d+) \(x(\d+)\) (.*?) \| (.*)$")
HEAD_PROCS = (0, 1, 4, 5)  # total-expanding, monthsup-expanding, total-reversed, monthsup-reversed
# fire columns that read price (or time) alone: first bar, ages, underwater, BTC bounce, absorption without the flow factor, stuck, timers
PRICE_ALONE = re.compile(r"^(bc\d|nobelowL|nofav10|underwater|btc_bounce|stuck|timer_|absorb_.*_Znone$)")
CORE_KEYS = ("s", "n_tp", "rf", "t_low", "t_high")
# the E + delta cells (turbo-critic step 1c). Core A = the modal LAD_K0N pick's exit keys; the RET pick = the modal RET_K0N pick's exit keys; both at the base portfolio.
CORE_A = [("s", "6"), ("n_tp", "4"), ("t_low", "2.5"), ("t_high", "3"), ("q", "70"), ("tpg", "0.5"), ("tpk", "1")]
RET_PICK = [("s", "6"), ("t_low", "2"), ("t_high", "10"), ("bm", "1"), ("a", "5"), ("rr", "3"), ("rf", "0"), ("rk", "0")]
ED_CELLS = [
    ("ed_base", []),
    ("ed_s6", [("s", "6")]),
    ("ed_tlow2", [("t_low", "2")]),
    ("ed_rf0p3", [("rf", "0.3")]),
    ("ed_rf0p4", [("rf", "0.4")]),
    ("ed_rf0p5", [("rf", "0.5")]),
    ("ed_rf1", [("rf", "1")]),
    ("ed_rf0", [("rf", "0"), ("rk", "0")]),
    ("ed_coreA", CORE_A),
    ("ed_coreA_burst", CORE_A + [("xr", "burst_a5_W60")]),
    ("ed_ret", RET_PICK),
    ("ed_w2_70", [("w2", "70")]),
]


def overlay(line, kv):
    toks = line.split()
    keys = [t.split("=", 1)[0] for t in toks]
    for k, v in kv:
        if k in keys:
            toks[keys.index(k)] = f"{k}={v}"
        else:
            toks.append(f"{k}={v}")
            keys.append(k)
    return " ".join(toks)


def base_line(specs):
    for ln in open(os.path.join(specs, "r0_ref_cells.txt"), encoding="utf-8"):
        if ln.startswith("x_e25_cn "):
            return ln.rstrip("\n").split(" ", 1)[1]
    sys.exit("FAIL no x_e25_cn line")


def rule_picks(path):
    blocks = []
    for ln in open(path, encoding="utf-8"):
        if ln.startswith("walk-forward selection"):
            blocks.append([])
        m = PICK.match(ln.rstrip("\n"))
        if m and blocks:
            blocks[-1].append(m)
    if len(blocks) < 6:
        sys.exit(f"FAIL {len(blocks)} procedure blocks in {path}")
    seen = {}
    for b in HEAD_PROCS:
        for m in blocks[b]:
            _, mon, run, vid, ncell, keys, _ = m.groups()
            kv = [tuple(t.split("=", 1)) for t in keys.split()]
            seen.setdefault((run, int(vid)), dict(kv=kv, months=[]))["months"].append(f"{b}:{mon}")
    return seen


def twins(path):
    """core -> [(xr name, sum of the 16 bucket nets)] from the titration tsv (rows of the R5 boxes of the picks' exit cores)."""
    out = {}
    if not path or not os.path.exists(path):
        return out
    for r in csv.DictReader(open(path, encoding="utf-8"), delimiter="\t"):
        d = dict(t.split("=", 1) for t in r["description"].split() if "=" in t)
        core = tuple(d.get(k) for k in CORE_KEYS)
        nets = [float(x) for x in r["nets_17"].split(";")]
        out.setdefault(core, {})[d.get("xr", "none")] = sum(nets[:16])
    return out


def main():
    specs, rpt, tit, out = sys.argv[1:5]
    os.makedirs(out, exist_ok=True)
    base = base_line(specs)
    tw = twins(tit)
    cells, meta, xe = {}, {}, []

    def xx(name):
        if name not in xe:
            xe.append(name)
        return xe.index(name) + 1

    for (run, vid), p in sorted(rule_picks(rpt).items()):
        kv = [(k, v) for k, v in p["kv"] if k != "xr"]
        rule = dict(p["kv"]).get("xr", "none")
        tag = f"{run}_{vid}"
        core = tuple(dict(kv).get(k) for k in CORE_KEYS)
        if rule != "none":
            cells[f"rp_{tag}"] = overlay(base, kv + [("xx", str(xx(rule)))])
            meta[f"rp_{tag}"] = dict(group="rule", rule=rule, keys=kv, folds=p["months"])
        cells[f"rn_{tag}"] = overlay(base, kv)
        meta[f"rn_{tag}"] = dict(group="twin_none", rule="none", keys=kv, folds=p["months"])
        cand = {n: s for n, s in tw.get(core, {}).items() if PRICE_ALONE.match(n)}
        if cand and rule != "none":
            best = max(cand, key=cand.get)
            cells[f"rt_{tag}"] = overlay(base, kv + [("xx", str(xx(best)))])
            meta[f"rt_{tag}"] = dict(group="twin_price", rule=best, keys=kv, folds=p["months"], grid_sum16=cand[best], pool=len(cand))
    for name, kv in ED_CELLS:
        rule = dict(kv).get("xr")
        kv2 = [(k, v) for k, v in kv if k != "xr"]
        if rule:
            kv2.append(("xx", str(xx(rule))))
        cells[name] = overlay(base, kv2)
        meta[name] = dict(group="ed", rule=rule or "none", keys=kv)
    with open(os.path.join(out, "cells.txt"), "w", encoding="utf-8", newline="\n") as o:
        for k, v in cells.items():
            o.write(f"{k} {v}\n")
    with open(os.path.join(out, "xe_cols.txt"), "w", encoding="utf-8", newline="\n") as o:
        o.write(",".join(xe) + "\n")
    json.dump(meta, open(os.path.join(out, "cells.json"), "w", encoding="utf-8"), indent=1)
    print(f"cells {len(cells)} (rule {sum(1 for m in meta.values() if m['group']=='rule')}, twin_none {sum(1 for m in meta.values() if m['group']=='twin_none')}, "
          f"twin_price {sum(1 for m in meta.values() if m['group']=='twin_price')}, ed {len(ED_CELLS)}), fire columns {len(xe)}")


main()
