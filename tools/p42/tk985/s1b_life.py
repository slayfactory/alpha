"""TK-985 stage 1b (a), critic round 18 part B (items 1-7): power, whole-life window, recall ladder, business read, price-alone control, B recall. Reads the trades of
`s1b.py abuild` (a2 build: raw short-liquidation series `cnt`, `notl`, `lok`, `thr` per trade) and `b-ctrl-*.json` of `s1b.py b --lives`.

  python3 s1b_life.py <a2 dir> <out.md> [--ctrl <b dir>] [--json out.json]

Everything is DESCRIPTIVE beside the preregistered read (`s1b.py read`); the trials are counted in the text. No event is called an association here.
"""
from __future__ import annotations

import datetime as dt
import json
import math
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import s1b  # noqa: E402
from s1b import Trade, cluster_cond, episodes, one_sided_p, poisson_binomial_ge, prefix_bad, rsum  # noqa: E402

UTC = dt.timezone.utc
SW_MS = int(dt.datetime(2026, 4, 14, tzinfo=UTC).timestamp() * 1000)
PARTS = ("2025", "2026<=13.04", "2026>=14.04")
ALPHA = 0.025


# ───────────────────────────── pure helpers ─────────────────────────────

def cp_upper(x: int, n: int, conf: float = 0.95) -> float:
    """one-sided Clopper-Pearson upper bound of a share: x of n (exact binomial, bisection)."""
    if n <= 0:
        return float("nan")
    if x >= n:
        return 1.0
    lo, hi = 0.0, 1.0
    for _ in range(60):
        p = 0.5 * (lo + hi)
        cdf = sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(x + 1))
        if cdf > 1 - conf:
            lo = p
        else:
            hi = p
    return hi


def min_x(ms: list[float], alpha: float = ALPHA):
    """the smallest number of preceded stops X with exact one-sided p <= alpha given the matched shares (None = not reachable even with every stop preceded)."""
    for x in range(0, len(ms) + 1):
        if poisson_binomial_ge(ms, x) <= alpha:
            return x
    return None


def prep(t: Trade) -> Trade:
    """prefix arrays of one trade (idempotent)."""
    if hasattr(t, "pc"):
        return t
    cnt = np.asarray(t.cnt, np.float64)
    notl = np.asarray(t.notl, np.float64)
    t.pc = np.concatenate(([0], np.cumsum(cnt, dtype=np.int64)))
    t.pbl = prefix_bad(t.lok)
    okL = np.asarray(t.ok["L"], bool)
    t.evP = cluster_cond(cnt, notl, None) & okL
    t.pP = np.concatenate(([0], np.cumsum(t.evP, dtype=np.int64)))
    t.ke = int(t.ent // 1000 - t.b0)                      # the entry second (bar index)
    t.xe = int(t.ext // 1000 - t.b0)                      # the exit second
    return t


def value(t: Trade, kind: str, a: int, b: int):
    """None = not evaluable (no data, never 0), else 0 / 1: the event in bars [a, b)."""
    prep(t)
    if a < 0 or b > t.n or b <= a:
        return None
    if kind in ("L", "B"):
        if t.Q[kind][b] - t.Q[kind][a] > 0:
            return None
        return int(t.P[kind][b] - t.P[kind][a] > 0)
    if kind == "P":
        if t.Q["L"][b] - t.Q["L"][a] > 0:
            return None
        return int(t.pP[b] - t.pP[a] > 0)
    if kind in ("c1", "c2", "c3"):
        if t.pbl[b] - t.pbl[a] > 0:
            return None
        return int(t.pc[b] - t.pc[a] >= int(kind[1]))
    raise ValueError(kind)


WINDOWS = {"5 min": lambda t, k: (k - 300, k - 10), "whole life": lambda t, k: (t.ke, k - 10)}


def match_cell(T: list[Trade], kind: str, wname: str, setno: int = 1):
    """one row per stop of the part: x (0 / 1 / None), matched n / hit / not evaluable, matched trades with the event. Matched = the other trades of the part still open at the stop's age
    (set 2: and the adverse excursion at the window start within +-25 bps, >= 5 matched)."""
    wf = WINDOWS[wname]
    out = []
    for s in T:
        if s.cl != "stop" or not s.trig:
            continue
        prep(s)
        age = s.trig - s.ent
        ks = s.trig // 1000 - s.b0
        a, b = wf(s, ks)
        x = value(s, kind, a, b)
        es = s.exc(ks)
        hit = tot = nd = 0
        hits = []
        for j in T:
            if j is s or j.ext <= j.ent + age:
                continue
            kj = (j.ent + age) // 1000 - j.b0
            if setno == 2 and abs(j.exc(kj) - es) > 25.0:
                continue
            aj, bj = wf(j, kj)
            v = value(j, kind, aj, bj)
            if v is None:
                nd += 1
            else:
                tot += 1
                hit += v
                if v:
                    hits.append((j, kj))
        out.append(dict(t=s, x=x, m_n=tot, m_hit=hit, m_nd=nd, m=(hit / tot) if tot else None, hits=hits, exc=es, ks=ks))
    return out


def summarize(rows: list[dict], setno: int = 1) -> dict:
    R = [r for r in rows if r["x"] is not None and r["m"] is not None and (setno == 1 or r["m_n"] >= 5)]
    xs, ms = [r["x"] for r in R], [r["m"] for r in R]
    if not R:
        return dict(n=0, of=len(rows))
    p, kind = one_sided_p(xs, ms)
    p_le = float(np.convolve.reduce([np.array([1 - m, m]) for m in ms])[: int(sum(xs)) + 1].sum()) if len(ms) else float("nan")
    return dict(n=len(R), of=len(rows), sx=int(sum(xs)), sm=float(sum(ms)), p=p, kind=kind, p_le=p_le, mean_m=100 * float(np.mean(ms)),
                pooled_m=100 * sum(r["m_hit"] for r in R) / max(1, sum(r["m_n"] for r in R)), pairs=sum(r["m_n"] for r in R), nd=sum(r["m_nd"] for r in R),
                xstar=min_x(ms), x_share=100 * float(np.mean(xs)))


def fmt_cell(s: dict) -> str:
    if not s["n"]:
        return f"0 (of {s['of']})"
    xs = "not reachable" if s["xstar"] is None else f"{s['xstar']} of {s['n']} ({100 * s['xstar'] / s['n']:.0f} %)"
    return f"{s['n']} (of {s['of']}) | {s['sx']} ({s['x_share']:.0f} %) | {s['sm']:.2f} ({s['mean_m']:.1f} %) | {s['p']:.3g} {s['kind']} | {s['p_le']:.2f} | {xs}"


def pb_le(ms: list[float], x: int) -> float:
    pm = np.array([1.0])
    for m in ms:
        pm = np.convolve(pm, [1.0 - m, m])
    return float(pm[: x + 1].sum())


# ───────────────────────────── firings ─────────────────────────────

def firings(t: Trade, print_only: bool = False) -> list[int]:
    """detection seconds (episode starts of `s1b.episodes`) of the short-liquidation cluster that lie INSIDE the open trade (entry second <= s < exit second) and are readable."""
    prep(t)
    cnt, notl = np.asarray(t.cnt, np.float64), np.asarray(t.notl, np.float64)
    ep = episodes(cnt, notl, None if print_only else t.thr)
    ok = np.asarray(t.ok["L"], bool)
    return [s for s, _t1, _e in ep if t.ke <= s < t.xe and ok[s]]


def clause_at(t: Trade, s: int) -> str:
    c60, n60 = float(rsum(np.asarray(t.cnt, np.float64), 60)[s]), float(rsum(np.asarray(t.notl, np.float64), 60)[s])
    pr = c60 >= 3
    no = t.thr is not None and n60 > 0 and n60 >= t.thr
    return "print + notional" if (pr and no) else ("print" if pr else ("notional" if no else "none"))


def business(T: list[Trade], print_only: bool) -> dict:
    """all firings inside open trades of the part: N, K on trades ending in a stop, b_fire (share of the part's trades open at the firing age that end in a stop, mean over firings)."""
    N = K = 0
    bf = []
    for t in T:
        for s in firings(t, print_only):
            age = (t.b0 + s) * 1000 - t.ent
            op = [j for j in T if j.ext > j.ent + age and j.ent <= (t.b0 + s) * 1000 + 10 ** 9]
            op = [j for j in T if j.ext > j.ent + age]
            N += 1
            K += t.cl == "stop"
            bf.append(100 * sum(j.cl == "stop" for j in op) / max(1, len(op)))
    return dict(N=N, K=K, share=(100 * K / N if N else float("nan")), b_fire=(float(np.mean(bf)) if bf else float("nan")))


# ───────────────────────────── control ─────────────────────────────

def load_ctrl(d: str):
    edges, agg = None, None
    errs = []
    for f in sorted(os.listdir(d)):
        if f.startswith("b-ctrl-") and f.endswith(".json"):
            x = json.load(open(f"{d}/{f}"))
            edges = np.array(x["edges"], float)
            errs += x.get("errors", [])
            for c in x["coins"]:
                agg = (agg or []) + [c]
    return edges, agg or [], errs


def band(edges: np.ndarray, coins: list[dict], lo: float, hi: float) -> dict:
    """moments of all coins whose rise lies in [lo, hi] bps: n and the hits of each variant; per-coin concentration."""
    mid = 0.5 * (edges[:-1] + edges[1:])
    sel = (mid >= lo) & (mid <= hi)
    out = dict(n=0, coins=0, top=0)
    for k in ("L", "P", "c1", "c2", "c3"):
        out[k] = 0
    per = []
    for c in coins:
        nn = int(np.asarray(c["n"])[sel].sum())
        if not nn:
            continue
        per.append(nn)
        out["n"] += nn
        out["coins"] += 1
        for k in ("L", "P", "c1", "c2", "c3"):
            out[k] += int(np.asarray(c[k])[sel].sum())
    out["top"] = (max(per) / out["n"]) if per else float("nan")
    return out


# ───────────────────────────── report ─────────────────────────────

def main(a_dir: str, out_md: str, ctrl_dir: str | None, out_json: str | None):
    ds = []
    for f in sorted(os.listdir(a_dir)):
        if f.startswith("tr-") and f.endswith(".pkl"):
            ds += pickle.load(open(f"{a_dir}/{f}", "rb"))
    seen, trades = set(), []
    for d in ds:
        k = (d["id"], d["line"])
        if k in seen:
            continue
        seen.add(k)
        d = dict(d)
        d["period"] = d["period"] if d["period"] == "2025" else (PARTS[1] if d["ent"] < SW_MS else PARTS[2])
        trades.append(Trade(d))
    parts = {p: [t for t in trades if t.period == p] for p in PARTS}
    stops = {p: [t for t in parts[p] if t.cl == "stop" and t.trig] for p in PARTS}
    md, js = [], {}
    o = md.append
    nst = sum(len(v) for v in stops.values())
    o(f"## (a) stage 1b — critic round 18 part B: {len(trades)} trades, {nst} stops with a trigger; parts split at 14.04.2026 (matching inside a part)\n")
    o("Trials counted: events L, P, c1-c3, B × windows 5 min and whole life × set 1 / 2 × 3 parts — descriptive, none called an association. Clock: the print's own event time; stops at the trigger second.\n")

    # --- 2 + 3: power, whole life, set 2 label
    o("### 1. L (cluster as defined) — power per cell and the whole-life window\n")
    o("`smallest X` = the least number of preceded stops that reaches exact one-sided p ≤ 0.025 given the matched shares (the MDE of the cell); `P(X ≤ Σx | none)` = chance of an outcome this low with no association (≈ 1: a minus cannot show).\n")
    o("| window | set | part | stops n | Σx (% of stops) | Σm (mean matched %) | p | P(X ≤ Σx \\| none) | smallest X with p ≤ 0.025 |")
    o("|---|---|---|---|---|---|---|---|---|")
    cells = {}
    for wname, setno, lab in (("5 min", 2, "set 2 = the fast stops only"), ("5 min", 1, "set 1 (age only)"), ("whole life", 1, "set 1 (age only)")):
        for p in PARTS:
            rows = match_cell(parts[p], "L", wname, setno)
            s = summarize(rows, setno)
            cells[(wname, setno, p)] = (rows, s)
            o(f"| {wname} | {lab} | {p} | {fmt_cell(s)} |")
    o("")
    js["cells_L"] = {f"{k[0]}|{k[1]}|{k[2]}": {kk: vv for kk, vv in v[1].items()} for k, v in cells.items()}

    # --- 4: ladder
    o("### 2. Recall ladder, print clause only (no 7-day history, no waiting for the download) — short-liquidation prints of the coin\n")
    o("Stops with ≥ 1 / ≥ 2 / ≥ 3 prints in the window against the same-age open trades of the part (set 1). `matched` = mean of the stops' matched shares. Description, 18 cells.\n")
    o("| window | prints | part | stops n (of) | stops with it n (%) | matched % (pooled pairs) | ratio | P(X ≥ Σx) exact |")
    o("|---|---|---|---|---|---|---|---|")
    for wname in WINDOWS:
        for kind in ("c1", "c2", "c3"):
            for p in PARTS:
                rows = match_cell(parts[p], kind, wname, 1)
                s = summarize(rows, 1)
                if not s["n"]:
                    o(f"| {wname} | ≥ {kind[1]} | {p} | 0 (of {s['of']}) ||||")
                    continue
                ratio = (s["x_share"] / s["mean_m"]) if s["mean_m"] > 0 else float("nan")
                o(f"| {wname} | ≥ {kind[1]} | {p} | {s['n']} (of {s['of']}) | {s['sx']} ({s['x_share']:.0f} %) | {s['mean_m']:.1f} ({s['pooled_m']:.1f}) | {ratio:.2f} | {s['p']:.3g} |")
    o("")

    # --- 5: business read
    o("### 3. Business read — all cluster firings inside open trades\n")
    o("A firing = the detection second of a cluster of the coin (`s1b.episodes`, new episode ≥ 5 min after the previous end) while a trade of ours is open and the liquidation hours are present. "
      "Of N firings K are on trades that end in a stop; b_fire = share of the part's trades open at the same age that end in a stop (mean over the firings). Yardstick (coordinator): 22–29 of 100 needed, base 5–8.\n")
    o("| definition | part | trades | N firings | K on a stop-ending trade | of 100 firings | b_fire | stops with a firing before the stop − 10 s (recall) |")
    o("|---|---|---|---|---|---|---|---|")
    rec = {}
    for po, nm in ((False, "as defined (notional + print)"), (True, "print clause only")):
        for p in PARTS + ("all",):
            T = parts[p] if p != "all" else trades
            if p == "all":
                bz = dict(N=0, K=0, share=float("nan"), b_fire=float("nan"))
                Nn = Kk = 0
                bfs = []
                for q in PARTS:
                    b = business(parts[q], po)
                    Nn += b["N"]
                    Kk += b["K"]
                    bfs += [b["b_fire"]] * b["N"] if b["N"] else []
                bz = dict(N=Nn, K=Kk, share=100 * Kk / Nn if Nn else float("nan"), b_fire=float(np.mean(bfs)) if bfs else float("nan"))
                S_ = [t for q in PARTS for t in stops[q]]
            else:
                bz = business(T, po)
                S_ = stops[p]
            rc = 0
            for t in S_:
                ks = t.trig // 1000 - t.b0
                fs = [s for s in firings(t, po) if s < ks - 10]
                rc += bool(fs)
            rec[(po, p)] = (rc, len(S_))
            o(f"| {nm} | {p} | {len(T)} | {bz['N']} | {bz['K']} | {bz['share']:.0f} | {bz['b_fire']:.1f} | {rc} of {len(S_)} |")
    rc, nn = rec[(False, "all")]
    rcp, _ = rec[(True, "all")]
    o(f"\nRecall ceiling: {rc} of {nn} stops preceded by the cluster as defined (one-sided 95 % upper bound {100 * cp_upper(rc, nn):.0f} %); {rcp} of {nn} with the print clause only ({100 * cp_upper(rcp, nn):.0f} %).\n")
    js["recall"] = dict(defined=[rc, nn], print_only=[rcp, nn])

    o("### 4. Trade by trade — the stops with a cluster before them (print clause only is the wider net) and the matched trades with a cluster\n")
    o("| part | stop | day | clause at detection | lead s (before the stop) | excursion at detection, bps | bps from detection to the stop | exit at detection saves ≈ bps of the entry price (before 1 bp slip + fee) |")
    o("|---|---|---|---|---|---|---|---|")
    n_listed = 0
    for p in PARTS:
        for t in stops[p]:
            ks = t.trig // 1000 - t.b0
            fs = [s for s in firings(t, True) if s < ks - 10]
            if not fs:
                continue
            s = fs[0]
            ex = (t.last[s] - t.ent_px) / t.ent_px * 1e4
            left = (t.last[ks] - t.last[s]) / t.ent_px * 1e4
            o(f"| {p} | {t.id} | {t.day} | {clause_at(t, s)} | {ks - s} | {ex:.0f} | {left:.0f} | {left:.0f} |")
            n_listed += 1
    if not n_listed:
        o("| — | none | | | | | | |")
    o("")
    o("Matched trades with a cluster in the stop's 5-min window (set 1; how they ended):\n")
    o("| part | for stop | matched trade | its class | seconds from the matched moment to its end |")
    o("|---|---|---|---|---|")
    n_m = 0
    for p in PARTS:
        rows = match_cell(parts[p], "L", "5 min", 1)
        for r in rows:
            for j, kj in r["hits"][:8]:
                age_end = (j.ext - (j.b0 + kj) * 1000) / 1000.0
                o(f"| {p} | {r['t'].id} | {j.id} | {j.cl} | {age_end:.0f} |")
                n_m += 1
    if not n_m:
        o("| — | | none | | |")
    o("")

    # --- 7: B and S
    o("### 5. B and S\n")
    Bn = sum(1 for p in PARTS for t in stops[p] if value(t, "B", t.trig // 1000 - t.b0 - 300, t.trig // 1000 - t.b0 - 10) is not None)
    Bx = sum(1 for p in PARTS for t in stops[p] if value(t, "B", t.trig // 1000 - t.b0 - 300, t.trig // 1000 - t.b0 - 10) == 1)
    Bw = sum(1 for p in PARTS for t in stops[p] if value(t, "B", t.ke, t.trig // 1000 - t.b0 - 10) == 1)
    o(f"B (BTC minute ≥ 3 sd up in the 5-min window): {Bx} of {Bn} evaluable stops; whole-life window {Bw}; one-sided 95 % upper bound of the recall {100 * cp_upper(Bx, Bn):.0f} %. Closed as defined; "
      "untested variants (listed, not run): BTC short-liquidation burst, whole-life BTC move, BTC move in bps rather than sd. S (stop-hunt burst, 5-s taker buy ≥ 3 × median): **not an event as defined** — it holds on 21–24 % of seconds "
      "(`s1b-a-attack.md` §4), so 100 of 100 means nothing; the level-tied version (a burst THROUGH the stop level) is arm 3 E3 against its comparator, nothing more here.\n")
    js["B"] = dict(x=Bx, n=Bn, whole_life=Bw)

    # --- 1: price-alone control
    if ctrl_dir and os.path.isdir(ctrl_dir) and any(f.startswith("b-ctrl-") for f in os.listdir(ctrl_dir)):
        edges, coins, errs = load_ctrl(ctrl_dir)
        o("### 6. Price-alone control — same rise in the same time, no trade of ours (Nov 2025, old feed regime, all coins of the tick store)\n")
        o(f"Control moments: every 5 s of every coin with a readable tape, liquidation hours present for [t − 359, t − 10), no trade of ours open in [t − 300, t]; rise = price(t − 10) / price(t − 300) − 1. "
          f"A stop's band = rise within [0.8 R, 1.25 R] of its own rise R. {len(coins)} coins, {len(errs)} coin errors. The period is Nov 2025 only (the 2025 stops are Aug–Dec): a description, not a match of the month.\n")
        o("| stop | day | rise R bps | cluster x (5 min) | control moments (coins · top coin share) | control share: cluster as defined / print clause / ≥ 1 print / ≥ 3 prints |")
        o("|---|---|---|---|---|---|")
        ms_all, xs_all, ms_fast, xs_fast = [], [], [], []
        for t in stops["2025"]:
            ks = t.trig // 1000 - t.b0
            p0, p1 = t.last[ks - 300], t.last[ks - 10]
            if not (p0 > 0 and p1 > 0):
                continue
            R = (p1 / p0 - 1) * 1e4
            if R < 20:
                continue
            x = value(t, "L", ks - 300, ks - 10)
            bd = band(edges, coins, 0.8 * R, 1.25 * R)
            if bd["n"] == 0:
                o(f"| {t.id} | {t.day} | {R:.0f} | {x} | 0 ||")
                continue
            shr = {k: bd[k] / bd["n"] for k in ("L", "P", "c1", "c3")}
            o(f"| {t.id} | {t.day} | {R:.0f} | {'—' if x is None else x} | {bd['n']} ({bd['coins']} · {100 * bd['top']:.0f} %) | " + " / ".join(f"{100 * shr[k]:.1f} %" for k in ("L", "P", "c1", "c3")) + " |")
            if x is not None:
                ms_all.append(shr["L"])
                xs_all.append(x)
                if abs(t.exc(ks)) < 1e-9:
                    ms_fast.append(shr["L"])
                    xs_fast.append(x)
        if ms_all:
            o(f"\nWith the control share as m_i (cluster as defined): all rising 2025 stops {sum(xs_all)} of {len(xs_all)} preceded vs expected {sum(ms_all):.2f}, P(X ≥ observed) = {poisson_binomial_ge(ms_all, sum(xs_all)):.3g}; "
              f"fast stops (window starts at the entry) {sum(xs_fast)} of {len(xs_fast)} vs expected {sum(ms_fast):.2f}, P = {poisson_binomial_ge(ms_fast, sum(xs_fast)) if ms_fast else float('nan'):.3g}. "
              "A cluster share at the same rise ≫ the age-matched 0.6 % means the L 2025 cell is the rise itself.\n")
        js["ctrl"] = dict(coins=len(coins), errors=len(errs))
    else:
        o("### 6. Price-alone control — runs inside `s1b.py b` (same tape pass); result file `b-ctrl-0.json` not there yet.\n")
    open(out_md, "w", encoding="utf-8").write("\n".join(md) + "\n")
    if out_json:
        json.dump(js, open(out_json, "w"), indent=1, default=str)
    print("\n".join(md))


if __name__ == "__main__":
    a = sys.argv[1]
    o_ = sys.argv[2]
    c = sys.argv[sys.argv.index("--ctrl") + 1] if "--ctrl" in sys.argv else None
    j = sys.argv[sys.argv.index("--json") + 1] if "--json" in sys.argv else None
    main(a, o_, c, j)
