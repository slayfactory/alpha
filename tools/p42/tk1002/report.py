#!/usr/bin/env python3
"""TK-1002 report: reads model.json (model.py) and prints, per cell, the three money lines + tail, months, key metrics, pp a month against (a) and the 2,5 % base, the verdict rule of PS-1369.

  python3 -I report.py <model.json> <out.txt> <out.json>        (srv or anywhere with numpy)
% of the deposit = engine net x 5 / 25 (position = deposit, one position at a time = first-come rows). Months: 2025 = 5, 2026 to 13.11 = 11 (TK-999 convention), the new days 14.11-10.12 = 27 / 30,44.
"""
from __future__ import annotations

import collections
import datetime as dt
import json
import sys

import numpy as np

MON = {"P25": 5.0, "P26o": 11.0, "NEW": 27.0 / 30.44}
MON["P26"] = MON["P26o"] + MON["NEW"]
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 12, 10)
SHAPES = {"S1": "2,5 % stop + one immediate re-entry", "S2": "10 % stop, no re-entry", "S3": "10 % stop + far take"}
VAR = ("a", "b", "c", "e", "f")
VLAB = {"a": "(a) as now", "b": "(b) run >= 5 s", "c": "(c) run >= 15 s", "e": "(d)=(e) no clause", "f": "(f) close within 10 bps"}
NEIGH = {"b": ("c",), "c": ("b", "e"), "e": ("c", "f"), "f": ("e",)}
PER4 = (("K0N", "P25"), ("K0N", "P26"), ("K5N", "P25"), ("K5N", "P26"))


def pc(r): return r["pnl"] / 25.0


def per(r):
    if r["mo"] < "2026":
        return "P25"
    return "P26o" if r["day"] <= "2026-11-13" else "NEW"


def fcrows(rows): return [r for r in rows if r["fc"]]


def pp(rows, p):
    ps = ("P26o", "NEW") if p == "P26" else (p,)
    return sum(pc(r) for r in rows if per(r) in ps) / MON[p]


def longest(flags):
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def daily(rows):
    a = np.zeros((D1 - D0).days + 1)
    for r in rows:
        a[min(max((dt.datetime.fromtimestamp(r["ext"] / 1000, dt.timezone.utc).date() - D0).days, 0), len(a) - 1)] += pc(r)
    return a


def metrics(rows):
    rr = fcrows(rows)
    mo = collections.OrderedDict()
    for r in rr:
        mo.setdefault(r["mo"], []).append(r)
    months = sorted({m for m in [f"2025-{i:02d}" for i in range(8, 13)] + [f"2026-{i:02d}" for i in range(1, 13)]})
    net = {m: sum(pc(r) for r in mo.get(m, [])) for m in months}
    d = daily(rr)
    cum = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, c in enumerate(cum):
        if c > hi + 1e-12:
            gap, hi, last = max(gap, i - last), c, i
    gap = max(gap, len(cum) - 1 - last)
    dd = float((np.maximum.accumulate(np.concatenate([[0.0], cum])) - np.concatenate([[0.0], cum])).max())
    o = sorted(rr, key=lambda r: r["ext"])
    st = [r for r in rr if r["kind"] == "stop"]
    sm = [r for r in rr if r["kind"] != "stop" and r["pnl"] <= 0]
    wi = [r for r in rr if r["kind"] != "stop" and r["pnl"] > 0]
    v = np.array([net[m] for m in months])
    return dict(n=len(rr), st_n=len(st), st=sum(map(pc, st)), sm_n=len(sm), sm=sum(map(pc, sm)), wi_n=len(wi), wi=sum(map(pc, wi)), tot=sum(map(pc, rr)),
                tail=sum(1 for r in rr if pc(r) < -2.5), tail_sum=sum(pc(r) for r in rr if pc(r) < -2.5), net=net, rehigh=gap, dd=dd, wr=100.0 * len(wi) / max(1, len(rr)),
                sh=float(d.mean() / d.std(ddof=1) * np.sqrt(365)) if d.std(ddof=1) > 0 else 0.0, srow=longest(r["kind"] == "stop" for r in o), mrow=longest(r["pnl"] <= 0 for r in o),
                worst=float(v.min()), worst_m=months[int(v.argmin())], neg=int((v < 0).sum()), m3=int((v >= 3).sum()),
                rr=float(np.mean([pc(r) for r in wi]) / abs(np.mean([pc(r) for r in st + sm]))) if wi and (st + sm) else 0.0)


def main(mp, outt, outj):
    M = json.load(open(mp))
    out, js = [], {}
    P = out.append
    P("# TK-1002 report: chatter variants of the 60-s stuck-short exit (tape model beside the engine rows); % of the deposit, position = deposit, first-come rows; seen data (PS-1369)")
    P("gate G-fire (model (a) = engine `sb` exits trade by trade): " + "; ".join(f"{k}: both {g['both']} engine-only {g['engine_only']} model-only {g['model_only']} undecided {g['undecided']}" for k, g in M["gate"].items()))
    P("")
    base = {ln: M["base"][ln] for ln in ("K0N", "K5N")}
    bm = {ln: metrics(base[ln]) for ln in base}
    cells = {}
    for sh in SHAPES:
        for ln in ("K0N", "K5N"):
            for v in VAR:
                cells[(sh, ln, v)] = M["cells"][f"{sh}/{ln}/{v}"]
    mt = {k: metrics(v) for k, v in cells.items()}
    # ---- section 1: per cell
    P("## 1. Per cell: stops n · Σ % | small minuses n · Σ % | wins n · Σ % | tail (< -2,5 %) n · Σ % | Σ % | months (K0N: 2025 / 2026 old / new days; pp a month)")
    for sh, lab in SHAPES.items():
        for ln in ("K0N", "K5N"):
            P(f"### {sh} {lab} — {ln} + e")
            b = bm[ln]
            P(f"base 2,5 % stop: stops {b['st_n']} · {b['st']:+.2f} | small {b['sm_n']} · {b['sm']:+.2f} | wins {b['wi_n']} · {b['wi']:+.2f} | tail {b['tail']} · {b['tail_sum']:+.2f} | Σ {b['tot']:+.2f}")
            for v in VAR:
                m = mt[(sh, ln, v)]
                rows = cells[(sh, ln, v)]
                fr = fcrows(rows)
                P(f"{VLAB[v]:26s} stops {m['st_n']:3d} · {m['st']:+7.2f} | small {m['sm_n']:3d} · {m['sm']:+7.2f} | wins {m['wi_n']:3d} · {m['wi']:+7.2f} | tail {m['tail']} · {m['tail_sum']:+6.2f} | Σ {m['tot']:+7.2f} | "
                  f"pp/mo {pp(fr, 'P25'):+.2f} / {pp(fr, 'P26o'):+.2f} / {pp(fr, 'NEW'):+.2f}")
    # ---- section 2: key metrics
    P("")
    P("## 2. Key metrics, whole period 01.08.2025–10.12.2026: перехай (days) · win rate % · Sharpe by day · max stops in a row · max minuses in a row · worst month · drawdown % · minus months · stops n · minuses n · R:R · months >= 3 %")
    for sh, lab in SHAPES.items():
        for ln in ("K0N", "K5N"):
            P(f"### {sh} {lab} — {ln} + e")
            for nm, m in [("base 2,5 % stop", bm[ln])] + [(VLAB[v], mt[(sh, ln, v)]) for v in VAR]:
                P(f"{nm:26s} {m['rehigh']:3d} d | WR {m['wr']:.0f} | Sh {m['sh']:.2f} | st row {m['srow']} | min row {m['mrow']} | worst {m['worst']:+.2f} ({m['worst_m']}) | dd {m['dd']:.2f} | m<0 {m['neg']} | st {m['st_n']} | sm {m['sm_n']} | R:R {m['rr']:.2f} | m>=3 {m['m3']}")
    # ---- section 3: months
    P("")
    P("## 3. By month: net % (stops n); columns: base, (a), (b), (c), (d)=(e), (f)")
    for sh, lab in SHAPES.items():
        for ln in ("K0N", "K5N"):
            P(f"### {sh} {lab} — {ln} + e")
            months = list(bm[ln]["net"])
            sc = {v: collections.Counter(r["mo"] for r in fcrows(cells[(sh, ln, v)]) if r["kind"] == "stop") for v in VAR}
            sb = collections.Counter(r["mo"] for r in fcrows(base[ln]) if r["kind"] == "stop")
            for mo in months:
                if all(abs(mt[(sh, ln, v)]["net"][mo]) < 1e-9 for v in VAR) and abs(bm[ln]["net"][mo]) < 1e-9:
                    continue
                P(f"{mo} | " + " | ".join([f"{bm[ln]['net'][mo]:+6.2f} ({sb[mo]})"] + [f"{mt[(sh, ln, v)]['net'][mo]:+6.2f} ({sc[v][mo]})" for v in VAR]))
    # ---- section 4: deltas + verdict
    P("")
    P("## 4. pp a month against (a) and against the 2,5 % base — order K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026 | 2026 split: old (to 13.11) / new (14.11–10.12) for K0N, K5N | whole-period pp for K0N, K5N")
    ver = {}
    for sh, lab in SHAPES.items():
        P(f"### {sh} {lab}")
        d_a = {}
        for v in VAR:
            dv = []
            for ln, p in PER4:
                dv.append(pp(fcrows(cells[(sh, ln, v)]), p) - pp(fcrows(cells[(sh, ln, "a")]), p))
            d_a[v] = dv
            split = []
            for ln in ("K0N", "K5N"):
                for p in ("P26o", "NEW"):
                    split.append(pp(fcrows(cells[(sh, ln, v)]), p) - pp(fcrows(cells[(sh, ln, "a")]), p))
            vb = [pp(fcrows(cells[(sh, ln, v)]), p) - pp(fcrows(base[ln]), p) for ln, p in PER4]
            whole = [sum(pc(r) for r in fcrows(cells[(sh, ln, v)])) / (MON["P25"] + MON["P26"]) for ln in ("K0N", "K5N")]
            P(f"{VLAB[v]:26s} vs (a): " + " · ".join(f"{x:+.2f}" for x in dv) + " | 2026 split " + " ".join(f"{x:+.2f}" for x in split) + " || vs base: " + " · ".join(f"{x:+.2f}" for x in vb) + " || whole pp/mo " + " · ".join(f"{x:+.2f}" for x in whole))
        pos = {v: all(x > 1e-9 for x in d_a[v]) for v in VAR if v != "a"}
        for v in pos:
            nb = NEIGH[v]
            strict = pos[v] and all(pos[n] for n in nb)
            loose = pos[v] and any(pos[n] for n in nb)
            # one-trade check: sum of per-trade deltas of the newly fired rows, without the best one
            for ln in ("K0N", "K5N"):
                pass
            ver[(sh, v)] = dict(pos=pos[v], strict=strict, loose=loose, delta=d_a[v])
        P("passes (net > 0 vs (a) in all four periods): " + ", ".join(f"{v}={'yes' if pos[v] else 'no'}" for v in pos) + " | plateau strict (all neighbours): " + ", ".join(f"{v}={'yes' if ver[(sh, v)]['strict'] else 'no'}" for v in pos))
    # ---- section 5: the newly fired trades
    P("")
    P("## 5. Newly fired trades (variant fires, (a) does not; Δ % of the deposit against the engine row) — per shape, K0N")
    for sh, lab in SHAPES.items():
        P(f"### {sh} {lab}")
        a_ids = {r["id"] for r in cells[(sh, "K0N", "a")] if r["kind"] == "sb" and not r.get("re")}
        rows_by = {v: {(r["id"]): r for r in cells[(sh, "K0N", v)] if r.get("new") and not r.get("re")} for v in VAR if v != "a"}
        eng = {r["id"]: r for r in cells[(sh, "K0N", "a")]}
        allid = sorted(set().union(*[set(x) for x in rows_by.values()]), key=lambda i: eng[i]["ent"] if i in eng else 0)
        dec = M["cells"][f"{sh}/K0N/dec"]
        for i in allid:
            r0 = eng.get(i, {})
            fv = "".join(v if i in rows_by[v] else "." for v in ("b", "c", "e", "f"))
            dl = [rows_by[v][i]["dlt"] for v in ("b", "c", "e", "f") if i in rows_by[v]]
            d = dec.get(i, {})
            P(f"{r0.get('day', '?')} {r0.get('sym', i):14s} {r0.get('kind', '?'):5s} engine {pc(r0):+6.2f} | fires in [{fv}] | Δ {dl[0] if dl else 0:+.2f} | run {d.get('run')} ever {d.get('ever')} close/entry {d.get('close', 0):.5f}")
    js["verdict"] = {f"{k[0]}/{k[1]}": v for k, v in ver.items()}
    js["metrics"] = {f"{k[0]}/{k[1]}/{k[2]}": {kk: vv for kk, vv in m.items() if kk != "net"} for k, m in mt.items()}
    js["base"] = {ln: {kk: vv for kk, vv in m.items() if kk != "net"} for ln, m in bm.items()}
    open(outt, "w").write("\n".join(out) + "\n")
    json.dump(js, open(outj, "w"), indent=1, default=float)
    print("\n".join(out[:60]))


if __name__ == "__main__":
    main(*sys.argv[1:4])
