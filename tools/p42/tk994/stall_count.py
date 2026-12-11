#!/usr/bin/env python3
"""TK-994 (framing audit, item 4): the auditor's recount of the «stalled approach» exit on the 616 stored trades of TK-991. Stored trades + the stored 1-s tape only, NO engine run.

  TK991_TICKFIX=/data/tk991/entry_sec.json python3 stall_count.py /data/tk985/p3/run /data/tk991/tape75 <out.json>      (srv; needs /data/tk991/code and TK985_CODE on the path)

Object: the owner's picture 3 («вошло в зону … и развернулось») read with the zone = the engine's OWN entry zone [L, E], E = L x (1 + 25 bps): we are sold when the price comes into that zone;
the scenario is locally cancelled when the price LEAVES it upward with the level never touched (the setup is alive: «сетап не кололся»).
  fire      = the first 1-s close >= E x (1 + g) held for N consecutive seconds, between the entry and the first 1-s low <= L (after a touch the rule is off: the engine's return exit owns that state);
  action    = market exit of the open position (`ev_cf` E8, engine formulas) + cost c per market leg;
  re-entry  = ONE (В-235): the engine's own entry line again (a fresh approach to E from above, level untouched, within 60 min, `lib.reentry_engine`, g = 0); after it the SAME rule may fire once more (final, no
              further re-entry); no second fire = the position rides the original trade to its original exit. A re-entry after the original exit is counted apart (no money).
Timer family (second, 5 cells): fire = the first close >= the entry price at or after T s with the level untouched.
Money: % of the deposit (engine net x 5 on 2 500 $ / 25), a move in bps is weighted by the open share f of the position at the fire (lot 1 alone = 0,5). pp a month = sum / 15,44 months.
Found on seen data, 41 cells x re-entry on / off: a description that sizes the test, not a verdict.
"""
from __future__ import annotations

import collections
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk991/code")
import lib as K  # noqa: E402
import counts as Cn  # noqa: E402
import ev_cf as C  # noqa: E402

DAYS = {"2025": 153.0, "2026": 317.0}
MON = 30.44
MONTHS = sum(DAYS.values()) / MON
FEE_RT = 2 * K.FEE_TAKER
GUARDS = [("bps", x) for x in (0.0, 5.0, 10.0, 20.0, 40.0, 80.0)] + [("natr", x) for x in (0.1, 0.25, 0.5, 1.0)]
HOLDS = (1, 5, 30)
TIMERS = (10, 30, 60, 120, 300)
CLS = ("stop", "small", "win")
TOT = 5e8


def fire_bar(t, line: float, n_hold: int, s: int, e: int):
    """first bar b in [s, e) whose close and the n_hold - 1 closes before it are all >= line, before the first bar with a low <= L (that bar excluded)."""
    lo, last = t.px["lo"], t.px["last"]
    if e <= s:
        return None
    tch = np.flatnonzero(lo[s:e] <= t.L)
    e2 = s + int(tch[0]) if len(tch) else e
    ok = last[s:e2] >= line
    if n_hold > 1:
        if len(ok) < n_hold:
            return None
        run = np.convolve(ok.astype(np.int64), np.ones(n_hold, np.int64), "valid")
        w = np.flatnonzero(run == n_hold)
        return s + int(w[0]) + n_hold - 1 if len(w) else None
    w = np.flatnonzero(ok)
    return s + int(w[0]) if len(w) else None


def reentry(t, j: int, horizon: int = 3600):
    """the engine's own entry line again: the first bar k > j with a low <= E after a close > E (a fresh approach from above), within `horizon`; fill at E (a gap below E: the first price of the bar).
    Dead only when that first price is already <= L (the level is pierced before any fill). A stab of L later INSIDE the fill second is not «dead»: the sell at E comes before it
    (TK-991 `lib.reentry_engine` calls that bar dead - a 1-s artifact that drops the fastest breakdowns; audit fix)."""
    lo, last, first = t.px["lo"], t.px["last"], t.px["first"]
    end = min(len(lo), j + 1 + horizon)
    if end <= j + 1:
        return None
    cross = np.flatnonzero((lo[j + 1:end] <= t.E) & (last[j:end - 1] > t.E))
    if len(cross) == 0:
        return None
    k = j + 1 + int(cross[0])
    if first[k] <= t.L:
        return ("dead", None)
    return k, (t.E if first[k] > t.E else float(first[k]))


def one(t, ctxs, natr: float, line: float, n_hold: int, s0: int) -> dict | None:
    b1 = fire_bar(t, line, n_hold, s0, t.xe)
    if b1 is None:
        return None
    cp = Cn.cap(t, ctxs, b1)
    if cp is None:
        return None
    ctx = ctxs.get(t)
    t_ms = int((t.b0 + b1 + 1) * 1000)
    f = sum(C.remaining(L, t_ms) for k, L in ctx.lots.items() if k >= 0 and L["ent_ms"] < t_ms) / TOT
    ent = t.ent_px / 1e8
    px1 = cp["px"]
    d = dict(id=t.id, cl=t.cl, mo=t.mo, part=t.period, line=t.line, f=f, base=t.pnl / 25.0, cap=cp["cf"] / 25.0, loss_bps=(px1 - ent) / ent * 1e4, fire_s=int(b1 - t.ke), state="none", gain=0.0, legs=1)
    r1 = reentry(t, b1)
    if r1 is not None and r1[0] == "dead":
        d["state"] = "dead"
    elif r1 is not None:
        k, f1 = r1
        if k >= t.xe:
            d["state"] = "after"
        else:
            b2 = fire_bar(t, line, n_hold, k + 1, t.xe)
            if b2 is None:
                d["state"], d["gain"], d["legs"] = "ride", (f1 - px1) / ent * 1e4, 2
            else:
                _ms, px2, _cut = C.exec_at(ctx, int((t.b0 + b2 + 1) * 1000))
                d["state"], d["gain"], d["legs"] = "second", (f1 - px2 / 1e8) / ent * 1e4, 3
    return d


def money(d: dict, c: float) -> tuple[float, float]:
    """(Δ without re-entry, Δ with ONE re-entry) in % of the deposit against the engine result."""
    f = d["f"]
    no = d["cap"] - d["base"] - 0.01 * c * f
    if d["state"] == "ride":
        return no, 0.01 * f * (d["gain"] - FEE_RT - 2 * c)
    if d["state"] == "second":
        return no, no + 0.01 * f * (d["gain"] - FEE_RT - 2 * c)
    return no, no


def summ(rows: list, T: list) -> dict:
    out = dict(fires={c: sum(1 for d in rows if d["cl"] == c) for c in CLS})
    n = len(rows)
    out["of100_stops"] = 100.0 * out["fires"]["stop"] / n if n else None
    out["state"] = dict(collections.Counter(d["state"] for d in rows))
    out["state_cl"] = {c: dict(collections.Counter(d["state"] for d in rows if d["cl"] == c)) for c in CLS}
    out["second_by_cl"] = {c: sum(1 for d in rows if d["cl"] == c and d["state"] == "second") for c in CLS}
    out["ride_by_cl"] = {c: sum(1 for d in rows if d["cl"] == c and d["state"] == "ride") for c in CLS}
    for c in (1.0, 5.0):
        for j, nm in ((0, "no"), (1, "re")):
            key = f"{nm}_c{int(c)}"
            out[key] = {cl: sum(money(d, c)[j] for d in rows if d["cl"] == cl) for cl in CLS}
            out[key]["pp"] = sum(out[key][cl] for cl in CLS) / MONTHS
            out[key]["pp25"] = sum(money(d, c)[j] for d in rows if d["part"] == "2025") / (DAYS["2025"] / MON)
            out[key]["pp26"] = sum(money(d, c)[j] for d in rows if d["part"] == "2026") / (DAYS["2026"] / MON)
            out[key]["pp_k5"] = sum(money(d, c)[j] for d in rows if d["line"] == "both") / MONTHS
    mos = sorted({t.mo for t in T})
    by = {m: sum(money(d, 1.0)[1] for d in rows if d["mo"] == m) for m in mos}
    out["months"] = by
    out["months_neg"] = sum(1 for v in by.values() if v < -1e-9)
    out["months_pos"] = sum(1 for v in by.values() if v > 1e-9)
    st = [d for d in rows if d["cl"] == "stop"]
    out["stop_loss_bps_med"] = float(np.median([d["loss_bps"] for d in st])) if st else None
    out["stop_fire_s_med"] = float(np.median([d["fire_s"] for d in st])) if st else None
    out["f_half"] = sum(1 for d in rows if d["f"] <= 0.5 + 1e-9)
    w = [d for d in rows if d["cl"] != "stop"]
    out["nonstop_loss_bps_med"] = float(np.median([d["loss_bps"] for d in w])) if w else None
    return out


def main(root: str, tape: str, outp: str):
    T = K.load_trades(root, tape)
    ctxs = Cn.Ctxs(tape)
    natrs = {t.id: t.natr() for t in T}
    res = dict(n=len(T), classes=dict(collections.Counter(t.cl for t in T)), base={c: sum(t.pnl / 25.0 for t in T if t.cl == c) for c in CLS}, months=MONTHS, cells={})
    # description: the highest close above E before the first touch of L (or the exit), bps over E, by class
    desc = collections.defaultdict(list)
    for t in T:
        lo, last = t.px["lo"], t.px["last"]
        s, e = t.i0, t.xe
        if e <= s:
            desc[t.cl].append(None)
            continue
        tch = np.flatnonzero(lo[s:e] <= t.L)
        e2 = s + int(tch[0]) if len(tch) else e
        desc[t.cl].append(float((last[s:e2].max() / t.E - 1.0) * 1e4) if e2 > s else None)
    res["desc"] = {c: dict(n=len(v), nowin=sum(1 for x in v if x is None), ge={str(g): sum(1 for x in v if x is not None and x >= g) for g in (0, 5, 10, 20, 40, 80, 150)}) for c, v in desc.items()}
    for kind, x in GUARDS:
        for nh in HOLDS:
            rows = []
            for t in T:
                g = x / 1e4 if kind == "bps" else x * natrs[t.id]
                d = one(t, ctxs, natrs[t.id], t.E * (1.0 + g), nh, t.i0)
                if d:
                    rows.append(d)
            res["cells"][f"E+{x:g}{'bps' if kind == 'bps' else 'natr'}·hold{nh}"] = summ(rows, T)
    for tm in TIMERS:
        rows = []
        for t in T:
            d = one(t, ctxs, natrs[t.id], t.ent_px / 1e8, 1, t.ke + tm)
            if d:
                rows.append(d)
        res["cells"][f"timer{tm}s·above entry"] = summ(rows, T)
    json.dump(res, open(outp, "w"))
    print("trades", res["n"], res["classes"], "base Σ %", {k: round(v, 2) for k, v in res["base"].items()})
    print("desc (highest close over E before the touch, bps): n · no window · >= 0/5/10/20/40/80/150")
    for c in CLS:
        dd = res["desc"][c]
        print(" ", c, dd["n"], dd["nowin"], [dd["ge"][k] for k in ("0", "5", "10", "20", "40", "80", "150")])
    print("cell | fires s·m·w | of100 stops | noR c1: stop small win pp | R1 c1: stop small win pp (25 / 26 / K5N) | R1 c5 pp | months +/- | states | second s·m·w | stop loss bps med, fire s med | non-stop loss bps med")
    for nm, s in res["cells"].items():
        fr = s["fires"]
        a, b = s["no_c1"], s["re_c1"]
        print(f"{nm} | {fr['stop']}·{fr['small']}·{fr['win']} | {s['of100_stops'] or 0:.1f} | {a['stop']:+.2f} {a['small']:+.2f} {a['win']:+.2f} {a['pp']:+.2f} | {b['stop']:+.2f} {b['small']:+.2f} {b['win']:+.2f} {b['pp']:+.2f} ({b['pp25']:+.2f} / {b['pp26']:+.2f} / {b['pp_k5']:+.2f}) | "
              f"{s['re_c5']['pp']:+.2f} | {s['months_pos']}/{s['months_neg']} | {s['state_cl']} | {s['second_by_cl']['stop']}·{s['second_by_cl']['small']}·{s['second_by_cl']['win']} | {s['stop_loss_bps_med']} {s['stop_fire_s_med']} | {s['nonstop_loss_bps_med']}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
