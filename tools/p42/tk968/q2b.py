#!/usr/bin/env python3
"""TK-968 Q2 re-read (critic `docs/research/reviews/tk968-q12-critic-2026-12-09.md` @ 2856f7aef, FIX 1, 2, 3, 5, 6) + Fable third pass part 2
(FIX 25 a / b / c, 26, 27, 31; speed item 3) + the R4 gate of batch B (re-validation, live critic ruling).

Reads q2-scores.npz of q2.py (the RAW MARGIN of the 72 cross-year fits on the eat frames and the causal frames, θ q 2 % and θ matched to SR from the
inner model) and fits only its own variants: the 4 main sets with the PS-1267 min leaf (rule «rows», 8 fits, no inner fit).
- FIX 1: precision at EQUAL fire counts, outcome-blind: per test year the park's first fires at the N-th largest per-setup max score, N = SR's
  fire count; and SR (its picked k) at the M-th largest per-setup max of its score, M = the park's fire count at the training θ (as q2.py).
  FIX 25 (a) the scores, θ, pools and counts are the raw margin in float64; (b) NO time tie-break: the setups tied at the threshold are counted;
  more setups at ≥ θ than asked and the tie group > 10 % of the asked count → the cell reads «не читается: насыщение»; else all setups at ≥ θ are read
  (their number is printed).
- FIX 2: per-year quantiles p50 / p90 / p99 of the test-year raw margin on the eat frames, θ (training hold-out), share of frames ≥ θ, base rate.
- FIX 3: the remaining-wall rule RW(r), r ∈ {0,2; 0,3; 0,5}: AUC of −ZL_P, native precision. FIX 26: the equal-count «RW @ N / @ M» columns and rows are
  dropped (−ZL_P is tied at 0 on the walls with no registered eat: dead by construction); the native RW(r) rows stay.
- FIX 5: the main sets with the PS-1267 min leaf (1 % of the training rows): test AUC + equal-count precision.
- FIX 6: every precision cell with < 30 first fires is marked «мало».
- FIX 25 (c): the cause table (trees / leaves that carry the margin, the share of the 2025 vs 2026 frames beyond, a single out-of-range feature named if it
  is the cause) is printed on top ONLY where ties > 10 % remain on the raw margin in a park cell (R4 ruling).
- R4: park vs SR precision at equal counts on the live-state frames (`rows` ∩ τ ≥ signal, owner window) per year -> r4-gate.txt (first line yes / no).
- Sensitivity (PS-1271 item 1, evaluation only): main sets without the k > 1 setups.
Out: q2b.md, q2b-scores.npz (the «rows» variants), r4-gate.txt.   python3 q2b.py <feat dir> <out dir>      (<out dir> holds q2-scores.npz of q2.py)
"""
import os
import sys

import numpy as np

import lib968 as L
from q2 import KS, MAIN_SETS, POST, SS, boot_prec, first_fires, precision

MIN_N = 30
TIE_FRAC = 0.10  # FIX 25 (b): ties > 10 % of the asked count n -> «не читается: насыщение»
TIES = []  # (tag, kind, info) of every at_count call: the tie table printed on top
NOT_CHECKED = ("Not checked on the engine: the eat-model entry (cells 61…66), the SR entry (71…79), the causal eat entry (261…290) and the stall exit "
               "(81…89). Earlier engine tests of the entry at the eat: TK-950 0 of 96, TK-951, TK-953 0 of 48.")


def prec_cell(ff, teat):
    pr, n = precision(ff, teat)
    if n == 0:
        return "— · 0"
    lo, hi = boot_prec(ff, teat)
    tag = " мало" if n < MIN_N else ""
    return f"{100 * pr:.1f} % [{100 * lo:.1f}; {100 * hi:.1f}] · {n}{tag}"


def at_count(score, m, gv, tv, n):
    """outcome-blind: first fires at the n-th largest per-setup max score over the frames m (NaN scores never fire; a rule's «no score» = NaN).
    FIX 25 (b): NO time tie-break. -> (first fires, info). info: n asked, n_ge setups at ≥ θ, ties = setups whose max equals θ exactly, cross = more
    setups at ≥ θ than asked, sat = cross and ties > 10 % of n -> no fires returned (the cell reads «не читается: насыщение»). Without a crossing
    tie group the fires are exactly the n; a small crossing group (≤ 10 % of n) is read in full, the printed fire count is its size."""
    info = dict(n=int(n), n_ge=0, ties=0, cross=False, sat=False, theta=None)
    if n <= 0:
        return {}, info
    idx = np.flatnonzero(m & np.isfinite(score))
    if not len(idx):
        return {}, info
    g = gv[idx]
    order = np.lexsort((-score[idx], g))
    first = np.ones(len(idx), bool)
    first[1:] = g[order][1:] != g[order][:-1]
    gmax = np.sort(score[idx][order][first])[::-1]
    th = float(gmax[min(n, len(gmax)) - 1])
    ff = first_fires(m & (score >= th), gv, tv)
    ties = int((gmax == th).sum())
    cross = len(ff) > n
    sat = bool(cross and ties > TIE_FRAC * n)
    info.update(theta=th, n_ge=len(ff), ties=ties, cross=cross, sat=sat)
    return ({} if sat else ff), info


def prec_at(res, teat, tag, kind, st=None, yy=None):
    """a precision cell of an at_count result; the call (with its set and test year) goes into the tie table."""
    ff, info = res
    TIES.append((tag, kind, info, st, yy))
    if info["sat"]:
        return f"не читается: насыщение · ties {info['ties']} of {info['n']}"
    return prec_cell(ff, teat) + (f" · ties {info['ties']}" if info["cross"] else "")


def tie_section():
    """FIX 25 (b): every equal-count read that had setups tied at θ crossing the count, and the totals."""
    cross = [t for t in TIES if t[2]["cross"]]
    sat = [t for t in TIES if t[2]["sat"]]
    W = [f"## FIX 25 (b) — setups tied at the threshold (raw margin, no time tie-break)\n",
         f"{len(TIES)} equal-count reads; {len(cross)} had a tie group crossing the asked count; {len(sat)} of them with ties > {int(100 * TIE_FRAC)} % of the "
         f"asked count -> «не читается: насыщение». A crossing group ≤ {int(100 * TIE_FRAC)} % is read in full (all setups at ≥ θ).\n"]
    if cross:
        W.append("| read | kind | asked n | setups at ≥ θ | tied at θ | θ | reading |\n|---|---|---|---|---|---|---|")
        for tag, kind, i, _, _ in cross:
            W.append(f"| {tag} | {kind} | {i['n']} | {i['n_ge']} | {i['ties']} | {i['theta']:.4f} | "
                     f"{'не читается: насыщение' if i['sat'] else 'read in full'} |")
    return W, sat


def cause_section(F, rows, yv, tv, fyv, outd, flagged):
    """FIX 25 (c) for every (main set, test year) with a park read that was unreadable (saturation): the margin cause table of the model that scored it."""
    import lightgbm as lgb
    W = ["\n## FIX 25 (c) — cause of the saturation: trees / leaves that carry the margin (printed because ties > 10 % remain on the raw margin)\n"]
    for st, yy in sorted(flagged):
        tr_y = "2026" if yy == "2025" else "2025"
        path = f"{outd}/q2-models/{st}_{tr_y}.txt"
        if st not in MAIN_SETS or not os.path.exists(path):
            W.append(f"\n### {st} · model on {tr_y} → {yy}: no stored model ({path}); cause table not printed\n")
            continue
        b = lgb.Booster(model_file=path)
        c = F.cols(st)
        W.append(f"\n### {st} · model on {tr_y}, scored on {yy} (eat frames, owner window and later part)\n")
        W += L.margin_cause(b, F.X[rows[fyv == tr_y]][:, c], F.X[rows[fyv == yy]][:, c], [F.names[i] for i in c], trn_label=tr_y, te_label=yy)
    return W


def main(d, outd):
    os.makedirs(outd, exist_ok=True)
    F = L.Frames(d)
    ix, S = F.ix, F.S
    yr_s = np.array([r["yr"] for r in S])
    t_s = np.array([r["t"] for r in S], np.int64)
    kk = np.array([int(r.get("k") or 1) for r in S])
    teat = {j: r["t_eat10"] for j, r in enumerate(S) if r.get("t_eat10") is not None}
    thru = np.array([r["t_thru"] if r.get("t_thru") is not None else 2 ** 62 for r in S], np.int64)
    te_arr = np.array([r["t_eat10"] if r.get("t_eat10") is not None else 2 ** 62 for r in S], np.int64)
    Lp = np.array([float(r["L"]) for r in S])
    tick = np.array([float(r["tick"]) for r in S])
    Nn = np.array([float(r["N"]) for r in S])
    s, tau = F.s, F.tau
    bb = Lp[s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[s] / 1e4)
    dist = (bb - Lp[s]) / tick[s]
    P_norm = F.X[:, ix["P_norm"]].astype(float)
    sel = (~F.bad) & (P_norm >= 1) & (tau < te_arr[s]) & (tau < thru[s]) & (dist >= -3 - 1e-6)
    y = (te_arr[s] - tau > 0) & (te_arr[s] - tau <= 2000)
    inW = tau <= t_s[s] + POST
    fy = yr_s[s]
    sL3 = np.nan_to_num(F.X[:, ix["sellL3_P"]].astype(float))
    rows = np.flatnonzero(sel)
    # amendment 7 critic FIX 1: the causal frame set (not bad, P_norm ≥ 1, best bid ≥ L − 3 ticks; frames after the eat / through kept)
    crow = np.flatnonzero((~F.bad) & (P_norm >= 1) & (dist >= -3 - 1e-6))
    fyc, gvc, tvc, wvc = fy[crow], s[crow], tau[crow], inW[crow]
    z = np.load(f"{outd}/q2-scores.npz")
    assert np.array_equal(z["rows"], rows) and np.array_equal(z["rows_causal"], crow), "q2-scores.npz was made on other eat frames (rerun q2.py)"
    yv, gv, tv, wv, fyv = y[rows], s[rows], tau[rows], inW[rows], fy[rows]
    zl = F.X[rows, ix["ZL_P"]].astype(float)
    sr = {(k, s_): (dist[rows] <= k + 1e-6) & (sL3[rows] >= s_) for k in KS for s_ in SS}
    sr_score = {k: np.where(dist[rows] <= k + 1e-6, sL3[rows], 0.0) for k in KS}
    pick = {}
    for tr_y in ("2025", "2026"):
        best = None
        for key, f in sr.items():
            ff = first_fires(f & wv & (fyv == tr_y), gv, tv)
            pr, n = precision(ff, teat)
            if n >= 5 and (best is None or pr > best[1]):
                best = (key, pr, n)
        pick[tr_y] = best
    sets = list(MAIN_SETS) + [f"T+{f}" for f in F.families()]
    scores, thm, thq = {}, {}, {}
    for st in sets:  # q2.py's raw margins and θ (speed item 3: the same 72 fits, saved once)
        scores[(st, "pos")] = z[f"{st}|pos"]
        for yy in ("2025", "2026"):
            thq[(st, "pos", yy)] = float(z[f"thq|{st}|{yy}"])
            v = float(z[f"thm|{st}|{yy}"])
            thm[(st, "pos", yy)] = None if np.isnan(v) else v
    cscores = {st: z[f"{st}|causal"] for st in MAIN_SETS}
    for st in MAIN_SETS:  # the only fits of q2b: the PS-1267 min leaf (1 % of the training rows); θ not needed (no inner fit)
        c = F.cols(st)
        p = np.full(len(rows), np.nan)
        for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
            tr = np.flatnonzero(fyv == tr_y)
            os.environ["TK968_CHILD_ROWS"] = "1"
            b, _, _ = L.fit(F.X[rows[tr]][:, c], yv[tr], tv[tr], child_of="pos", raw=True, theta=False)
            os.environ.pop("TK968_CHILD_ROWS", None)
            p[fyv == te_y] = b.predict(F.X[rows[fyv == te_y]][:, c], raw_score=True)
        scores[(st, "rows")] = p
        print(st, "rows", flush=True)
    np.savez_compressed(f"{outd}/q2b-scores.npz", **{f"{st}|rows": v for (st, rule), v in scores.items() if rule == "rows"})

    W = []
    W.append("SR picked on the training year (as q2.md): " + " · ".join(f"train {k}: k {v[0][0]}, s {v[0][1]}" for k, v in pick.items() if v) + ". "
             f"Precision cells with < {MIN_N} first fires are marked «мало» (no verdict). Owner window W = (… , signal + 3 min], W+ after. Scores = the raw "
             "margin (predict(raw_score=True), float64) stored by q2.py; θ matched to SR is read from the inner model on its held-out 25 % (FIX 31). "
             "Frame set of the tables without «causal set»: the live-state frames (`rows`: not eaten at τ, not through at τ, P_norm ≥ 1, best bid ≥ L − 3 ticks); "
             "t_eat10 and t_thru are states the bot sees at τ, not future data.\n")
    # FIX 1 + 3: equal counts
    for part in ("W", "W+"):
        pm = wv if part == "W" else ~wv
        W.append(f"\n## FIX 1 / 3 — {part}: precision at equal fire counts (outcome-blind thresholds; test year)\n")
        W.append("N = SR's first-fire count in the test year (its picked cell); M = the park's count at the training θ (as q2.md). "
                 "«park @ N» = the park's first fires at the N-th largest per-setup max raw margin; «SR @ M» = SR's own score (sells at L ÷ P within k "
                 "ticks) at the M-th largest. The RW equal-count columns are dropped (FIX 26).\n")
        W.append("| set | year | AUC | park @ N | SR @ N (its cell) | park @ M (θ) | SR @ M | AUC exact / warm (968-B) |\n|---|---|---|---|---|---|---|---|")
        for st in sets:
            p = scores[(st, "pos")]
            for yy in ("2025", "2026"):
                tr_y = "2026" if yy == "2025" else "2025"
                m = pm & (fyv == yy)
                if pick[tr_y] is None:
                    W.append(f"| {st} | {yy} | — | SR n/a | | | | |")
                    continue
                key = pick[tr_y][0]
                ff_sr = first_fires(sr[key] & m, gv, tv)
                N = len(ff_sr)
                th = thm[(st, "pos", yy)]
                ff_pm = first_fires(m & (p >= th), gv, tv)
                M = len(ff_pm)
                tag = f"{part} · {st} · {yy}"
                cells = [L.f3(L.auc(yv[m], p[m])), prec_at(at_count(p, m, gv, tv, N), teat, tag + " · park @ N", "park", st, yy), prec_cell(ff_sr, teat),
                         prec_cell(ff_pm, teat),
                         prec_at(at_count(np.where(sr_score[key[0]] > 0, sr_score[key[0]], np.nan), m, gv, tv, M), teat, tag + " · SR @ M", "SR", st, yy),
                         L.xw(yv, p, gv, m, F.exact[gv], boot=False)]
                W.append(f"| {st} | {yy} | " + " | ".join(cells) + " |")
        W.append(f"\nRemaining-wall rule RW(r) native ({part}): AUC of −ZL_P and precision of the first fire at ZL_P ≤ r\n")
        W.append("| year | AUC −ZL_P | r 0,2 | r 0,3 | r 0,5 | SR (its cell) AUC |\n|---|---|---|---|---|---|")
        for yy in ("2025", "2026"):
            tr_y = "2026" if yy == "2025" else "2025"
            m = pm & (fyv == yy)
            rr = [prec_cell(first_fires(m & (zl <= r), gv, tv), teat) for r in (0.2, 0.3, 0.5)]
            a_sr = L.f3(L.auc(yv[m], sr_score[pick[tr_y][0][0]][m])) if pick[tr_y] else "—"
            W.append(f"| {yy} | {L.f3(L.auc(yv[m], -np.nan_to_num(zl[m], nan=9e9)))} | " + " | ".join(rr) + f" | {a_sr} |")
    # FIX 2: score distributions
    W.append("\n## FIX 2 — why the training θ does not transfer: test-year raw-margin quantiles on the eat frames (W), θ, share ≥ θ, base rate\n")
    W.append("| set | test year | p50 | p90 | p99 | θ q 2 % (training hold-out, inner model) | θ matched to SR (inner model) | frames ≥ θ matched | setups firing | "
             "base rate (frames) | base rate (setups with an eat) |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for st in MAIN_SETS:
        p = scores[(st, "pos")]
        for yy in ("2025", "2026"):
            m = wv & (fyv == yy)
            q = np.nanpercentile(p[m], [50, 90, 99])
            th = thm[(st, "pos", yy)]
            nset = len({int(g) for g in gv[m]})
            fire = len(first_fires(m & (p >= th), gv, tv)) if th is not None else 0
            eat_set = len({int(g) for g in gv[m & yv]})
            W.append(f"| {st} | {yy} | {q[0]:.3f} | {q[1]:.3f} | {q[2]:.3f} | {thq[(st, 'pos', yy)]:.3f} | {th if th is None else f'{th:.3f}'} | "
                     f"{100 * np.mean(p[m] >= (th if th is not None else np.inf)):.2f} % | {fire} of {nset} | {100 * yv[m].mean():.3f} % | {eat_set} of {nset} |")
    # FIX 5: PS-1267 min leaf
    W.append("\n## FIX 5 — main sets with the PS-1267 min leaf (1 % of the training rows), beside: test AUC and precision at SR's count N\n")
    W.append("| set | part | AUC 2025 (item 13 → PS-1267) | AUC 2026 | park @ N 2025 | park @ N 2026 |\n|---|---|---|---|---|---|")
    for st in MAIN_SETS:
        for part in ("W", "W+"):
            pm = wv if part == "W" else ~wv
            a, pc = [], []
            for yy in ("2025", "2026"):
                tr_y = "2026" if yy == "2025" else "2025"
                m = pm & (fyv == yy)
                p0, p1 = scores[(st, "pos")], scores[(st, "rows")]
                a.append(f"{L.f3(L.auc(yv[m], p0[m]))} → {L.f3(L.auc(yv[m], p1[m]))}")
                N = len(first_fires(sr[pick[tr_y][0]] & m, gv, tv)) if pick[tr_y] else 0
                pc.append(prec_at(at_count(p1, m, gv, tv, N), teat, f"{part} · {st} rows · {yy} · park @ N", "park", st, yy))
            W.append(f"| {st} | {part} | {a[0]} | {a[1]} | {pc[0]} | {pc[1]} |")
    # sensitivity without k > 1 (evaluation only)
    W.append("\n## Sensitivity — without the k > 1 setups (evaluation only; models as above), W\n")
    W.append("| set | year | AUC | park @ N | SR (its cell) |\n|---|---|---|---|---|")
    ok_k = (kk == 1)[gv]
    for st in MAIN_SETS:
        p = scores[(st, "pos")]
        for yy in ("2025", "2026"):
            tr_y = "2026" if yy == "2025" else "2025"
            m = wv & (fyv == yy) & ok_k
            if pick[tr_y] is None:
                continue
            ff_sr = first_fires(sr[pick[tr_y][0]] & m, gv, tv)
            N = len(ff_sr)
            W.append(f"| {st} | {yy} | {L.f3(L.auc(yv[m], p[m]))} | {prec_at(at_count(p, m, gv, tv, N), teat, f'k=1 · {st} · {yy} · park @ N', 'park', st, yy)} | "
                     f"{prec_cell(ff_sr, teat)} |")
    # amendment 5 item 5 (Fable D8): precision at FIXED counts 30 / 60 / 100 setups per test year — park (main sets), SR score (the cell picked
    # on the training year, its own score); descriptive (the count thresholds are set on the test year, not causal). RW rows dropped (FIX 26).
    for part in ("W", "W+"):
        pm = wv if part == "W" else ~wv
        W.append(f"\n## Amendment 5 item 5 — {part}: precision at fixed counts 30 / 60 / 100 (test year; descriptive). Rows without «causal set» use the "
                 f"live-state frames (`rows`: not eaten, not through at τ); «causal set» rows use every frame with P_norm ≥ 1 and best bid ≥ L − 3 ticks "
                 f"(frames after the eat / through included: a fire there is a miss)\n")
        W.append("| score | year | @ 30 | @ 60 | @ 100 |\n|---|---|---|---|---|")
        for yy in ("2025", "2026"):
            tr_y = "2026" if yy == "2025" else "2025"
            m = pm & (fyv == yy)
            cand = [(f"park {st}", scores[(st, "pos")], "park", st) for st in MAIN_SETS]
            if pick[tr_y]:
                k_ = pick[tr_y][0][0]
                cand.append((f"SR score k {k_}", np.where(sr_score[k_] > 0, sr_score[k_], np.nan), "SR", None))
            for nm, sc_, kind, st_ in cand:
                W.append(f"| {nm} | {yy} | " + " | ".join(prec_at(at_count(sc_, m, gv, tv, n), teat, f"{part} · {nm} · {yy} · @ {n}", kind, st_, yy)
                                                      for n in (30, 60, 100)) + " |")
            mc = (wvc if part == "W" else ~wvc) & (fyc == yy)
            srs = {k_: np.where(dist[crow] <= k_ + 1e-6, np.nan_to_num(F.X[crow, ix["sellL3_P"]].astype(float)), 0.0) for k_ in KS}
            cc = [(f"park {st} · causal set", cscores[st], "park-causal", st) for st in MAIN_SETS]
            if pick[tr_y]:
                k_ = pick[tr_y][0][0]
                cc.append((f"SR score k {k_} · causal set", np.where(srs[k_] > 0, srs[k_], np.nan), "SR", None))
            for nm, sc_, kind, st_ in cc:
                W.append(f"| {nm} | {yy} | " + " | ".join(prec_at(at_count(sc_, mc, gvc, tvc, n), teat, f"{part} · {nm} · {yy} · @ {n}", kind, st_, yy)
                                                      for n in (30, 60, 100)) + " |")
    # R4 gate: park vs SR at equal counts on the live-state frames (rows ∩ τ ≥ signal, owner window), both years, raw margin
    gate, yes = r4_gate(sets, scores, sr, pick_live(sr, wv, fyv, gv, tv, t_s, teat), wv, fyv, gv, tv, t_s, teat, yv)
    W += ["\n## R4 — batch B gate: park vs SR precision at equal counts on the live-state frames (`rows` with τ ≥ signal, owner window), raw margin\n"] + gate[1:]
    open(f"{outd}/r4-gate.txt", "w").write("\n".join(gate) + "\n")
    tw, sat = tie_section()
    head = ["# TK-968 Q2 re-read — equal fire counts, no tie-break, remaining-wall rule, PS-1267 min leaf, R4 gate (critic FIX 1–3, 5, 6; Fable FIX 25–27, 31)\n"]
    flagged = {(t[3], t[4]) for t in sat if t[1].startswith("park") and t[3] in MAIN_SETS}
    cause = cause_section(F, rows, yv, tv, fyv, outd, flagged) if flagged else \
        ["\n## FIX 25 (c) — cause table: not printed (no park read with ties > 10 % of the asked count on the raw margin)\n"]
    open(f"{outd}/q2b.md", "w").write("\n".join(head + tw + cause + ["\n"] + W) + "\n")
    print("q2b done", flush=True)


def pick_live(sr, wv, fyv, gv, tv, t_s, teat):
    """the SR cell picked on the training year's LIVE-STATE frames (τ ≥ signal, owner window): the comparator of the R4 gate."""
    lv = tv >= t_s[gv]
    out = {}
    for tr_y in ("2025", "2026"):
        best = None
        for key, f in sr.items():
            pr, n = precision(first_fires(f & wv & lv & (fyv == tr_y), gv, tv), teat)
            if n >= 5 and (best is None or pr > best[1]):
                best = (key, pr, n)
        out[tr_y] = best
    return out


def r4_gate(sets, scores, sr, pick_l, wv, fyv, gv, tv, t_s, teat, yv):
    """R4 (live critic ruling): batch B goes to the engine only if the park's precision exceeds SR's at EQUAL counts on the live-state frames in BOTH
    years, on the raw margin (FIX 25 a, b: an unreadable «насыщение» read does not pass). Sets T / N / A (the sets of the engine cells); yes = at least
    one of them passes in both years (a false «yes» costs engine time, a false «no» drops a test). -> (lines, yes); line 0 = «yes» / «no»."""
    lv = tv >= t_s[gv]
    lines, passed, res = [], [], {}
    for st in ("T", "N", "A"):
        p = scores[(st, "pos")]
        per = []
        for yy in ("2025", "2026"):
            tr_y = "2026" if yy == "2025" else "2025"
            if pick_l[tr_y] is None:
                per.append(dict(yy=yy, ok=False, txt=f"{st} {yy}: SR n/a (no cell with ≥ 5 first fires on the {tr_y} live-state frames)"))
                continue
            m = wv & lv & (fyv == yy)
            ff_sr = first_fires(sr[pick_l[tr_y][0]] & m, gv, tv)
            N = len(ff_sr)
            ff_p, info = at_count(p, m, gv, tv, N)
            pr_p, n_p = precision(ff_p, teat)
            pr_s, n_s = precision(ff_sr, teat)
            ok = bool(info["sat"] is False and n_p > 0 and n_s > 0 and np.isfinite(pr_p) and np.isfinite(pr_s) and pr_p > pr_s)
            key = pick_l[tr_y][0]
            txt = (f"{st} {yy}: park {prec_cell(ff_p, teat) if not info['sat'] else 'не читается: насыщение'} vs SR (k {key[0]}, s {key[1]}) "
                   f"{prec_cell(ff_sr, teat)} at N = {N}; setups at ≥ θ {info['n_ge']}, tied at θ {info['ties']} · "
                   f"{'park > SR' if ok else 'park ≤ SR' if not info['sat'] else 'unreadable'}")
            per.append(dict(yy=yy, ok=ok, txt=txt))
        res[st] = per
        if all(x["ok"] for x in per):
            passed.append(st)
    yes = bool(passed)
    lines.append("yes" if yes else "no")
    if yes:
        lines.append(f"Batch B goes to the engine: park precision > SR at equal counts in both years for set(s) {', '.join(passed)} (live-state frames, raw margin).")
    else:
        lines.append("не проверено движком: парк не предсказывает съедание лучше простого правила")
        lines.append(NOT_CHECKED)
    for st in ("T", "N", "A"):
        lines += [x["txt"] for x in res[st]]
    return lines, yes


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
