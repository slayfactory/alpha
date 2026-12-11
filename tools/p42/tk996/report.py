#!/usr/bin/env python3
"""TK-996 step 1: the tables of the pre-registration (`kb/task/TK-996/prereg.md`), from `run.py` output.

  python3 report.py <eval.json> [--stops]
Order: coverage counts first (valid / dropped by reason, by class and year), then per population and condition «из 100 срабатываний N на стопах» (Wilson 95 %), the base, the random-thinning twin (hypergeometric p),
recall on the valid stops and on all stops, by year; the condition-false side; the gate on P258; the list of the stops (--stops).
"""
import collections
import json
import math
import sys

CONDS = (("A", "Def A: depth under L + flow"), ("B", "Def B: depth under the touch + flow"), ("depth_a", "depth_A alone"), ("depth_b", "depth_B alone"), ("flow", "flow alone"))
YEARS = ("2025", "2026")


def wilson(x, n, z=1.96):
    if n == 0:
        return (float("nan"), float("nan"))
    p = x / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return ((c - h) / d, (c + h) / d)


def hyp_p(M, K, n, x):
    """P(X >= x): x stops among n random fires of M with K stops."""
    tot = math.comb(M, n)
    return sum(math.comb(K, i) * math.comb(M - K, n - i) for i in range(x, min(K, n) + 1)) / tot if n else float("nan")


def cls_cnt(rows):
    c = collections.Counter(r["cl"] for r in rows)
    return f"{c['win']}·{c['small']}·{c['stop']}"


def main(path, stops=False):
    R = json.load(open(path))
    pops = collections.OrderedDict((p, [r for r in R if r["pop"] == p]) for p in ("P258", "S60", "S300"))
    print("COVERAGE (w·s·st = wins · small minuses · stops)")
    print("pop | all | valid | dropped by reason | stops all / valid | by year valid (2025 | 2026)")
    for p, rows in pops.items():
        v = [r for r in rows if r.get("valid")]
        why = collections.Counter(w for r in rows if not r.get("valid") for w in r.get("why", [])[:1])
        ys = " | ".join(f"{cls_cnt([r for r in v if r['part'] == y])}" for y in YEARS)
        print(f"{p} | {len(rows)} = {cls_cnt(rows)} | {len(v)} = {cls_cnt(v)} | {dict(why)} | {sum(1 for r in rows if r['cl'] == 'stop')} / {sum(1 for r in v if r['cl'] == 'stop')} | {ys}")
    for p, rows in pops.items():
        v = [r for r in rows if r.get("valid")]
        tl = sum(1 for r in v if r["dl"][1] == r["dl"][0])
        tt = sum(1 for r in v if r["dt"][1] == r["dt"][0])
        z = sum(1 for r in v if r["dl"][0] == 0 and r["dl"][1] == 0)
        print(f"{p} depth ties (description): D_L fire == fill {tl} of {len(v)} (both zero {z}); D_T fire == fill {tt} of {len(v)}")
    gate = {}
    for p, rows in pops.items():
        v = [r for r in rows if r.get("valid")]
        stops_all = sum(1 for r in rows if r["cl"] == "stop")
        print(f"\n== {p}: valid {len(v)} ({cls_cnt(v)}); base stops of 100 firings = always-fires {100 * sum(1 for r in v if r['cl'] == 'stop') / max(1, len(v)):.1f} (stops of all 616 trades 6,8)")
        print("condition | year | firing w·s·st | N of 100 [Wilson 95 %] | recall (valid stops) | recall (all stops) | twin p (random thinning) || false side: n w·s·st | N of 100")
        for key, name in CONDS:
            for y in ("all",) + YEARS:
                vy = [r for r in v if y == "all" or r["part"] == y]
                fire = [r for r in vy if r[key]]
                nf = [r for r in vy if not r[key]]
                K = sum(1 for r in vy if r["cl"] == "stop")
                x = sum(1 for r in fire if r["cl"] == "stop")
                n = len(fire)
                lo, hi = wilson(x, n)
                allst = sum(1 for r in rows if r["cl"] == "stop" and (y == "all" or r["part"] == y))
                xf = sum(1 for r in nf if r["cl"] == "stop")
                N = 100 * x / n if n else float("nan")
                rec = x / K if K else float("nan")
                print(f"{name:38s} | {y:4s} | {n:3d} = {cls_cnt(fire)} | {N:5.1f} [{100 * lo:4.1f}; {100 * hi:4.1f}] | {x}/{K} = {rec:.2f} | {x}/{allst} = {x / max(1, allst):.2f} | {hyp_p(len(vy), K, n, x):.3f} || {len(nf)} = {cls_cnt(nf)} | {100 * xf / max(1, len(nf)):.1f}")
                if p == "P258" and key in ("A", "B") and y in YEARS:
                    gate.setdefault(key, {})[y] = (N, rec, n, x)
    print("\nGATE (P258; N >= 24 at recall >= 0,5 in BOTH years; Def A or Def B, best of 2):")
    for key in ("A", "B"):
        g = gate.get(key, {})
        ok = all(y in g and g[y][0] >= 24 and g[y][1] >= 0.5 for y in YEARS)
        print(f"  Def {key}: " + "; ".join(f"{y} N {g[y][0]:.1f} recall {g[y][1]:.2f} (n {g[y][2]}, stops {g[y][3]})" for y in YEARS if y in g) + f"  -> {'PASS' if ok else 'fail'}")
    if stops:
        for p in ("P258", "S60"):
            print(f"\nSTOPS of {p}: id | sym | day | year | age-at-fire s | valid/why | D_L fire/fill | D_T fire/fill | TS / MED | flow depthA depthB A B")
            for r in sorted((r for r in pops[p] if r["cl"] == "stop"), key=lambda r: r["fill_ms"]):
                if not r.get("valid"):
                    print(f"  {r['id']} | {r['sym']} | {r['day']} | {r['part']} | - | invalid {r.get('why')}")
                    continue
                rt = lambda a: (a[1] / a[0] if a[0] > 0 else float("inf") if a[1] > 0 else float("nan"))  # noqa: E731
                print(f"  {r['id']} | {r['sym']} | {r['day']} | {r['part']} | {r['w_s']} | ok | {rt(r['dl']):.2f} | {rt(r['dt']):.2f} | {r['ts']:.0f} / {r['med']:.0f} | {int(r['flow'])} {int(r['depth_a'])} {int(r['depth_b'])} {int(r['A'])} {int(r['B'])}")


if __name__ == "__main__":
    main(sys.argv[1], "--stops" in sys.argv)
