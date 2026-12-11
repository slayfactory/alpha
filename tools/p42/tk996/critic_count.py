#!/usr/bin/env python3
"""TK-996 critic count (11.12.2026): MONEY as three lines for the cells of the executor's step 1, and the «activity» twins of the selling clause. Stored trades + stored 1-s tape + the executor's eval2.json; no book read, no engine run.

  TK991_TICKFIX=/data/tk991/entry_sec.json /data/tk943/venv/bin/python critic_count.py /data/tk985/p3/run /data/tk991/tape75 /data/tk996/out/eval2.json <out.json>      (srv; /data/tk996/code + /data/tk991/code on the path)

Part 1 — P258 (zone exit at E + 20 bps held 1 s, `stall_count.one`): per trade the money of the exit (no re-entry / ONE re-entry, 1 bp a leg) -> three lines for: all fires (the price-alone twin), Def A, Def B,
         the selling alone, and the false side of each. The book flag is applied at the FIRST fire only; a second fire after the re-entry is the price rule (no book flag there): stated beside.
Part 2 — S60 / S300 (state «open N s, never 10 bps our way, level untouched, not in profit», `states.in_state`): exit at market at tau_S (engine formulas, +1 bp a leg);
         `no` = no re-entry; `ride` = ONE re-entry at the engine's entry line E, then the original trade (`stall_count.reentry`); `sec` = the same state rule once more N s after the re-entry (state only, no flow flag).
         Three lines for: the state alone (twin), state + selling (tape flag and the executor's flag), the false side, and the activity twins.
Part 3 — activity twins of FLOW on the 1-s tape (bv / sv = taker-buy / taker-sell notional a second): a flag = the sum over the N bars after the entry bar >= the median of the rolling N-s sums over the 30 min before the entry bar.
         SELL (the executor's clause on the tape), BUY, ALL (buy + sell), CNT (prints), RNG (high - low), NETSELL (sell > buy in the window). Counts by class and year; agreement of SELL with the executor's flag.
Found on seen data: a description for the critic's record, not a verdict rule.
"""
from __future__ import annotations

import collections
import json
import sys

import numpy as np

for p in ("/data/tk996/code", "/data/tk991/code"):
    sys.path.insert(0, p)
import stall_count as S  # noqa: E402
import states as ST  # noqa: E402

K, Cn, C = S.K, S.Cn, S.C
CLS = ("stop", "small", "win")
COST = 1.0
MON = {"2025": 153.0 / 30.44, "2026": 317.0 / 30.44}
MONTHS = sum(MON.values())


def state_exit(t, ctxs, n: int) -> dict | None:
    b1 = t.ke + n
    cp = Cn.cap(t, ctxs, b1)
    if cp is None:
        return None
    ctx = ctxs.get(t)
    t_ms = int((t.b0 + b1 + 1) * 1000)
    f = sum(C.remaining(L, t_ms) for k, L in ctx.lots.items() if k >= 0 and L["ent_ms"] < t_ms) / S.TOT
    ent, px1 = t.ent_px / 1e8, cp["px"]
    no = cp["cf"] / 25.0 - t.pnl / 25.0 - 0.01 * COST * f
    d = dict(f=f, adv=(px1 - ent) / ent * 1e4, base=t.pnl / 25.0, no=no, ride=no, sec=no, st="none")
    r1 = S.reentry(t, b1)
    if r1 is not None and r1[0] == "dead":
        d["st"] = "dead"
    elif r1 is not None:
        k, f1 = r1
        if k >= t.xe:
            d["st"] = "after"
        else:
            d["ride"] = d["sec"] = 0.01 * f * ((f1 - px1) / ent * 1e4 - S.FEE_RT - 2 * COST)
            d["st"] = "ride"
            px = t.px
            a, b = k + 1, k + n + 1
            tau2 = int((t.b0 + k + n + 1) * 1000)
            if k + n < len(px["last"]) and tau2 < t.ext and not (px["last"][a:b] < f1 * 0.999).any() and not (px["lo"][a:b] <= t.L).any() and px["last"][k + n] >= f1:
                _ms, px2, _cut = C.exec_at(ctx, tau2)
                d["sec"] = no + 0.01 * f * ((f1 - px2 / 1e8) / ent * 1e4 - S.FEE_RT - 2 * COST)
                d["st"] = "second"
    return d


def activity(t, n: int) -> dict:
    z, ke = np.load(f"{t._tape_dir}/{t.id}.npz"), t.ke
    a0 = max(0, ke - 1800)
    out = {}
    ser = dict(SELL=z["sv"].astype(float), BUY=z["bv"].astype(float), CNT=z["cnt"].astype(float))
    ser["ALL"] = ser["SELL"] + ser["BUY"]
    for nm, v in ser.items():
        c = np.concatenate([[0.0], np.cumsum(v[a0:ke])])
        roll = c[n:] - c[:-n]
        x = float(v[ke + 1:ke + n + 1].sum())
        out[nm] = bool(len(roll) and x > 0 and x >= float(np.median(roll)))
        out[nm + "_r"] = x / float(np.median(roll)) if len(roll) and np.median(roll) > 0 else None
    hi, lo = t.px["hi"], t.px["lo"]
    w = np.lib.stride_tricks.sliding_window_view
    if ke - a0 >= n:
        rr = w(hi[a0:ke], n).max(1) - w(lo[a0:ke], n).min(1)
        out["RNG"] = bool(hi[ke + 1:ke + n + 1].max() - lo[ke + 1:ke + n + 1].min() >= float(np.median(rr)))
    else:
        out["RNG"] = False
    out["NETSELL"] = bool(ser["SELL"][ke + 1:ke + n + 1].sum() > ser["BUY"][ke + 1:ke + n + 1].sum())
    return out


def lines(rows: list, key: str) -> str:
    """three lines n · Σ %, pp a month all / 2025 / 2026 / K5N + e, months + / −."""
    if not rows:
        return "0 fires"
    s = {c: (sum(1 for r in rows if r["cl"] == c), sum(r[key] for r in rows if r["cl"] == c)) for c in CLS}
    tot = sum(v for _, v in s.values())
    y = {p: sum(r[key] for r in rows if r["part"] == p) / MON[p] for p in MON}
    k5 = sum(r[key] for r in rows if r["line"] == "both") / MONTHS
    by = collections.defaultdict(float)
    for r in rows:
        by[r["mo"]] += r[key]
    pos, neg = sum(1 for v in by.values() if v > 1e-9), sum(1 for v in by.values() if v < -1e-9)
    n = len(rows)
    return (f"{n:3d} = {s['win'][0]}·{s['small'][0]}·{s['stop'][0]} N {100 * s['stop'][0] / n:4.1f} | stops {s['stop'][1]:+7.2f} | small {s['small'][1]:+7.2f} | wins {s['win'][1]:+7.2f} | "
            f"pp/mo {tot / MONTHS:+.2f} ({y['2025']:+.2f} / {y['2026']:+.2f} / K5N {k5:+.2f}) | months {pos}+/{neg}−")


def yearcnt(rows: list) -> str:
    o = []
    for p in ("2025", "2026"):
        c = collections.Counter(r["cl"] for r in rows if r["part"] == p)
        n = sum(c.values())
        o.append(f"{p}: {n} = {c['win']}·{c['small']}·{c['stop']} N {100 * c['stop'] / n if n else 0:.1f}")
    return " ; ".join(o)


def main(root: str, tape: str, evalp: str, outp: str):
    T = K.load_trades(root, tape)
    ctxs = Cn.Ctxs(tape)
    natrs = {t.id: t.natr() for t in T}
    ev = {(r["id"], r["pop"]): r for r in json.load(open(evalp))}
    allst = collections.Counter(t.cl for t in T)
    print("trades", len(T), dict(allst), "months", round(MONTHS, 2), "| base Σ % by class", {c: round(sum(t.pnl / 25.0 for t in T if t.cl == c), 2) for c in CLS})
    dump = {}

    # ---------- part 1: P258
    rows = []
    for t in T:
        d = S.one(t, ctxs, natrs[t.id], t.E * 1.002, 1, t.i0)
        if not d:
            continue
        no, re = S.money(d, COST)
        e = ev.get((t.id, "P258"), {})
        rows.append(dict(id=t.id, cl=t.cl, part=t.period, mo=t.mo, line=t.line, no=no, re=re, st=d["state"], adv=d["loss_bps"], age=d["fire_s"], valid=bool(e.get("valid")),
                         **{k: bool(e.get(k)) for k in ("flow", "depth_a", "depth_b", "A", "B")}))
    dump["P258"] = rows
    V = [r for r in rows if r["valid"]]
    print(f"\n== P258 zone exit E + 20 bps held 1 s: {len(rows)} fires, {len(V)} with a valid book. Columns: n = w·s·st N | stops Σ % | small Σ % | wins Σ % | pp a month (2025 / 2026 / K5N + e) | months")
    for key, lab in (("no", "no re-entry"), ("re", "ONE re-entry (second fire = price rule)")):
        print(f"-- {lab}")
        for nm, sel in (("all 258 fires (price alone)", rows), ("valid 241 (price alone, twin)", V), ("Def A", [r for r in V if r["A"]]), ("Def A false side", [r for r in V if not r["A"]]),
                        ("Def B", [r for r in V if r["B"]]), ("Def B false side", [r for r in V if not r["B"]]), ("selling alone", [r for r in V if r["flow"]]), ("no selling", [r for r in V if not r["flow"]]),
                        ("depth A alone", [r for r in V if r["depth_a"]]), ("depth A false", [r for r in V if not r["depth_a"]])):
            print(f"{nm:30s} | {lines(sel, key)}")
    for c in CLS:
        x = [r for r in rows if r["cl"] == c]
        print(f"per trade, all 258, {c}: n {len(x)} no {np.mean([r['no'] for r in x]):+.3f} re {np.mean([r['re'] for r in x]):+.3f} adverse bps at the fire p50 {np.median([r['adv'] for r in x]):.0f} age s p50 {np.median([r['age'] for r in x]):.0f}")

    # ---------- parts 2 + 3: states
    for n in (60, 300):
        pop = f"S{n}"
        rows = []
        for t in T:
            if not ST.in_state(t, n):
                continue
            d = state_exit(t, ctxs, n)
            if d is None:
                rows.append(dict(id=t.id, cl=t.cl, part=t.period, mo=t.mo, line=t.line, nocap=True))
                continue
            e = ev.get((t.id, pop), {})
            rows.append(dict(id=t.id, sym=t.sym, cl=t.cl, part=t.period, mo=t.mo, line=t.line, valid=bool(e.get("valid")), xflow=bool(e.get("flow")), xA=bool(e.get("A")), xB=bool(e.get("B")),
                             life=(t.ext - t.ent) / 1000.0, **d, **activity(t, n)))
        nc = [r for r in rows if r.get("nocap")]
        rows = [r for r in rows if not r.get("nocap")]
        dump[pop] = rows
        V = [r for r in rows if r["valid"]]
        print(f"\n== {pop}: {len(rows)} in the state ({len(nc)} without a counterfactual), {len(V)} with a valid book; class counts {dict(collections.Counter(r['cl'] for r in rows))}")
        ag = sum(1 for r in V if r["SELL"] == r["xflow"])
        print(f"tape SELL flag == the executor's flow flag on {ag} of {len(V)} valid; re-entry states {dict(collections.Counter(r['st'] for r in rows))}")
        for c in CLS:
            x = [r for r in rows if r["cl"] == c]
            if x:
                print(f"per trade {c}: n {len(x)} base {np.mean([r['base'] for r in x]):+.3f} no {np.mean([r['no'] for r in x]):+.3f} ride {np.mean([r['ride'] for r in x]):+.3f} sec {np.mean([r['sec'] for r in x]):+.3f} "
                      f"adverse bps at tau p25/50/75 {[round(float(np.percentile([r['adv'] for r in x], q))) for q in (25, 50, 75)]} open share f mean {np.mean([r['f'] for r in x]):.2f}")
        for key, lab in (("no", "no re-entry"), ("ride", "ONE re-entry, then the original trade"), ("sec", "ONE re-entry + the state rule once more")):
            print(f"-- {lab}")
            sels = [("state alone, all (twin)", rows), ("state alone, valid (twin)", V), ("state + selling (executor flag, valid)", [r for r in V if r["xflow"]]), ("state, no selling (executor, valid)", [r for r in V if not r["xflow"]]),
                    ("state + SELL (tape, all)", [r for r in rows if r["SELL"]]), ("state, no SELL (tape, all)", [r for r in rows if not r["SELL"]])]
            for a in ("BUY", "ALL", "CNT", "RNG", "NETSELL"):
                sels.append((f"state + {a} (tape, all)", [r for r in rows if r[a]]))
                sels.append((f"state, no {a} (tape, all)", [r for r in rows if not r[a]]))
            for nm, sel in sels:
                print(f"{nm:38s} | {lines(sel, key)}")
        print("-- counts by year (w·s·st, N of 100)")
        for a in ("SELL", "BUY", "ALL", "CNT", "RNG", "NETSELL"):
            print(f"{a:8s} true: {yearcnt([r for r in rows if r[a]])} || false: {yearcnt([r for r in rows if not r[a]])}")
        both = collections.Counter((r["SELL"], r["BUY"], r["cl"] == "stop") for r in rows)
        print("SELL × BUY × stop:", {f"S{int(a)}B{int(b)}{'st' if c else 'non'}": v for (a, b, c), v in sorted(both.items())})
        if n == 60:
            sel = [r for r in rows if r["SELL"]]
            by = collections.defaultdict(lambda: collections.defaultdict(float))
            cn = collections.defaultdict(collections.Counter)
            for r in sel:
                by[r["mo"]][r["cl"]] += r["no"]
                cn[r["mo"]][r["cl"]] += 1
            print("-- S60 + SELL (tape, all), no re-entry, by month: n w·s·st | stops Σ % | small Σ % | wins Σ % | net")
            for m in sorted(by):
                print(f"{m} | {cn[m]['win']}·{cn[m]['small']}·{cn[m]['stop']} | {by[m]['stop']:+.2f} | {by[m]['small']:+.2f} | {by[m]['win']:+.2f} | {sum(by[m].values()):+.2f}")
            print("-- the stops of S60, one line each: id | year | SELL BUY ALL RNG | sell ratio | adverse bps at 60 s | base % | Δ no / ride / sec | life s")
            for r in sorted((r for r in rows if r["cl"] == "stop"), key=lambda r: r["id"].split("-")[-1]):
                print(f"{r['id']} | {r['part']} | {int(r['SELL'])} {int(r['BUY'])} {int(r['ALL'])} {int(r['RNG'])} | {r['SELL_r'] if r['SELL_r'] is None else round(r['SELL_r'], 2)} | {r['adv']:.0f} | {r['base']:+.2f} | {r['no']:+.2f} / {r['ride']:+.2f} / {r['sec']:+.2f} | {r['life']:.0f}")
    json.dump(dump, open(outp, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:5])
