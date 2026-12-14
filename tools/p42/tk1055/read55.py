#!/usr/bin/env python3
"""TK-1055 reader of the engine cells (protocol v2, PS-1390): A-pre reading of the 12 cells + the models R1 / R2 beside the base, per cell the ladder M label (PS-1389 section 10), profile bars P1-P8, the monthly table,
the leave-top-N-out curve (own top 5 / 10 / 20, the FIXED keys F6 / F0 from step 0, bootstrap interval), column C (take cells: affected Δ vs the h0 twin without F6 against the same-trim null p75, both years),
column H (hole fixes vs p10k6), column D (dial), far-kind lines, overlap seconds / gross. Reuses read53 / lib53 / lib55 / read45 (no copy of their logic). Everything «seen only», pp of the deposit a month, $ = pp x 5 on $500.

  srv: PYTHONPATH=/data/tk1055/code:/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:<ev_tape dir> /data/tk592/venv/bin/python read55.py <run root (<window>/<cell>)> <out dir (xe55.csv, step0/fixed_keys55.json)> <report dir>
"""
import csv
import json
import os
import sys

import numpy as np

import lib as L
import lib53 as Z
import lib55 as Q
import read45 as RD
import read53 as R

RD.N_ALL = 151
BASE = Q.BASE
SEED = 1055
NS = (0, 5, 10, 20)
CAP = Z.CAP
INFO = {"p10k6": dict(fp=10, k=6, xid=41, twin="p10h0"), "p10h0": dict(fp=10, k=None), "p05k6": dict(fp=5, k=6, xid=41, twin="p05h0"), "p05h0": dict(fp=5, k=None),
        "p20k6": dict(fp=20, k=6, xid=41, twin="p20h0"), "p20h0": dict(fp=20, k=None), "p10k6s3": dict(fp=10, k=6, xid=41, twin=None, hole=3), "p10k6s4": dict(fp=10, k=6, xid=41, twin=None, hole=4),
        "p10k4": dict(fp=10, k=4, xid=43, twin="p10h0"), "p10k8": dict(fp=10, k=8, xid=44, twin="p10h0"), "p10k10": dict(fp=10, k=10, xid=45, twin="p10h0"), "p10n30": dict(fp=10, k=None, xid=None, twin="p10h0", maker=True),
        "R1": dict(fp=10, k=6, xid=41, twin=None, model=True, hole="R1"), "R2": dict(fp=10, k=6, xid=41, twin=None, model=True, hole="R2")}
ORDER = ["p10k6", "p10h0", "p05k6", "p05h0", "p20k6", "p20h0", "p10k6s3", "p10k6s4", "R1", "R2", "p10k4", "p10k8", "p10k10", "p10n30"]
TRIALS = ["p05k6", "p20k6", "p05h0", "p20h0", "p10k6s3", "p10k6s4", "R1", "R2", "p10k4", "p10k8", "p10k10", "p10n30"]
ENGINE = [n for n in ORDER if not INFO[n].get("model")]
f2 = lambda x, w=2: f"{x:+.{w}f}"      # noqa: E731


def kind55(c, b, nm, xe):
    """far kind of a merged row (read53.far_kind extended to the take ids 43-45 and the maker cell)."""
    if c["kind"] == "stop":
        return "base stop (no far effect)" if (b is not None and b["kind"] == "stop" and c["ext"] <= b["ext"] + 1000) else "far stop"
    if c["ext"] - c["ent"] >= CAP - 90_000:
        return "far cap"
    if b is not None and c["ext"] <= b["ext"] + 1000:
        return "no far effect"
    inf = INFO[nm]
    t42 = xe.get((42, c["sym"], c["sig"]))
    if inf["k"] is None and not inf.get("maker"):
        return "far pre-empted"
    if inf.get("maker"):
        return "far take" if (t42 is None or c["ext"] < t42 - 1000) else "far pre-empted"
    t = xe.get((inf["xid"], c["sym"], c["sig"]))
    return "far pre-empted" if (t is not None and t42 is not None and t == t42) else "far take"


def main(root, outd, rep):
    os.makedirs(rep, exist_ok=True)
    xe = {}
    for r in csv.DictReader(open(f"{outd}/xe55.csv")):
        xe[(int(r["cell"]), r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    fk = json.load(open(f"{outd}/step0/fixed_keys55.json"))
    F6, F0 = {tuple(k) for k in fk["fixed_p10k6"]}, {tuple(k) for k in fk["fixed_p10h0"]}
    # isolation: the max entry day of every file opened (one pass per cell)
    scan = []
    for c in [BASE] + ENGINE:
        rr = Q.raw_rows(root, c)
        scan.append((c, len(rr), max(r["day"] for r in rr)))
        if any(r["day"] >= Q.RESERVED for r in rr):
            raise SystemExit(f"STOP: {c} has rows at or after {Q.RESERVED}")
    base_all = Z.all_rows(root, BASE)
    base = Z.reading_a(base_all)
    months = sorted({r["mo"] for r in base})
    assert len(months) == 16 and all(r["day"] <= "2026-11-13" for r in base)
    mo_of = {L.skey(r): r["mo"] for r in base}
    bmap = {L.skey(r): r for r in base}
    bmon = R.monthly(base, months)
    bb = R.block(base, bmon, months, bmon, {m: 0.0 for m in months})
    bb["beat"], bb["q_pos"] = None, None
    base_takes = {L.skey(r): r["takes"] for r in Q.raw_rows(root, BASE)}
    day_of = {k: R.day_idx(bmap[k]["ent"]) for k in bmap}
    A, ALL, OV, LOST = {}, {}, {}, {}
    for nm in ENGINE:
        al = Z.all_rows(root, nm)
        a, lost, ov = Z.reading_apre(al, base_all)
        A[nm], ALL[nm], OV[nm], LOST[nm] = a, al, ov, len(lost)
    A["R1"] = Q.r1_rows(A["p10k6"], base, base_takes)
    ev = []
    A["R2"], n_pause, paused = Q.r2_rows(A["p10k6"], base, events=ev)
    X = {}
    for nm in ORDER:
        rr = A[nm]
        res = RD.cell_read(nm, rr, base, "long", {}, None, None)
        mon = R.monthly(rr, months)
        dm = R.paired_month(rr, base, months)
        b = R.block(rr, bmon, months, mon, dm)
        cnt, fails = R.bars(b)
        kn = {}
        for r in rr:
            kk = kind55(r, bmap.get(L.skey(r)), "p10k6" if INFO[nm].get("model") else nm, xe)
            o = kn.setdefault(kk, {"n": 0, "d": 0.0, "n25": 0, "n26": 0})
            bb_ = bmap.get(L.skey(r))
            o["n"] += 1
            o["d"] += (r["pnl"] - (bb_["pnl"] if bb_ else 0.0)) / 5.0
            o["n25" if r["period"] == "2025" else "n26"] += 1
        X[nm] = dict(res=res, mon=mon, dm=dm, b=b, bars=(cnt, fails), kinds=kn, d=Q.pair_d(rr, base))
    hp = RD.holm([X[n]["res"]["pooled"]["p_boot"] for n in TRIALS])
    for n, h in zip(TRIALS, hp):
        X[n]["holm"] = h
    # affected nulls of the take cells (vs the h0 twin): same rng order as read53.aff_null, N largest of each draw removed
    AF = {}
    for nm in ORDER:
        tw = INFO[nm].get("twin")
        if tw and not INFO[nm].get("model"):
            d, aff = Q.aff_d(ALL[nm], ALL[tw], base)
            AF[nm] = dict(d=d, aff=aff, cnt={y: sum(1 for k in aff if Q.year_of(mo_of[k]) == y) for y in ("2025", "2026")},
                          t=Q.trim_rows(d, aff, mo_of, NS, drop=F6), t0=Q.trim_rows(d, aff, mo_of, NS, drop=F0), nl=Q.null_trim(d, aff, base, 400, SEED, NS))
            ya, o53, c53 = R.aff_null(ALL[nm], ALL[tw], base, 400, SEED)
            AF[nm]["g1e"] = max(float(np.max(np.abs(np.array(o53[y]) - np.array(AF[nm]["nl"][0][y])))) for y in ("2025", "2026"))
    pc = lambda a, q: float(np.percentile(a, q))      # noqa: E731

    # ---------------------------------------------------------------- ladder M label (PS-1389 section 10, read53.label logic)
    def take_n(nm):
        k = X[nm]["kinds"]
        return {y: sum(v[f"n{y[2:]}"] for kk, v in k.items() if kk == "far take") for y in ("2025", "2026")}

    def label(nm):
        r = X[nm]["res"]
        P, pl = r["paired"], r["pooled"]
        inf = INFO[nm]
        if inf["fp"] != 10 and not inf.get("model"):
            return "no independent label (p10's scaled; DD / перехай / worst month / gross read only)", ""
        tn = take_n(nm) if (inf["k"] is not None or inf.get("maker")) else None
        why = ""
        if tn is not None:
            rate = {y: tn[y] * 12.0 / R.MON[y] for y in ("2025", "2026")}
            ratep = (tn["2025"] + tn["2026"]) * 12.0 / R.MON["pooled"]
            why = f"take-fired far parts {tn['2025']} · {tn['2026']} (rate a year pooled {ratep:.1f} · 2025 {rate['2025']:.1f} · 2026 {rate['2026']:.1f}); affected setups {pl['aff']}"
            if ratep < 20 or any(rate[y] < 20 for y in rate):
                return "мало сделок", why
        pos = all(P[p]["d"] > 0 for p in L.PER)
        tw = INFO[nm].get("twin") or ("p10k6" if inf.get("hole") else None)
        beaten = bool(tw) and all(P[p]["d"] > X[tw]["res"]["paired"][p]["d"] for p in L.PER)
        nl = None
        if nm in AF:
            nl = {y: (pc(AF[nm]["nl"][0][y], 50), pc(AF[nm]["nl"][0][y], 95)) for y in ("2025", "2026")}
        dv = {y: P[y]["d"] for y in ("2025", "2026")}
        if inf["k"] is None and not inf.get("maker") and nm.endswith("h0"):
            if pos:
                return "плюс, не отличим от волатильности", why + "; the twin by price alone is not run (PS-1389)"
        elif nl is None:
            if pos and beaten:
                return "lead — null not evaluated", why
            if pos:
                return "плюс, не отличим от волатильности", why + "; comparator not beaten"
        else:
            hi_one = (dv["2025"] > nl["2025"][1] and dv["2026"] > nl["2026"][0]) or (dv["2026"] > nl["2026"][1] and dv["2025"] > nl["2025"][0])
            if pos and hi_one and beaten:
                return "candidate", why
            if pos and not beaten:
                return "плюс, не отличим от волатильности", why + "; comparator not beaten"
        if all(P[p]["d"] < 0 for p in L.PER) and pl["hi"] < 0:
            return "no money at this definition", why
        if nl is not None and all(dv[y] <= nl[y][0] for y in dv):
            return "no money at this definition", why + "; Δ <= null p50 in both years"
        if (P["2025"]["d"] > 0) != (P["2026"]["d"] > 0):
            return "unclear (year split)", why
        return f"unclear (sees >= {(pl['hi'] - pl['lo']) / 2 * 2.8 / 1.645:.2f} pp a month)", why

    for nm in ORDER:
        X[nm]["label"] = label(nm)
    out = {}

    # ---------------------------------------------------------------- 1. grid
    G_ = [f"# TK-1055 grid, A-pre reading (one place, whole deposit, no leverage; the base's 615 keys) — seen only, 16 months 2025-08..2026-11-13, % of the deposit, $ on $500 = pp x 5, VIP 3, 4 ms; Δ = cell − base `{BASE}` (paired, 90 % 7-day-block interval)\n",
          f"Base: перехай {bb['gap']} days · DD {bb['dd']:.1f} % · WR {bb['wr']:.0f} % · Sharpe {bb['sh']:.2f} · worst month {bb['worst']:+.1f} · months >= 0 {bb['nonneg']} · {bb['tot']:+.2f} pp a month · n {bb['n']} · stops {bb['stops']} · {bb['stops_d']:+.0f} $ · small minuses {bb['minus']} · {bb['minus_d']:+.0f} $ · avg win {bb['aw']:+.1f} $ ({bb['nw']}) / avg loss {bb['al']:+.1f} $ ({bb['nl']}).\n",
          f"Trials: 12 (numbers 87–98: {', '.join(TRIALS)}); DSR N = 151, Holm over the 12 (info only, never a reason to drop). Engine cells = 10 + 2 gate replications; R1 / R2 = reading MODELS on the stored p10k6 rows.\n",
          "| cell | label (M · profile) | Δ 2025 / 2026 | Δ pooled [90 %] | pp a month | перехай | DD % | WR % | Sharpe | worst month | months ≥ 0 · beat | n | stops n · $ | small minuses n · $ | avg win $ (n) / avg loss $ (n) | max stops in a row | far take n | gross × | profile fails | Holm | DSR |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for nm in ORDER:
        x = X[nm]
        b, P, pl = x["b"], x["res"]["paired"], x["res"]["pooled"]
        ds = x["res"]["extra"]["dsr"]
        gross = f"{1 + INFO[nm]['fp'] / 100:.2f}" + (" (≤ 30 s at 259 of 608 entries)" if INFO[nm]["fp"] == 20 else "")
        G_.append(f"| {nm} | {x['label'][0]} · profile {x['bars'][0]} / 8 | {f2(P['2025']['d'])} / {f2(P['2026']['d'])} | {f2(pl['d'])} [{f2(pl['lo'])}; {f2(pl['hi'])}] | {b['tot']:+.2f} | {b['gap']} | {b['dd']:.1f} | {b['wr']:.0f} | {b['sh']:.2f} | "
                  f"{b['worst']:+.1f} | {b['nonneg']} · {b['beat']} | {b['n']} | {b['stops']} · {b['stops_d']:+.0f} | {b['minus']} · {b['minus_d']:+.0f} | {b['aw']:+.1f} ({b['nw']}) / {b['al']:+.1f} ({b['nl']}) | {x['res']['extra']['mstop_all']} | "
                  f"{x['kinds'].get('far take', {}).get('n', 0)} | {gross} | {'; '.join(s.split(' ')[0] for s in x['bars'][1]) or '—'} | {x.get('holm', float('nan')):.2f} | {(format(ds['N51']['dsr'], '.2f') if ds else '—')} |")
    G_.append("\nWhy each label: " + "; ".join(f"{nm}: {X[nm]['label'][1]}" for nm in ORDER if X[nm]["label"][1]))
    open(f"{rep}/grid55.md", "w", encoding="utf-8").write("\n".join(G_) + "\n")

    # ---------------------------------------------------------------- 2. month by month, quarters
    M_ = ["# TK-1055 month by month (A-pre; entry month; Δ vs base in pp of the deposit, $ = pp x 5). A month or a quarter that carries the sum is visible in the last rows.\n",
          "| month | base % | " + " | ".join(f"Δ {nm}" for nm in ORDER) + " |", "|---|---|" + "---|" * len(ORDER)]
    for m in months:
        M_.append(f"| {m} | {bmon[m]['pnl']:+.1f} | " + " | ".join(f"{X[nm]['dm'][m]:+.2f}" for nm in ORDER) + " |")
    tot = {nm: sum(X[nm]["dm"].values()) for nm in ORDER}
    M_.append(f"| Σ 16 months (pp) | {sum(bmon[m]['pnl'] for m in months):+.1f} | " + " | ".join(f"{tot[nm]:+.2f}" for nm in ORDER) + " |")
    M_.append("| Σ without 2025-08 (15 months) | | " + " | ".join(f"{tot[nm] - X[nm]['dm']['2025-08']:+.2f}" for nm in ORDER) + " |")
    M_.append("| pp a month without 2025-08 | | " + " | ".join(f"{(tot[nm] - X[nm]['dm']['2025-08']) / 15:+.2f}" for nm in ORDER) + " |")
    M_.append("| largest single month · share of Σ | | " + " | ".join(f"{max(X[nm]['dm'].values()):+.2f} ({max(X[nm]['dm'], key=X[nm]['dm'].get)}) · {100 * max(X[nm]['dm'].values()) / tot[nm] if tot[nm] > 1e-9 else float('nan'):.0f} %" for nm in ORDER) + " |")
    M_.append("| months with Δ > 0 of 16 | | " + " | ".join(str(sum(1 for m in months if X[nm]['dm'][m] > 1e-9)) for nm in ORDER) + " |")
    M_.append("| months with Δ < 0 of 16 | | " + " | ".join(str(sum(1 for m in months if X[nm]['dm'][m] < -1e-9)) for nm in ORDER) + " |")
    M_.append("\n## By quarter: Δ vs base (pp summed over the quarter's entry months; Q3-25 and Q4-26 partial)\n")
    M_ += ["| quarter | " + " | ".join(ORDER) + " |", "|---|" + "---|" * len(ORDER)]
    for qi, (qn, _a, _z) in enumerate(R.QUARTERS):
        M_.append(f"| {qn} | " + " | ".join(f"{X[nm]['b']['qd'][qi]:+.2f}" for nm in ORDER) + " |")
    M_.append("\n## Robustness block (cell levels, not Δ; pp a month): without own best 1 / 2 / 3 months · without top 5 / 10 trades (by P&L) · without top 5 coins · top 5 coins\n")
    M_ += ["| measure | base | " + " | ".join(ORDER) + " |", "|---|---|" + "---|" * len(ORDER)]
    defs = [("own best 1 / 2 / 3 months out", lambda b: f"{b['own1']:+.2f} / {b['own2']:+.2f} / {b['own3']:+.2f}"), ("top 5 / 10 trades out", lambda b: f"{b['no5']:+.2f} / {b['no10']:+.2f}"),
            ("top 5 coins out", lambda b: f"{b['no5c']:+.2f}"), ("top 5 coins", lambda b: ", ".join(b["top5c"])), ("worst month · worst 3 months", lambda b: f"{b['worst']:+.1f} ({b['worst_m']}) · {b['w3']:+.1f} ({b['w3_m']})"),
            ("DD length · recovery days", lambda b: f"{b['dd_len']} · {b['rec']}"), ("monthly mean / std", lambda b: f"{b['mean']:+.2f} / {b['sd']:.2f}")]
    for n_, f in defs:
        M_.append(f"| {n_} | {f(bb)} | " + " | ".join(f(X[nm]["b"]) for nm in ORDER) + " |")
    open(f"{rep}/months55.md", "w", encoding="utf-8").write("\n".join(M_) + "\n")

    # ---------------------------------------------------------------- 3. leave-top-N-out (column C), fixed keys F6 / F0
    C_ = [f"# TK-1055 leave-top-N-out (paired Δ vs base, 615 keys, pp a month, pooled / 2025 / 2026) and column C — F6 = the stored p10k6 top-10 paired keys, F0 = the stored p10h0 top-10 (step 0, `fixed_keys55.json`); bootstrap = 7-day blocks, 4000 resamples, trim inside each resample, seed 7\n",
          "| cell | N = 0 [90 %] | own top 5 out | own top 10 out [90 %] | own top 20 out | share of own top 10 | episodes in own top 10 | without F6 [90 %] | without F0 | 2025 / 2026 without F6 |", "|---|---|---|---|---|---|---|---|---|---|"]
    CL = {}
    for nm in ORDER:
        d = X[nm]["d"]
        keys = list(d)
        t = Q.trim_rows(d, keys, mo_of, NS, drop=F6)
        t0 = Q.trim_rows(d, keys, mo_of, NS, drop=F0)
        bt = Q.boot_trim(d, day_of, R.NDAY, NS)
        bf = Q.boot_trim({k: v for k, v in d.items() if k not in F6}, day_of, R.NDAY, (0,))
        top = sorted(d, key=lambda k: -d[k])[:10]
        ne = len(Q.episodes([bmap[k] for k in top]))
        CL[nm] = dict(t=t, t0=t0, bt=bt, bf=bf, ne=ne)
        C_.append(f"| {nm} | {t[0]['pooled']:+.2f} [{bt[0][0]:+.2f}; {bt[0][2]:+.2f}] | {t[5]['pooled']:+.2f} | {t[10]['pooled']:+.2f} [{bt[10][0]:+.2f}; {bt[10][2]:+.2f}] | {t[20]['pooled']:+.2f} | {100 * t[10]['share']:.0f} % | {ne} | "
                  f"{t['fixed']['pooled']:+.2f} [{bf[0][0]:+.2f}; {bf[0][2]:+.2f}] | {t0['fixed']['pooled']:+.2f} | {t['fixed']['y2025']:+.2f} / {t['fixed']['y2026']:+.2f} |")
    C_.append("\n## Column C: take cells, affected Δ (cell − its h0 twin at the same share, the keys where they differ) without F6 against the same-trim null (400 draws, seed 1055, the 10 largest d of each draw removed inside the draw), per year\n")
    C_ += ["| cell (twin) | affected n 2025 · 2026 | affected Δ pooled / 2025 / 2026 | without F6: 2025 / 2026 | null trim 10, 2025 p50 / p75 / p95 | null trim 10, 2026 p50 / p75 / p95 | C label (F6 rule) | matched: own top 10 out 2025 / 2026 | own top-10 share (info) | «+0.5 pp» info column |", "|---|---|---|---|---|---|---|---|---|---|"]
    for nm in ORDER:
        if nm not in AF or INFO[nm]["k"] is None and not INFO[nm].get("maker"):
            continue
        a = AF[nm]
        q = {y: [pc(a["nl"][10][y], p) for p in (50, 75, 95)] for y in ("2025", "2026")}
        v = a["t"]
        spread = v["fixed"]["y2025"] > q["2025"][1] and v["fixed"]["y2026"] > q["2026"][1]
        lab = "spread" if spread else "tail"
        if INFO[nm]["fp"] != 10:
            lab += " (scaled from p10; no independent label)"
        CL[nm]["C"] = lab
        under = "under the bar (sees ≥ 2.4 pp at fp 10)" + (" · ≥ +0.5" if v["fixed"]["pooled"] >= 0.5 else " · < +0.5")
        C_.append(f"| {nm} ({INFO[nm]['twin']}) | {a['cnt']['2025']} · {a['cnt']['2026']} | {v[0]['pooled']:+.2f} / {v[0]['y2025']:+.2f} / {v[0]['y2026']:+.2f} | {v['fixed']['y2025']:+.2f} / {v['fixed']['y2026']:+.2f} | "
                  + " / ".join(f"{x:+.2f}" for x in q["2025"]) + " | " + " / ".join(f"{x:+.2f}" for x in q["2026"]) + f" | **{lab}** | {v[10]['y2025']:+.2f} / {v[10]['y2026']:+.2f} | {100 * CL[nm]['t'][10]['share']:.0f} % | {under} |")
    C_.append("\nG1-e per take cell (the N = 0 null of `lib55.null_trim` equals `read53.aff_null` draw by draw): " + "; ".join(f"{nm} max |diff| {AF[nm]['g1e']:.1e}" for nm in AF))
    C_.append("\nB cells, R1, R2, p05 / p20 cells: the trims above are printed, no C label (protocol).")
    open(f"{rep}/leaveout55.md", "w", encoding="utf-8").write("\n".join(C_) + "\n")

    # ---------------------------------------------------------------- 4. column H (hole fixes vs p10k6) and D (dial)
    H_ = ["# TK-1055 column H (opening hole; vs p10k6 at the same share; designed on the months it fixes — found after the look, in-sample) and column D (dial)\n",
          "| cell | P2 перехай ≤ 61 | P4 worst ≥ −4.2 | Δ vs base pooled | Δ 2026 vs p10k6 | Δ vs p10k6 outside 2025-08 (pp a month, 15 months) | Δ vs p10k6 in 2025-08 | actions outside 2025-08 | actions in 2025-08 | label |", "|---|---|---|---|---|---|---|---|---|---|"]
    p6 = X["p10k6"]
    cm6 = {L.skey(r): r for r in A["p10k6"]}
    HL = {}
    for nm in ("p10k6s3", "p10k6s4", "R1", "R2"):
        x = X[nm]
        fails = " ".join(x["bars"][1])
        p2, p4 = "P2" not in fails, "P4" not in fails
        dvb = x["res"]["pooled"]["d"]
        d26 = x["res"]["paired"]["2026"]["d"] - p6["res"]["paired"]["2026"]["d"]
        out_ = sum(x["dm"][m] - p6["dm"][m] for m in months if m != "2025-08") / 15.0
        in_ = x["dm"]["2025-08"] - p6["dm"]["2025-08"]
        cmx = {L.skey(r): r for r in A[nm]}
        diff = [k for k in cm6 if k in cmx and (abs(cmx[k]["pnl"] - cm6[k]["pnl"]) > 1e-9 or cmx[k]["ext"] != cm6[k]["ext"])]
        a_out, a_in = sum(1 for k in diff if mo_of[k] != "2025-08"), sum(1 for k in diff if mo_of[k] == "2025-08")
        if nm == "R2":
            a_out, a_in = sum(1 for m in ev if m != "2025-08"), sum(1 for m in ev if m == "2025-08")
        extra = ""
        if nm in ("p10k6s3", "p10k6s4"):
            xs = [k for k in diff if k in cmx and Q.is_far_stop(cmx[k], bmap[k]) and not Q.is_far_stop(cm6[k], bmap[k])]
            extra = f" (extra far stops {len(xs)}: outside 2025-08 {sum(1 for k in xs if mo_of[k] != '2025-08')}, in 2025-08 {sum(1 for k in xs if mo_of[k] == '2025-08')})"
        if nm == "R2":
            extra = f" (pause events {n_pause}; paused keys {len(paused)}; events by month {sorted(set(ev))})"
        if p2 and p4 and dvb > 0 and d26 >= -0.3 and out_ >= -0.1:
            lab = "hole closed" if a_out > 0 else f"one-event fix (n = {a_out})"
        elif p2 and p4 and (dvb <= 0 or d26 < -0.3):
            lab = "hole closed, money paid"
        else:
            lab = "hole open" + (" (P2, P4 held; Δ outside 2025-08 < −0.1)" if p2 and p4 else "")
        HL[nm] = lab
        H_.append(f"| {nm} | {'held' if p2 else 'failed'} ({x['b']['gap']}) | {'held' if p4 else 'failed'} ({x['b']['worst']:+.1f}) | {dvb:+.2f} | {d26:+.2f} | {out_:+.2f} | {in_:+.2f} | {a_out}{extra} | {a_in} | **{lab}** |")
    H_.append("\nReference p10k6: P2 " + ("held" if "P2" not in " ".join(p6["bars"][1]) else "failed") + f" (перехай {p6['b']['gap']}), P4 " + ("held" if "P4" not in " ".join(p6["bars"][1]) else "failed") + f" (worst month {p6['b']['worst']:+.1f}); 2025-08 Δ vs base {p6['dm']['2025-08']:+.2f} pp.")
    H_.append("\n## Column D: dial (per share, k 6 cells; the P count and the highest share with P1–P4 held — a count, not a pick)\n")
    H_ += ["| share | cell | P held / 8 | P1–P4 held | gross × | overlap n (exit after the next entry) · seconds p50 / p90 / max | DD % | перехай | worst month | pp a month |", "|---|---|---|---|---|---|---|---|---|---|"]
    top_held = None
    for nm, fp in (("p05k6", 5), ("p10k6", 10), ("p20k6", 20)):
        x = X[nm]
        f14 = all(not s.startswith(f"P{i}") for s in x["bars"][1] for i in (1, 2, 3, 4))
        top_held = fp if f14 else top_held
        ov = OV[nm]
        H_.append(f"| fp {fp} | {nm} | {x['bars'][0]} | {'yes' if f14 else 'no'} | {1 + fp / 100:.2f} | {len(ov)} · " + (" / ".join(f"{v / 1000:.2f}" for v in (pc(ov, 50), pc(ov, 90), max(ov))) if ov else "—") + f" | {x['b']['dd']:.1f} | {x['b']['gap']} | {x['b']['worst']:+.1f} | {x['b']['tot']:+.2f} |")
    H_.append(f"\nHighest share with P1–P4 held: fp {top_held}. Lost keys (engine refused) p05k6 / p10k6 / p20k6: {LOST['p05k6']} / {LOST['p10k6']} / {LOST['p20k6']}.")
    open(f"{rep}/hole_dial55.md", "w", encoding="utf-8").write("\n".join(H_) + "\n")

    # ---------------------------------------------------------------- 5. far kinds
    K_ = ["# TK-1055 vessel lines by far kind (A-pre; n · Σ paired net cell − base in $ on $500; model split by exit time and kind against the base row of the same key)\n"]
    order = ["far take", "far pre-empted", "far stop", "far cap", "no far effect", "base stop (no far effect)"]
    K_ += ["| cell | " + " | ".join(order) + " | lost keys |", "|---|" + "---|" * (len(order) + 1)]
    for nm in ORDER:
        k = X[nm]["kinds"]
        K_.append(f"| {nm} | " + " | ".join(f"{k.get(o, {}).get('n', 0)} · {k.get(o, {}).get('d', 0.0):+.0f}" for o in order) + f" | {LOST.get(nm, '—')} |")
    open(f"{rep}/kinds55.md", "w", encoding="utf-8").write("\n".join(K_) + "\n")
    # ---------------------------------------------------------------- 5b. amendment 1 (PS-1391): the vessel (far-part wins against far stops) month by month, spread block, largest beside steadiest
    VM = {}
    for nm in ORDER:
        rows_ = {L.skey(r): r for r in A[nm]}
        kn_ = "p10k6" if INFO[nm].get("model") else nm
        mm = {m: dict(W=[0, 0.0], S=[0, 0.0], O=[0, 0.0], pnl=0.0, n=0, nw=0, sw=0.0, nl=0, sl=0.0, act=0) for m in months}
        for k, b in bmap.items():
            r = rows_.get(k)
            m = b["mo"]
            if r is None:
                p_, kk = -b["pnl"] / 25.0, "lost"
            else:
                p_, kk = (r["pnl"] - b["pnl"]) / 25.0, kind55(r, b, kn_, xe)
            g = "S" if kk == "far stop" else ("W" if p_ > 1e-9 else "O")
            mm[m][g][0] += 1 if abs(p_) > 1e-9 else 0
            mm[m][g][1] += p_
            mm[m]["act"] += 1 if abs(p_) > 1e-9 else 0
            if r is not None:
                mm[m]["pnl"] += r["pnl"] / 25.0
                mm[m]["n"] += 1
                if r["pnl"] > 0:
                    mm[m]["nw"] += 1
                    mm[m]["sw"] += r["pnl"] / 5.0
                else:
                    mm[m]["nl"] += 1
                    mm[m]["sl"] += r["pnl"] / 5.0
        VM[nm] = mm
        bad = [(m, mm[m]['W'][1] + mm[m]['S'][1] + mm[m]['O'][1], X[nm]['dm'][m]) for m in months if abs(mm[m]['W'][1] + mm[m]['S'][1] + mm[m]['O'][1] - X[nm]['dm'][m]) > 1e-6]
        assert not bad, (nm, bad[:3])
    def wr_(c):
        return 100.0 * c["nw"] / c["n"] if c["n"] else float("nan")
    def rr_(c):
        return (c["sw"] / c["nw"]) / abs(c["sl"] / c["nl"]) if c["nw"] and c["nl"] and c["sl"] else float("nan")
    base_m = {m: dict(pnl=bmon[m]["pnl"], wr=bmon[m]["wr"]) for m in months}
    V_ = ["# TK-1055 the vessel month by month (amendment 1, PS-1391; OURS reading of his 14.12 words) — A-pre, entry month, pp of the deposit ($ = pp x 5); V = Σ paired net of the far part (cell − base, same key) = W (paired net > 0, not a far stop) + S (far-stop rows) + O (the rest incl. lost keys); table order, not sorted by profit; seen only\n"]
    def mat(title, fn, cols=ORDER, base_col=None):
        V_.append(f"\n## {title}\n")
        V_.append("| month | " + (f"{base_col[0]} | " if base_col else "") + " | ".join(cols) + " |")
        V_.append("|---|" + ("---|" if base_col else "") + "---|" * len(cols))
        for m in months:
            V_.append(f"| {m} | " + (f"{base_col[1](m)} | " if base_col else "") + " | ".join(fn(nm, m) for nm in cols) + " |")
    mat("V: the far part's paired net a month (pp)", lambda nm, m: f"{X[nm]['dm'][m]:+.2f}")
    mat("W: far-part rows with paired net > 0: n · pp", lambda nm, m: f"{VM[nm][m]['W'][0]} · {VM[nm][m]['W'][1]:+.2f}")
    mat("S: far-stop rows: n · pp (paired net)", lambda nm, m: f"{VM[nm][m]['S'][0]} · {VM[nm][m]['S'][1]:+.2f}")
    mat("O: the rest (pre-empted / cap with net <= 0, lost keys): n · pp", lambda nm, m: f"{VM[nm][m]['O'][0]} · {VM[nm][m]['O'][1]:+.2f}")
    mat("the account's monthly P&L % (A-pre cell)", lambda nm, m: f"{VM[nm][m]['pnl']:+.1f}", base_col=("base", lambda m: f"{bmon[m]['pnl']:+.1f}"))
    mat("monthly WR % (cell; n in the grid)", lambda nm, m: f"{wr_(VM[nm][m]):.0f}", base_col=("base", lambda m: f"{bmon[m]['wr']:.0f}"))
    mat("monthly R:R (avg win $ / avg loss $)", lambda nm, m: f"{rr_(VM[nm][m]):.2f}")
    SP = {}
    V_.append("\n## Spread block per variant (descriptive: no bar, no label; V = the far part's paired net a month, pp; 16 months)\n")
    V_.append("| cell | mean V | std V | min V (month) | max V (month) | months V < 0 · ≥ 0 | months with no far change | cell months ≥ +2 % · ≥ +3 % | cell mean % / std / min | WR % mean / std / min | R:R mean / std / min | monthly Sharpe (info) |")
    V_.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    nan_ = float("nan")
    for nm in ORDER:
        v = np.array([X[nm]["dm"][m] for m in months])
        pn = np.array([VM[nm][m]["pnl"] for m in months])
        wr = np.array([wr_(VM[nm][m]) for m in months])
        rr = np.array([rr_(VM[nm][m]) for m in months])
        imn, imx = int(np.argmin(v)), int(np.argmax(v))
        SP[nm] = dict(mean=float(v.mean()), std=float(v.std(ddof=1)), neg=int((v < -1e-9).sum()), sum=float(v.sum()), min=float(v.min()), min_m=months[imn])
        V_.append(f"| {nm} | {v.mean():+.2f} | {v.std(ddof=1):.2f} | {v.min():+.2f} ({months[imn]}) | {v.max():+.2f} ({months[imx]}) | {int((v < -1e-9).sum())} · {int((v >= -1e-9).sum())} | {sum(1 for m in months if VM[nm][m]['act'] == 0)} | "
                  f"{int((pn >= 2).sum())} · {int((pn >= 3).sum())} | {pn.mean():+.2f} / {pn.std(ddof=1):.2f} / {pn.min():+.1f} | {np.nanmean(wr):.0f} / {np.nanstd(wr, ddof=1):.1f} / {np.nanmin(wr):.0f} | "
                  f"{np.nanmean(rr) if np.isfinite(rr).any() else nan_:.2f} / {np.nanstd(rr, ddof=1) if np.isfinite(rr).sum() > 1 else nan_:.2f} / {np.nanmin(rr) if np.isfinite(rr).any() else nan_:.2f} | {X[nm]['b']['sh']:.2f} |")
    bp_ = np.array([bmon[m]["pnl"] for m in months])
    V_.append(f"| base (the account, for scale) | — | — | — | — | — | — | {int((bp_ >= 2).sum())} · {int((bp_ >= 3).sum())} | {bp_.mean():+.2f} / {bp_.std(ddof=1):.2f} / {bp_.min():+.1f} | — | — | {bb['sh']:.2f} |")
    big = max(ORDER, key=lambda n: SP[n]["sum"])
    stead = min(ORDER, key=lambda n: (SP[n]["neg"], SP[n]["std"]))
    V_.append(f"\nLargest Σ V beside the steadiest (fewest months with V < 0, ties the smaller std): **{big}** Σ V {SP[big]['sum']:+.2f} pp over 16 months ({SP[big]['neg']} negative months, std {SP[big]['std']:.2f}, worst {SP[big]['min']:+.2f} {SP[big]['min_m']}) "
              f"beside **{stead}** Σ V {SP[stead]['sum']:+.2f} pp ({SP[stead]['neg']} negative months, std {SP[stead]['std']:.2f}, worst {SP[stead]['min']:+.2f} {SP[stead]['min_m']}). A reading of the seen months, not a winner (В-282); transfer to neighbours is not the stability test.")
    open(f"{rep}/vessel55.md", "w", encoding="utf-8").write("\n".join(V_) + "\n")
    # ---------------------------------------------------------------- 6. isolation + json
    json.dump(dict(scan=scan, base=bb, labels={n: X[n]["label"] for n in ORDER}, hole=HL, spread={n: CL[n].get("C") for n in CL}, top_held=top_held, n_pause=n_pause,
                   cells={n: dict(bars=X[n]["bars"], paired=X[n]["res"]["paired"], pooled=X[n]["res"]["pooled"], b={k: v for k, v in X[n]["b"].items() if k != "qd"}, qd=X[n]["b"]["qd"], kinds=X[n]["kinds"], dm=X[n]["dm"]) for n in ORDER}),
              open(f"{rep}/read55.json", "w"), indent=1, default=float)
    print("max entry day per cell:", [(c, d) for c, _n, d in scan])
    print("reports written to", rep)
    print(open(f"{rep}/grid55.md", encoding="utf-8").read())


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
