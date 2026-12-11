#!/usr/bin/env python3
"""TK-998 critic: independent recount of the off-cells (no tape) from the stored engine rows of /data/tk985/p3/run.

  python3 critic_recount.py [/data/tk985/p3/run]  ->  stdout        (srv; needs /data/tk985/code-s1b-a3 on the path; reads only)

A  stop x take surface: delta pp a month vs the base, all 16 windows (as part3.md) and cut at 13.11 (as TK-998), rank of 10 % + far
B  the days the executor cut (entries 14.11 - 04.12.2026)
C  delta of a cell vs the base by setup / day / coin, top 5, leave-top-out, day-block bootstrap, months + / -
D  how many extra tail hits erase the wide-stop gain
E  market-leg notional a month, haircut per bp
F  key metrics (own code)   G  account rule (count rule and an equal-loss rule)   H  hard stops by month per stop cell
Money = % of the deposit (engine net / 5), position = deposit, first-come trades.
"""
from __future__ import annotations

import collections
import datetime as dt
import math
import random
import sys

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk985/p3/run"
CUT = "2026-11-13"
MONTHS = {"2025": 5.0, "2026": 11.0}
STOPS = ["1p0", "1p5", "2p0", "2p5", "3p0", "4p0", "10p0"]
TAKES = ["05", "075", "1", "15", "2"]
LINES = ("K0N", "K5N")
PERS = ("2025", "2026")
UTC = dt.timezone.utc
TOT = 5e8


def cell(line: str, s: str, m: str) -> str:
    if s == "2p5" and m == "1":
        return "x_e25_cn" if line == "K0N" else "k5n_e25"
    if line == "K5N" and s == "3p0" and m == "1":
        return "k5n_e25_s30"
    return f"{'cn' if line == 'K0N' else 'k5'}_s{s}_m{m}"


def day_of(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, UTC).date().isoformat()


_cache: dict = {}


def rows(line: str, s: str, m: str, cut: bool = True) -> list:
    cn = cell(line, s, m)
    if cn not in _cache:
        rr = T.load_cell(ROOT, cn)
        for r in rr:
            r["p"] = r["pnl"] / 25.0
            r["key"] = (r["sym"], r["level"], r["sig"])
        _cache[cn] = rr
    return [r for r in _cache[cn] if r["fc"] and (not cut or r["day"] <= CUT)]


def pp(rr: list, per: str) -> float:
    return sum(r["p"] for r in rr if r["period"] == per) / MONTHS[per]


def lines3(rr: list) -> str:
    out = []
    for c in ("stop", "small", "win"):
        sel = [r["p"] for r in rr if r["cl"] == c]
        out.append(f"{len(sel)}·{sum(sel):+.1f}")
    tail = [r["p"] for r in rr if r["p"] < -2.5]
    return " / ".join(out) + f" | tail {len(tail)}·{sum(tail):+.1f}"


def run_len(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def daily(rr: list, d0: str, d1: str) -> list:
    a, b = dt.date.fromisoformat(d0), dt.date.fromisoformat(d1)
    v = [0.0] * ((b - a).days + 1)
    for r in rr:
        i = (dt.date.fromisoformat(day_of(r["ext"])) - a).days
        if 0 <= i < len(v):
            v[i] += r["p"]
    return v


def metrics(rr: list) -> str:
    n = len(rr)
    wins = [r["p"] for r in rr if r["p"] > 0]
    loss = [r["p"] for r in rr if r["p"] <= 0]
    ordx = sorted(rr, key=lambda r: r["ext"])
    days = sorted([r["day"] for r in rr] + [day_of(r["ext"]) for r in rr])
    v = daily(rr, days[0], days[-1])
    cum, hi, last_hi, gap = 0.0, 0.0, -1, 0
    for i, x in enumerate(v):
        cum += x
        if cum > hi + 1e-12:
            gap = max(gap, i - last_hi)
            hi, last_hi = cum, i
    gap = max(gap, len(v) - 1 - last_hi)
    mu = sum(v) / len(v)
    sd = math.sqrt(sum((x - mu) ** 2 for x in v) / (len(v) - 1))
    return (f"n {n} WR {100 * len(wins) / n:.1f} R:R {(sum(wins) / len(wins)) / abs(sum(loss) / len(loss)):.2f} Sharpe {mu / sd * math.sqrt(365):.2f} rehigh {gap} d "
            f"stops/minuses in a row {run_len([r['cl'] == 'stop' for r in ordx])}/{run_len([r['p'] <= 0 for r in ordx])}")


def boot(d: list, months: float, nb: int = 4000, seed: int = 7) -> tuple:
    n = len(d)
    blk = max(1, math.ceil(n ** (1 / 3)))
    rnd = random.Random(seed)
    sims = []
    for _ in range(nb):
        s, k = 0.0, 0
        while k < n:
            a = rnd.randrange(n)
            for j in range(blk):
                if k >= n:
                    break
                s += d[(a + j) % n]
                k += 1
        sims.append(s / months)
    sims.sort()
    return sims[int(0.05 * nb)], sims[int(0.95 * nb)], blk


def acct_count(rr: list, nmax: int = 2) -> list:
    t2, cnt = {}, collections.Counter()
    for r in sorted((r for r in rr if r["cl"] == "stop"), key=lambda r: r["ext"]):
        m = day_of(r["ext"])[:7]
        cnt[m] += 1
        if cnt[m] == nmax and m not in t2:
            t2[m] = r["ext"]
    return [r for r in rr if not (day_of(r["ent"])[:7] in t2 and r["ent"] >= t2[day_of(r["ent"])[:7]])]


def acct_loss(rr: list, lim: float = -3.0) -> list:
    t2, cum = {}, collections.Counter()
    for r in sorted((r for r in rr if r["cl"] == "stop"), key=lambda r: r["ext"]):
        m = day_of(r["ext"])[:7]
        cum[m] += r["p"]
        if cum[m] <= lim and m not in t2:
            t2[m] = r["ext"]
    return [r for r in rr if not (day_of(r["ent"])[:7] in t2 and r["ent"] >= t2[day_of(r["ent"])[:7]])]


def main():
    # ---- A
    print("## A. surface: delta pp a month vs the base, cut at 13.11 (all 16 windows in brackets)")
    for line in LINES:
        for per in PERS:
            b_cut, b_all = pp(rows(line, "2p5", "1"), per), pp(rows(line, "2p5", "1", False), per)
            print(f"\n{line} {per}: base {b_cut:+.2f} ({b_all:+.2f})")
            print("| s \\ m | " + " | ".join(TAKES) + " |")
            rank = []
            for s in STOPS:
                cells = []
                for m in TAKES:
                    try:
                        dc, da = pp(rows(line, s, m), per) - b_cut, pp(rows(line, s, m, False), per) - b_all
                    except Exception as e:  # a missing cell
                        cells.append(f"n/a {type(e).__name__}")
                        continue
                    rank.append((dc, da, s, m))
                    cells.append(f"{dc:+.2f} ({da:+.2f})")
                print(f"| {s} | " + " | ".join(cells) + " |")
            rank.sort(reverse=True)
            pos = [i for i, x in enumerate(rank) if x[2:] == ("10p0", "2")][0] + 1
            print(f"rank of 10p0 m2 (cut): {pos} of {len(rank)}; top 3: {[(x[2], x[3], round(x[0], 2)) for x in rank[:3]]}; cells > 0: {sum(1 for x in rank if x[0] > 0)}")
    # ---- B
    print("\n## B. the days cut by the executor (entries 14.11 - 04.12.2026): n, sum %, three lines")
    for line in LINES:
        for s, m in (("2p5", "1"), ("2p5", "2"), ("4p0", "1"), ("4p0", "2"), ("10p0", "1"), ("10p0", "2")):
            sel = [r for r in rows(line, s, m, False) if r["day"] > CUT]
            print(f"{line} s{s} m{m}: n {len(sel)} sum {sum(r['p'] for r in sel):+.2f} | {lines3(sel)} | days {min((r['day'] for r in sel), default='-')} .. {max((r['day'] for r in sel), default='-')}")
    # ---- C, D
    for s, m in (("10p0", "2"), ("10p0", "1"), ("2p5", "2"), ("4p0", "2")):
        print(f"\n## C. delta s{s} m{m} vs the base (cut at 13.11)")
        for line in LINES:
            for per in PERS:
                base = [r for r in rows(line, "2p5", "1") if r["period"] == per]
                cel = [r for r in rows(line, s, m) if r["period"] == per]
                bk, ck = {r["key"]: r for r in base}, {r["key"]: r for r in cel}
                tot = sum(r["p"] for r in cel) - sum(r["p"] for r in base)
                d = {k: (ck[k]["p"] if k in ck else 0.0) - (bk[k]["p"] if k in bk else 0.0) for k in set(bk) | set(ck)}
                only_b, only_c = [k for k in bk if k not in ck], [k for k in ck if k not in bk]
                srt = sorted(d.items(), key=lambda kv: -kv[1])
                pos, neg = [v for v in d.values() if v > 1e-9], [v for v in d.values() if v < -1e-9]
                print(f"\n{line} {per}: delta {tot:+.2f} % = {tot / MONTHS[per]:+.2f} pp a month | setups {len(d)}: changed + {len(pos)}·{sum(pos):+.1f}, changed - {len(neg)}·{sum(neg):+.1f}, only base {len(only_b)}·{-sum(bk[k]['p'] for k in only_b):+.1f}, only cell {len(only_c)}·{sum(ck[k]['p'] for k in only_c):+.1f}")
                print(f"  base {lines3(base)}\n  cell {lines3(cel)}")
                for k_out in (1, 3, 5, 10):
                    print(f"  without the top {k_out} setups: {(tot - sum(v for _, v in srt[:k_out])) / MONTHS[per]:+.2f} pp", end=";")
                print()
                if (s, m) == ("10p0", "2"):
                    def desc(k):
                        b, c = bk.get(k), ck.get(k)
                        return f"{k[0]} {(b or c)['day']} base {b['kind'] + ' ' + format(b['p'], '+.2f') if b else '-'} -> cell {c['kind'] + ' ' + format(c['p'], '+.2f') if c else '-'}"
                    print("  top 5 +: " + " | ".join(f"{v:+.2f} {desc(k)}" for k, v in srt[:5]))
                    print("  top 5 -: " + " | ".join(f"{v:+.2f} {desc(k)}" for k, v in srt[-5:][::-1]))
                byday, bycoin, bymo = collections.Counter(), collections.Counter(), collections.Counter()
                for k, v in d.items():
                    r = bk.get(k) or ck.get(k)
                    byday[r["day"]] += v
                    bycoin[r["sym"]] += v
                    bymo[r["mo"]] += v
                td, tc = byday.most_common(3), bycoin.most_common(3)
                print(f"  top days {[(a, round(b, 2)) for a, b in td]}; without the top day {(tot - td[0][1]) / MONTHS[per]:+.2f} pp; top coins {[(a, round(b, 2)) for a, b in tc]}; without the top coin {(tot - tc[0][1]) / MONTHS[per]:+.2f} pp")
                print(f"  months + {sum(1 for v in bymo.values() if v > 0)} / - {sum(1 for v in bymo.values() if v < 0)}: " + " ".join(f"{k[5:]}:{v:+.1f}" for k, v in sorted(bymo.items())))
                days = sorted([r["day"] for r in base + cel] + [day_of(r["ext"]) for r in base + cel])
                dd = [a - b for a, b in zip(daily(cel, days[0], days[-1]), daily(base, days[0], days[-1]))]
                lo, hi, blk = boot(dd, MONTHS[per])
                print(f"  day-block bootstrap (block {blk} d, exit day) 90 % interval of the delta: [{lo:+.2f}; {hi:+.2f}] pp a month")
                # D
                bs, cs = [r["p"] for r in base if r["cl"] == "stop"], [r["p"] for r in cel if r["cl"] == "stop"]
                if s != "2p5" and cs and bs:
                    extra = sum(cs) / len(cs) - sum(bs) / len(bs)
                    print(f"  D: stop line {len(bs)}·{sum(bs):+.1f} -> {len(cs)}·{sum(cs):+.1f} ({sum(cs) - sum(bs):+.1f}); one more wide-stop hit instead of a base stop = {extra:+.2f} %; hits that erase the whole delta: {tot / -extra:.1f} (seen {len(cs)})")
    # ---- tail list
    print("\n## tail trades (< -2,5 %) of 10 % + far take, both lines; unique setups")
    seen = {}
    for line in LINES:
        for r in rows(line, "10p0", "2"):
            if r["p"] < -2.5:
                lots = sum(1 for o in r["orders"] if o[1] in ("e1", "e2") and o[2] == "fill")
                seen.setdefault(r["key"], []).append((line, r["sym"], r["day"], r["kind"], round(r["p"], 2), lots, round((r["ext"] - r["ent"]) / 1000)))
    for k, v in sorted(seen.items(), key=lambda kv: kv[1][0][2]):
        print("  ", v)
    print(f"unique tail setups {len(seen)}; line-period rows {sum(len(v) for v in seen.values())}")
    # ---- E
    print("\n## E. market-leg notional (deposits a month): e1, e2, stop, rt fills; take fills beside; delta pp a month per +1 bp on every market leg")
    for line in LINES:
        for per in PERS:
            ref = None
            for s, m in (("2p5", "1"), ("2p5", "2"), ("10p0", "1"), ("10p0", "2"), ("4p0", "2")):
                sel = [r for r in rows(line, s, m) if r["period"] == per]
                leg = collections.Counter()
                for r in sel:
                    for o in r["orders"]:
                        if o[2] == "fill":
                            leg[o[1]] += o[5] / TOT
                mk = sum(leg[x] for x in ("e1", "e2", "stop", "rt")) / MONTHS[per]
                ref = mk if ref is None else ref
                print(f"{line} {per} s{s} m{m}: market legs {mk:.1f} a month ({-0.01 * mk:+.3f} pp per bp; vs base {-0.01 * (mk - ref):+.3f} pp per bp) | " + " ".join(f"{k} {v / MONTHS[per]:.1f}" for k, v in sorted(leg.items())))
    # ---- F
    print("\n## F. key metrics, own code")
    for line in LINES:
        for per in PERS:
            for s, m in (("2p5", "1"), ("2p5", "2"), ("4p0", "2"), ("10p0", "1"), ("10p0", "2")):
                sel = [r for r in rows(line, s, m) if r["period"] == per]
                print(f"{line} {per} s{s} m{m}: pp {pp(sel, per):+.2f} | {lines3(sel)} | {metrics(sel)}")
    # ---- G
    print("\n## G. account rule: pp a month without / after the 2nd hard stop of the month / after hard stops of the month sum to <= -3 % / <= -5 % / <= -10 %")
    for line in LINES:
        for per in PERS:
            for s, m in (("2p5", "1"), ("4p0", "2"), ("10p0", "1"), ("10p0", "2")):
                sel = [r for r in rows(line, s, m) if r["period"] == per]
                print(f"{line} {per} s{s} m{m}: {pp(sel, per):+.2f} / {pp(acct_count(sel), per):+.2f} / " + " / ".join(f"{pp(acct_loss(sel, x), per):+.2f}" for x in (-3.0, -5.0, -10.0)))
    # ---- H
    print("\n## H. hard stops by month of the exit, per stop cell (base take): n in the period, worst month, max inside any 30 days")
    for line in LINES:
        for per in PERS:
            for s in ("2p5", "4p0", "10p0"):
                st = sorted((r for r in rows(line, s, "1") if r["period"] == per and r["cl"] == "stop"), key=lambda r: r["ext"])
                bm = collections.Counter(day_of(r["ext"])[:7] for r in st)
                ts = [r["ext"] for r in st]
                w30 = max((sum(1 for b in ts[i:] if b < a + 30 * 86_400_000) for i, a in enumerate(ts)), default=0)
                print(f"{line} {per} s{s}: n {len(st)} worst month {bm.most_common(1)} max 30 d {w30} | pnl " + " ".join(f"{r['p']:+.2f}" for r in st) if s == "10p0" else f"{line} {per} s{s}: n {len(st)} worst month {bm.most_common(1)} max 30 d {w30}")


if __name__ == "__main__":
    main()
