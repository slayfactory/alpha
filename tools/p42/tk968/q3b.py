#!/usr/bin/env python3
"""TK-968 Q3 re-read by В-267 (amendment 3, PS-1275; amendment 4 — critic В-267 (a): whole stake vs the K1 run, entry strata month × base state,
short / incomplete null → «нулевая неполная») with tools/p42/affected.py.
Amendment 13 (`kb/task/TK-968/amend13-nulls.md`): the null of every family is SLOT-WISE (`affected.slot_draw`: each acting row of the cell = a slot (stratum, delay), a setup open AT THAT DELAY is drawn
per slot; `rows` prints the cell vs null delays and the gate |Δ p50| ≤ 10 %); critic R5: no null job for skip / boost / entry / lot 2 when the pick has Δ ≤ 0 in a read year (stops and small-minus not both cut),
the pick table (both directions, non-traded share) and the power line are printed.
Amendment 12 (PS-1296, Fable third pass T1 / T7): the eat entry (`xe` on K1, the whole stake) is read on the COMBINED line — the cell's trade on the fired
setups + the K1 base trade on the rest (`entry_line`; the null draws the same way), the whole-line read beside it («фильтр + вход»); the causal cells'
base-trade share is printed beside share_all.

  python3 q3b.py rows <eng root> <out root>     picks (largest affected Δ on year A per family) + the null rows: <out root>/n25/x, <out root>/n26/x
                                                (then TK968_ROOT=<out root>/n25 TK968_SET=25 bash run.sh; same for n26 / 26)
  python3 q3b.py read <eng root> <out root>     the В-267 read -> <out root>/q3b.md, q3b.json
"""
import collections
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import affected as A  # noqa: E402

W25 = [("y08", "2025-07-12", "2025-08-01", "2025-08-31"), ("y09", "2025-08-12", "2025-09-01", "2025-09-30"), ("y10", "2025-09-11", "2025-10-01", "2025-10-31"),
       ("y11", "2025-10-12", "2025-11-01", "2025-11-30"), ("y12", "2025-11-11", "2025-12-01", "2025-12-31")]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")]
SPAN = {"2025": ("2025-08-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
YY = ("2025", "2026")
C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"
K1 = C5N.replace("e2=0.05", "e2=0")
LAT = 4
FAM = {"skip": "xk", "exit": "xx", "cut": "x2c", "boost": "boost", "entry": "xe", "lot2": "x2"}  # amendment 7: eat entry / lot 2 = the causal cells
NOT_CHECKED = {}
WARM = 20  # amendment 5 item 4: the first 20 base trades of a test year are never boosted (no score history yet)
FAM_I = {f: i for i, f in enumerate(FAM)}
ENTRY = ("entry", "lot2")  # amendment 4 item 2: strata month × base state
INFO = os.environ.get("TK968_INFO", "/data/tk968/full/info.jsonl")
EXACT = {}  # Fable 968-B: filled by read()


def load(root, var, years=YY):
    ws = (W25 if "2025" in years else []) + (W26 if "2026" in years else [])
    return A.load_trades(lambda w: f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{var}", ws, fwd_forced_after="2026-12-03")


def fam_base(f, base, k1):
    """amendment 4 item 1: the whole stake at the fire runs on K1 → its base is the K1 run k5n1; every other family — c5n."""
    return k1 if f == "entry" else base


def nontraded(base):
    """amendment 4 item 2: setups of the feature pass without a base trade — {key: dict(day, state)}: ev nofill → 'nofill', touch → 'held';
    ev trade without a base trade (outside the owned windows) is left out (its trade is not read)."""
    out = {}
    for ln in open(INFO):
        d = json.loads(ln)
        st = {"nofill": "nofill", "touch": "held"}.get(d.get("ev"))
        k = (d.get("sym"), int(d["t"])) if d.get("t") is not None else None
        if st and k not in base:
            out[k] = dict(day=d["day"], state=st)
    return out


def exact_of():
    """Fable 968-B: (sym, t) -> snapshot-anchored window (annot.py field `exact`)."""
    out = {}
    for ln in open(INFO):
        d = json.loads(ln)
        if d.get("t") is not None and "exact" in d:
            out[(d.get("sym"), int(d["t"]))] = bool(d["exact"])
    return out


def net_stops(sp):
    """critic R1: stops removed − stops added over the affected setups."""
    return sp["removed"]["stop"][0] - sp["added"]["stop"][0]


# ---- amendment 13 (Fable U4 / FIX 28, critic R5): the slot-wise null, the delay gate, the R5 null plan, the power line ----
NULL_NOT_RUN = "не работает (нулевая не считалась: Δ ≤ 0)"
GATE_REL = 0.10  # FIX 28: |Δ p50| of the delays (null vs cell) ≤ 10 % of the cell's p50
NO_NULL_IF_NEG = ("skip", "boost", "entry", "lot2")  # R5: no null job when the pick's Δ ≤ 0 in the read year (and stops / small-minus not both cut); exit / cut (stop class) keep theirs
LOSS_CUT = ("skip", "exit", "cut")  # actions whose best case is the removal of a loss: reachable gain = Σ of the losses of the touched trades


def delay_pcts(ms_list):
    """[p10, p50, p90] of the delays, seconds ([] when there are none)."""
    return [float(np.percentile(ms_list, q)) / 1000 for q in (10, 50, 90)] if len(ms_list) else []


def delay_gate(cell_ms, null_ms):
    """FIX 28 gate of one null job: the cell's slot delays vs the delays of the null rows (all draws pooled). PASS when |Δ p50| ≤ 10 % of the cell's p50 (a cell p50 of 0 needs a
    null p50 of 0); ok None = the cell has no slots (nothing to compare), False = the null has no rows."""
    c, n = delay_pcts(cell_ms), delay_pcts(null_ms)
    if not c:
        return dict(cell=c, null=n, gap=None, ok=None)
    if not n:
        return dict(cell=c, null=n, gap=None, ok=False)
    gap = n[1] - c[1]
    # the p90 is printed beside the p50 gate (critic, snapwarm / full2 note 2): it can differ where the p50 is equal; the gate is the p50 as written
    p90 = (n[2] - c[2]) / c[2] if c[2] else (0.0 if n[2] == c[2] else float("inf"))
    return dict(cell=c, null=n, gap=gap, p90_gap=p90, ok=bool(abs(gap) <= GATE_REL * abs(c[1]) + 1e-9))


def delay_line(label, g):
    """one log line of the gate: cell vs null delays p10 / p50 / p90 and PASS / FAIL."""
    f = lambda p: "/".join(f"{x:.1f}" for x in p) if p else "—"  # noqa: E731
    st = "n/a (no slots)" if g["ok"] is None else ("PASS" if g["ok"] else "FAIL")
    gap = "—" if g["gap"] is None else f"{g['gap']:+.1f} s"
    p90 = "" if g.get("p90_gap") is None else f" · p90 cell {g['cell'][2]:.1f} vs null {g['null'][2]:.1f} s ({100 * g['p90_gap']:+.0f} %, beside, not the gate)"
    return f"{label}: delays s p10/p50/p90 cell {f(g['cell'])} · null {f(g['null'])} · Δ p50 {gap} · gate |Δ p50| ≤ 10 % {st}{p90}"


def r5_negative(delta, by_cls):
    """critic R5: the pick's affected Δ ≤ 0 in the read year AND the stops $ and the small-minus $ are not BOTH cut (class Δ = action − base > 0 = the loss of that class shrank)."""
    return bool(delta <= 0 and not (by_cls["stop"] > 0 and by_cls["small"] > 0))


def r5_read(fb, act, yb):
    """the pick's affected Δ in the read year yb, the Δ per class and the R5 flag (act = the action's line: the combined line for the entry family)."""
    ks = A.affected(fb, act, yb)
    sp = A.split(fb, act, ks)
    d = A.delta(fb, act, ks)
    return dict(delta=d, n=len(ks), by_cls={c: sp["by_cls"][c] for c in A.CLS}, neg=r5_negative(d, sp["by_cls"]))


def null_plan(P, base, k1, D, rows, V, nt):
    """critic R5 (after eng2): per (family, pick year) the pick's affected Δ in the READ year (both directions) and the R5 flag; per family `skip` = the family is in NO_NULL_IF_NEG and
    some read year is negative → «не работает», no null job (`make_rows` does not generate it), label «нулевая не считалась: Δ ≤ 0». Stop-class families keep their null."""
    per, skip = {}, {}
    for (f, ya), p in P.items():
        fb = fam_base(f, base, k1)
        top, yb = p["top"], p["test"]
        act = D[top]
        if f == "entry":
            act = entry_line(fb, act, set(acting(f, fb, rows[V[top]["cell"]], yb, nt)), yb)
        per[(f, ya)] = r5_read(fb, act, yb)
    for f in {f for f, _ in P}:
        skip[f] = f in NO_NULL_IF_NEG and any(per[(f, ya)]["neg"] for ya in YY if (f, ya) in per)
    return per, skip


def reachable(f, base, keys, loss_cut=LOSS_CUT):
    """the family's REACHABLE gain on the setups the picked cell touches (acting rows on base trades in the read year; effective rows in q3c): ($, stops). Loss-cutting actions
    (skip, exit, cut, stop-be): the best case removes the whole loss of a touched trade, Σ max(0, −$) and every touched base stop; the others (boost, entry, lot 2, add-on): the
    trade's own size, Σ |$| (the action cannot move more than the trade it acts on), every touched base stop."""
    ts = [base[k] for k in keys if k in base]
    usd = sum(max(0.0, -r["pnl"]) for r in ts) if f in loss_cut else sum(abs(r["pnl"]) for r in ts)
    return float(usd), sum(1 for r in ts if r["cl"] == "stop")


def power_line(rr, reach_usd, reach_stops):
    """critic R5 power line (where a null ran): the null's p95 − p50 in $ and in net stops against the reachable gain; spread > reachable = the check is blind («проверка слепа»),
    not «не работает». None when no null ran."""
    if not rr.get("null_n"):
        return None
    sp = rr["p95"] - rr["p50"]
    ss = rr["r1"]["p95"] - rr["r1"]["p50"]
    return dict(spread=float(sp), reach=reach_usd, blind=bool(sp > reach_usd), spread_stops=float(ss), reach_stops=reach_stops, blind_stops=bool(ss > reach_stops))


def setup(eng):
    cj = json.load(open(f"{eng}/x/cells.json"))
    V = cj["variants"]
    rows = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{eng}/x/xe.csv")):
        rows[int(r["cell"])][(r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    feat = {(s.split(",")[0], int(s.split(",")[1])) for s in cj["tinfo"]}
    fam_model, fam_sr = collections.defaultdict(list), collections.defaultdict(list)
    for v, d in V.items():
        if d["fam"] in ("grid", "eat-model-lat", "eat-model"):  # amendment 7: the carried-θ eat cells are out (rate never realised)
            continue
        if d["fam"] == "eat-causal" and not all(cj["causal"][f"{d['cell']}|{y}"]["read"] for y in YY):
            continue  # amendment 7 critic FIX 2: realised setup share outside [r / 2, 2 r] in a year → not read
        f = {"xk": "skip", "xx": "exit", "x2c": "cut", "xe": "entry", "x2": "lot2"}[d["key"]]
        (fam_sr if d["fam"] in ("eat-SR", "stall", "adverse") else fam_model)[f].append(v)
    return cj, V, rows, feat, fam_model, fam_sr


def warm(base, y):
    """the first WARM base trades of year y in signal order (never boosted; out of the boost null's pool)."""
    return set(sorted((k for k, r in base.items() if r["y"] == y), key=lambda k: (k[1], k[0]))[:WARM])


def boost_cells(eng, base, cj):
    """amendment 5 item 4: causal outcome-blind rate — base trade i of year y is boosted iff its score (the model fit on the other year) ≤ the
    q-quantile of the scores of the base trades with an earlier signal in year y; the first WARM trades of the year are never boosted."""
    import pickle
    q1 = pickle.load(open(cj["q1p"], "rb")) if "q1p" in cj else pickle.load(open("/data/tk968/full/q/q1-fires.pkl", "rb"))
    keys = [tuple(k) for k in q1["keys"]]
    out = {}
    for li, lab in enumerate(("stop", "loss")):
        for si, st in enumerate(("N", "A")):
            r = q1["skip"][(lab, st)]
            sc = {keys[a]: float(r["p"][a]) for a in range(len(keys)) if keys[a] in base and np.isfinite(r["p"][a])}
            for qi, q in enumerate((5, 10, 20)):
                ks = set()
                for y in YY:
                    seq = sorted((k for k in base if base[k]["y"] == y), key=lambda k: (k[1], k[0]))
                    past = []
                    for i, k in enumerate(seq):
                        if k in sc:
                            if i >= WARM and past and sc[k] <= np.percentile(past, q):
                                ks.add(k)
                            past.append(sc[k])
                out[f"boost{1 + li * 6 + si * 3 + qi}"] = (f"boost ×1,5 · score ≤ causal {q} % quantile of the year's past P({lab}) · set {st}", ks)
    return out


def boosted(base, ks):
    t = A.Trades({k: (dict(r, pnl=1.5 * r["pnl"]) if k in ks else r) for k, r in base.items()}, raw=base.raw)
    for k in ks:
        t.raw[base[k]["y"]] += 0.5 * base[k]["pnl"]
    return t


def acting(fam, base, rowmap, y, nt=None):
    """the picked cell's acting setups in year y: {key: t} (skip: every row on a base trade; else the engine's eligibility on base trades);
    nt (entry families, amendment 4) = non-traded setups: every row on them in year y (signal day) acts — the engine decides."""
    out = {}
    for k, t in rowmap.items():
        b = base.get(k)
        if b is None:
            if nt is not None and k in nt and nt[k]["day"][:4] == y:
                out[k] = t
            continue
        if b["y"] != y:
            continue
        if fam == "skip" or b["ent"] <= t + LAT < b["ext"]:
            out[k] = t
    return out


def entry_line(fb, x, fired, y):
    """amendment 12 T1: the COMBINED line of the eat entry (`xe` on K1 = the whole stake at the fire; the engine gives «no row — no trade»): on the fired
    setups the cell's trade (none if the engine gave none), on every other setup the K1 base trade. `fired` = the acting rows of year y (`acting`:
    eligible rows on base trades + rows on non-traded setups); rows the anchor rule refuses are not fired (the base trade stands, as in the null).
    Post-hoc from the engine outputs `fb` (K1) and `x` (the cell run); no slot interactions. `.raw[y]` = K1 raw − Σ base $ of the fired base trades
    (year y) + the cell run's raw, so `A.check_identity` compares the dict line with the csv rows."""
    comb = A.Trades()
    for k, r in fb.items():
        if k not in fired:
            comb[k] = r
    for k, r in x.items():
        if k in fired:
            comb[k] = r
    comb.raw[y] = fb.raw.get(y, 0.0) - sum(fb[k]["pnl"] for k in fired if k in fb and fb[k]["y"] == y) + x.raw.get(y, 0.0)
    return comb


def slot_shared(fb, keys):
    """amendment 12 T1 knock-on print: how many of `keys` (setups with a base trade) have a base window [entry, exit) that overlaps the window of another
    base trade (the combined line ignores slot interactions). Sweep over the entry order: an earlier trade still open at this entry, or the next entry
    before this exit."""
    ws = sorted((r["ent"], r["ext"], k) for k, r in fb.items())
    over, m = set(), None
    for i, (e, x_, k) in enumerate(ws):
        if m is not None and m > e:
            over.add(k)
        if i + 1 < len(ws) and ws[i + 1][0] < x_:
            over.add(k)
        m = x_ if m is None else max(m, x_)
    return sum(1 for k in keys if k in over)


def null_rows(nr, lo, hi):
    """{cell: {(sym, sig): t}} of the null batch's xe.csv for the cells lo…hi (the combined null needs the fired setups of every draw)."""
    out = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{nr}/x/xe.csv")):
        c = int(r["cell"])
        if lo <= c <= hi:
            out[c][(r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    return out


def share_flag(v):
    """amendment 12 T7 (print only): the base-trade share of a causal cell against the share of all setups with frames; stated beside the cell if > 1,5 ×."""
    return " · share > 1,5 × share_all" if v["share"] > 1.5 * v["share_all"] else ""


def engine_wording(raw):
    """amendment 12 T1(h): the combined line is post-hoc (no engine mode «`xe`: no row = base trade» yet) — a «работает» needs that mode before any report;
    a «кандидат» is a candidate without the engine; every other word stands."""
    if raw == "работает":
        return "работает → needs engine mode before report (кандидат, без движка)"
    if raw == "кандидат":
        return "кандидат, без движка"
    return raw


def entry_notes(fb, x, comb, rm, fired, y):
    """amendment 12 T1(d)(e), test year y: the family split (fired = cell − base on the combined line; unfired = the whole-line Δ of the setups without
    an acting row = − base) and the knock-on counts: fired base trades, fired rows on non-traded setups, eligible rows without an engine trade, rows the
    anchor rule refuses (n · Σ base $), fired setups whose base window overlaps another K1 trade. `identity` = whole-line Δ − combined Δ − unfired Δ (0)."""
    aff_c = A.affected(fb, comb, y)
    aff_w = A.affected(fb, x, y)
    unfired = [k for k in aff_w if k not in fired]
    base_fired = [k for k in fired if k in fb and fb[k]["y"] == y]
    refused = [k for k in rm if k in fb and fb[k]["y"] == y and k not in fired]
    fs, us = A.split(fb, comb, aff_c), A.split(fb, x, unfired)
    return dict(fired=fs, unfired=us, n_fired_base=len(base_fired), n_fired_new=sum(1 for k in fired if k not in fb),
                no_trade=sum(1 for k in fired if k not in x), refused=(len(refused), sum(fb[k]["pnl"] for k in refused)),
                slot=slot_shared(fb, base_fired), identity=A.delta(fb, x, aff_w) - fs["delta"] - us["delta"])


def stratum(f, k, base, nt):
    """the null stratum of setup k: month, or (month, base state) for the entry families (amendment 4)."""
    if f not in ENTRY:
        return base[k]["mo"]
    return (base[k]["mo"] if k in base else nt[k]["day"][:7], A.base_state(k, base, nt))


def picks(eng):
    cj, V, rows, feat, fam_model, fam_sr = setup(eng)
    base, k1 = load(eng, "c5n"), load(eng, "k5n1")
    D = {v: load(eng, v) for f in fam_model for v in fam_model[f]}
    B = boost_cells(eng, base, cj)
    for v, (nm, ks) in B.items():
        D[v] = boosted(base, ks)
        V[v] = dict(name=nm, key="boost", fam="boost", boosted=sorted(ks))
        fam_model["boost"].append(v)
    P = {}
    G = {}
    nt = nontraded(base)  # amendment 12 T1: the entry family's fired setups include rows on non-traded setups
    for f in FAM:
        if not fam_model[f]:  # R2 (critic b9675a5f1): a family with no cells in this engine root lives in the other batch (A = eng2, B = eng2b)
            print(f"{f}: no cells in {eng} — the other batch's root, not picked here")
            continue
        for ya, yb in (("2025", "2026"), ("2026", "2025")):
            fb = fam_base(f, base, k1)
            sc = {v: excess(f, v, fb, D[v], rows, V, ya, cj, eng, G, nt) for v in fam_model[f]}
            top = max(fam_model[f], key=lambda v: sc[v]["adj"])
            P[(f, ya)] = dict(top=top, test=yb, score=sc[top], raw_top=max(fam_model[f], key=lambda v: sc[v]["raw"]), n_cells=len(sc))
    return cj, V, rows, feat, fam_model, fam_sr, base, k1, D, P


def grid_unit(key, base, y, cj, eng, G):
    """amendment 6 (Fable D11): per grid delay d — the mean per-trade Δ $ over the base trades of year y eligible at d (entry ≤ sig + d + 4 ms < exit)
    in the grid cell `v<key><101 + g>` (every trade acted at signal + d): the chance Δ of one random acting trade at delay d."""
    if (key, y) in G:
        return G[(key, y)]
    out = []
    for g, dm in enumerate(cj["grid_ms"]):
        x = load(eng, f"v{key}{101 + g}", (y,))
        ds = [(x[k]["pnl"] if k in x else 0.0) - r["pnl"] for k, r in base.items() if r["y"] == y and r["ent"] <= k[1] + dm + LAT < r["ext"]]
        out.append(float(np.mean(ds)) if ds else 0.0)
    G[(key, y)] = (np.array(cj["grid_ms"]), np.array(out))
    return G[(key, y)]


def excess(f, v, fb, act, rows, V, ya, cj, eng, G, nt=None):
    """amendment 6 (Fable D11, critic option 1): the pick score on year A = affected Δ − the same-count chance expectation:
    skip −count × mean base trade $; boost +0,5 × count × mean base trade $; exit / cut / entry / lot 2 Σ over the acting rows of the grid per-trade Δ
    at the nearest grid delay (= the mean Δ of a random eligible trade at the row's delay). Amendment 12 T1: the entry family's affected Δ is the
    COMBINED line (fired setups only; `entry_line`), so the Δ and the chance cover the same fired rows (exposure)."""
    fired = acting(f, fb, rows[V[v]["cell"]], ya, nt) if f in ENTRY else {}
    if f == "entry":
        act = entry_line(fb, act, set(fired), ya)
    raw = A.delta(fb, act, A.affected(fb, act, ya))
    mean = float(np.mean([r["pnl"] for r in fb.values() if r["y"] == ya]))
    if f == "boost":
        n = sum(1 for k in V[v]["boosted"] if fb[k]["y"] == ya)
        e = 0.5 * n * mean
    else:
        rm = rows[V[v]["cell"]]
        ac = {k: t for k, t in acting(f, fb, rm, ya).items() if k in fb}
        n = len(ac)
        if f == "skip":
            e = -n * mean
        else:
            gd, gu = grid_unit(FAM[f], fb, ya, cj, eng, G)
            e = float(sum(gu[np.argmin(np.abs(gd - (t - k[1])))] for k, t in ac.items()))
    # critic note on amendment 12 (T1): the fired rows on non-traded setups have chance 0 — printed beside the pick score (the exposure tilt of the pick), no rule change
    return dict(raw=raw, n=n, chance=e, adj=raw - e, fired=len(fired), nt_fired=sum(1 for k in fired if k not in fb))


def make_rows(eng, outr):
    """the null rows. Amendment 13 (Fable U4 / FIX 28): the draw is SLOT-WISE — every acting row of the picked cell is one slot (its stratum, its delay after the signal); per slot a
    setup of the same stratum open AT THAT DELAY is drawn (rejection on the setup, the delay is never redrawn; `A.slot_draw`). Critic R5: a family in NO_NULL_IF_NEG whose pick has
    Δ ≤ 0 in a read year (stops $ and small-minus $ not both cut) gets no null job («нулевая не считалась: Δ ≤ 0»). The log prints per job the cell vs null delays and the gate."""
    cj, V, rows, feat, fam_model, fam_sr, base, k1, D, P = picks(eng)
    nt = nontraded(base)
    assert set(k1) == set(base), "K1 and c5n trade different setups"
    rng = np.random.default_rng(9682)
    plan, skip_fam = null_plan(P, base, k1, D, rows, V, nt)
    meta, gates = {}, {}
    for yb in YY:
        out, var = [], [f"c5n {C5N}", f"k5n1 {K1}"]
        for (f, ya), p in P.items():
            if p["test"] != yb or f == "boost":
                continue
            top = p["top"]
            if skip_fam[f]:
                meta[f"{f}|{ya}"] = dict(top=top, test=yb, skipped=True, reason="нулевая не считалась: Δ ≤ 0", r5=plan[(f, ya)])
                continue
            fb = fam_base(f, base, k1)
            rm = rows[V[top]["cell"]]
            ntf = nt if f in ENTRY else None
            act = acting(f, fb, rm, yb, ntf)
            slots = collections.defaultdict(list)  # stratum -> the delays (ms after the signal) of the acting rows: one slot each
            for k, t in act.items():
                slots[stratum(f, k, fb, nt)].append(int(t - k[1]))
            cnt = {s_: len(v) for s_, v in slots.items()}
            cell_dl = [d for v in slots.values() for d in v]
            pool = collections.defaultdict(list)
            for k, r in fb.items():
                if r["y"] == yb and (f != "skip" or k in feat):
                    pool[stratum(f, k, fb, nt)].append(k)
            if ntf:
                for k, x in nt.items():
                    if x["day"][:4] == yb:
                        pool[stratum(f, k, fb, nt)].append(k)

            def elig(k, d, f=f, fb=fb):
                t = k[1] + d
                if f == "skip" or k not in fb:
                    return t  # skip: every setup of the stratum; a no-fill / held setup: the engine decides (amendment 4 item 2)
                return t if fb[k]["ent"] <= t + LAT < fb[k]["ext"] else None
            c0 = 10000 + FAM_I[f] * 1000
            shorts, short_draws, null_dl = [], 0, []
            for i in range(A.NULL_DRAWS):
                got, short = A.slot_draw(rng, pool, slots, elig)
                shorts += short
                short_draws += bool(short)
                for k, (d, t) in got.items():
                    out.append((c0 + i, k[0], k[1], t))
                    null_dl.append(d)
                key = FAM[f]
                var.append(f"n{c0 + i} {K1 if key == 'xe' else C5N} {key}={c0 + i}{' x2m=2' if key == 'x2' else ''}")
            g = delay_gate(cell_dl, null_dl)
            gates[f"{f}|{ya}"] = g
            meta[f"{f}|{ya}"] = dict(top=top, test=yb, acting=len(act), per_stratum={str(s_): n for s_, n in cnt.items()}, cells=[c0, c0 + A.NULL_DRAWS - 1],
                                    short=len(shorts), short_draws=short_draws, delays_s=g["cell"], delays_null_s=g["null"], delay_gate=g["ok"], r5=plan[(f, ya)])
        d = f"{outr}/n{yb[2:]}/x"
        os.makedirs(d, exist_ok=True)
        with open(f"{d}/xe.csv", "w") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for r in out:
                fo.write("%d,%s,%d,%d\n" % r)
        open(f"{d}/cells.txt", "w").write("\n".join(var) + "\n")
        print(yb, "rows", len(out), "variants", len(var), "last", var[-1].split()[0])
    json.dump(dict(meta=meta, skip_null=skip_fam, picks={f"{f}|{ya}": p for (f, ya), p in P.items()}), open(f"{outr}/picks.json", "w"), indent=1, ensure_ascii=False, default=float)
    print("Picks and the pick's affected Δ in the READ year, both directions (critic R5; class Δ = action − base):")
    for (f, ya), p in P.items():
        r5 = plan[(f, ya)]
        sc = p["score"]
        print(f"  {f} · pick {ya} → read {p['test']}: `{p['top']}` · read-year affected n {r5['n']} Δ {r5['delta']:+.0f} · stops {r5['by_cls']['stop']:+.0f} · small {r5['by_cls']['small']:+.0f} "
              f"· wins {r5['by_cls']['win']:+.0f} · R5 {'Δ ≤ 0, stops and small not both cut' if r5['neg'] else 'ok'} · pick-year excess {sc['adj']:+.0f}"
              + (f" · fired {sc['fired']} · non-traded fired {sc['nt_fired']}" + (f" ({100 * sc['nt_fired'] / sc['fired']:.0f} %)" if sc["fired"] else "") if f == "entry" else ""))  # the entry family only
    for f, sk in skip_fam.items():
        if sk:
            print(f"  family {f}: no null job — «нулевая не считалась: Δ ≤ 0»")
    for k, m in meta.items():
        if m.get("skipped"):
            print(k, m["top"], "null job NOT generated:", m["reason"])
            continue
        print(k, m["top"], "acting", m["acting"], "short", m["short"], "short draws", m["short_draws"], "strata", m["per_stratum"])
        print("  " + delay_line(k, gates[k]))
    bad = [k for k, g in gates.items() if g["ok"] is False]
    print("delay gate (|Δ p50| ≤ 10 %):", "all jobs PASS" if not bad else "FAIL: " + ", ".join(bad))


MONTH_CLASS = (("stop", "stops"), ("small", "small-minus"), ("win", "wins"))


def months_by_class(base, act, ks):
    """critic note 4 (snapwarm / full2): {month: `A.split` of the affected setups of that month} — removed = the base trades by the BASE class, added = the action's trades by the ACTION class."""
    g = collections.defaultdict(list)
    for k in ks:
        g[A.month_key(k, base.get(k), act.get(k))].append(k)
    return {m: A.split(base, act, v) for m, v in sorted(g.items())}


def month_class_rows(label, mc):
    """the lines of the «Months by class» table for one family · test year: per month the stops, the small-minus and the wins on SEPARATE lines (removed n · $ | added n · $ | Δ $ = added − removed),
    then the same three lines for all months (Σ)."""
    out = []
    tot = {c: dict(rem=[0, 0.0], add=[0, 0.0]) for c, _ in MONTH_CLASS}
    for m, sp in mc.items():
        for c, nm in MONTH_CLASS:
            r_, a_ = sp["removed"][c], sp["added"][c]
            tot[c]["rem"][0] += r_[0]
            tot[c]["rem"][1] += r_[1]
            tot[c]["add"][0] += a_[0]
            tot[c]["add"][1] += a_[1]
            out.append(f"| {label} | {m} | {nm} | {nc(r_)} | {nc(a_)} | {f0(a_[1] - r_[1])} |")
    for c, nm in MONTH_CLASS:
        t_ = tot[c]
        out.append(f"| {label} | all months | {nm} | {nc(t_['rem'])} | {nc(t_['add'])} | {f0(t_['add'][1] - t_['rem'][1])} |")
    return out


def lots(root, var, years=YY):
    """{setup: (lot 2 filled 0 / 1, lot 2 entry epoch ms)} from short-lots.csv (owned windows only, same rule as load)."""
    out = {}
    for w, t0, lo, hi in (W25 if "2025" in years else []) + (W26 if "2026" in years else []):
        b = A.ms(t0)
        for r in csv.DictReader(open(f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{var}/short-lots.csv")):
            k = (r["sym"], b + int(r["sig_ms"]))
            if k not in out:
                out[k] = (int(r["lot2"]), b + int(r["entry2_ms"]) if int(r["lot2"]) else 0)
    return out


GAP_MAX = 0.10


def count_gap(f, fb, act, rm, ac, yb, lb, la):
    """critic check (09.12, after PS-1277): acting rows on base trades vs the affected base-traded setups of the picked cell; every mismatch is
    explained by an engine rule or counted as unexplained; unexplained / acting > 10 % → that family's read stops.
    Rules: skip / exit / cut / lot 2 — an affected setup without a row = a knock-on (slots); cut (x2c) — a row with no effect is explained when the
    base lot 2 never filled or filled before the cancel arrived (t + 4 ms); whole stake (xe) — an affected setup without an eligible row must have
    no trade in the cell (no row / order outside the anchor's life → no trade); lot 2 at the fire (x2 x2m=1) — an ineligible row must leave the cell
    without lot 2 (the row replaces the e2 limit)."""
    acT = {k for k in ac if k in fb}
    ks = set(A.affected(fb, act, yb))
    ksT = {k for k in ks if k in fb}
    unexp, why = [], collections.Counter()
    for k in acT - ksT:
        if f == "cut" and (lb[k][0] == 0 or lb[k][1] < rm[k] + LAT):
            why["cut: lot 2 not filled / filled before the cancel"] += 1
        else:
            unexp.append(k)
    for k in ksT - acT:
        if k not in rm:
            if f != "entry":
                why["knock-on (no row)"] += 1
            elif k not in act:
                why["entry: no row → no trade"] += 1
            else:
                unexp.append(k)
        elif f == "entry" and k not in act:
            why["entry: row outside the anchor → no trade"] += 1
        elif f == "lot2" and la.get(k, (0, 0))[0] == 0:
            why["lot 2: row outside lot 1 → no lot 2"] += 1
        else:
            unexp.append(k)
    return dict(acting=len(acT), affected=len(ksT), new=len(ks - ksT), both=len(acT & ksT), explained=dict(why), unexplained=len(unexp),
                share=len(unexp) / max(1, len(acT)), stop=len(unexp) > GAP_MAX * max(1, len(acT)), unexp_keys=sorted(unexp)[:5])


def f0(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:+.0f}".replace("-", "−")


def f2(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.2f}".replace(".", ",").replace("-", "−")


def nc(p):
    return f"{p[0]} · {f0(p[1])}"


def read(eng, outr):
    cj, V, rows, feat, fam_model, fam_sr, base, k1, D, P = picks(eng)
    global EXACT
    EXACT = exact_of()
    pk = json.load(open(f"{outr}/picks.json"))
    nt = nontraded(base)
    plan, skip_fam = null_plan(P, base, k1, D, rows, V, nt)  # critic R5: the same plan as the rows step
    assert pk.get("skip_null", skip_fam) == skip_fam, "the R5 null plan changed since the null rows were written"
    rng = np.random.default_rng(9683)
    span = {y: (A.ms(SPAN[y][0]), A.ms(SPAN[y][1])) for y in YY}
    R, ident = {}, []
    for (f, ya), p in P.items():
        top, yb = p["top"], p["test"]
        fb = fam_base(f, base, k1)
        assert pk["picks"][f"{f}|{ya}"]["top"] == top, "picks changed since the null rows were written"
        ndc, ndsc = [], []  # amendment 12 T1(b): the same draws on the combined line (entry family)
        if skip_fam[f]:  # critic R5: Δ ≤ 0 in a read year — no null job was generated, none is read
            nd, nds, short_draws = [], [], 0
        elif f == "boost":
            ks0 = V[top]["boosted"]
            act = [k for k in ks0 if base[k]["y"] == yb]
            cnt = collections.Counter(base[k]["mo"] for k in act)
            pool = collections.defaultdict(list)
            wm = warm(base, yb)
            for k, r in base.items():
                if r["y"] == yb and k not in wm:
                    pool[r["mo"]].append(k)
            nd, short_draws = [], 0
            nds = []
            for _ in range(A.NULL_DRAWS):
                got, sh = A.stratified_draw(rng, pool, dict(cnt))
                short_draws += bool(sh)
                nb = boosted(base, set(got))
                ks_ = A.affected(base, nb, yb)
                nd.append(A.delta(base, nb, ks_))
                nds.append(net_stops(A.split(base, nb, ks_)))
        else:
            m = pk["meta"][f"{f}|{ya}"]
            short_draws = m["short_draws"]
            nr = f"{outr}/n{yb[2:]}"
            for nm, ref in (("c5n", base), ("k5n1", k1)):
                assert dict(load(nr, nm, (yb,))) == {k: r for k, r in ref.items() if r["y"] == yb}, f"null batch {nm} differs"
            nd, nds = [], []
            nrows = null_rows(nr, m["cells"][0], m["cells"][1]) if f == "entry" else {}
            for c in range(m["cells"][0], m["cells"][1] + 1):
                x = load(nr, f"n{c}", (yb,))
                ks_ = A.affected(fb, x, yb)
                nd.append(A.delta(fb, x, ks_))
                nds.append(net_stops(A.split(fb, x, ks_)))
                if f == "entry":
                    xc = entry_line(fb, x, set(acting(f, fb, nrows.get(c, {}), yb, nt)), yb)
                    ksc = A.affected(fb, xc, yb)
                    ndc.append(A.delta(fb, xc, ksc))
                    ndsc.append(net_stops(A.split(fb, xc, ksc)))
        act_top, whole = D[top], None
        if f == "entry":  # amendment 12 T1: the verdict line is the combined line; the whole-line read («фильтр + вход») stays beside it
            rm = rows[V[top]["cell"]]
            fired = set(acting(f, fb, rm, yb, nt))
            act_top = entry_line(fb, D[top], fired, yb)
            whole = A.year_read(fb, D[top], yb, *span[yb], nd, rng, short=short_draws)
            nd, nds = ndc, ndsc
        rr = A.year_read(fb, act_top, yb, *span[yb], nd, rng, short=short_draws)
        if whole is not None:
            rr["whole"], rr["ent"] = whole, entry_notes(fb, D[top], act_top, rm, fired, yb)
        if f != "boost":
            rm = rows[V[top]["cell"]]
            rr["gap"] = count_gap(f, fb, D[top], rm, acting(f, fb, rm, yb), yb, lots(eng, "c5n", (yb,)) if f == "cut" else {},
                                  lots(eng, top, (yb,)) if f == "lot2" else {})
        # critic R1 (fable-all-adjudication): stops removed − added vs the same null draws; stops-cut % ÷ trades-cut %
        sp_ = rr["split"]
        ns = net_stops(sp_)
        nb_st = sum(1 for r_ in fb.values() if r_["y"] == yb and r_["cl"] == "stop")
        nb_tr = sum(1 for r_ in fb.values() if r_["y"] == yb)
        ntr = sum(v[0] for v in sp_["removed"].values()) - sum(v[0] for v in sp_["added"].values())
        rr["r1"] = dict(net=ns, p50=float(np.percentile(nds, 50)) if nds else float("nan"), p95=float(np.percentile(nds, 95)) if nds else float("nan"),
                        ratio=(ns / max(nb_st, 1)) / (ntr / nb_tr) if ntr and nb_tr else float("nan"), base_stops=nb_st)
        # critic R5: the power line (where a null ran) and the R5 pick numbers
        touched = [k for k in V[top]["boosted"] if base[k]["y"] == yb] if f == "boost" else [k for k in acting(f, fb, rows[V[top]["cell"]], yb) if k in fb]
        rr["reach"] = reachable(f, fb, touched)
        rr["pw"] = power_line(rr, *rr["reach"])
        rr["r5"] = plan[(f, ya)]
        # Fable 968-B: affected Δ split by the window format
        rr["xw"] = A.by_group(fb, act_top, A.affected(fb, act_top, yb), lambda k, b_, a_: "exact" if EXACT.get(k) else "warm")
        rr["mcls"] = months_by_class(fb, act_top, A.affected(fb, act_top, yb))
        a, fl = A.check_identity(fb, act_top, yb)
        ident.append((top + (" combined" if f == "entry" else ""), yb, a, fl))
        if f == "entry":
            a, fl = A.check_identity(fb, D[top], yb)
            ident.append((top + " whole line", yb, a, fl))

        def side(v_, f=f, fb=fb, yb=yb):
            x_ = load(eng, v_)
            if f == "entry":  # the simple-rule cells on the same combined line
                x_ = entry_line(fb, x_, set(acting(f, fb, rows[V[v_]["cell"]], yb, nt)), yb)
            return A.delta(fb, x_, A.affected(fb, x_, yb))
        rr["side_sr"] = {v_: side(v_) for v_ in fam_sr.get(f, [])} if f != "boost" else {}
        if f == "entry":
            rr["side_k1"] = A.split(base, k1, A.affected(base, k1, yb))  # amendment 4 item 1: K1 vs c5n, one side line
        R[(f, yb)] = dict(top=top, rank=ya, read=rr)
    W = ["# TK-968 Q3 re-read by В-267 — affected setups vs a month-stratified same-count null (amendment 3 PS-1275 + amendment 4)\n",
         "Pick: per family the model cell with the largest affected Δ on year A, read on year B. Null: 400 draws, month-stratified (entry families: "
         "month × base state traded / no-fill / held), through the engine (boost post-hoc). Base: c5n; whole stake at the fire — the K1 run k5n1 "
         "(amendment 4). Money = net × 5. «removed» = base trades of the affected setups, «added» = the action's trades there.\n",
         "Identity check (affected Δ vs the full-line Δ from the raw csv rows): " + " · ".join(f"`{t}` {y} {f0(a)} / {f0(fl)}" for t, y, a, fl in ident) + "\n",
         "Null completeness (draws · short draws): " + " · ".join(f"{f} {y} {x['read']['null_n']} · {x['read']['null_short']}" for (f, y), x in R.items()) + "\n"]
    for (f, y), x in R.items():
        if "side_k1" in x["read"]:
            s_ = x["read"]["side_k1"]
            W.append(f"Side line, K1 (lot 1 only) vs c5n, {y}: Δ {f0(s_['delta'])} $ · stops {f0(s_['by_cls']['stop'])} · small {f0(s_['by_cls']['small'])} · "
                     f"wins {f0(s_['by_cls']['win'])} (affected {s_['n']})\n")
    if NOT_CHECKED:
        W.append("Not in this read — «не проверено»: " + "; ".join(NOT_CHECKED.values()) + ".\n")
    W.append("Causal eat cells (amendment 7 + Fable 968-C + amendment 12 T7; cell|year: rate r · base trades fired / base trades = share (band [r / 2, 2 r]) · "
             "setups fired / setups = share_all (trades have frames up to the exit, non-trades up to signal + 3 min; share > 1,5 × share_all is stated) · "
             "rows t < signal · rows t + 4 ms < base entry · read · θ p10 / p50 / p90): " + " · ".join(
        f"{k} r {v['r']} % · {v['base_fired']} / {v['base_trades']} = {100 * v['share']:.1f} % · {v['fires']} / {v['setups']} = {100 * v['share_all']:.1f} %"
        f"{share_flag(v)} · pre-signal {v['pre_signal']} · before entry {v['before_entry']} · {'read' if v['read'] else 'NOT read'} · "
        f"{', '.join(f'{x:.3f}' for x in v['theta_p10_p50_p90'])}" for k, v in cj.get("causal", {}).items()) + "\n")
    W.append("## Picks, the pick's affected Δ in both directions (critic R5) and the non-traded share (critic note on amendment 12)\n")
    W.append("Per family and pick year: the picked cell, its pick-year score (raw Δ · same-count chance · excess), the fired rows of the ENTRY family (acting rows plus the rows on non-traded "
             "setups, whose chance is 0) with the non-traded share (other families: —), and the affected Δ of the SAME cell in the read year with the Δ per class (action − base; > 0 = the loss of the class "
             "shrank). R5: Δ ≤ 0 in the read year and the stops $ and the small-minus $ not both cut → the family is «не работает», no null job («нулевая не считалась: Δ ≤ 0»; "
             f"families in the rule: {', '.join(NO_NULL_IF_NEG)}; exit / cut keep their null).\n")
    W.append("| family | pick year → read year | cell | cells | pick-year raw Δ · chance · excess | fired rows · non-traded · share | read-year affected n · Δ $ | stops Δ · small Δ · wins Δ | R5 |\n|" + "---|" * 9)
    for (f, ya), p in P.items():
        sc, r5 = p["score"], plan[(f, ya)]
        sh_ = f"{100 * sc['nt_fired'] / sc['fired']:.0f} %" if f == "entry" and sc["fired"] else "—"
        W.append(f"| {f} | {ya} → {p['test']} | `{p['top']}` {V[p['top']]['name']} | {p['n_cells']} | {f0(sc['raw'])} · {f0(sc['chance'])} · {f0(sc['adj'])} | "
                 f"{(str(sc['fired']) + ' · ' + str(sc['nt_fired']) + ' · ' + sh_) if f == 'entry' else '—'} | {r5['n']} · {f0(r5['delta'])} | "
                 f"{f0(r5['by_cls']['stop'])} · {f0(r5['by_cls']['small'])} · {f0(r5['by_cls']['win'])} | {'Δ ≤ 0, not both cut' if r5['neg'] else 'ok'}{' → no null' if skip_fam[f] else ''} |")
    W.append("\n## Null delays (critic ruling FIX 28: slot-wise draw; gate |Δ p50| ≤ 10 % of the cell's p50) and the power line (critic R5)\n")
    W.append("Delays after the signal, seconds, p10 / p50 / p90: the cell's acting rows vs the pooled rows of the 400 null draws (each slot of the cell draws a setup open at its own delay, so "
             "the two agree except for slots that found no setup — short draws). Power line: the null's p95 − p50 in $ and in net stops against the reachable gain of the cell "
             "(loss-cutting families: Σ of the losses of the touched base trades and their base stops; the others: Σ |$| of the touched base trades); spread > reachable → «проверка слепа».\n")
    W.append("| job | delays cell p10 / p50 / p90 | delays null p10 / p50 / p90 | p50 gate | p90 cell vs null (beside, not the gate) | read year | null p95 − p50 $ | reachable $ | "
             "null p95 − p50 net stops | reachable stops | power |\n|" + "---|" * 11)
    for (f, y), x in R.items():
        ya = x["rank"]
        m = pk["meta"].get(f"{f}|{ya}", {})
        fm = lambda v: "/".join(f"{z:.1f}" for z in v) if v else "—"  # noqa: E731
        gate_ = "—" if f == "boost" or m.get("skipped") else {True: "PASS", False: "FAIL", None: "n/a"}[m.get("delay_gate")]
        pw = x["read"]["pw"]
        dc_, dn_ = m.get("delays_s") or [], m.get("delays_null_s") or []
        p90_ = f"{dc_[2]:.1f} vs {dn_[2]:.1f} s ({100 * (dn_[2] - dc_[2]) / dc_[2]:+.0f} %)" if len(dc_) == 3 and len(dn_) == 3 and dc_[2] else "—"
        if pw is None:
            W.append(f"| {f} · {ya} → {y} | — | — | {gate_} | — | {y} | — | {f0(x['read']['reach'][0])} | — | {x['read']['reach'][1]} | null not run |")
        else:
            W.append(f"| {f} · {ya} → {y} | {fm(m.get('delays_s'))} | {fm(m.get('delays_null_s'))} | {gate_} | {p90_} | {y} | {f0(pw['spread'])} | {f0(pw['reach'])} | {pw['spread_stops']:.0f} | "
                     f"{pw['reach_stops']} | {'**проверка слепа** ($)' if pw['blind'] else 'ok ($)'}{' · **слепа (стопы)**' if pw['blind_stops'] else ''} |")
    W.append("\n## Acting rows vs affected setups (critic check 09.12; unexplained > 10 % of acting → the family's read stops)\n")
    W.append("| family · test year | acting rows on base trades | affected base trades | both | new setups (no base trade) | explained by the engine rules | "
             "unexplained · share |\n|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        g = x["read"].get("gap")
        if g:
            W.append(f"| {f} · {y} | {g['acting']} | {g['affected']} | {g['both']} | {g['new']} | "
                     f"{'; '.join(f'{a} {b}' for a, b in g['explained'].items()) or '—'} | {g['unexplained']} · {100 * g['share']:.0f} % |")
    W.append("")
    W.append("## Verdicts\n")
    W.append("Wording (critic on Fable fable-all, 09.12): until the warm-vs-snapshot replay (968-A) every «at the signal» verdict (skip, boost) reads "
             "«не ясно: данные»; until the power line (R2) every «не работает» of skip / exit / cut reads «не работает по деньгам; стопы — не проверено». "
             "Raw В-267 verdict in brackets. Eat entry (amendment 12 T1): the verdict line is the COMBINED line (post-hoc: the cell's trade on the fired "
             "setups + the K1 base trade on the rest; no engine mode «xe: no row = base trade» yet) — a «работает» reads «работает → needs engine mode before "
             "report», a «кандидат» reads «кандидат, без движка»; the whole-line read follows labelled «фильтр + вход». Lot 2 is the whole-line read as before.\n")
    W.append("| family | verdict | pick → test | affected n | affected Δ $ [CI 95 %] · Δ > 0 | null p50 / p95 | stops removed / added n · $ | small removed / added n · $ | "
             "wins removed / added n · $ | months Δ ≥ 0 (of ≥ 3-setup months) | − best month / − best coin | guards перехай · stops row |\n|" + "---|" * 12)
    VER = {}

    def vrow(label, v, y, x, r):
        s = r["split"]
        return (f"| {label} | {v if y == '2025' else ''} | `{x['top']}` {V[x['top']]['name']}: {x['rank']} → {y} | {r['n']} | {f0(r['delta'])} [{f0(r['ci'][0])}; {f0(r['ci'][1])}] · {'yes' if r['delta'] > 0 else 'NO'} | "
                f"{f0(r['p50'])} / {f0(r['p95'])} | {nc(s['removed']['stop'])} / {nc(s['added']['stop'])} | {nc(s['removed']['small'])} / {nc(s['added']['small'])} | "
                f"{nc(s['removed']['win'])} / {nc(s['added']['win'])} | {sum(1 for m in r['months'].values() if m[0] >= 3 and m[1] >= 0)} of {r['n_months']} | "
                f"{f0(r['drop_month'])} / {f0(r['drop_coin'])} | {r['act_line']['gap']:.0f} vs {r['base_line']['gap']:.0f} · {r['act_line']['ss']} vs {r['base_line']['ss']} |")
    for f in FAM:
        if (f, "2025") not in R:  # R2: the family is in the other batch's engine root
            W.append(f"| {f} | — | not in this engine root (R2 batches: A = eng2, B = eng2b) | | | | | | | | | |")
            continue
        r25, r26 = R[(f, "2025")]["read"], R[(f, "2026")]["read"]
        v = A.verdict(r25, r26)
        if skip_fam[f] and v != "мало сделок":
            v = NULL_NOT_RUN  # critic R5: Δ ≤ 0 in a read year — «не работает» without a null
        if any(R[(f, y)]["read"].get("gap", {}).get("stop") for y in YY):
            v = "остановлено: acting ≠ affected > 10 %"
        raw = v
        blind = raw == "не работает" and any(R[(f, y)]["read"]["pw"] and R[(f, y)]["read"]["pw"]["blind"] for y in YY)
        if blind:  # critic R5 power line: the null's p95 − p50 exceeds the reachable gain — the check could not have seen a gain
            v = f"проверка слепа (p95 − p50 нуля > достижимого выигрыша) [{raw}]"
        elif f in ("skip", "boost"):
            v = f"не ясно: данные [{raw}]"
        elif f in ("exit", "cut") and raw == "не работает":
            v = f"не работает по деньгам; стопы — не проверено [{raw}]"
        elif f == "entry":
            v = engine_wording(raw)
        VER[f] = v
        for y in YY:
            W.append(vrow(f + (" · вход по сработке (combined line)" if f == "entry" else ""), v, y, R[(f, y)], R[(f, y)]["read"]))
    if ("entry", "2025") in R:  # R2: batch A (eng2) has no entry cells — the eat-entry sections belong to batch B
        # amendment 12 T1(c): the whole-line read of the entry family, beside the combined line
        vw = A.verdict(R[("entry", "2025")]["read"]["whole"], R[("entry", "2026")]["read"]["whole"])
        if skip_fam["entry"] and vw != "мало сделок":
            vw = NULL_NOT_RUN
        if any(R[("entry", y)]["read"].get("gap", {}).get("stop") for y in YY):
            vw = "остановлено: acting ≠ affected > 10 %"
        VER["entry_whole"] = vw
        for y in YY:
            W.append(vrow("entry · фильтр + вход (whole line, no row — no trade)", vw, y, R[("entry", y)], R[("entry", y)]["read"]["whole"]))
        W.append("\n## Eat entry (amendment 12 T1): family split, knock-ons, trials\n")
        W.append("Combined line = the cell's trade on the fired setups (acting rows) + the K1 base trade on the rest; fired = cell − base, unfired = − base (no acting row "
                 "→ no trade in the whole-line run). Identity = whole-line Δ − combined Δ − unfired Δ (must be 0). Knock-ons the combined line ignores: slot "
                 "interactions (fired base trades whose window overlaps another K1 trade); refused rows (order before the anchor's entry / at or after its exit: "
                 "the base trade stands here; n · Σ base $ = what the line would lose if «ineligible row — no trade» stood).\n")
        W.append("| test year | pick | fired: base trades · non-traded setups · no engine trade | fired stops removed / added n · $ | fired small removed / added n · $ | "
                 "fired wins removed / added n · $ | unfired (− base) stops n · $ | unfired small n · $ | unfired wins n · $ | refused rows n · Σ base $ | "
                 "fired with a shared slot window | identity |\n|" + "---|" * 12)
        for y in YY:
            e, p = R[("entry", y)]["read"]["ent"], R[("entry", y)]
            fs_, us_ = e["fired"], e["unfired"]
            W.append(f"| {y} | `{p['top']}` | {e['n_fired_base']} · {e['n_fired_new']} · {e['no_trade']} | "
                     + " | ".join(f"{nc(fs_['removed'][c])} / {nc(fs_['added'][c])}" for c in A.CLS) + " | "
                     + " | ".join(nc(us_["removed"][c]) for c in A.CLS) + f" | {e['refused'][0]} · {f0(e['refused'][1])} | {e['slot']} | {f0(e['identity'])} |")
    trials = []
    for f in FAM:
        cs = fam_model[f]
        sets = {frozenset(V[v]["boosted"]) if f == "boost" else frozenset(rows[V[v]["cell"]].items()) for v in cs}
        trials.append(f"{f} {len(cs)} cells, {len(sets)} distinct row sets")
    cc = {k.split("|")[0] for k in cj.get("causal", {})}
    cr = {c for c in cc if all(cj["causal"][f"{c}|{y}"]["read"] for y in YY)}
    W.append(f"\nTrials (cells in each family's pick · distinct row sets): " + " · ".join(trials) + f". Causal eat cells made {len(cc)}, in the band in both "
             f"years {len(cr)} (best of N is flagged, not a finding).\n")
    W.append("\n## Stops (critic R1) and window format (Fable 968-B) of the picked cells\n")
    W.append("| family · test year | stops removed − added n | null p50 / p95 | stops-cut % ÷ trades-cut % | base stops | affected n · Δ $ exact | "
             "affected n · Δ $ warm |\n|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r1, xw = x["read"]["r1"], x["read"]["xw"]
        W.append(f"| {f} · {y} | {r1['net']} | {r1['p50']:.0f} / {r1['p95']:.0f} | {f2(r1['ratio'])} | {r1['base_stops']} | "
                 + " | ".join(f"{xw[g][0]} · {f0(xw[g][1])}" if g in xw else "0" for g in ("exact", "warm")) + " |")
    W.append("\n## Months (affected n · Δ $ of the picked cells)\n")
    mos = sorted({m for x in R.values() for m in x["read"]["months"]})
    W.append("| family · test year | " + " | ".join(mos) + " |\n|---|" + "---|" * len(mos))
    for (f, y), x in R.items():
        mm = x["read"]["months"]
        W.append(f"| {f} · {y} | " + " | ".join(f"{mm[m][0]} · {f0(mm[m][1])}" if m in mm else "" for m in mos) + " |")
    W.append("\n## Months by class (affected setups of the picked cells; stops, small-minus and wins on separate lines per month)\n")
    W.append("Class as in `affected.split`: removed = the base trades of the affected setups by their BASE class (stop = engine stop exit; small-minus = non-stop ≤ 0 $; wins > 0 $), added = the "
             "action's trades there by the ACTION class; n · $ each; Δ $ = added $ − removed $ of that class (a class Δ > 0 on stops / small-minus = the loss of the class shrank). Entry: the "
             "combined line. «all months» = the family · test year in total (equals the verdict table's removed / added).\n")
    W.append("| family · test year | month | class | removed n · $ | added n · $ | Δ $ |\n|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        W += month_class_rows(f"{f} · {y}", x["read"]["mcls"])
    W.append("\n## Side lines (no decision): full line Sharpe · Σ $ · перехай; money at equal risk (Σ $ scaled; % with 100 % reinvest, base %); simple-rule cells' affected Δ\n")
    W.append("| family · test year | Sharpe action / base | Σ $ action / base | перехай action / base | equal risk dd: × · $ · % | equal risk SD: × · $ · % | base % | best simple-rule affected Δ |\n|---|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r = x["read"]
        al, bl, e = r["act_line"], r["base_line"], r["eqr"]
        sr = max(r["side_sr"].items(), key=lambda z: z[1]) if r["side_sr"] else None
        W.append(f"| {f} · {y} | {f2(al['sh'])} / {f2(bl['sh'])} | {f0(al['tot'])} / {f0(bl['tot'])} | {al['gap']:.0f} / {bl['gap']:.0f} | "
                 f"{f2(e['dd']['f'])} · {f0(e['dd']['usd'])} · {f0(e['dd']['pct'])} % | {f2(e['sd']['f'])} · {f0(e['sd']['usd'])} · {f0(e['sd']['pct'])} % | {f0(e['base_pct'])} % | "
                 f"{(V[sr[0]]['name'] + ' ' + f0(sr[1])) if sr else '—'} |")
    open(f"{outr}/q3b.md", "w").write("\n".join(W) + "\n")
    json.dump(dict(verdicts=VER, reads={f"{f}|{y}": dict(top=x["top"], rank=x["rank"], n=x["read"]["n"], delta=x["read"]["delta"], ci=x["read"]["ci"],
                                                         p50=x["read"]["p50"], p95=x["read"]["p95"], split=x["read"]["split"], months=x["read"]["months"],
                                                         pass_=A.year_pass(x["read"]), gap=x["read"].get("gap"),
                                                         ent=x["read"].get("ent"), pw=x["read"]["pw"], r5=x["read"]["r5"], reach=x["read"]["reach"]) for (f, y), x in R.items()},
                         whole={f"entry|{y}": dict(n=x["read"]["whole"]["n"], delta=x["read"]["whole"]["delta"], ci=x["read"]["whole"]["ci"],
                                                   p50=x["read"]["whole"]["p50"], p95=x["read"]["whole"]["p95"], split=x["read"]["whole"]["split"],
                                                   pass_=A.year_pass(x["read"]["whole"])) for (f, y), x in R.items() if f == "entry"}),
              open(f"{outr}/q3b.json", "w"), indent=1, ensure_ascii=False, default=float)
    print("\n".join(W[:4 + 2 * len(FAM) + 2]))


if __name__ == "__main__":
    {"rows": make_rows, "read": read}[sys.argv[1]](*sys.argv[2:4])
