#!/usr/bin/env python3
"""TK-1107 Wave 1A reader of the return line: SM-13 (tight line A7 `rf 0.1` by class), SM-14 (hold to `rf 0.5` only for a shallow dip), SM-15 (the 161 runners split by control class; the lagged-net switch
on the stored rows, in-sample), with A8 whole beside every bin, by month, and the 27 unseen days (14.11–10.12.2026, seen, used up) as the 17th bucket.
Stored rows only: the TK-1036 stage-1 cells x_e25_cn / a8_l1 / a7_l1 / a3_l1 (`/data/tk1036/batch1/run`, first-come rows, entries <= 13.11.2026) and the unseen n1 + fwd cells x_e25_cn / a8_l1
(`/data/tk1036/unseen/mix`, as tools/p42/tk1036/unseen36.py); the dip depth = the lowest print between the fill and the base `rt` exit, % of the level (tick store, the reader of tools/p42/tk1042/r0b.py).
No engine run. K5N: no A8 cell is stored for the K5N line; the K5N subset read = the K0N keys that the `fu` rule keeps (rows.csv of TK-1003, the (sym, ent) list passed as a file), derived.
  srv: PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_a8.py <out dir> [k5n_keys.txt]
Money = % of the deposit (pnl / 25); pp a month = Σ / 16 (2025: Σ / 5, 2026: Σ / 11); class of a row: stop = kind stop, win = pnl > 0, small minus = the rest.
"""
import collections
import json
import os
import sys

os.environ.setdefault("P42_TICKS25", "/data/tk1055/r/tk904w/ticks")      # the 2025 tick store moved here; the old default /data/tk904/w/ticks is gone from srv (read at import of ev_tape, so set it first)

import numpy as np

import collect as COL
import ev_tape as T
import lib as L
import w1a_common as C

ROOT1 = "/data/tk1036/batch1/run"
MIX = "/data/tk1036/unseen/mix"
BINS = [(0.0, 0.1), (0.1, 0.3), (0.3, 1.0), (1.0, 1e9)]
BE = 0.27


def per_of(r):
    return "2025" if r["mo"] < "2026" else "2026"


def main(outd, k5n_file=None):
    os.makedirs(outd, exist_ok=True)
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", "2026-12-10")
    T.FWD_FORCED_AFTER = "2026-11-24"
    seen = {c: L.rows(ROOT1, c) for c in ("x_e25_cn", "a8_l1", "a7_l1", "a3_l1")}
    un = {}
    for c in ("x_e25_cn", "a8_l1"):
        un[c] = [r for r in T.load_cell(MIX, c, windows=("n1", "fwd")) if "2026-11-14" <= r["day"] <= "2026-12-10" and r["fc"]]
    for rr in un.values():
        for r in rr:
            r["mo"] = "u-" + r["day"][:7]
    MS = sorted({r["mo"] for r in seen["x_e25_cn"]})
    assert len(MS) == 16, MS
    UM = ["u-2026-11", "u-2026-12"]
    k5 = None
    if k5n_file and os.path.exists(k5n_file):
        k5 = {tuple(ln.split()[:2]) for ln in open(k5n_file) if ln.strip()}
    out = []
    P = out.append

    # ---------- paired keys (R0b) -----------
    def trans(cell_rows, ctl_rows):
        c, b = {L.skey(r): r for r in cell_rows}, {L.skey(r): r for r in ctl_rows}
        res = []
        for k, br in b.items():
            if br["kind"] != "rt" or k not in c:
                continue
            cr = c[k]
            cls = "stop" if cr["kind"] == "stop" else "deeper" if cr["kind"] == "rt" else "runner"
            res.append(dict(k=k, b=br, c=cr, d=(cr["pnl"] - br["pnl"]) / 25.0, cls=cls, ccl="small minus" if br["pnl"] <= 0 else "small win", mo=br["mo"]))
        return res
    def trans_all(cell_rows, ctl_rows):
        """every base first-come key: Δ = cell row - base row (a key the cell lost counts Δ = - base); the cell's rows outside the base keys are returned apart."""
        c, b = {L.skey(r): r for r in cell_rows}, {L.skey(r): r for r in ctl_rows}
        res = []
        for k, br in b.items():
            cr = c.get(k)
            res.append(dict(k=k, b=br, c=cr, d=((cr["pnl"] if cr else 0.0) - br["pnl"]) / 25.0, bkind=br["kind"], mo=br["mo"], ccl="small minus" if br["pnl"] <= 0 else "small win"))
        outside = [r for k, r in c.items() if k not in b]
        return res, outside
    A8ALL, A8OUT = trans_all(seen["a8_l1"], seen["x_e25_cn"])
    A7ALL, A7OUT = trans_all(seen["a7_l1"], seen["x_e25_cn"])
    T8 = trans(seen["a8_l1"], seen["x_e25_cn"])
    T7 = trans(seen["a7_l1"], seen["x_e25_cn"])
    T3 = trans(seen["a3_l1"], seen["x_e25_cn"])
    U8 = trans(un["a8_l1"], un["x_e25_cn"])
    # ---------- dip depth (lowest print between the fill and the rt exit) -----------
    dipf = f"{outd}/dips.json"
    dips = json.load(open(dipf)) if os.path.exists(dipf) else {}
    T.LAST_MS = T.ms_of("2026-12-11")
    UNREAD = []
    todo = [x for x in T8 + T7 + T3 + U8 + A7ALL if "|".join(map(str, x["k"])) not in dips]
    for x in todo:
        br = x["b"]
        key = "|".join(map(str, x["k"]))
        if key in dips:
            continue
        lv = br["level_e8"]
        t, p, okd = COL.path(br["period"], br["sym"], br["ent"], br["ext"] + 1)
        if not len(t) and lv:
            UNREAD.append(key)                         # no tick path for a trade that exists: do not cache a None
            continue
        dips[key] = None if (not len(t) or not lv) else max(0.0, (lv - int(p.min())) / lv * 100.0)
    for x in A7ALL:                      # the dip at the A7 decision: lowest print from the fill to the A7 row's own exit when that exit is the tight return line
        key = "a7|" + "|".join(map(str, x["k"]))
        if key in dips:
            continue
        cr, br = x["c"], x["b"]
        if cr is None or cr["kind"] != "rt" or not br["level_e8"]:
            dips[key] = None
            continue
        t, p, okd = COL.path(br["period"], br["sym"], br["ent"], cr["ext"] + 1)
        dips[key] = None if not len(t) else max(0.0, (br["level_e8"] - int(p.min())) / br["level_e8"] * 100.0)
    json.dump(dips, open(dipf, "w"))
    if UNREAD:
        print(f"ERROR: no tick path for {len(UNREAD)} setups (2025 rows not read: {sum(1 for k in UNREAD if k.split('|')[0] in ('y08', 'y09', 'y10', 'y11', 'y12'))}); P42_TICKS25={os.environ.get('P42_TICKS25')}", flush=True)
        sys.exit(2)
    for x in T8 + T7 + T3 + U8 + A7ALL + A8ALL:
        x["dip"] = dips.get("|".join(map(str, x["k"])))
    for x in A7ALL:
        x["dip7"] = dips.get("a7|" + "|".join(map(str, x["k"])))

    def f2(v):
        return "nc" if v is None or v != v else f"{v:+.2f}"

    def summ(xs):
        n = len(xs)
        run = [x for x in xs if x["cls"] == "runner"]
        dp = [x for x in xs if x["cls"] == "deeper"]
        st = [x for x in xs if x["cls"] == "stop"]
        pay = sum(x["d"] for x in run)
        cost = sum(x["d"] for x in dp)
        return dict(n=n, run=len(run), share=100.0 * len(run) / n if n else float("nan"), pay=pay, deeper=len(dp), cost=cost, stops=len(st), net=sum(x["d"] for x in xs))

    def pmo(xs, key="d"):
        """Σ pp by period: pooled / 16, 2025 / 5, 2026 / 11."""
        a = sum(x[key] for x in xs if x["mo"] < "2026")
        b = sum(x[key] for x in xs if "2026" <= x["mo"] < "u")
        return f"{(a + b) / 16:+.2f} / {a / 5:+.2f} / {b / 11:+.2f}"

    def acc_month(cell, side="seen"):
        src = (seen if side == "seen" else un)
        base = collections.defaultdict(lambda: [0, 0.0])
        cel = collections.defaultdict(lambda: [0, 0.0])
        cls = collections.defaultdict(lambda: {"stop": [0, 0.0], "small": [0, 0.0], "win": [0, 0.0]})
        bcls = collections.defaultdict(lambda: {"stop": [0, 0.0], "small": [0, 0.0], "win": [0, 0.0]})
        for r in src["x_e25_cn"]:
            base[r["mo"]][0] += 1
            base[r["mo"]][1] += r["pnl"] / 25.0
            c = bcls[r["mo"]][C.cl_of(r["kind"], r["pnl"])]
            c[0] += 1
            c[1] += r["pnl"] / 25.0
        for r in src[cell]:
            cel[r["mo"]][0] += 1
            cel[r["mo"]][1] += r["pnl"] / 25.0
            c = cls[r["mo"]][C.cl_of(r["kind"], r["pnl"])]
            c[0] += 1
            c[1] += r["pnl"] / 25.0
        return base, cel, cls, bcls

    P("# TK-1107 Wave 1A — the return line on stored rows (SM-13, SM-14, SM-15)\n")
    P("Seen data: 16 monthly buckets 01.08.2025–13.11.2026 (K0N first-come rows of the TK-1036 stage-1 cells, entries ≤ 13.11.2026), then the 27 days 14.11–10.12.2026 as the 17th bucket (**seen, used up**: "
      "no cut may be chosen on them). Money in pp of the deposit; pp a month pooled / 2025 / 2026 = Σ / 16, Σ / 5, Σ / 11 (the 27 days are not in these). Seen, not pre-registered: a direction. "
      "Labels: **m** measured on stored rows, **g** guess.\n")
    # ---------------- A8 / A7 / A3 whole ---------------
    P("## 0. The parents whole, by month (account level: Σ of the cell's own first-come rows of the month minus Σ of the base's; class Δ = change of the class sum and count) (m)\n")
    for cell, nm in (("a8_l1", "A8 `rf 0.5`"), ("a7_l1", "A7 `rf 0.1`"), ("a3_l1", "A3 `rs 30`")):
        base, cel, cls, bcls = acc_month(cell)
        rows = []
        tot = {"2025": 0.0, "2026": 0.0}
        for m in MS:
            d = cel[m][1] - base[m][1]
            tot[per_of({"mo": m})] += d
            cc = []
            for k in ("stop", "small", "win"):
                cc.append(f"{cls[m][k][0] - bcls[m][k][0]:+d} · {cls[m][k][1] - bcls[m][k][1]:+.2f}")
            rows.append([m, f"{base[m][0]} / {cel[m][0]}", f"{base[m][1]:+.2f}", f"{cel[m][1]:+.2f}", f"{d:+.2f}"] + cc)
        P(f"### {nm} against the base\n")
        P(C.md_table(["month", "trades base / cell", "base Σ pp", "cell Σ pp", "Δ pp in the month", "stops Δn · Δpp", "small minuses Δn · Δpp", "wins Δn · Δpp"], rows))
        P(f"\n{nm}: Δ pooled **{(tot['2025'] + tot['2026']) / 16:+.2f}** / 2025 {tot['2025'] / 5:+.2f} / 2026 {tot['2026'] / 11:+.2f} pp a month; months with Δ < 0: "
          f"{sum(1 for m in MS if cel[m][1] - base[m][1] < 0)} of 16; worst month {min((cel[m][1] - base[m][1], m) for m in MS)[1]} {min(cel[m][1] - base[m][1] for m in MS):+.2f}. (m)\n")
        if cell in un:
            bu, cu, _cl, _bl = acc_month(cell, "un")
            for m in UM:
                P(f"- 17th bucket {m}: base {bu[m][0]} trades {bu[m][1]:+.2f}, cell {cu[m][0]} trades {cu[m][1]:+.2f}, Δ {cu[m][1] - bu[m][1]:+.2f} pp over the piece")
            P(f"- 27 days: Δ **{sum(cu[m][1] - bu[m][1] for m in UM):+.2f}** pp over the 27 days (TK-1036 amendment 2 prints −4.79 for A8; the rows are the same stored cells).\n")
        else:
            P("- 27 days: not counted — this cell was not run on the unseen days (no stored rows).\n")
    # ---------------- R0b reproduction + bins -----------------
    P("## 1. The 441 control `rt` exits by dip depth: runner share, Σ payoff, Σ cost (A8 against the base; reproduces `kb/task/TK-1042/data/r0b.md`) (m)\n")
    rows = []
    for per in ("2025", "2026", "pooled"):
        for lo, hi in BINS + [(0.0, 1e9)]:
            xs = [x for x in T8 if (per == "pooled" or per_of(x["b"]) == per) and x["dip"] is not None and lo <= x["dip"] < hi]
            s = summ(xs)
            rows.append([f"{per} [{lo:g}, {'∞' if hi > 1e8 else format(hi, 'g')})", s["n"], s["run"], f"{s['share']:.1f}", f2(s["pay"]), s["deeper"], f2(s["cost"]), s["stops"], f2(s["net"])])
    P(C.md_table(["period · dip %", "control rt n", "runners n", "runner share %", "runners' Σ payoff pp", "deeper rt n", "deeper exits' Σ cost pp", "stop-outs", "Σ Δ pp (over the period)"], rows))
    P(f"\nNo tick path for {sum(1 for x in T8 if x['dip'] is None)} of {len(T8)} setups (left out of the bins). Quoted from R0b (TK-1042): the runner share at which the runners' Σ payoff equals the deeper exits' Σ cost was {100 * BE:.0f} % of the control rt exits; here the runner count and both Σ are in the row.\n")
    # ---------------- SM-14 -----------------
    P("## 2. SM-14 — hold to `rf 0.5` only when the dip below L is under θ (else the base exit): the bin gate on the stored A8 rows (m; the edge 0.1 % was chosen after the look)\n")
    rows = []
    allT = [x for x in T8 if x["dip"] is not None]
    for th in (0.05, 0.1, 0.2, 0.3, 1.0, 1e9):
        xs = [x for x in allT if x["dip"] < th]
        s = summ(xs)
        a25 = [x for x in xs if per_of(x["b"]) == "2025"]
        a26 = [x for x in xs if per_of(x["b"]) == "2026"]
        rows.append([f"< {'∞ (A8 on every rt exit)' if th > 1e8 else th}", s["n"], s["run"], s["deeper"], pmo(xs), f"{len(a25)} / {len(a26)}", f"{sum(1 for m in MS if sum(x['d'] for x in xs if x['mo'] == m) < 0)}"])
    P(C.md_table(["gate: dip below θ %", "keys held", "runners", "deeper exits", "Σ pp a month pooled / 2025 / 2026 (on the rt keys)", "keys 2025 / 2026", "months with Σ < 0 (of 16)"], rows))
    xs0 = [x for x in allT if x["dip"] < 0.1]
    orc = [x for x in allT if x["d"] > 0]
    P(f"\nBeside: A8 whole at the account level (section 0) is the plain always-fires number; the hindsight bound = hold only the keys with Δ > 0 = the runners: {len(orc)} keys, "
      f"{pmo(orc)} pp a month (the plan's oracle +7.32). The θ = 0.1 gate keeps {len(xs0)} keys; its runners {sum(1 for x in xs0 if x['cls'] == 'runner')}. The twin by price alone: the rule is price alone; the age-cut twin "
      f"(A3 `rs 30`, hold 30 s on every rt exit) is section 0, and A3 inside the same bin below.\n")
    P("### 2.1 By month (θ = 0.1 %): keys in the bin, runners, deeper exits, Σ Δ pp in the month; A3 inside the same bin; the 17th bucket (m)\n")
    t3 = {x["k"]: x for x in T3}
    rows = []
    for m in MS:
        xs = [x for x in xs0 if x["mo"] == m]
        a3 = [t3[x["k"]]["d"] for x in xs if x["k"] in t3]
        rows.append([m, len(xs), sum(1 for x in xs if x["cls"] == "runner"), sum(1 for x in xs if x["cls"] == "deeper"), f2(sum(x["d"] for x in xs)), f2(sum(a3)),
                     f2(sum(x["d"] for x in T8 if x["mo"] == m))])
    P(C.md_table(["month", "keys dip < 0.1 %", "runners", "deeper", "gate Σ pp", "A3 in the same keys Σ pp", "A8 on all rt keys of the month Σ pp"], rows))
    ub = [x for x in U8 if x["dip"] is not None and x["dip"] < 0.1]
    P(f"\n17th bucket (27 days, seen, used up): control rt exits {len(U8)}, in the bin {len(ub)}, runners {sum(1 for x in ub if x['cls'] == 'runner')}, deeper {sum(1 for x in ub if x['cls'] == 'deeper')}, "
      f"gate Σ **{sum(x['d'] for x in ub):+.2f}** pp over the 27 days; A8 on all {len(U8)} rt keys {sum(x['d'] for x in U8):+.2f}; outside the bin {sum(x['d'] for x in U8 if x not in ub):+.2f} (m).\n")
    # K5N subset
    if k5 is not None:
        k8 = [x for x in allT if (x["b"]["sym"], str(x["b"]["ent"])) in k5]
        kg = [x for x in k8 if x["dip"] < 0.1]
        P(f"K5N subset (derived: the K0N keys that are K5N trades, {len(k8)} of {len(allT)} rt keys): A8 on all {pmo(k8)}, gate θ 0.1 {pmo(kg)} pp a month (derived, not an engine K5N cell).\n")
    # ---------------- SM-13 -----------------
    P("## 3. SM-13 — the tight line A7 `rf 0.1` only in classes with few runners (m)\n")
    P("### 3.0 All 615 base keys (not only the control `rt` exits): the tight line also cuts base trail wins and re-times entries; Δ = A7 row − base row per base key (a lost key = −base), bin = the dip below L "
      "at the A7 decision (lowest print between the fill and the A7 row's own tight exit: known when the line is crossed) (m)\n")
    rows = []
    for lo, hi in BINS + [(0.0, 1e9)]:
        cells = [f"[{lo:g}, {'∞' if hi > 1e8 else format(hi, 'g')})"]
        for bk in ("rt", "trail", "stop"):
            xs = [x for x in A7ALL if x["bkind"] == bk and x["dip7"] is not None and lo <= x["dip7"] < hi]
            cells.append(f"{len(xs)} · {sum(x['d'] for x in xs):+.2f}")
        xs = [x for x in A7ALL if x["dip7"] is not None and lo <= x["dip7"] < hi]
        cells += [f"{len(xs)}", pmo(xs)]
        rows.append(cells)
    xs = [x for x in A7ALL if x["dip7"] is None]
    rows.append(["A7 row not a tight exit (Δ ≈ 0 or a lost / re-timed key)", f"{sum(1 for x in xs if x['bkind'] == 'rt')} · {sum(x['d'] for x in xs if x['bkind'] == 'rt'):+.2f}",
                 f"{sum(1 for x in xs if x['bkind'] == 'trail')} · {sum(x['d'] for x in xs if x['bkind'] == 'trail'):+.2f}", f"{sum(1 for x in xs if x['bkind'] == 'stop')} · {sum(x['d'] for x in xs if x['bkind'] == 'stop'):+.2f}",
                 f"{len(xs)}", pmo(xs)])
    P(C.md_table(["dip at the A7 exit, % (known at the decision)", "base rt keys n · A7 Σ pp (16 mo)", "base trail keys", "base stop keys", "all keys n", "A7 pp a month pooled / 2025 / 2026"], rows))
    P("\nSeparation try: the same A7 decisions by the age at the tight exit (A7 exit − entry; known at the decision) — can the 43 cut base trail wins be told from the 441 `rt` keys? (m)\n")
    rows = []
    for lo, hi in ((0, 10), (10, 30), (30, 120), (120, 600), (600, 1e9)):
        cells = [f"[{lo}, {'∞' if hi > 1e8 else hi}) s"]
        for bk in ("rt", "trail"):
            xs = [x for x in A7ALL if x["bkind"] == bk and x["dip7"] is not None and lo <= (x["c"]["ext"] - x["b"]["ent"]) / 1000.0 < hi]
            cells.append(f"{len(xs)} · {sum(x['d'] for x in xs):+.2f}")
        xs = [x for x in A7ALL if x["dip7"] is not None and lo <= (x["c"]["ext"] - x["b"]["ent"]) / 1000.0 < hi]
        cells.append(pmo(xs))
        rows.append(cells)
    P(C.md_table(["age at the A7 exit", "base rt keys n · Σ pp (16 mo)", "base trail keys n · Σ pp", "all keys: pp a month pooled / 2025 / 2026"], rows))
    o7 = sum(r["pnl"] for r in A7OUT) / 25.0
    o8 = sum(r["pnl"] for r in A8OUT) / 25.0
    P(f"\nReconciliation: A7 paired over the 615 base keys {pmo(A7ALL)} pp a month; the cell's rows outside the base keys {len(A7OUT)} · {o7 / 16:+.2f}; the account-level number of section 0 is the sum. "
      f"A8: paired {pmo(A8ALL)}, outside {len(A8OUT)} · {o8 / 16:+.2f}. (m)\n")
    P("The same table on the control `rt` keys only (the R0b basis):\n")
    t8 = {x["k"]: x for x in T8}
    rows = []
    for lo, hi in BINS + [(0.0, 1e9)]:
        xs = [x for x in T7 if x["dip"] is not None and lo <= x["dip"] < hi]
        x8 = [t8[x["k"]] for x in xs if x["k"] in t8]
        sh = 100.0 * sum(1 for x in x8 if x["cls"] == "runner") / max(len(x8), 1)
        neg = sum(1 for x in xs if x["d"] < -1e-9)
        pos = sum(1 for x in xs if x["d"] > 1e-9)
        rows.append([f"[{lo:g}, {'∞' if hi > 1e8 else format(hi, 'g')})", len(xs), f"{sh:.1f}", pos, neg, pmo(xs)])
    P(C.md_table(["dip bin %", "control rt keys", "A8 runner share % (same keys)", "A7 Δ > 0 keys", "A7 Δ < 0 keys", "A7 Σ pp a month pooled / 2025 / 2026"], rows))
    P("\nBy control class × bin (A7 minus base, paired on the rt keys; pp Σ over the 16 months; n):\n")
    rows = []
    for ccl in ("small minus", "small win"):
        cells = [ccl]
        for lo, hi in BINS:
            xs = [x for x in T7 if x["ccl"] == ccl and x["dip"] is not None and lo <= x["dip"] < hi]
            cells.append(f"{len(xs)} · {sum(x['d'] for x in xs):+.2f}")
        cells.append(f"{sum(1 for x in T7 if x['ccl'] == ccl)} · {sum(x['d'] for x in T7 if x['ccl'] == ccl):+.2f}")
        rows.append(cells)
    P(C.md_table(["control class", "[0, 0.1)", "[0.1, 0.3)", "[0.3, 1)", "[1, ∞)", "all rt keys"], rows))
    best = max(BINS, key=lambda b: sum(x["d"] for x in T7 if x["dip"] is not None and b[0] <= x["dip"] < b[1]))
    xb = [x for x in T7 if x["dip"] is not None and best[0] <= x["dip"] < best[1]]
    P(f"\nThe bin with the highest A7 Σ is [{best[0]:g}, {best[1]:g}) ({len(xb)} keys, {pmo(xb)}; the plan's hope is [0.1, 0.3), A8 runner share 22.6 %): A7 only there. A7 whole at the account level is in section 0 "
      f"(the plain always-on number); the hindsight bound (tight only where it helps) = {pmo([x for x in T7 if x['d'] > 0])}. No A7 cell exists on the 27 days: **not counted**. A7 per month in that bin:\n")
    rows = [[m, len([x for x in xb if x["mo"] == m]), f2(sum(x["d"] for x in xb if x["mo"] == m))] for m in MS]
    P(C.md_table(["month", "keys", "A7 Σ pp in the month"], rows))
    P("")
    # ---------------- SM-15 -----------------
    P("\n## 4. SM-15 — the 161 runners split by the control's class (small minus 239 against small win 202) (m)\n")
    rows = []
    for per in ("2025", "2026", "pooled"):
        for ccl in ("small minus", "small win", "both"):
            xs = [x for x in T8 if (per == "pooled" or per_of(x["b"]) == per) and (ccl == "both" or x["ccl"] == ccl)]
            s = summ(xs)
            rows.append([f"{per} · {ccl}", s["n"], s["run"], f"{s['share']:.1f}", f2(s["pay"]), s["deeper"], f2(s["cost"]), s["stops"], f2(s["net"]), pmo([x for x in xs if per == "pooled" or per_of(x["b"]) == per]) if per == "pooled" else ""])
    P(C.md_table(["period · control class", "control rt n", "runners", "runner share %", "runners' Σ payoff pp", "deeper exits", "deeper exits' Σ cost pp", "stop-outs", "Σ Δ pp over the period", "pp a month pooled / 2025 / 2026"], rows))
    run_all = [x for x in T8 if x["cls"] == "runner"]
    P(f"\nRunners {len(run_all)}: control small minus {sum(1 for x in run_all if x['ccl'] == 'small minus')}, control small win {sum(1 for x in run_all if x['ccl'] == 'small win')}; "
      f"their Σ payoff {sum(x['d'] for x in run_all) / 16:+.2f} pp a month (the oracle); the deeper exits cost {sum(x['d'] for x in T8 if x['cls'] == 'deeper') / 16:+.2f}; net {sum(x['d'] for x in T8) / 16:+.2f} (on the rt keys). (m)\n")
    P("### 4.1 By month and class: runners n of control n, Σ Δ pp (m)\n")
    rows = []
    for m in MS + UM:
        src = T8 if m in MS else U8
        cells = [m]
        for ccl in ("small minus", "small win"):
            xs = [x for x in src if x["mo"] == m and x["ccl"] == ccl]
            cells.append(f"{sum(1 for x in xs if x['cls'] == 'runner')} of {len(xs)} · {sum(x['d'] for x in xs):+.2f}")
        rows.append(cells)
    P(C.md_table(["month (u- = the 27 days)", "control small minus: runners of n · Σ Δ", "control small win: runners of n · Σ Δ"], rows))
    # dip bin x class
    P("\n### 4.2 Dip bin × control class (pooled): control n, runners, Σ Δ pp over 16 months (m)\n")
    rows = []
    for ccl in ("small minus", "small win"):
        cells = [ccl]
        for lo, hi in BINS:
            xs = [x for x in T8 if x["ccl"] == ccl and x["dip"] is not None and lo <= x["dip"] < hi]
            cells.append(f"{len(xs)} · {sum(1 for x in xs if x['cls'] == 'runner')} runners · {sum(x['d'] for x in xs):+.2f}")
        rows.append(cells)
    P(C.md_table(["control class", "[0, 0.1)", "[0.1, 0.3)", "[0.3, 1)", "[1, ∞)"], rows))
    if k5 is not None:
        k8 = [x for x in T8 if (x["b"]["sym"], str(x["b"]["ent"])) in k5]
        P(f"\nK5N subset (derived): control rt keys {len(k8)}, runners {sum(1 for x in k8 if x['cls'] == 'runner')} (small minus {sum(1 for x in k8 if x['cls'] == 'runner' and x['ccl'] == 'small minus')} / small win "
          f"{sum(1 for x in k8 if x['cls'] == 'runner' and x['ccl'] == 'small win')}), A8 Σ {pmo(k8)} pp a month.\n")
    # ---------------- gauge -----------------
    P("## 5. SM-15 gauge — A8 switched on and off by the lagged net per touched setup (in-sample on the seen rows: a family of 3 looks; the plan keeps the gauge as a forward read) (m)\n")
    P("Rule: touched setups = control `rt` exits in entry order; at each entry the gauge = Σ Δ of the last N touched setups whose A8 exit lies before this entry; A8 ON when the gauge > 0 (and while fewer "
      "than N are known: ON); OFF = the base exit. «Opposite» = ON when the gauge < 0. Fixed ON = A8 as run.\n")
    seq = sorted(T8, key=lambda x: x["b"]["ent"]) + sorted(U8, key=lambda x: x["b"]["ent"])
    rows = []
    gauge_months = {}
    for N in (20, 30, 50):
        for mode in ("gauge", "opposite"):
            on_list, tot = [], 0.0
            hist = []
            res = []
            for x in seq:
                t = x["b"]["ent"]
                known = [h for h in hist if h[0] <= t][-N:]
                if len(known) < N:
                    on = True
                else:
                    g = sum(h[1] for h in known)
                    on = (g > 0) if mode == "gauge" else (g < 0)
                res.append((x, on))
                hist.append((x["c"]["ext"], x["d"], x["b"]["ent"]))
                hist.sort(key=lambda h: h[0])
            seen_res = [(x, on) for x, on in res if x["mo"] < "u"]
            un_res = [(x, on) for x, on in res if x["mo"] >= "u"]
            s_on = sum(x["d"] for x, on in seen_res if on)
            s_on25 = sum(x["d"] for x, on in seen_res if on and x["mo"] < "2026")
            s_on26 = s_on - s_on25
            neg_m = sum(1 for m in MS if sum(x["d"] for x, on in seen_res if on and x["mo"] == m) < 0)
            u_on = sum(x["d"] for x, on in un_res if on)
            rows.append([f"N {N} {mode}", f"{sum(1 for _x, on in seen_res if on)} of {len(seen_res)}", f"{s_on / 16:+.2f} / {s_on25 / 5:+.2f} / {s_on26 / 11:+.2f}", neg_m, f"{sum(1 for _x, on in un_res if on)} of {len(un_res)} · {u_on:+.2f}"])
            if N == 30 and mode == "gauge":
                gauge_months = {m: (sum(1 for x, on in seen_res if on and x["mo"] == m), sum(1 for x, on in seen_res if x["mo"] == m), sum(x["d"] for x, on in seen_res if on and x["mo"] == m)) for m in MS}
    rows.append(["fixed ON = A8 on the rt keys", f"{len(T8)} of {len(T8)}", pmo(T8), sum(1 for m in MS if sum(x["d"] for x in T8 if x["mo"] == m) < 0), f"{len(U8)} of {len(U8)} · {sum(x['d'] for x in U8):+.2f}"])
    rows.append(["hindsight: only the runners", f"{len(run_all)} of {len(T8)}", pmo(run_all), sum(1 for m in MS if sum(x["d"] for x in run_all if x["mo"] == m) < 0), f"{sum(1 for x in U8 if x['cls'] == 'runner')} of {len(U8)} · {sum(x['d'] for x in U8 if x['cls'] == 'runner'):+.2f}"])
    P(C.md_table(["switch", "setups ON", "Σ pp a month pooled / 2025 / 2026 (rt keys)", "months < 0 (of 16)", "27 days: setups ON · Σ pp over the 27 days"], rows))
    P("\nN = 30 gauge by month (setups ON of touched, Σ pp of the ON setups):\n")
    P(C.md_table(["month", "ON of touched", "Σ pp"], [[m, f"{gauge_months[m][0]} of {gauge_months[m][1]}", f2(gauge_months[m][2])] for m in MS]))
    open(f"{outd}/a8.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("written", f"{outd}/a8.md")


if __name__ == "__main__":
    main(sys.argv[1], *(sys.argv[2:3]))
