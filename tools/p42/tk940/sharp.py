#!/usr/bin/env python3
"""TK-940: a sharper S2 + S9 core (bid wall under the price + blinking bids [+ no sell burst, + bids pulled]) with continuous
thresholds as a stop SKIP filter — grid (3 675 cells) + score (36 cells), pick on one year, confirm on the other (prereg PS-1210 / L-804).

  python sharp.py <measures.csv> <shapes-flags.csv> <out_dir> [null_shuffles=200]

Pre-entry numbers only (tools/p42/tk938/combos.numbers). Outcome is read only to score cells, never to define a threshold.
"""
import collections
import csv
import itertools
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk938"))
import combos as CB  # noqa: E402
from effect import curve  # noqa: E402

SEED, NULL_SEED, DRAWS = 940, 9401, 2000
YEARS = ("2025", "2026")
OUTS3 = ("stop", "loss", "win")
LINE = {"stop": "stops", "loss": "small", "win": "wins"}
AX_W = [3, 5, 8, 12, 20, 35, 60]
AX_D = [5, 10, 15, 20, 30]
AX_P = [50, 60, 70, 75, 80, 85, 90]
AX_S = [1.5, 3, 5, 10, None]
AX_C = [None, 1.0, 1.1]
SHAPE = (len(AX_W), len(AX_D), len(AX_P), len(AX_S), len(AX_C))
SC_VARS = [("wall_near", "blink"), ("wall_near", "blink", "quiet"), ("wall_near", "blink", "quiet", "pulled")]
SC_COMB = ("mean", "min")
SC_K = [3, 5, 7.5, 10, 15, 20]
FLAG_V = {"2025": None, "2026": None}  # filled from the data (TK-938 flag S2 & not S7 & S9)


def arr(ev, k):
    return np.array([np.nan if e["num"].get(k) is None else e["num"][k] for e in ev], dtype=float)


def prank(v):
    """pooled percentile rank in [0, 1]; nan → 0."""
    ok = ~np.isnan(v)
    r = np.zeros(len(v))
    order = np.argsort(v[ok], kind="stable")
    rk = np.empty(ok.sum())
    rk[order] = np.arange(1, ok.sum() + 1) / ok.sum()
    r[ok] = rk
    return r


def grid_matrix(W, D, B, S, C, bcut):
    n = len(W)
    ge = lambda v, t: np.where(np.isnan(v), False, v >= t)  # noqa: E731
    cW = np.array([ge(W, w) for w in AX_W])
    cD = np.array([np.where(np.isnan(D), False, D <= d) for d in AX_D])
    cB = np.array([ge(B, bcut[p]) for p in AX_P])
    cS = np.array([np.ones(n, bool) if s is None else np.where(np.isnan(S), False, S < s) for s in AX_S])
    cC = np.array([np.ones(n, bool) if c is None else ge(C, c) for c in AX_C])
    M = (cW[:, None, None, None, None, :] & cD[None, :, None, None, None, :] & cB[None, None, :, None, None, :]
         & cS[None, None, None, :, None, :] & cC[None, None, None, None, :, :])
    return M.reshape(-1, n).T  # trades × cells


def grid_name(ci):
    iw, idd, ip, i_s, ic = np.unravel_index(ci, SHAPE)
    s = f"wall ≥ {AX_W[iw]}× within {AX_D[idd]} bps · blink ≥ p{AX_P[ip]}"
    s += "" if AX_S[i_s] is None else f" · sell burst < {AX_S[i_s]}×"
    s += "" if AX_C[ic] is None else f" · bids pulled/added ≥ {AX_C[ic]}"
    return s


def score_cells(W, D, B, S, C):
    wall_near = np.where(np.isnan(W) | np.isnan(D), np.nan, W / (1 + np.nan_to_num(D) / 15))
    R = dict(wall_near=prank(wall_near), blink=prank(B), quiet=prank(np.where(np.isnan(S), np.nan, -S)), pulled=prank(C))
    cols, names = [], []
    for vs in SC_VARS:
        for cmb in SC_COMB:
            m = np.array([R[v] for v in vs])
            sc = m.mean(0) if cmb == "mean" else m.min(0)
            for k in SC_K:
                cut = np.quantile(sc, 1 - k / 100)
                cols.append(sc >= cut)
                names.append(f"score {cmb}({', '.join(vs)}) top {k} %")
    return np.array(cols).T, names


def stats(M, pnl, out, mask):
    Mm = M[mask].astype(np.float32)
    p, o = pnl[mask].astype(np.float32), out[mask]
    r = {"n": Mm.sum(0)}
    for l in OUTS3:
        sel = (o == l).astype(np.float32)
        r[f"{l}_n"] = sel @ Mm
        r[f"{l}_usd"] = (p * sel) @ Mm
    r["V"] = -(p @ Mm)
    tt, ts = mask.sum(), (o == "stop").sum()
    with np.errstate(divide="ignore", invalid="ignore"):
        r["enr"] = np.where(r["n"] > 0, (r["stop_n"] / ts) / (r["n"] / tt), 0.0)
    return r


class Rand:
    def __init__(self, pnl_by_year):
        self.p, self.c = pnl_by_year, {}

    def dist(self, y, k):
        if (y, k) not in self.c:
            rng = np.random.default_rng(SEED + k + (0 if y == "2025" else 100_000))
            p = self.p[y]
            self.c[(y, k)] = np.array([-p[rng.choice(len(p), k, replace=False)].sum() for _ in range(DRAWS)])
        return self.c[(y, k)]

    def p95(self, y, k):
        return float(np.percentile(self.dist(y, k), 95)) if k > 0 else 0.0

    def pct(self, y, k, V):
        return 100.0 * (self.dist(y, k) < V).mean() if k > 0 else 0.0


def neighbours(ci):
    idx = np.unravel_index(ci, SHAPE)
    out = []
    for a in range(5):
        for d in (-1, 1):
            j = list(idx)
            j[a] += d
            if 0 <= j[a] < SHAPE[a]:
                out.append(int(np.ravel_multi_index(j, SHAPE)))
    return out


NB = None
NBM = None


def picks(st_g, st_s, years_n, ys):
    s = st_g[ys]
    ok = (s["n"] >= 10) & (s["stop_n"] >= 3) & (s["n"] <= 0.30 * years_n[ys])
    res = {}
    if ok.any():
        V = np.where(ok, s["V"], -np.inf)
        res["G1"] = ("g", int(np.argmax(V)))
        Vn = np.where(NBM >= 0, s["V"][np.maximum(NBM, 0)], 0.0)
        plate = (s["V"] + Vn.sum(1)) / (1 + (NBM >= 0).sum(1))
        res["G2"] = ("g", int(np.argmax(np.where(ok, plate, -np.inf))))
    t = st_s[ys]
    oks = (t["n"] >= 10) & (t["stop_n"] >= 3) & (t["n"] <= 0.30 * years_n[ys])
    if oks.any():
        res["S"] = ("s", int(np.argmax(np.where(oks, t["V"], -np.inf))))
    return res


def passes(st, kind, ci, yc, rnd):
    s = st[yc]
    V, n = float(s["V"][ci]), int(s["n"][ci])
    return V > 0 and n > 0 and V >= rnd.p95(yc, n)


def lines(s, ci):
    return " · ".join(f"{LINE[l]} {int(s[f'{l}_n'][ci])} · {s[f'{l}_usd'][ci]:+.0f} $" for l in OUTS3)


def tr_lines(tr):
    return " · ".join(f"{LINE[l]} {sum(e['out'] == l for e in tr)} · {sum(e['pnl'] for e in tr if e['out'] == l):+.0f} $" for l in OUTS3)


def coin_out(col, ev, mask):
    c = collections.defaultdict(float)
    for i in np.where(mask & col)[0]:
        c[ev[i]["sym"]] -= ev[i]["pnl"]
    if not c:
        return 0.0, None
    top = max(c, key=c.get)
    return sum(c.values()) - c[top], top.replace("USDT", "")


def main(mpath, fpath, odir, nshuf=200):
    global NB, NBM
    nshuf = int(nshuf)
    os.makedirs(odir, exist_ok=True)
    ev = sorted([e for e in CB.load(mpath) if e["ev"] == "trade"], key=lambda e: e["t"])
    after = {}
    for r in csv.DictReader(open(fpath, encoding="utf-8")):
        after[(r["sym"], r["t"])] = {k.split(" ")[0]: r[k] for k in r if k.startswith("A")}
    year = np.array([e["year"] for e in ev])
    out = np.array([e["out"] for e in ev])
    pnl = np.array([e["pnl"] for e in ev])
    masks = {y: year == y for y in YEARS}
    years_n = {y: int(masks[y].sum()) for y in YEARS}
    W, D, B, S, C = (arr(ev, k) for k in ("Wb_r_t", "Wb_bps_t", "blink_bids", "sell_burst", "bid_cancel_add"))
    bcut = {p: float(np.nanpercentile(B, p)) for p in AX_P}
    Mg = grid_matrix(W, D, B, S, C, bcut)
    Ms, snames = score_cells(W, D, B, S, C)
    flag = np.array([e["fl"].get("S2") == 1 and e["fl"].get("S7") == 0 and e["fl"].get("S9") == 1 for e in ev])
    NB = [neighbours(ci) for ci in range(Mg.shape[1])]
    NBM = np.full((len(NB), 10), -1, dtype=int)
    for ci, nb in enumerate(NB):
        NBM[ci, :len(nb)] = nb
    rnd = Rand({y: pnl[masks[y]] for y in YEARS})

    def all_stats(o, p):
        return ({y: stats(Mg, p, o, masks[y]) for y in YEARS}, {y: stats(Ms, p, o, masks[y]) for y in YEARS},
                {y: stats(flag[:, None], p, o, masks[y]) for y in YEARS})

    st_g, st_s, st_f = all_stats(out, pnl)
    for y in YEARS:
        FLAG_V[y] = float(st_f[y]["V"][0])
    ST = {"g": st_g, "s": st_s}
    MAT = {"g": Mg, "s": Ms}
    NAME = {"g": grid_name, "s": lambda ci: snames[ci]}

    # ── picks and pass
    P = {}
    for ys, yc in (("2025", "2026"), ("2026", "2025")):
        for typ, (kind, ci) in picks(st_g, st_s, years_n, ys).items():
            st = ST[kind]
            n = int(st[yc]["n"][ci])
            vco, topc = coin_out(MAT[kind][:, ci], ev, masks[yc])
            P[(ys, typ)] = dict(kind=kind, ci=ci, yc=yc, name=NAME[kind](ci), pass_=passes(st, kind, ci, yc, rnd),
                                pct=rnd.pct(yc, n, float(st[yc]["V"][ci])), p95=rnd.p95(yc, n),
                                beats=float(st[yc]["V"][ci]) > FLAG_V[yc], vco=vco, topc=topc)

    # ── null
    rng = np.random.default_rng(NULL_SEED)
    null = collections.Counter()
    for _ in range(nshuf):
        o2, p2 = out.copy(), pnl.copy()
        for y in YEARS:
            ii = np.where(masks[y])[0]
            perm = rng.permutation(ii)
            o2[ii], p2[ii] = out[perm], pnl[perm]
        g2, s2, _ = all_stats(o2, p2)
        ST2 = {"g": g2, "s": s2}
        res = collections.defaultdict(list)
        for ys, yc in (("2025", "2026"), ("2026", "2025")):
            pk = picks(g2, s2, years_n, ys)
            for typ in ("G1", "G2", "S"):
                if typ in pk:
                    kind, ci = pk[typ]
                    res[typ].append(passes(ST2[kind], kind, ci, yc, rnd))
                else:
                    res[typ].append(False)
        for typ, v in res.items():
            null[(typ, "one")] += any(v)
            null[(typ, "both")] += all(v)

    # ── tables
    md = ["# TK-940 sharper S2 + S9 core — grid + score, pick on one year, confirm on the other (generated by tools/p42/tk940/sharp.py)", "",
          f"Trades 575: 2025 {years_n['2025']} (stops {int((out[masks['2025']] == 'stop').sum())}), 2026 {years_n['2026']} "
          f"(stops {int((out[masks['2026']] == 'stop').sum())}). Cells: grid {Mg.shape[1]} + score {Ms.shape[1]} = {Mg.shape[1] + Ms.shape[1]}. "
          f"Blink cuts (pooled trade percentiles): " + ", ".join(f"p{p} {bcut[p]:.4f}" for p in AX_P) + ".",
          "", f"TK-938 flag «S2 & not S7 & S9»: 2025 {lines(st_f['2025'], 0)} · V {FLAG_V['2025']:+.0f} $; 2026 {lines(st_f['2026'], 0)} · V {FLAG_V['2026']:+.0f} $.",
          "", "## Picks (prereg) and the pass", "",
          "| select → confirm | pick | rule | selection year: three lines · V | confirmation year: three lines · V | random pct (95th $) | pass | beats TK-938 | V w/o top coin |",
          "|---|---|---|---|---|---|---|---|---|"]
    for (ys, typ), r in P.items():
        st = ST[r["kind"]]
        ci, yc = r["ci"], r["yc"]
        md.append(f"| {ys} → {yc} | {typ} | {r['name']} | {lines(st[ys], ci)} · **{st[ys]['V'][ci]:+.0f} $** | {lines(st[yc], ci)} · "
                  f"**{st[yc]['V'][ci]:+.0f} $** | {r['pct']:.1f} ({r['p95']:+.0f} $) | {'yes' if r['pass_'] else 'no'} | "
                  f"{'yes' if r['beats'] else 'no'} | {r['vco']:+.0f} $ (w/o {r['topc']}) |")
    md += ["", f"Null ({nshuf} within-year shuffles of out + pnl): " + "; ".join(
        f"{t} passes ≥ 1 direction {null[(t, 'one')]} ({100 * null[(t, 'one')] / nshuf:.1f} %), both {null[(t, 'both')]} "
        f"({100 * null[(t, 'both')] / nshuf:.1f} %)" for t in ("G1", "G2", "S")), ""]

    # top 10 distinct per direction
    allc = [("g", ci) for ci in range(Mg.shape[1])] + [("s", ci) for ci in range(Ms.shape[1])]
    for ys, yc in (("2025", "2026"), ("2026", "2025")):
        md += [f"## Top 10 distinct (Jaccard < 0,7) selected on {ys} → confirmed on {yc}", "",
               f"| rule | {ys}: three lines · V | {yc}: three lines · V | enr {yc} | random pct | pass | beats TK-938 |", "|---|---|---|---|---|---|---|"]
        cand = []
        for kind, ci in allc:
            s = ST[kind][ys]
            if s["n"][ci] >= 10 and s["stop_n"][ci] >= 3 and s["n"][ci] <= 0.30 * years_n[ys]:
                cand.append((float(s["V"][ci]), kind, ci))
        cand.sort(key=lambda z: -z[0])
        kept = []
        for V, kind, ci in cand:
            a = MAT[kind][masks[ys], ci]
            if all((a & b).sum() / max((a | b).sum(), 1) < 0.7 for b in (MAT[k2][masks[ys], c2] for k2, c2 in kept)):
                kept.append((kind, ci))
                st = ST[kind]
                n = int(st[yc]["n"][ci])
                Vc = float(st[yc]["V"][ci])
                md.append(f"| {NAME[kind](ci)} | {lines(st[ys], ci)} · **{V:+.0f} $** | {lines(st[yc], ci)} · **{Vc:+.0f} $** | "
                          f"{st[yc]['enr'][ci]:.1f} | {rnd.pct(yc, n, Vc):.0f} | {'yes' if passes(st, kind, ci, yc, rnd) else 'no'} | "
                          f"{'yes' if Vc > FLAG_V[yc] else 'no'} |")
                if len(kept) == 10:
                    break
        md.append("")

    # both-years list
    md += ["## Both years positive (labelled: both years used for selection) — ranked by min(V 2025, V 2026)", ""]
    rows = []
    for kind, ci in allc:
        a, b = ST[kind]["2025"], ST[kind]["2026"]
        if a["V"][ci] > 0 and b["V"][ci] > 0 and a["stop_n"][ci] >= 2 and b["stop_n"][ci] >= 2:
            rows.append((min(a["V"][ci], b["V"][ci]), kind, ci))
    rows.sort(key=lambda z: -z[0])
    nb = sum(1 for _, kind, ci in rows if ST[kind]["2025"]["V"][ci] > FLAG_V["2025"] and ST[kind]["2026"]["V"][ci] > FLAG_V["2026"])
    md += [f"Cells with V > 0 and ≥ 2 stops cut in both years: {len(rows)} of {len(allc)}; beating the TK-938 flag in both years: {nb}.", "",
           "| rule | 2025: three lines · V | 2026: three lines · V | pct 2025 / 2026 | beats TK-938 both |", "|---|---|---|---|---|"]
    kept = []
    for _, kind, ci in rows:
        a = MAT[kind][:, ci]
        if all((a & b).sum() / max((a | b).sum(), 1) < 0.7 for b in (MAT[k2][:, c2] for k2, c2 in kept)):
            kept.append((kind, ci))
            s5, s6 = ST[kind]["2025"], ST[kind]["2026"]
            md.append(f"| {NAME[kind](ci)} | {lines(s5, ci)} · **{s5['V'][ci]:+.0f} $** | {lines(s6, ci)} · **{s6['V'][ci]:+.0f} $** | "
                      f"{rnd.pct('2025', int(s5['n'][ci]), float(s5['V'][ci])):.0f} / {rnd.pct('2026', int(s6['n'][ci]), float(s6['V'][ci])):.0f} | "
                      f"{'yes' if s5['V'][ci] > FLAG_V['2025'] and s6['V'][ci] > FLAG_V['2026'] else 'no'} |")
            if len(kept) == 15:
                break
    md.append("")

    # plateau
    md += ["## Plateau of the grid picks", ""]
    done = set()
    for (ys, typ), r in P.items():
        if r["kind"] != "g" or r["ci"] in done:
            continue
        done.add(r["ci"])
        ci = r["ci"]
        nbs = NB[ci]
        md.append(f"**{r['name']}** (pick {typ}, selected on {ys}): axis neighbours {len(nbs)} — " + "; ".join(
            f"{y}: positive {sum(st_g[y]['V'][j] > 0 for j in nbs)} of {len(nbs)}, worst {min(st_g[y]['V'][j] for j in nbs):+.0f} $, "
            f"best {max(st_g[y]['V'][j] for j in nbs):+.0f} $" for y in YEARS))
        md.append("")
        iw, idd, ip, i_s, ic = np.unravel_index(ci, SHAPE)
        for y in YEARS:
            md += [f"V {y} $ (trades / stops), wall multiple × blink percentile at D ≤ {AX_D[idd]} bps, sell burst "
                   f"{'off' if AX_S[i_s] is None else '< ' + str(AX_S[i_s])}, pulled {'off' if AX_C[ic] is None else '≥ ' + str(AX_C[ic])}:", "",
                   "| W \\ blink | " + " | ".join(f"p{p}" for p in AX_P) + " |", "|---|" + "---|" * len(AX_P)]
            for a, w in enumerate(AX_W):
                cells = []
                for b in range(len(AX_P)):
                    j = int(np.ravel_multi_index((a, idd, b, i_s, ic), SHAPE))
                    s = st_g[y]
                    t = f"{s['V'][j]:+.0f} ({int(s['n'][j])}/{int(s['stop_n'][j])})"
                    cells.append(f"**{t}**" if j == ci else t)
                md.append(f"| ≥ {w}× | " + " | ".join(cells) + " |")
            md.append("")

    # money of each distinct pick on the trade line
    md += ["## Money of each pick on the trade line (both years shown; the selection year is in-sample)", ""]
    seen = set()
    for (ys, typ), r in list(P.items()) + [(("both", "TK-938"), dict(kind="f", ci=0, name="TK-938 flag S2 & not S7 & S9"))]:
        key = (r["kind"], r["ci"])
        if key in seen:
            continue
        seen.add(key)
        col = flag if r["kind"] == "f" else MAT[r["kind"]][:, r["ci"]]
        md += [f"### {r['name']} (pick {typ}, selected on {ys})", "",
               "| year | base: three lines · Σ | DD $ (%) · longest days w/o high | with the skip: three lines · Σ | DD $ (%) · longest | skipped: three lines · stop enrichment |",
               "|---|---|---|---|---|---|"]
        for y in YEARS:
            b = [e for e, m in zip(ev, masks[y]) if m]
            hit = col[masks[y]]
            k = [e for e, h in zip(b, hit) if not h]
            s = [e for e, h in zip(b, hit) if h]
            eb, db, lb = curve(b)
            ek, dk, lk = curve(k)
            ns = sum(e["out"] == "stop" for e in s)
            enr = (ns / max(sum(e["out"] == "stop" for e in b), 1)) / (len(s) / len(b)) if s else 0
            md.append(f"| {y} | {tr_lines(b)} · **{eb:+.0f} $** | {db:.0f} $ ({100 * db / 500:.0f} %) · {lb:.0f} | {tr_lines(k)} · **{ek:+.0f} $** | "
                      f"{dk:.0f} $ ({100 * dk / 500:.0f} %) · {lk:.0f} | {tr_lines(s)} · × {enr:.1f} |")
        mon = collections.defaultdict(list)
        for i, e in enumerate(ev):
            mon[e["month"]].append(i)
        md += ["", "Months (base → with the skip, skipped n / stops): " + ", ".join(
            f"{m} {pnl[ii].sum():+.0f} → {pnl[ii][~col[ii]].sum():+.0f} ({int(col[ii].sum())}/{int((col[ii] & (out[ii] == 'stop')).sum())})"
            for m, ii in sorted((m, np.array(v)) for m, v in mon.items())), ""]
        md += ["| when (GMT+4) | coin | outcome | $ | wall × | wall bps | blink | sell burst | pulled/added | A1 | A2 |", "|---|---|---|---|---|---|---|---|---|---|---|"]
        st_hit = 0
        for i in np.where(col)[0]:
            e = ev[i]
            a = after.get((e["sym"], str(e["t"])), {})
            st_hit += a.get("A1") == "1" or a.get("A2") == "1"
            f = lambda v, d=1: "" if np.isnan(v) else f"{v:.{d}f}"  # noqa: E731
            md.append(f"| {e['when']} | {e['sym'].replace('USDT', '')} | {LINE[e['out']]} | {e['pnl']:+.1f} | {f(W[i])} | {f(D[i])} | {f(B[i], 3)} | "
                      f"{f(S[i])} | {f(C[i], 2)} | {a.get('A1', '')} | {a.get('A2', '')} |")
        md += ["", f"Stall above L after R (A1 or A2): {st_hit} of {int(col.sum())} skipped vs all trades "
               f"{sum(after.get((e['sym'], str(e['t'])), {}).get('A1') == '1' or after.get((e['sym'], str(e['t'])), {}).get('A2') == '1' for e in ev)} of {len(ev)}.", ""]

    open(os.path.join(odir, "sharp.md"), "w", encoding="utf-8").write("\n".join(md) + "\n")
    with open(os.path.join(odir, "cells-all.csv"), "w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["rule"] + [f"{y}_{k}" for y in YEARS for k in ("n", "stop_n", "stop_usd", "loss_n", "loss_usd", "win_n", "win_usd", "V")])
        for kind, ci in allc:
            w.writerow([NAME[kind](ci)] + [f"{ST[kind][y][k][ci]:.1f}" for y in YEARS
                                           for k in ("n", "stop_n", "stop_usd", "loss_n", "loss_usd", "win_n", "win_usd", "V")])
    print("\n".join(md[:40]))


if __name__ == "__main__":
    main(*sys.argv[1:])
