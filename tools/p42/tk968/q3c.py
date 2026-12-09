#!/usr/bin/env python3
"""TK-968 P-3 (amendment 11 + 11a, Fable fable-all 3.2, critic FIX 1–3 on PS-1291): the В-267 read of two families on the batch eng3 (`cells3.py`) with tools/p42/affected.py and the
q3b machinery (pick on year A by affected Δ above the same-count chance, read on year B; month-stratified null of 400 draws through the engine; R1 stop line; exact / warm split):
  stop-be  key `xbe` with `xbm=1` — the stop of every lot open at the fire moves to its own entry price, a lot at or beyond its entry at the first print drops the row
           (cells 301…312 pick cells, 321…332 the adverse-move twins and the 401…490 grid, all under `xbm=1`; `vxba301…312` = the all-fires cells under `xbm=0`: side lines)
  addon    key `x2` with `x2m=3 x2f=50` — an extra lot of 50 % of lot 1 at entry + 60 / 180 s (cells 341…352; 361 / 362 in profit only = a side read with its own null, best of 2)
Acting rows = EFFECTIVE rows: the engine armed a lot (`short-xbe.csv`) / opened the add-on lot (`short-x2.csv`); the same count basis in the chance (grid per-effective-trade Δ) and in the
null (two passes: the first N_m effective candidates per month are the draw, then the draw alone runs through the engine: the same count of effective rows per stratum as the cell).

Two-pass null (critic on PS-1292): pass 1 = candidates (per month at least ceil((N_m + 3 sqrt(N_m) + 2) / p_m), p_m = the effective share of eng3's grid at the job's delays, capped at the
eligible pool) → the engine → the first N_m effective candidates in draw order are the draw; pass 2 = the selected rows only → the engine → Δ and R1 by `affected` (knock-ons included, as the pick).

  python3 q3c.py gate <eng root> <out root>     the stop-be gate (amendment 11c): effective setups per cell and year; the stop-be grid batch and the stop-be nulls run only if some cell has >= 20 in
                                                BOTH years (writes <out root>/gate.json); a null job whose picked cell has < 20 affected setups in either year is skipped
  python3 q3c.py rows1 <eng root> <out root>    picks + the pass-1 candidate rows: <out root>/p1/n25/x, <out root>/p1/n26/x (then TK968_ROOT=<out root>/p1/n25 TK968_SET=25 bash run.sh; same for n26 / 26)
  python3 q3c.py rows2 <eng root> <out root>    the pass-2 rows (the draws) from the pass-1 effective flags: <out root>/n25/x, <out root>/n26/x (then run.sh on <out root>/n25 · n26)
  python3 q3c.py read <eng root> <out root>     the read -> <out root>/q3c.md, q3c.json
Smoke: TK968_SMOKE_W=y12,n1 keeps only those windows (code path check on a narrowed batch; never a result).
"""
import collections
import csv
import json
import os
import pickle
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import affected as A  # noqa: E402
import q3b as B  # noqa: E402

FAM = {"stopbe": "xbe", "addon": "x2"}
FAM_I = {f: i for i, f in enumerate(FAM)}
EXTRA = {"stopbe": " xbm=1", "addon": " x2m=3 x2f=50"}
TWIN = 20  # stop-be: the adverse twin of cell c is c + 20
SIDE_CELLS = (361, 362)  # add-on in profit only (delay 60 s / 180 s): a side read with its own null (critic FIX 2)
SIDE_C0 = 12000  # null cells of the side reads: 12000 + 1000 · delay index + draw
MIN_EFF = int(os.environ.get("TK968_MIN_EFF", "20"))  # (the env is for the smoke only)  # amendment 11c: the stop-be gate (effective setups per cell, both years) and the null-job gate (affected setups of the picked cell, either year) — as affected.MIN_AFFECTED
SIGMAS = 3  # pass 1: candidates per month >= ceil((N_m + SIGMAS sqrt(N_m) + 2) / p_m)
NO_PRINT_SHARE = 0.30
LAT, YY, C5N = B.LAT, B.YY, B.C5N
SMOKE = [w for w in os.environ.get("TK968_SMOKE_W", "").split(",") if w]
if SMOKE:
    B.W25 = [w for w in B.W25 if w[0] in SMOKE]
    B.W26 = [w for w in B.W26 if w[0] in SMOKE]
    A.NULL_DRAWS = int(os.environ.get("TK968_SMOKE_NULL", "20"))  # smoke only: a short null (the verdict then reads «нулевая неполная»)


def fams_run(outr):
    """the families that run past the gate: the add-on always; stop-be only when `gate.json` says so (no gate file yet — both)."""
    g = f"{outr}/gate.json"
    ok = (not os.path.exists(g)) or json.load(open(g))["stopbe"]
    return [f for f in FAM if f != "stopbe" or ok]


def windows(years):
    return (B.W25 if "2025" in years else []) + (B.W26 if "2026" in years else [])


def wdir(root, w, var):
    return f"{root}/{'y25' if w.startswith('y') else 'y26'}/{w}/{var}"


def eff_set(root, var, f, years, base):
    """{setup: effective}: stop-be — the engine armed at least one lot (`short-xbe.csv` state 1); add-on — the add-on lot was opened (`short-x2.csv` lot3 = 1). The row of a setup is read
    from its OWNED window (the window of its base trade)."""
    out = {}
    for w, t0, lo, hi in windows(years):
        b = A.ms(t0)
        fn = f"{wdir(root, w, var)}/short-{'xbe' if f == 'stopbe' else 'x2'}.csv"
        if not os.path.exists(fn):
            continue
        for r in csv.DictReader(open(fn)):
            k = (r["sym"], b + int(r["sig_ms"]))
            if k not in base or base[k]["w"] != w:
                continue
            out[k] = (r["lot1"] == "1" or r["lot2"] == "1" or r["lot3"] == "1") if f == "stopbe" else r["lot3"] == "1"
    return out


def meta_sum(root, var, key, years):
    """the engine counter `key` of meta.json summed over the windows of `years` (per engine window: setups of the warm-up days included)."""
    tot = None
    for w, _, _, _ in windows(years):
        p = f"{wdir(root, w, var)}/meta.json"
        if not os.path.exists(p):
            continue
        v = json.load(open(p)).get("short", {}).get(key)  # the engine counters sit under the side name (`short`)
        if v is not None:
            tot = list(v) if tot is None else [a + b for a, b in zip(tot, v)]
    return tot


def setup(eng):
    cj = json.load(open(f"{eng}/x/cells.json"))
    V = cj["variants"]
    rows = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{eng}/x/xe.csv")):
        c = int(r["cell"])
        if c < 400:  # the grids (401…590) are not needed row by row
            rows[c][(r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    fam_model = {f: sorted(v for v, d in V.items() if d["fam"] == f) for f in FAM}
    return cj, V, rows, fam_model


def acting_eff(base, rm, y, eff):
    """the cell's rows of year y on base trades that are open at t + lat (engine rule of the base trade) and EFFECTIVE (a lot armed / the add-on lot opened)."""
    return {k: t for k, t in B.acting("exit", base, rm, y).items() if k in base and eff.get(k)}


def grid_unit(f, base, y, cj, eng, G):
    """per grid delay d: the mean per-trade Δ $ over the base trades of year y eligible at d (entry ≤ sig + d + lat < exit) AND effective in the grid cell where every trade acted at
    signal + d (variant `v<key><grid0 + g>`): the chance Δ of one random effective row at that delay (q3b.grid_unit on the effective basis)."""
    if (f, y) in G:
        return G[(f, y)]
    key = FAM[f]
    c0 = cj["grid0"][key]
    root = cj.get("grid_root", {}).get(key, eng)  # the stop-be grid is a separate gated batch (eng3g)
    out, share = [], collections.defaultdict(list)  # share[month][g] = effective ÷ eligible base trades of the month at the grid delay g
    mos = sorted({r["mo"] for r in base.values() if r["y"] == y})
    for g, dm in enumerate(cj["grid_ms"]):
        v = f"v{key}{c0 + g}"
        x = B.load(root, v, (y,))
        ef = eff_set(root, v, f, (y,), base)
        el = [(k, r) for k, r in base.items() if r["y"] == y and r["ent"] <= k[1] + dm + LAT < r["ext"]]
        ds = [(x[k]["pnl"] if k in x else 0.0) - r["pnl"] for k, r in el if ef.get(k)]
        out.append(float(np.mean(ds)) if ds else 0.0)
        for m_ in mos:
            em = [k for k, r in el if r["mo"] == m_]
            share[m_].append(sum(1 for k in em if ef.get(k)) / len(em) if em else 0.0)
    G[(f, y)] = (np.array(cj["grid_ms"]), np.array(out), {m_: np.array(v_) for m_, v_ in share.items()})
    return G[(f, y)]


def excess(f, v, base, act, rows, V, ya, cj, eng, G):
    """the pick score on year A = affected Δ − the same-count chance expectation: Σ over the effective acting rows of the grid per-effective-trade Δ at the nearest grid delay."""
    raw = A.delta(base, act, A.affected(base, act, ya))
    ac = acting_eff(base, rows[V[v]["cell"]], ya, eff_set(eng, v, f, (ya,), base))
    gd, gu, _ = grid_unit(f, base, ya, cj, eng, G)
    e = float(sum(gu[np.argmin(np.abs(gd - (t - k[1])))] for k, t in ac.items()))
    return dict(raw=raw, n=len(ac), chance=e, adj=raw - e)


def picks(eng, fams=tuple(FAM)):
    cj, V, rows, fam_model = setup(eng)
    base = B.load(eng, "c5n")
    D = {v: B.load(eng, v) for f in fams for v in fam_model[f]}
    P, G, ALL = {}, {}, {}
    for f in fams:
        for ya, yb in (("2025", "2026"), ("2026", "2025")):
            sc = {v: excess(f, v, base, D[v], rows, V, ya, cj, eng, G) for v in fam_model[f]}
            top = max(fam_model[f], key=lambda v: sc[v]["adj"])
            P[(f, ya)] = dict(top=top, test=yb, score=sc[top], n_cells=len(sc))
            ALL[(f, ya)] = sc
    return cj, V, rows, fam_model, base, D, P, ALL


def null_cells(P, base, rows, V, eng):
    """the null jobs: [(label, family, variant, test year, null cell0)] — the two picks per test year and the two side cells in both years."""
    jobs = [(f"{f}|{ya}", f, p["top"], p["test"], 10000 + FAM_I[f] * 1000) for (f, ya), p in P.items()]
    for di, c in enumerate(SIDE_CELLS):
        for y in YY:
            jobs.append((f"side{c}|{y}", "addon", f"vx2{c}", y, SIDE_C0 + 1000 * di))
    return jobs


def gate_pass(eff_by_cell):
    """the stop-be gate: some cell has >= MIN_EFF effective setups in BOTH years (eff_by_cell = {cell: {year: n}})."""
    return any(all(n[y] >= MIN_EFF for y in YY) for n in eff_by_cell.values())


def skip_null(n_aff):
    """the null-job gate: the picked cell has fewer than MIN_EFF affected setups in either year (n_aff = {year: n}) — «мало сделок» before any null."""
    return min(n_aff.values()) < MIN_EFF


def distinct_row_sets(rows, V, fam):
    """(cells, distinct row sets) of a family: the cells of the family whose (setup, time) rows are the same set count once (the number of independent trials)."""
    cells = sorted({d["cell"] for d in V.values() if d["fam"] == fam})
    return len(cells), len({frozenset(rows[c].items()) for c in cells})


def gate(eng, outr):
    """amendment 11c, Fable T2: run the 12 stop-be model cells, `vxba` and the twins; the stop-be grid (401…490) and both stop-be null passes only if some model cell has >= 20 EFFECTIVE setups
    (a lot armed) in BOTH years. Writes <out root>/gate.json (also the mechanism line: armed / beyond / no_row, the adverse bps at the fire)."""
    cj, V, rows, fam_model = setup(eng)
    base = B.load(eng, "c5n")
    cells = {}
    for v in fam_model["stopbe"]:
        n = {y: sum(1 for e in eff_set(eng, v, "stopbe", (y,), base).values() if e) for y in YY}
        c = V[v]["cell"]
        cells[str(c)] = dict(var=v, name=V[v]["name"], eff=n, counters={y: meta_sum(eng, v, "xbe_[lots_armed,lots_beyond_entry,setups_no_row]", (y,)) for y in YY},
                             all_fires={y: meta_sum(eng, f"vxba{c}", "xbe_[lots_armed,lots_beyond_entry,setups_no_row]", (y,)) for y in YY},
                             fire_adv={y: cj.get("fire_adv", {}).get(f"{c}|{y}") for y in YY})
    ok = gate_pass({c: d["eff"] for c, d in cells.items()})
    json.dump(dict(stopbe=ok, min_eff=MIN_EFF, cells=cells), open(f"{outr}/gate.json", "w"), indent=1, ensure_ascii=False)
    print(f"stop-be gate: {'PASS — the grid and the nulls run' if ok else 'FAIL — «мало сделок», the grid and the nulls are skipped'} (a cell needs >= {MIN_EFF} effective setups in both years)")
    for c, d in cells.items():
        print(f"  {c} effective 2025 / 2026 {d['eff']['2025']} / {d['eff']['2026']} · armed / beyond / no_row {fmt_cnt(d['counters']['2025'])} | {fmt_cnt(d['counters']['2026'])} · "
              f"adverse bps at the fire p50 {d['fire_adv']['2025'][1] if d['fire_adv']['2025'] else None} | {d['fire_adv']['2026'][1] if d['fire_adv']['2026'] else None}")


def n_candidates(n, p, pool):
    """pass 1: candidates per month = ceil((N_m + 3 sqrt(N_m) + 2) / p_m) (p_m = the effective share of the grid at the job's delays), at most the eligible pool; nothing needed — nothing drawn."""
    if n <= 0:
        return 0
    return min(pool, int(np.ceil((n + SIGMAS * np.sqrt(n) + 2) / max(p, 1e-6))))


def select_draw(cands, eff, need):
    """pass 2 selection: cands = [(setup, month, t)] in draw order, eff = {setup: effective}, need = {month: N_m}: the first N_m effective candidates of each month are the draw;
    returns (chosen [(setup, t)], short = some month found fewer than N_m)."""
    taken, chosen = collections.Counter(), []
    for k, mo, t in cands:
        if eff.get(k) and taken[mo] < need.get(mo, 0):
            taken[mo] += 1
            chosen.append((k, t))
    return chosen, any(taken[m_] < n for m_, n in need.items())


def rows1(eng, outr):
    """pass 1: the picks and the CANDIDATE rows of every null job (per draw and month at least ceil((N_m + 3 sqrt(N_m) + 2) / p_m) random setups with the cell's delays, capped at the eligible
    pool); the engine then tells which candidates are effective (`rows2`)."""
    cj, V, rows, fam_model, base, D, P, ALL = picks(eng, fams_run(outr))
    G, ACT_ = {}, dict(D)
    rng = np.random.default_rng(9684)
    meta, cand = {}, {}
    for yb in YY:
        out, var = [], [f"c5n {C5N}"]
        for label, f, v, y_, c0 in null_cells(P, base, rows, V, eng):
            if y_ != yb:
                continue
            cell = V[v]["cell"]
            if v not in ACT_:
                ACT_[v] = B.load(eng, v)
            n_aff = {y: len(A.affected(base, ACT_[v], y)) for y in YY}
            if skip_null(n_aff):  # amendment 11c (Fable T3): the picked cell has < 20 affected setups in either year — «мало сделок» before any null
                cand[label] = []
                meta[label] = dict(var=v, family=f, test=yb, skipped=True, n_aff=n_aff, per_month={}, cells=[c0, c0 + A.NULL_DRAWS - 1])
                continue
            ef = eff_set(eng, v, f, (yb,), base)
            act = acting_eff(base, rows[cell], yb, ef)
            cnt = collections.Counter(base[k]["mo"] for k in act)
            dl = np.array([t - k[1] for k, t in act.items()], np.int64)  # the effective rows' delays after the signal
            gd, _, sh = grid_unit(f, base, yb, cj, eng, G)
            gi = np.array([int(np.argmin(np.abs(gd - d))) for d in dl], np.int64) if len(dl) else np.array([], np.int64)
            pm = {m_: float(np.mean(sh[m_][gi])) if m_ in sh and len(gi) else 0.0 for m_ in cnt}  # the effective share of the grid at the job's delays, per month
            pool = collections.defaultdict(list)
            for k, r in base.items():
                if r["y"] == yb:
                    pool[r["mo"]].append(k)
            over = {m_: n_candidates(n, pm[m_], len(pool[m_])) for m_, n in cnt.items()}

            def elig(k):
                t = k[1] + int(dl[rng.integers(len(dl))])
                return t if base[k]["ent"] <= t + LAT < base[k]["ext"] else None
            draws, short_pool = [], 0
            for i in range(A.NULL_DRAWS):
                got, short = A.stratified_draw(rng, pool, over, eligible=elig)
                short_pool += bool(short)
                draws.append([(k, base[k]["mo"], t) for k, t in got.items()])
                for k, t in got.items():
                    out.append((c0 + i, k[0], k[1], t))
                var.append(f"n{c0 + i} {C5N} {FAM[f]}={c0 + i}{EXTRA[f]}")
            cand[label] = draws
            meta[label] = dict(var=v, family=f, test=yb, effective=len(act), per_month={str(m_): n for m_, n in cnt.items()}, p_m={str(m_): pm[m_] for m_ in pm},
                               candidates_per_month={str(m_): over[m_] for m_ in over}, cells=[c0, c0 + A.NULL_DRAWS - 1], short_pool_draws=short_pool,
                               delays_s=[float(np.percentile(dl, q)) / 1000 for q in (10, 50, 90)] if len(dl) else [])
        d = f"{outr}/p1/n{yb[2:]}/x"
        os.makedirs(d, exist_ok=True)
        with open(f"{d}/xe.csv", "w") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for r in out:
                fo.write("%d,%s,%d,%d\n" % r)
        open(f"{d}/cells.txt", "w").write("\n".join(var) + "\n")
        print(yb, "pass 1 rows", len(out), "variants", len(var), "last", var[-1].split()[0])
    pickle.dump(cand, open(f"{outr}/nullcand.pkl", "wb"))
    json.dump(dict(meta=meta, picks={f"{f}|{ya}": p for (f, ya), p in P.items()},
                   scores={f"{f}|{ya}": {v: s for v, s in sc.items()} for (f, ya), sc in ALL.items()}),
              open(f"{outr}/picks.json", "w"), indent=1, ensure_ascii=False, default=float)
    for k, m in meta.items():
        if m.get("skipped"):
            print(k, m["var"], "null SKIPPED: affected setups per year", m["n_aff"], f"< {MIN_EFF} in some year")
            continue
        print(k, m["var"], "effective", m["effective"], "p_m", {a: round(b, 2) for a, b in m["p_m"].items()}, "candidates/month", m["candidates_per_month"],
              "short pool draws", m["short_pool_draws"], "delays s p10/50/90", m["delays_s"])


def rows2(eng, outr):
    """pass 2: from the pass-1 effective flags the first N_m effective candidates per month in draw order are the draw (a month with fewer is a short draw); the rows of the selected setups only
    go to <out root>/n25|n26/x — the engine then runs the draws alone, as the pick."""
    base = B.load(eng, "c5n")
    pk = json.load(open(f"{outr}/picks.json"))
    cand = pickle.load(open(f"{outr}/nullcand.pkl", "rb"))
    sel, rows_out, var_out = {}, {y: [] for y in YY}, {y: [f"c5n {C5N}"] for y in YY}
    for label, m in pk["meta"].items():
        yb, f, c0 = m["test"], m["family"], m["cells"][0]
        if m.get("skipped"):
            sel[label] = None
            continue
        p1 = f"{outr}/p1/n{yb[2:]}"
        need = {m_: n for m_, n in m["per_month"].items()}
        res = []
        for i, cs in enumerate(cand[label]):
            v = f"n{c0 + i}"
            ef = eff_set(p1, v, f, (yb,), base)
            chosen, short1 = select_draw(cs, ef, need)
            res.append(dict(chosen=chosen, short1=short1, eff1=sum(1 for k, _, _ in cs if ef.get(k)), cands=len(cs)))
            for k, t in chosen:
                rows_out[yb].append((c0 + i, k[0], k[1], t))
            var_out[yb].append(f"n{c0 + i} {C5N} {FAM[f]}={c0 + i}{EXTRA[f]}")
        sel[label] = res
        print(label, "draws", len(res), "short in pass 1", sum(r["short1"] for r in res), "candidates / draw p50", int(np.median([r["cands"] for r in res])),
              "effective candidates p50", int(np.median([r["eff1"] for r in res])), "N", sum(need.values()))
    for yb in YY:
        d = f"{outr}/n{yb[2:]}/x"
        os.makedirs(d, exist_ok=True)
        with open(f"{d}/xe.csv", "w") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for r in rows_out[yb]:
                fo.write("%d,%s,%d,%d\n" % r)
        open(f"{d}/cells.txt", "w").write("\n".join(var_out[yb]) + "\n")
        print(yb, "pass 2 rows", len(rows_out[yb]), "variants", len(var_out[yb]), "last", var_out[yb][-1].split()[0], "(c5n only — no null job runs this year)" if len(var_out[yb]) == 1 else "")
    pickle.dump(sel, open(f"{outr}/nullsel.pkl", "wb"))


def per_lot(root, var, years, base):
    """{setup: dict(k1, k2 exit kinds of lot 1 / 2, lot3 = the add-on lot filled)} from short-lots.csv (+ short-x2.csv when present), the owned window of the setup."""
    out = {}
    for w, t0, lo, hi in windows(years):
        b = A.ms(t0)
        d = wdir(root, w, var)
        for r in csv.DictReader(open(f"{d}/short-lots.csv")):
            k = (r["sym"], b + int(r["sig_ms"]))
            if k in base and base[k]["w"] == w:
                out[k] = dict(k1=r["kind1"], k2=r["kind2"], lot3=0)
        if os.path.exists(f"{d}/short-x2.csv"):
            for r in csv.DictReader(open(f"{d}/short-x2.csv")):
                k = (r["sym"], b + int(r["sig_ms"]))
                if k in out:
                    out[k]["lot3"] = int(r["lot3"])
    return out


def count_gap(f, fb, act, rm, ac, yb, pl, ef):
    """all acting rows (open base trades) vs the affected base-traded setups of the cell; `ef` = the effective flags (a lot armed / the add-on lot opened).
    stop-be — an acting row without a change is normal: dropped at the first print (a lot at or beyond its entry price) or armed and the price never came back to the entry; an affected
    setup with a row must show a `be` exit in the variant's lots; an affected setup without a row is a knock-on.
    add-on — an acting row without an add-on lot is explained by the engine rules (lot 1 already out / no print within 1 s), with an add-on lot but unaffected is not; an affected
    setup without a row is a knock-on. unexplained / acting > 10 % → this family's read stops."""
    acT = {k for k in ac if k in fb}
    ks = set(A.affected(fb, act, yb))
    ksT = {k for k in ks if k in fb}
    unexp, why = [], collections.Counter()
    for k in acT - ksT:
        if f == "stopbe":
            why["armed, the price never came back to the entry" if ef.get(k) else "dropped (at or beyond the entry at the first print) / no open lot"] += 1
        elif not ef.get(k):
            why["no add-on lot (lot 1 already out / no print within 1 s)"] += 1
        else:
            unexp.append(k)
    for k in ksT - acT:
        if k not in rm:
            why["knock-on (no row)"] += 1
        else:
            unexp.append(k)
    for k in acT & ksT:
        if f == "stopbe":
            if "be" not in (pl.get(k, {}).get("k1"), pl.get(k, {}).get("k2")):
                unexp.append(k)
        elif not ef.get(k):
            unexp.append(k)
    return dict(acting=len(acT), affected=len(ksT), new=len(ks - ksT), both=len(acT & ksT), explained=dict(why), unexplained=len(unexp),
                share=len(unexp) / max(1, len(acT)), stop=len(unexp) > B.GAP_MAX * max(1, len(acT)), unexp_keys=sorted(unexp)[:5])


def null_read(f, base, nr, cell0, sel, n_need, yb):
    """the pass-2 null draws of a job (the selected rows alone through the engine): Δ and the R1 net stops by `affected`, knock-ons included, as the pick. A draw is short when pass 1 found fewer
    than N_m effective candidates in some month or when pass 2 ends with fewer effective setups than N (a mismatch above N is a slot knock-on, not short). Returns (deltas, net stops, short draws,
    stats)."""
    nd, nds, eff2, short_draws, mism = [], [], [], 0, 0
    for i, r in enumerate(sel):
        v = f"n{cell0 + i}"
        x = B.load(nr, v, (yb,))
        e2 = sum(1 for e in eff_set(nr, v, f, (yb,), base).values() if e)
        eff2.append(e2)
        short_draws += bool(r["short1"] or e2 < n_need)
        mism += e2 != n_need
        ks_ = A.affected(base, x, yb)
        nd.append(A.delta(base, x, ks_))
        nds.append(B.net_stops(A.split(base, x, ks_)))
    st = dict(n_need=n_need, eff2_min=min(eff2) if eff2 else 0, eff2_p50=float(np.median(eff2)) if eff2 else 0.0, eff2_max=max(eff2) if eff2 else 0, mismatch=mism,
              short1=sum(1 for r in sel if r["short1"]), short=short_draws)
    return nd, nds, short_draws, st


def addon_stats(eng, var, yb, base):
    """the add-on lots of the cell in year yb: n opened, n stopped, the stop loss $ (net3 × 5) p50 / p90 — R:R first (the stop is `s` = 2,5 % of the lot's own entry, `s2` off)."""
    n, stop = 0, []
    for w, t0, lo, hi in windows((yb,)):
        b = A.ms(t0)
        fn = f"{wdir(eng, w, var)}/short-x2.csv"
        if not os.path.exists(fn):
            continue
        for r in csv.DictReader(open(fn)):
            k = (r["sym"], b + int(r["sig_ms"]))
            if k in base and base[k]["w"] == w and r["lot3"] == "1":
                n += 1
                if r["kind3"] == "stop":
                    stop.append(-5.0 * float(r["net3"]))
    return n, len(stop), (float(np.percentile(stop, 50)), float(np.percentile(stop, 90))) if stop else (float("nan"), float("nan"))


def fmt_cnt(v):
    return "—" if v is None else " / ".join(str(x) for x in v)


def read(eng, outr):
    fams = fams_run(outr)
    cj, V, rows, fam_model, base, D, P, ALL = picks(eng, fams)
    gt = json.load(open(f"{outr}/gate.json"))
    B.EXACT = B.exact_of()
    pk = json.load(open(f"{outr}/picks.json"))
    sel = pickle.load(open(f"{outr}/nullsel.pkl", "rb"))
    rng = np.random.default_rng(9685)
    span = {y: (A.ms(B.SPAN[y][0]), A.ms(B.SPAN[y][1])) for y in YY}
    R, ident, S = {}, [], {}
    for (f, ya), p in P.items():
        R[(f, p["test"])] = dict(read=read_one(f, p["top"], p["test"], f"{f}|{ya}", eng, outr, base, D[p["top"]], rows, V, pk, sel, span, rng, ident), top=p["top"], rank=ya)
    for di, c in enumerate(SIDE_CELLS):
        for y in YY:
            v = f"vx2{c}"
            S[(c, y)] = dict(read=read_one("addon", v, y, f"side{c}|{y}", eng, outr, base, B.load(eng, v), rows, V, pk, sel, span, rng, ident), top=v)
    W = ["# TK-968 P-3 — stop-coming fire used for the stop (xbe, xbm = 1) and the add-on (x2 x2m=3 x2f=50), В-267 read (amendment 11 + 11a)\n",
         "Pick: per family the model cell with the largest affected Δ above the same-count chance on year A (grid per-effective-trade Δ at the nearest delay), read on year B. Acting rows = "
         "effective rows (a lot armed / the add-on lot opened). Null: 400 draws, month-stratified, the same count of EFFECTIVE rows per month and the same delays after the signal "
         "(two passes: the first effective candidates are the draw, the draw alone runs through the engine; Δ by `affected`, knock-ons included). Base: c5n. «removed» = base trades of the affected setups, «added» = the action's trades "
         "there. Money = net × 5.\n",
         "Identity check (affected Δ vs the full-line Δ from the raw csv rows): " + " · ".join(f"`{t}` {y} {B.f0(a)} / {B.f0(fl)}" for t, y, a, fl in ident) + "\n",
         "Null completeness (draws · short draws): " + " · ".join(f"{f} {y} {x['read']['null_n']} · {x['read']['null_short']}" for (f, y), x in R.items()) + "\n"]
    W.append("## Stop-be gate and mechanism (amendment 11c, Fable T2)\n")
    W.append(f"Gate: some stop-be cell with >= {MIN_EFF} effective (armed) setups in BOTH years → {'PASS' if gt['stopbe'] else 'FAIL: «мало сделок»; the stop-be grid and both null passes were not run'}. "
             "Lots: armed / at or beyond the entry at the first print / setups without a row; adverse bps = the frame price at the fire vs the base entry price (median, n fired).\n")
    W.append("| cell | effective 2025 / 2026 | lots armed / beyond / no_row 2025 | 2026 | all fires (xbm 0) 2025 | 2026 | adverse bps at the fire p50 (n) 2025 | 2026 |\n|---|---|---|---|---|---|---|---|")
    for c, d in gt["cells"].items():
        fa = d["fire_adv"]
        W.append(f"| {c} `{d['var']}` | {d['eff']['2025']} / {d['eff']['2026']} | {fmt_cnt(d['counters']['2025'])} | {fmt_cnt(d['counters']['2026'])} | {fmt_cnt(d['all_fires']['2025'])} | "
                 f"{fmt_cnt(d['all_fires']['2026'])} | " + " | ".join(f"{fa[y][1]:.0f} ({fa[y][0]})" if fa.get(y) else "—" for y in YY) + " |")
    W.append("\nTrials (distinct row sets): " + " · ".join(f"{f}: {n_c} cells, {n_d} distinct row sets" for f, (n_c, n_d) in
                                                           ((f, distinct_row_sets(rows, V, {"stopbe": "stopbe", "addon": "addon"}[f])) for f in FAM)) + " (the pick is best of the distinct sets).\n")
    W.append("## Pick scores on year A (all model cells; effective acting rows · affected Δ · chance · excess)\n")
    W.append("| family · pick year | cell · n · raw Δ · chance · excess |\n|---|---|")
    for (f, ya), sc in ALL.items():
        W.append(f"| {f} · {ya} | " + " · ".join(f"{V[v]['cell']}: {s['n']} · {B.f0(s['raw'])} · {B.f0(s['chance'])} · {B.f0(s['adj'])}" for v, s in sorted(sc.items())) + " |")
    W.append("\n## Null per job (two passes; pass 2 = the selected rows alone through the engine)\n")
    W.append("N = the effective rows of the cell (test year). Pass-2 effective = setups with a lot armed / the add-on lot opened in the draw variant; a count above N is a slot knock-on, "
             "a draw is short only below N, or when pass 1 found fewer than N_m effective candidates in some month.\n")
    W.append("| job | N | pass-2 effective min / p50 / max | draws with ≠ N | short in pass 1 | short draws (all) |\n|---|---|---|---|---|---|")
    for lab_, x in [(f"{f}|{y}", x) for (f, y), x in R.items()] + [(f"side {c}|{y}", x) for (c, y), x in S.items()]:
        st = x["read"]["null_stats"]
        if st.get("skipped"):
            W.append(f"| {lab_.replace('|', ' ')} · `{x['top']}` | null skipped: affected setups per year {st['n_aff']} < {MIN_EFF} | | | | |")
            continue
        W.append(f"| {lab_.replace('|', ' ')} · `{x['top']}` | {st['n_need']} | {st['eff2_min']} / {st['eff2_p50']:.0f} / {st['eff2_max']} | {st['mismatch']} | {st['short1']} | {st['short']} |")
    W.append("\n## Engine counters per cell and year (critic FIX 1 / 3; the engine windows incl. warm-up days, rows exist on the featured setups only)\n")
    W.append("stop-be: `xbe_[lots armed, lots at or beyond the entry at the first print (dropped under xbm 1; exit at that print under xbm 0), setups without a row]`; add-on: "
             "`x2_[no_row, before_lot1, after_lot1_exit, no_print, external_taken, line_no_addon]`, no_print share = no_print ÷ (rows that reached the engine's decision), "
             f"flag > {100 * NO_PRINT_SHARE:.0f} %.\n")
    W.append("| cell · variant | year | counters | no_print share |\n|---|---|---|---|")
    for v in sorted(V):
        d = V[v]
        if d["fam"] in ("stopbe", "stopbe-all"):
            for y in YY:
                W.append(f"| {d['cell']} · `{v}` {d['name']} | {y} | {fmt_cnt(meta_sum(eng, v, 'xbe_[lots_armed,lots_beyond_entry,setups_no_row]', (y,)))} | |")
        elif d["fam"] in ("addon", "addon-profit"):
            for y in YY:
                c = meta_sum(eng, v, "x2_[no_row,before_lot1,after_lot1_exit,no_print,external_taken,line_no_addon]", (y,))
                dec = sum(c[1:]) if c else 0
                sh = c[3] / dec if c and dec else float("nan")
                W.append(f"| {d['cell']} · `{v}` {d['name']} | {y} | {fmt_cnt(c)} | {100 * sh:.0f} %{' **> 30 %**' if sh > NO_PRINT_SHARE else ''} |")
    W.append("\n## Acting rows vs affected setups (all open rows; unexplained > 10 % of acting → the family's read stops)\n")
    W.append("| family · test year | acting rows on base trades | affected base trades | both | new setups (no base trade) | explained by the engine rules | "
             "unexplained · share |\n|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        g = x["read"]["gap"]
        W.append(f"| {f} · {y} | {g['acting']} | {g['affected']} | {g['both']} | {g['new']} | "
                 f"{'; '.join(f'{a} {b}' for a, b in g['explained'].items()) or '—'} | {g['unexplained']} · {100 * g['share']:.0f} % |")
    W.append("\n## Verdicts\n")
    W.append("Wording (amendment 9 item 4, unchanged): until the power line (R2) a stop-be «не работает» reads «не работает по деньгам; стопы — не проверено» (the R1 line is "
             "below, not a verdict); the add-on reads as measured. Raw В-267 verdict in brackets.\n")
    W.append("| family | verdict | pick → test | effective n | affected n | affected Δ $ [CI 95 %] · Δ > 0 | null p50 / p95 | stops removed / added n · $ | small removed / added n · $ | "
             "wins removed / added n · $ | months Δ ≥ 0 (of ≥ 3-setup months) | − best month / − best coin | guards перехай · stops row |\n|" + "---|" * 13)
    VER = {}

    def vrow(label, v, x, y):
        r = x["read"]
        s = r["split"]
        return (f"| {label} | {v if y == '2025' else ''} | `{x['top']}` {V[x['top']]['name']}" + (f": {x['rank']} → {y}" if "rank" in x else f" · {y}") +
                f" | {r['eff']} | {r['n']} | {B.f0(r['delta'])} [{B.f0(r['ci'][0])}; {B.f0(r['ci'][1])}] · {'yes' if r['delta'] > 0 else 'NO'} | {B.f0(r['p50'])} / {B.f0(r['p95'])} | "
                f"{B.nc(s['removed']['stop'])} / {B.nc(s['added']['stop'])} | {B.nc(s['removed']['small'])} / {B.nc(s['added']['small'])} | "
                f"{B.nc(s['removed']['win'])} / {B.nc(s['added']['win'])} | "
                f"{sum(1 for m_ in r['months'].values() if m_[0] >= 3 and m_[1] >= 0)} of {r['n_months']} | {B.f0(r['drop_month'])} / {B.f0(r['drop_coin'])} | "
                f"{r['act_line']['gap']:.0f} vs {r['base_line']['gap']:.0f} · {r['act_line']['ss']} vs {r['base_line']['ss']} |")
    if "stopbe" not in fams:
        VER["stopbe"] = "мало сделок (ворота: нет ячейки с ≥ 20 эффективных сетапов в обоих годах; на сработке позиция уже за ценой входа — перенос стопа в безубыток почти не применим)"
        W.append(f"| stopbe | {VER['stopbe']} | — | | | | | | | | | | |")
    for f in fams:
        r25, r26 = R[(f, "2025")]["read"], R[(f, "2026")]["read"]
        v = A.verdict(r25, r26)
        if any(R[(f, y)]["read"]["gap"]["stop"] for y in YY):
            v = "остановлено: acting ≠ affected > 10 %"
        raw = v
        if f == "stopbe" and raw == "не работает":
            v = f"не работает по деньгам; стопы — не проверено [{raw}]"
        if f == "addon":  # amendment 11c (Fable T3): a pass of the add-on null is a PRICE rule, not the fire condition
            ds = sorted({60 if R[(f, y)]["top"] and V[R[(f, y)]["top"]]["cell"] < 347 else 180 for y in YY})
            v = f"{v} · «в прибыли на + {' / + '.join(str(d_) for d_ in ds)} с» (правило цены; условие «без сработки» отдельно не доказано — сторона 361 / 362)"
        VER[f] = v
        for y in YY:
            W.append(vrow(f, v, R[(f, y)], y))
    W.append("\nSide read (critic FIX 2; **side, best of 2, not a pick**: the add-on in profit only, its own same-count null; neither the verdict above nor the pick count changes):\n")
    W.append("| side cell | raw verdict | variant · year | effective n | affected n | affected Δ $ [CI 95 %] · Δ > 0 | null p50 / p95 | stops removed / added n · $ | small removed / added n · $ | "
             "wins removed / added n · $ | months Δ ≥ 0 | − best month / − best coin | guards |\n|" + "---|" * 13)
    SVER = {}
    for c in SIDE_CELLS:
        SVER[c] = A.verdict(S[(c, "2025")]["read"], S[(c, "2026")]["read"])
        for y in YY:
            W.append(vrow(f"{c}", SVER[c], S[(c, y)], y))
    W.append("\n## Stops (critic R1), window format (Fable 968-B), the row fate and the side cells of the picked cells\n")
    W.append("| family · test year | stops removed − added n | null p50 / p95 | stops-cut % ÷ trades-cut % | base stops | affected n · Δ $ exact | affected n · Δ $ warm | "
             "the cell's engine counters | stop-be: the all-fires cell (`xbm` 0) affected n · Δ $ · net stops · counters · the adverse twin n · Δ $ · net stops; add-on: the "
             "in-profit-only cell n · Δ $ · net stops |\n|---|---|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r = x["read"]
        r1, xw, sd = r["r1"], r["xw"], r["side"]
        W.append(f"| {f} · {y} | {r1['net']} | {r1['p50']:.0f} / {r1['p95']:.0f} | {B.f2(r1['ratio'])} | {r1['base_stops']} | "
                 + " | ".join(f"{xw[g][0]} · {B.f0(xw[g][1])}" if g in xw else "0" for g in ("exact", "warm")) + f" | {r['counters']} | "
                 + " · ".join(f"`{s_['var']}` {s_['n']} · {B.f0(s_['delta'])} · {s_['net_stops']}" + (f" · {s_['counters']}" if s_.get("counters") else "") for s_ in sd) + " |")
    W.append("\n## Add-on lots of the picked cells (R:R first): opened · stopped · stop loss $ p50 / p90 (the add-on stop = `s` 2,5 % of its own entry price, 250 bps; `s2` off)\n")
    W.append("| test year | cell | add-on lots | stopped | stop loss $ p50 / p90 |\n|---|---|---|---|---|")
    for y in YY:
        x = R[("addon", y)]
        n3, ns, (q50, q90) = addon_stats(eng, x["top"], y, base)
        W.append(f"| {y} | `{x['top']}` | {n3} | {ns} | {B.f0(q50)} / {B.f0(q90)} |")
    W.append("\n## Months (affected n · Δ $ of the picked cells)\n")
    mos = sorted({m_ for x in R.values() for m_ in x["read"]["months"]})
    W.append("| family · test year | " + " | ".join(mos) + " |\n|---|" + "---|" * len(mos))
    for (f, y), x in R.items():
        mm = x["read"]["months"]
        W.append(f"| {f} · {y} | " + " | ".join(f"{mm[m_][0]} · {B.f0(mm[m_][1])}" if m_ in mm else "" for m_ in mos) + " |")
    W.append("\n## Side lines (no decision): full line Sharpe · Σ $ · перехай; money at equal risk (Σ $ scaled; % with 100 % reinvest, base %)\n")
    W.append("| family · test year | Sharpe action / base | Σ $ action / base | перехай action / base | equal risk dd: × · $ · % | equal risk SD: × · $ · % | base % |\n|---|---|---|---|---|---|---|")
    for (f, y), x in R.items():
        r = x["read"]
        al, bl, e = r["act_line"], r["base_line"], r["eqr"]
        W.append(f"| {f} · {y} | {B.f2(al['sh'])} / {B.f2(bl['sh'])} | {B.f0(al['tot'])} / {B.f0(bl['tot'])} | {al['gap']:.0f} / {bl['gap']:.0f} | "
                 f"{B.f2(e['dd']['f'])} · {B.f0(e['dd']['usd'])} · {B.f0(e['dd']['pct'])} % | {B.f2(e['sd']['f'])} · {B.f0(e['sd']['usd'])} · {B.f0(e['sd']['pct'])} % | "
                 f"{B.f0(e['base_pct'])} % |")
    open(f"{outr}/q3c.md", "w").write("\n".join(W) + "\n")
    keep = lambda x: dict(top=x["top"], rank=x.get("rank"), n=x["read"]["n"], eff=x["read"]["eff"], delta=x["read"]["delta"], ci=x["read"]["ci"], p50=x["read"]["p50"],  # noqa: E731
                          p95=x["read"]["p95"], split=x["read"]["split"], months=x["read"]["months"], pass_=A.year_pass(x["read"]), gap=x["read"]["gap"], r1=x["read"]["r1"])
    json.dump(dict(verdicts=VER, side_verdicts={str(c): v for c, v in SVER.items()}, reads={f"{f}|{y}": keep(x) for (f, y), x in R.items()},
                   side_reads={f"{c}|{y}": keep(x) for (c, y), x in S.items()}),
              open(f"{outr}/q3c.json", "w"), indent=1, ensure_ascii=False, default=float)
    print("\n".join(W[:4]))
    for f in FAM:
        print(f, VER[f])
    for c in SIDE_CELLS:
        print("side", c, SVER[c])


def read_one(f, v, yb, label, eng, outr, base, act, rows, V, pk, sel, span, rng, ident):
    """one year_read of the cell `v` (a variant of the batch) in year yb with its own null (job `label`); fills the identity list."""
    m = pk["meta"][label]
    nr = f"{outr}/n{yb[2:]}"
    if m.get("skipped"):  # amendment 11c (Fable T3): the picked cell has < 20 affected setups in some year — no null; `affected.verdict` reads «мало сделок» before the null
        nd, nds, short_draws, nst = [], [], 0, dict(skipped=True, n_aff=m["n_aff"], n_need=0, eff2_min=0, eff2_p50=0.0, eff2_max=0, mismatch=0, short1=0, short=0)
    else:
        assert dict(B.load(nr, "c5n", (yb,))) == {k: r for k, r in base.items() if r["y"] == yb}, "null batch c5n differs from the base"
        nd, nds, short_draws, nst = null_read(f, base, nr, m["cells"][0], sel[label], sum(m["per_month"].values()), yb)
    rr = A.year_read(base, act, yb, *span[yb], nd, rng, short=short_draws)
    cell = V[v]["cell"]
    rm = {k: t for k, t in rows[cell].items()}
    ef = eff_set(eng, v, f, (yb,), base)
    rr["eff"] = len(acting_eff(base, rm, yb, ef))
    rr["null_stats"] = nst
    pl = per_lot(eng, v, (yb,), base)
    rr["gap"] = count_gap(f, base, act, rm, B.acting("exit", base, rm, yb), yb, pl, ef)
    sp_ = rr["split"]
    ns = B.net_stops(sp_)
    nb_st = sum(1 for r_ in base.values() if r_["y"] == yb and r_["cl"] == "stop")
    nb_tr = sum(1 for r_ in base.values() if r_["y"] == yb)
    ntr = sum(x[0] for x in sp_["removed"].values()) - sum(x[0] for x in sp_["added"].values())
    rr["r1"] = dict(net=ns, p50=float(np.percentile(nds, 50)) if nds else float("nan"), p95=float(np.percentile(nds, 95)) if nds else float("nan"),
                    ratio=(ns / max(nb_st, 1)) / (ntr / nb_tr) if ntr and nb_tr else float("nan"), base_stops=nb_st)
    ks = A.affected(base, act, yb)
    rr["xw"] = A.by_group(base, act, ks, lambda k, b_, a_: "exact" if B.EXACT.get(k) else "warm")
    a, fl = A.check_identity(base, act, yb)
    ident.append((v, yb, a, fl))
    rr["counters"] = fmt_cnt(meta_sum(eng, v, "xbe_[lots_armed,lots_beyond_entry,setups_no_row]" if f == "stopbe" else "x2_[no_row,before_lot1,after_lot1_exit,no_print,external_taken,line_no_addon]", (yb,)))
    side = []
    if f == "stopbe":  # the all-fires cell (xbm 0) and the adverse twin, same test year
        for sv, mk in ((f"vxba{cell}", "xbe_[lots_armed,lots_beyond_entry,setups_no_row]"), (f"vxbe{cell + TWIN}", "xbe_[lots_armed,lots_beyond_entry,setups_no_row]")):
            x = B.load(eng, sv, (yb,))
            ks2 = A.affected(base, x, yb)
            side.append(dict(var=sv, n=len(ks2), delta=A.delta(base, x, ks2), net_stops=B.net_stops(A.split(base, x, ks2)), counters=fmt_cnt(meta_sum(eng, sv, mk, (yb,)))))
    elif label.startswith("addon"):  # the in-profit-only cell of the same delay
        sv = f"vx2{361 + (0 if cell < 347 else 1)}"
        x = B.load(eng, sv, (yb,))
        ks2 = A.affected(base, x, yb)
        side.append(dict(var=sv, n=len(ks2), delta=A.delta(base, x, ks2), net_stops=B.net_stops(A.split(base, x, ks2))))
    rr["side"] = side
    return rr


if __name__ == "__main__":
    {"gate": gate, "rows1": rows1, "rows2": rows2, "read": read}[sys.argv[1]](*sys.argv[2:4])
