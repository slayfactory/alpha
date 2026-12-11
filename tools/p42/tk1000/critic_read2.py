#!/usr/bin/env python3
"""TK-1000 critic read, part 2 (srv, read only, stored rows only): the rule cells against their no-rule twins on 14.11–06.12 (stored TK-999 rows), the old-period base stops the rule left alone under the 10 % stop, months of the whole period.

  /data/tk592/venv/bin/python -I critic_read2.py > critic-read2.txt"""
import sys, csv
sys.path.insert(1, "/data/tk985/code-s1b-a3")
import ev_tape as T
T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10"); T.FWD_FORCED_AFTER = "2026-11-24"
OLD = "/data/tk999/p/run"
print("## [twin] stored TK-999 rows, 14.11–06.12 (the days both the rule cells and their no-rule twins have): stops | small | wins | net, % of the deposit")
for cell in ("x_e25_cn", "x_e25_cn_sk1", "cn_s10p0_m1", "cn_s10p0_m1_sk", "cn_s10p0_m2", "cn_s10p0_m2_sk"):
    rows = [r for r in T.load_cell(OLD, cell) if r["fc"] and "2026-11-14" <= r["day"] <= "2026-12-06"]
    o = []
    for c in ("stop", "small", "win"):
        v = [r["pnl"] / 25 for r in rows if r["cl"] == c]
        o.append(f"{len(v)} · {sum(v):+.2f}")
    print(f"{cell} | n {len(rows)} | " + " | ".join(o) + f" | {sum(r['pnl'] for r in rows) / 25:+.2f} | worst {min(r['pnl'] for r in rows) / 25:+.2f} | forced in stored fwd: {sum(1 for r in csv.DictReader(open(f'{OLD}/fwd/{cell}/short-trades.csv')) if r['kind'] == 'forced')}")
# old period: base stops the rule left alone, what they became under the 10 % stop + rule
base = [r for r in T.load_cell(OLD, "x_e25_cn") if r["fc"] and r["day"] <= "2026-11-13"]
s10 = {(r["sym"], r["ent"]): r for r in T.load_cell(OLD, "cn_s10p0_m1_sk") if r["day"] <= "2026-11-13"}
left = [(b, s10.get((b["sym"], b["ent"]))) for b in base if b["kind"] == "stop"]
kept = [(b, s) for b, s in left if s is not None and s["kind"] != "sb"]
print(f"\n## [left] old period: base stops {len(left)}; in the 10 % + rule line: rule exit {sum(1 for b, s in left if s is not None and s['kind'] == 'sb')}, no such trade {sum(1 for b, s in left if s is None)}, left alone {len(kept)}")
for b, s in kept:
    print(f"   {b['day']} {b['sym']}: base stop {b['pnl'] / 25:+.2f} after {int((b['ext'] - b['ent']) / 1000)} s -> 10 % line {s['kind']} {s['pnl'] / 25:+.2f} after {int((s['ext'] - s['ent']) / 1000)} s")
print(f"   Σ base {sum(b['pnl'] for b, s in kept) / 25:+.2f} -> 10 % line {sum(s['pnl'] for b, s in kept) / 25:+.2f}")
allr = [r for r in T.load_cell(OLD, "cn_s10p0_m1_sk") if r["fc"] and r["day"] <= "2026-11-13"]
long_ = [r for r in allr if r["kind"] != "sb" and r["ext"] - r["ent"] > 61_000]
print(f"old period, 10 % + rule line: trades {len(allr)}, rule exits {sum(1 for r in allr if r['kind'] == 'sb')}, alive past 61 s without a rule exit {len(long_)}: worst {sorted(round(r['pnl'] / 25, 2) for r in long_)[:6]}, worse than -1 %: {sum(1 for r in long_ if r['pnl'] / 25 < -1)}")
# whole period by line: months
import collections
for tag, cell in (("base", "x_e25_cn"), ("sk1", "x_e25_cn_sk1"), ("s10-sk", "cn_s10p0_m1_sk"), ("s10f-sk", "cn_s10p0_m2_sk")):
    rows = [r for r in T.load_cell("/data/tk1000/p/run", cell) if r["fc"]]
    m = collections.OrderedDict()
    for r in rows:
        m.setdefault(r["day"][:7], []).append(r)
    last = [(k, len(v), sum(1 for r in v if r["kind"] == "stop"), round(sum(r["pnl"] for r in v) / 25, 2)) for k, v in m.items()][-3:]
    neg = sum(1 for v in m.values() if sum(r["pnl"] for r in v) < 0)
    print(f"{tag}: months {len(m)}, minus months {neg}, worst month {min(round(sum(r['pnl'] for r in v) / 25, 2) for v in m.values())}, last 3 (month, n, stops, net %): {last}; whole Σ {sum(r['pnl'] for r in rows) / 25:+.2f}")
