"""TK-985 stage 1b (b), critic round 22 item 2: the RAW event return of ALL readable episodes, no control, no re-match; plus the resumption share of the end anchors.

  python3 s1b_raw.py <b dir with b-rows-*.json> <out.md> [--month 2025-11]        (srv: reads the CHD hour files for the resumption share)

Sign: + = price DOWN after the anchor (as `s1b.py`). Rows = every readable episode of the month (start and end anchor), matched or not. Down / up = the raw return beyond +-6,3 bps (cost scale).
Resumption (end anchor only): a new long-liquidation print of the coin in (anchor, anchor + h]; the end anchor = the last print + 30 s, so the 30 s before it hold no print by construction.
Slices: matched / unmatched (primary line), terciles of the signed prior 1-min move (lowest = the biggest fall), flush size = the prior 5-min move in bps and the episode duration `dur` (the start anchor holds exactly 3 prints by construction, so a print count is not a size; `dur` is known only at the END anchor — for a start anchor it is look-ahead and labelled so), coin class (the 10 % of coins with the most episodes / the rest).
All of this is description of the stored rows (found on these data); nothing here is a test and no control is involved.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from s1b import SIDE_LONG, LiqTable, liq_dirs  # noqa: E402

UTC = dt.timezone.utc
COST = 6.3
HS = (5, 15, 30, 60, 120, 300)


def load(d: str) -> list[dict]:
    return [r for f in sorted(x for x in os.listdir(d) if x.startswith("b-rows-")) for r in json.load(open(f"{d}/{f}"))]


def add_resumption(rows: list[dict], cnt_of, n: int, hs=HS) -> None:
    """cnt_of(sym) -> per-second long-liquidation print count of the month grid. Adds res{h} = 1 / 0 / nan to every END row (nan when anchor + h is past the grid)."""
    by: dict = {}
    for r in rows:
        if r["tag"] == "end":
            by.setdefault(r["sym"], []).append(r)
    for sym, R in by.items():
        pr = np.concatenate(([0], np.cumsum(cnt_of(sym) > 0)))
        for r in R:
            k = r["k"]
            for h in hs:
                r[f"res{h}"] = float(pr[k + h + 1] - pr[k + 1] > 0) if k + h + 1 <= n else float("nan")


def stat(R: list[dict], h: int, with_res: bool) -> dict | None:
    v = np.array([r[f"raw{h}"] for r in R if r[f"raw{h}"] == r[f"raw{h}"]])
    if not len(v):
        return None
    out = dict(n=len(v), n_all=len(R), mean=float(v.mean()), median=float(np.median(v)), dn=100 * float((v > COST).mean()), up=100 * float((v < -COST).mean()), down_any=100 * float((v > 0).mean()))
    if with_res:
        nan = float("nan")
        rs = np.array([r.get(f"res{h}", nan) for r in R if r.get(f"res{h}", nan) == r.get(f"res{h}", nan) and r[f"raw{h}"] == r[f"raw{h}"]])
        out["res"] = 100 * float(rs.mean()) if len(rs) else float("nan")
    return out


def slices(rows: list[dict]) -> list[tuple[str, list[dict]]]:
    st = [r for r in rows if r["tag"] == "start"]
    cnt: dict = {}
    for r in st:
        cnt[r["sym"]] = cnt.get(r["sym"], 0) + 1
    order = sorted(cnt, key=lambda s: -cnt[s])
    top = set(order[:max(1, len(order) // 10)])
    r1 = sorted(r["r1"] for r in st if r["r1"] == r["r1"])
    q1, q2 = (r1[len(r1) // 3], r1[2 * len(r1) // 3]) if r1 else (0.0, 0.0)
    out = [("all readable episodes", rows),
           ("matched (primary line)", [r for r in rows if r["n_primary"] > 0]),
           ("unmatched (no quiet moment of the same prior move)", [r for r in rows if r["n_primary"] == 0]),
           (f"prior 1-min move: lowest third (≤ {q1:+.1f} bps, the biggest falls)", [r for r in rows if r["r1"] == r["r1"] and r["r1"] <= q1]),
           (f"prior 1-min move: middle third", [r for r in rows if r["r1"] == r["r1"] and q1 < r["r1"] <= q2]),
           (f"prior 1-min move: highest third (> {q2:+.1f} bps)", [r for r in rows if r["r1"] == r["r1"] and r["r1"] > q2]),
           ("prior 5-min move ≤ −300 bps (the biggest flushes)", [r for r in rows if r["r5"] == r["r5"] and r["r5"] <= -300]),
           ("prior 5-min move −300 … −150 bps", [r for r in rows if r["r5"] == r["r5"] and -300 < r["r5"] <= -150]),
           ("prior 5-min move −150 … −75 bps", [r for r in rows if r["r5"] == r["r5"] and -150 < r["r5"] <= -75]),
           ("prior 5-min move −75 … 0 bps", [r for r in rows if r["r5"] == r["r5"] and -75 < r["r5"] <= 0]),
           ("prior 5-min move > 0 (price rose into the cluster)", [r for r in rows if r["r5"] == r["r5"] and r["r5"] > 0]),
           ("episode lasted 0 s after the start anchor (3 prints, then 30 s quiet)", [r for r in rows if r["dur"] == 0]),
           ("episode lasted 1–30 s", [r for r in rows if 1 <= r["dur"] <= 30]),
           ("episode lasted 31–120 s", [r for r in rows if 31 <= r["dur"] <= 120]),
           ("episode lasted 121–600 s", [r for r in rows if 121 <= r["dur"] <= 600]),
           ("episode lasted > 600 s", [r for r in rows if r["dur"] > 600]),
           ("the 10 % of coins with the most episodes", [r for r in rows if r["sym"] in top]),
           ("the other 90 % of coins", [r for r in rows if r["sym"] not in top])]
    return out


def render(rows: list[dict]) -> list[str]:
    W = []
    o = W.append
    o("## (b) RAW event return of all readable episodes — no control, no re-match (critic round 22 item 2; description of the stored rows)\n")
    o(f"+ = price down after the anchor, bps from the quasi-mid at the anchor second; down / up = beyond ±{COST} bps (cost scale, not a net result). Resumption = a new long-liquidation print of the coin in (anchor, anchor + h] (end anchor only; the end anchor already holds 30 s without a print).\n")
    o("### 1. All readable episodes, every horizon\n")
    o("| anchor | h | episodes (valid of all) | mean bps | median bps | of 100: down (> 0) | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |")
    o("|---|---|---|---|---|---|---|---|---|")
    for tag in ("start", "end"):
        R = [r for r in rows if r["tag"] == tag]
        for h in HS:
            s = stat(R, h, tag == "end")
            if s:
                o(f"| {tag} | {h} s | {s['n']} of {s['n_all']} | {s['mean']:+.1f} | {s['median']:+.1f} | {s['down_any']:.0f} | {s['dn']:.0f} | {s['up']:.0f} | " + (f"{s['res']:.0f}" if tag == "end" else "—") + " |")
    o("\n### 1b. Raw price path after the anchor by flush size; + = price down\n")
    o("The median alone misleads for the big flushes: the median says «price up» (−21 … −27 bps at 5 min) but the mean is only −3 … −7: a small majority bounces, a large minority keeps falling and falls far enough to offset most of the bounce in the mean. Read the «of 100: up / down beyond 6,3» table with the mean beside it, never the median alone. Valid n = episodes whose price is readable at the horizon; «of all» = every episode of the class (the valid share falls with the horizon and is not a random loss).\n")
    for tag in ("end", "start"):
        look = " (the duration classes are look-ahead for a start anchor)" if tag == "start" else ""
        classes = [(nm, R_) for nm, R_ in slices(rows) if nm.startswith("prior 5-min") or nm.startswith("episode lasted") or nm.startswith("all")]
        o(f"\n**{tag} anchor** — mean / median bps (valid of all){look}\n")
        o("| flush class | " + " | ".join(f"{h} s" for h in HS) + " |")
        o("|---|" + "---|" * len(HS))
        for nm, R_ in classes:
            cells = []
            for h in HS:
                s_ = stat([r for r in R_ if r["tag"] == tag], h, False)
                cells.append(f"{s_['mean']:+.1f} / {s_['median']:+.1f} ({s_['n']} of {s_['n_all']})" if s_ else "—")
            o(f"| {nm} | " + " | ".join(cells) + " |")
        o(f"\n**{tag} anchor** — of 100 valid episodes: up beyond {COST} bps / down beyond {COST} bps, and the mean beside\n")
        o("| flush class | " + " | ".join(f"{h} s" for h in HS) + " |")
        o("|---|" + "---|" * len(HS))
        for nm, R_ in classes:
            cells = []
            for h in HS:
                s_ = stat([r for r in R_ if r["tag"] == tag], h, False)
                cells.append(f"{s_['up']:.0f} up / {s_['dn']:.0f} down, mean {s_['mean']:+.1f}" if s_ else "—")
            o(f"| {nm} | " + " | ".join(cells) + " |")
    for h in (60, 300):
        for tag in ("start", "end"):
            o(f"\n### 2. Slices — {tag} anchor, h = {h} s\n")
            o("| slice | episodes (valid of all) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |")
            o("|---|---|---|---|---|---|---|")
            for nm, R in slices(rows):
                s = stat([r for r in R if r["tag"] == tag], h, tag == "end")
                if not s:
                    o(f"| {nm} | 0 |||||")
                    continue
                o(f"| {nm} | {s['n']} of {s['n_all']} | {s['mean']:+.1f} | {s['median']:+.1f} | {s['dn']:.0f} | {s['up']:.0f} | " + (f"{s['res']:.0f}" if tag == "end" else "—") + " |")
    return W


def main(d: str, md: str, month: str = "2025-11"):
    rows = load(d)
    y, mo = (int(x) for x in month.split("-"))
    a = dt.datetime(y, mo, 1, tzinfo=UTC)
    b = dt.datetime(y + (mo == 12), mo % 12 + 1, 1, tzinfo=UTC)
    sec0, n = int(a.timestamp()), int((b - a).total_seconds())
    liq = LiqTable(liq_dirs(), lo_hour=sec0 // 3600, hi_hour=sec0 // 3600 + n // 3600)
    add_resumption(rows, lambda s: liq.series(s, SIDE_LONG, sec0, n)[0], n)
    open(md, "w", encoding="utf-8").write("\n".join(render(rows)) + "\n")


if __name__ == "__main__":
    a = sys.argv[1:]
    main(a[0], a[1], a[a.index("--month") + 1] if "--month" in a else "2025-11")
