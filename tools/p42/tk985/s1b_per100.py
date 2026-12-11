"""TK-985 stage 1b (b): «of 100 events N» beside the base rate, and slices of the primary line (descriptive, after the read; coordinator 11.12).

  python3 s1b_per100.py <b dir with b-rows-*.json> <out.md>

Sign convention of `s1b.py`: + = price DOWN after the anchor (continuation of the forced selling); `raw{h}` = the event's return in bps, `ep{h}` = raw − mean of its matched moments (primary line),
so the matched mean of an event = raw − ep. Nothing here is a new test: the four primary tests stay in `s1b.py read`; these are readings of the same rows (found on these data).
Of 100 events: share with raw > 0; the base = share of events whose MATCHED MEAN is > 0 (a mean of up to 5 matched moments, not a single moment); share with effect > 0; share with effect > COST (round-trip taker scale).
"""
from __future__ import annotations

import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from s1b import sign_p  # noqa: E402

COST_BPS = 6.3                      # 2 x 3.15 bps (PS-1353 §2)
HS = (60, 300)


def load(d: str) -> list[dict]:
    return [r for f in sorted(x for x in os.listdir(d) if x.startswith("b-rows-")) for r in json.load(open(f"{d}/{f}"))]


def per100(R: list[dict], h: int) -> dict | None:
    """R = rows of one tag. Rows with a primary match and a valid return only."""
    M = [r for r in R if r[f"ep{h}"] == r[f"ep{h}"] and r[f"raw{h}"] == r[f"raw{h}"]]
    if not M:
        return None
    raw = np.array([r[f"raw{h}"] for r in M])
    ep = np.array([r[f"ep{h}"] for r in M])
    base = raw - ep
    return dict(n=len(M), coins=len({r["sym"] for r in M}),
                down=100 * float((raw > 0).mean()), base_down=100 * float((base > 0).mean()), eff_pos=100 * float((ep > 0).mean()), eff_cost=100 * float((ep > COST_BPS).mean()),
                raw_dn_cost=100 * float((raw > COST_BPS).mean()), raw_up_cost=100 * float((raw < -COST_BPS).mean()), median_raw=float(np.median(raw)),
                mean=float(ep.mean()), median=float(np.median(ep)), mean_raw=float(raw.mean()), mean_base=float(base.mean()))


def per_coin(R: list[dict], h: int) -> dict:
    by: dict = {}
    for r in R:
        v = r[f"ep{h}"]
        if v == v:
            by.setdefault(r["sym"], []).append(v)
    eff = np.array([float(np.mean(v)) for v in by.values() if len(v) >= 3])
    k = int((eff > 0).sum())
    return dict(coins=len(eff), share=(100 * k / len(eff) if len(eff) else float("nan")), p=(sign_p(k, len(eff)) if len(eff) else float("nan")),
                median=(float(np.median(eff)) if len(eff) else float("nan")))


def slices(rows: list[dict]) -> list[tuple[str, list[dict]]]:
    st = [r for r in rows if r["tag"] == "start"]
    mn: dict = {}                                              # market minute = >= 5 coins with an anchor of the SAME tag in the UTC minute
    for r in rows:
        mn[(r["tag"], r["minute"])] = mn.get((r["tag"], r["minute"]), 0) + 1
    eps_by_coin: dict = {}
    for r in st:
        eps_by_coin[r["sym"]] = eps_by_coin.get(r["sym"], 0) + 1
    order = sorted(eps_by_coin, key=lambda s: -eps_by_coin[s])
    top = set(order[:max(1, len(order) // 10)])
    days = sorted({r["day"] for r in rows})
    wk = {d: i // 7 for i, d in enumerate(days)}
    out = [("all", rows)]
    out.append(("in market minutes (>= 5 coins with the same kind of anchor in the minute)", [r for r in rows if mn.get((r["tag"], r["minute"]), 0) >= 5]))
    out.append(("outside market minutes", [r for r in rows if mn.get((r["tag"], r["minute"]), 0) < 5]))
    out.append(("the 10 % of coins with the most episodes", [r for r in rows if r["sym"] in top]))
    out.append(("the other 90 % of coins", [r for r in rows if r["sym"] not in top]))
    for w in sorted(set(wk.values())):
        out.append((f"days {w * 7 + 1}–{min(len(days), w * 7 + 7)} of the month", [r for r in rows if wk[r["day"]] == w]))
    out.append(("prior 1-min move down (r1 < 0)", [r for r in rows if r["r1"] == r["r1"] and r["r1"] < 0]))
    out.append(("prior 1-min move up (r1 > 0)", [r for r in rows if r["r1"] == r["r1"] and r["r1"] > 0]))
    pr = sorted(r["prints"] for r in st)
    if pr:
        q = pr[len(pr) // 2]
        out.append((f"cluster of < {q} prints (below the median)", [r for r in rows if r["prints"] < q]))
        out.append((f"cluster of >= {q} prints", [r for r in rows if r["prints"] >= q]))
    return out


def main(d: str, md: str):
    rows = load(d)
    W = []
    o = W.append
    o("## (b) of 100 events N — descriptive, after the read (found on these data; the four primary tests are in `s1b.md`)\n")
    o("Primary line only (events with ≥ 1 matched quiet moment; 41 % of the start anchors — the mild flushes). + = price down after the anchor. "
      "**All slices below share the same control** (the matched quiet moments of `control_grid`, which drops a quiet moment when a liquidation print follows within 5 min — selected with look-ahead, critic round 22), so a slice is not an independent check of the effect. "
      "Base = of 100 events, N whose MATCHED MEAN (mean of ≤ 5 quiet moments of the same coin with the same prior move) is down. Effect = event return − its matched mean. "
      f"Cost scale = {COST_BPS} bps (round trip, taker, PS-1353 §2): a scale, not a net result (no slippage, no queue, no latency).\n")
    o("| t | h | events | coins | of 100 events: price down | of 100 matched: down (base) | of 100: effect > 0 | of 100: effect > 6,3 bps | mean effect bps | median effect bps | mean raw / mean matched bps | median raw bps | of 100: raw down > 6,3 / up > 6,3 bps |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for h in (300, 60):
        for tag in ("end", "start"):
            s = per100([r for r in rows if r["tag"] == tag], h)
            if s:
                o(f"| {tag} | {h} s | {s['n']} | {s['coins']} | {s['down']:.0f} | {s['base_down']:.0f} | {s['eff_pos']:.0f} | {s['eff_cost']:.0f} | {s['mean']:+.1f} | {s['median']:+.1f} | {s['mean_raw']:+.1f} / {s['mean_base']:+.1f} | {s['median_raw']:+.1f} | {s['raw_dn_cost']:.0f} / {s['raw_up_cost']:.0f} |")
    for h in (300,):
        for tag in ("end", "start"):
            o(f"\n### Slices — {tag} anchor, h = {h} s, primary line\n")
            o("| slice | events | coins (≥ 3 ep.) | per-coin share > 0 | sign p (raw) | median per-coin bps | of 100 events: effect > 0 | of 100: effect > 6,3 bps | mean effect bps | mean raw bps | of 100: raw down > 6,3 / up > 6,3 bps |")
            o("|---|---|---|---|---|---|---|---|---|---|---|")
            for nm, R in slices(rows):
                Rt = [r for r in R if r["tag"] == tag]
                s, c = per100(Rt, h), per_coin(Rt, h)
                if not s:
                    o(f"| {nm} | 0 |||||||||")
                    continue
                o(f"| {nm} | {s['n']} | {c['coins']} | {c['share']:.0f} % | {c['p']:.2g} | {c['median']:+.1f} | {s['eff_pos']:.0f} | {s['eff_cost']:.0f} | {s['mean']:+.1f} | {s['mean_raw']:+.1f} | {s['raw_dn_cost']:.0f} / {s['raw_up_cost']:.0f} |")
    open(md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
