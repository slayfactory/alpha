#!/usr/bin/env python3
"""TK-968 Q2 re-read (critic `docs/research/reviews/tk968-q12-critic-2026-12-09.md` @ 2856f7aef, FIX 1, 2, 3, 5, 6).

Same eat frames, labels, SR pick and cross-year models as q2.py (the models are refitted: q2.py kept no frame scores; deterministic, seed 968).
- FIX 1: precision at EQUAL fire counts, outcome-blind: per test year the park's first fires at the N-th largest per-setup max score, N = SR's
  fire count; and SR (its picked k) at the M-th largest per-setup max of its score, M = the park's fire count at the training θ (as q2.py).
- FIX 2: per-year quantiles p50 / p90 / p99 of the test-year scores on the eat frames, θ (training hold-out), share of frames ≥ θ, base rate.
- FIX 3: the remaining-wall rule RW(r): wall at L ÷ P (ZL_P) ≤ r, r ∈ {0,2; 0,3; 0,5}: AUC of −ZL_P, native precision, equal-count precision.
- FIX 5: the main sets with the PS-1267 min leaf (1 % of the training rows): test AUC + equal-count precision.
- FIX 6: every precision cell with < 30 first fires is marked «мало».
- Sensitivity (PS-1271 item 1, evaluation only): main sets without the k > 1 setups.
Out: q2b.md, q2-scores.npz (rows + per set cross-year frame scores).   python3 q2b.py <feat dir> <out dir>
"""
import os
import sys

import numpy as np

import lib968 as L
from q2 import KS, MAIN_SETS, POST, SS, boot_prec, first_fires, precision

MIN_N = 30


def prec_cell(ff, teat):
    pr, n = precision(ff, teat)
    if n == 0:
        return "— · 0"
    lo, hi = boot_prec(ff, teat)
    tag = " мало" if n < MIN_N else ""
    return f"{100 * pr:.1f} % [{100 * lo:.1f}; {100 * hi:.1f}] · {n}{tag}"


def at_count(score, m, gv, tv, n):
    """outcome-blind: first fires at the n-th largest per-setup max score over the frames m (score > 0 required when the score is a rule)."""
    if n <= 0:
        return {}
    idx = np.flatnonzero(m & np.isfinite(score))
    if not len(idx):
        return {}
    g = gv[idx]
    order = np.lexsort((-score[idx], g))
    first = np.ones(len(idx), bool)
    first[1:] = g[order][1:] != g[order][:-1]
    gm = dict(zip(g[order][first].tolist(), score[idx][order][first].tolist()))
    gmax = np.sort(np.array(list(gm.values())))[::-1]
    th = gmax[min(n, len(gmax)) - 1]
    ff = first_fires(m & (score >= th), gv, tv)
    if len(ff) > n:  # ties at θ: keep exactly n setups — the highest max score, then the earliest first fire (outcome-blind)
        keep = sorted(ff, key=lambda k: (-gm[k], ff[k]))[:n]
        ff = {k: ff[k] for k in keep}
    return ff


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
    # amendment 7 critic FIX 1: the causal frame set (no future times): not bad, P_norm ≥ 1, best bid ≥ L − 3 ticks; frames after the eat / through kept
    crow = np.flatnonzero((~F.bad) & (P_norm >= 1) & (dist >= -3 - 1e-6))
    fyc, gvc, tvc, wvc = fy[crow], s[crow], tau[crow], inW[crow]
    cscores = {}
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
    runs = [(st, "pos") for st in sets] + [(st, "rows") for st in MAIN_SETS]
    scores, thm, thq = {}, {}, {}
    for st, rule in runs:
        c = F.cols(st)
        p = np.full(len(rows), np.nan)
        for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
            tr = np.flatnonzero(fyv == tr_y)
            if rule == "rows":
                os.environ["TK968_CHILD_ROWS"] = "1"
            b, th = L.fit(F.X[rows[tr]][:, c], yv[tr], tv[tr], qs=(2,), child_of="pos")
            os.environ.pop("TK968_CHILD_ROWS", None)
            te = fyv == te_y
            p[te] = b.predict(F.X[rows[te]][:, c])
            if rule == "pos" and st in MAIN_SETS:
                pc = cscores.setdefault(st, np.full(len(crow), np.nan, np.float32))
                tc = np.flatnonzero(fyc == te_y)
                for a0 in range(0, len(tc), 500_000):
                    pc[tc[a0:a0 + 500_000]] = b.predict(F.X[crow[tc[a0:a0 + 500_000]]][:, c])
            thq[(st, rule, te_y)] = th[2]
            o = tr[np.argsort(tv[tr], kind="stable")]
            ho = o[int(len(o) * 0.75):]
            ph = b.predict(F.X[rows[ho]][:, c])
            if pick[tr_y] is None:
                thm[(st, rule, te_y)] = None
                continue
            n_sr = len(first_fires(sr[pick[tr_y][0]][ho] & wv[ho], gv[ho], tv[ho]))
            hw = wv[ho]
            gmax = {}
            for g_, v_ in zip(gv[ho][hw].tolist(), ph[hw].tolist()):
                if v_ > gmax.get(g_, -1.0):
                    gmax[g_] = v_
            gs = np.sort(np.array(list(gmax.values())))[::-1]
            thm[(st, rule, te_y)] = float(gs[min(max(1, n_sr), len(gs)) - 1]) if len(gs) else 1.0
        scores[(st, rule)] = p.astype(np.float32)
        print(st, rule, flush=True)
    np.savez_compressed(f"{outd}/q2-scores.npz", rows=rows, rows_causal=crow, **{f"{st}|{rule}": v for (st, rule), v in scores.items()},
                        **{f"{st}|causal": v for st, v in cscores.items()})

    W = ["# TK-968 Q2 re-read — equal fire counts, causes of the θ shift, remaining-wall rule, PS-1267 min leaf (critic FIX 1–3, 5, 6)\n",
         "SR picked on the training year (as q2.md): " + " · ".join(f"train {k}: k {v[0][0]}, s {v[0][1]}" for k, v in pick.items() if v) + ". "
         f"Precision cells with < {MIN_N} first fires are marked «мало» (no verdict). Owner window W = (… , signal + 3 min], W+ after.\n"]
    # FIX 1 + 3: equal counts
    for part in ("W", "W+"):
        pm = wv if part == "W" else ~wv
        W.append(f"\n## FIX 1 / 3 — {part}: precision at equal fire counts (outcome-blind thresholds; test year)\n")
        W.append("N = SR's first-fire count in the test year (its picked cell); M = the park's count at the training θ (as q2.md). "
                 "«park @ N» = the park's first fires at the N-th largest per-setup max score; «SR @ M» = SR's own score (sells at L ÷ P within k "
                 "ticks) at the M-th largest; RW = −(wall at L ÷ P).\n")
        W.append("| set | year | AUC | park @ N | SR @ N (its cell) | RW @ N | park @ M (θ) | SR @ M | RW @ M | AUC exact / warm (968-B) |\n"
                 "|---|---|---|---|---|---|---|---|---|---|")
        for st in sets:
            p = scores[(st, "pos")].astype(float)
            for yy in ("2025", "2026"):
                tr_y = "2026" if yy == "2025" else "2025"
                m = pm & (fyv == yy)
                if pick[tr_y] is None:
                    W.append(f"| {st} | {yy} | — | SR n/a | | | | | |")
                    continue
                key = pick[tr_y][0]
                ff_sr = first_fires(sr[key] & m, gv, tv)
                N = len(ff_sr)
                th = thm[(st, "pos", yy)]
                ff_pm = first_fires(m & (p >= th), gv, tv)
                M = len(ff_pm)
                cells = [L.f3(L.auc(yv[m], p[m])), prec_cell(at_count(p, m, gv, tv, N), teat), prec_cell(ff_sr, teat),
                         prec_cell(at_count(-zl, m, gv, tv, N), teat), prec_cell(ff_pm, teat),
                         prec_cell(at_count(np.where(sr_score[key[0]] > 0, sr_score[key[0]], np.nan), m, gv, tv, M), teat),
                         prec_cell(at_count(-zl, m, gv, tv, M), teat), L.xw(yv, p, gv, m, F.exact[gv], boot=False)]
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
    W.append("\n## FIX 2 — why the training θ does not transfer: test-year score quantiles on the eat frames (W), θ, share ≥ θ, base rate\n")
    W.append("| set | test year | p50 | p90 | p99 | θ q 2 % (training hold-out) | θ matched to SR | frames ≥ θ matched | setups firing | base rate (frames) | base rate (setups with an eat) |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for st in MAIN_SETS:
        p = scores[(st, "pos")].astype(float)
        for yy in ("2025", "2026"):
            m = wv & (fyv == yy)
            q = np.nanpercentile(p[m], [50, 90, 99])
            th = thm[(st, "pos", yy)]
            nset = len({int(g) for g in gv[m]})
            fire = len(first_fires(m & (p >= th), gv, tv)) if th is not None else 0
            eat_set = len({int(g) for g in gv[m & yv]})
            W.append(f"| {st} | {yy} | {q[0]:.4f} | {q[1]:.4f} | {q[2]:.4f} | {thq[(st, 'pos', yy)]:.4f} | {th if th is None else f'{th:.4f}'} | "
                     f"{100 * np.mean(p[m] >= (th if th is not None else 9)):.2f} % | {fire} of {nset} | {100 * yv[m].mean():.3f} % | {eat_set} of {nset} |")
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
                p0, p1 = scores[(st, "pos")].astype(float), scores[(st, "rows")].astype(float)
                a.append(f"{L.f3(L.auc(yv[m], p0[m]))} → {L.f3(L.auc(yv[m], p1[m]))}")
                N = len(first_fires(sr[pick[tr_y][0]] & m, gv, tv)) if pick[tr_y] else 0
                pc.append(prec_cell(at_count(p1, m, gv, tv, N), teat))
            W.append(f"| {st} | {part} | {a[0]} | {a[1]} | {pc[0]} | {pc[1]} |")
    # sensitivity without k > 1 (evaluation only)
    W.append("\n## Sensitivity — without the k > 1 setups (evaluation only; models as above), W\n")
    W.append("| set | year | AUC | park @ N | SR (its cell) | RW @ N |\n|---|---|---|---|---|---|")
    ok_k = (kk == 1)[gv]
    for st in MAIN_SETS:
        p = scores[(st, "pos")].astype(float)
        for yy in ("2025", "2026"):
            tr_y = "2026" if yy == "2025" else "2025"
            m = wv & (fyv == yy) & ok_k
            if pick[tr_y] is None:
                continue
            ff_sr = first_fires(sr[pick[tr_y][0]] & m, gv, tv)
            N = len(ff_sr)
            W.append(f"| {st} | {yy} | {L.f3(L.auc(yv[m], p[m]))} | {prec_cell(at_count(p, m, gv, tv, N), teat)} | {prec_cell(ff_sr, teat)} | "
                     f"{prec_cell(at_count(-zl, m, gv, tv, N), teat)} |")
    # amendment 5 item 5 (Fable D8): precision at FIXED counts 30 / 60 / 100 setups per test year — park (main sets), SR score (the cell picked
    # on the training year, its own score), RW; descriptive (the count thresholds are set on the test year, not causal)
    for part in ("W", "W+"):
        pm = wv if part == "W" else ~wv
        W.append(f"\n## Amendment 5 item 5 — {part}: precision at fixed counts 30 / 60 / 100 (test year; descriptive). Rows without «causal set» use the "
                 f"Q2 eat frames (selected with τ < eat and τ < through — future times, look-ahead); «causal set» rows use every frame with P_norm ≥ 1 and "
                 f"best bid ≥ L − 3 ticks\n")
        W.append("| score | year | @ 30 | @ 60 | @ 100 |\n|---|---|---|---|---|")
        for yy in ("2025", "2026"):
            tr_y = "2026" if yy == "2025" else "2025"
            m = pm & (fyv == yy)
            cand = [(f"park {st}", scores[(st, "pos")].astype(float)) for st in MAIN_SETS]
            if pick[tr_y]:
                k_ = pick[tr_y][0][0]
                cand.append((f"SR score k {k_}", np.where(sr_score[k_] > 0, sr_score[k_], np.nan)))
            cand.append(("RW −(wall ÷ P)", -zl))
            for nm, sc_ in cand:
                W.append(f"| {nm} | {yy} | " + " | ".join(prec_cell(at_count(sc_, m, gv, tv, n), teat) for n in (30, 60, 100)) + " |")
            # the same on the causal frame set (amendment 7 critic FIX 1): frames after the eat / through included (a fire there is a miss)
            mc = (wvc if part == "W" else ~wvc) & (fyc == yy)
            zc = F.X[crow, ix["ZL_P"]].astype(float)
            srs = {k_: np.where(dist[crow] <= k_ + 1e-6, np.nan_to_num(F.X[crow, ix["sellL3_P"]].astype(float)), 0.0) for k_ in KS}
            cc = [(f"park {st} · causal set", cscores[st].astype(float)) for st in MAIN_SETS if st in cscores]
            if pick[tr_y]:
                k_ = pick[tr_y][0][0]
                cc.append((f"SR score k {k_} · causal set", np.where(srs[k_] > 0, srs[k_], np.nan)))
            cc.append(("RW · causal set", -zc))
            for nm, sc_ in cc:
                W.append(f"| {nm} | {yy} | " + " | ".join(prec_cell(at_count(sc_, mc, gvc, tvc, n), teat) for n in (30, 60, 100)) + " |")
    open(f"{outd}/q2b.md", "w").write("\n".join(W) + "\n")
    print("q2b done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
