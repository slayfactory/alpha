#!/usr/bin/env python3
"""TK-1053 pre-run count (descriptive, NO strategy run, no lever P&L; В-293 MFE / MAE of the far part first).

For the 615 base trades (kb/task/TK-1026/data/trades.csv; `ent` = lot-0 fill ms, `e8` = fill price x1e8) the raw coin path from the lot-0 fill is read under the REAL far-part structure of
TK-1045 F0n / F3n: `fzf -1` (no return exit), own stop S = 6 % above the fill (first print >= fill x 1,06), 24 h cap, no take. Per setup:
  MFE = the deepest print before the structure ends (% of the fill, short: 1 - low / fill), MAE = the print that ends it (stop print above the fill, or the highest print up to the cap);
  the +kR touch (R = 2,5 % of the fill) for k in K_GRID with its time from the fill, and the touch by a print STRICTLY through the level (what the engine's resting far take needs, `fz`);
  after the touch: the further fall (MFE beyond the touch), the rebound (MAE from the touch print), and `hold - take` = (touch price - end price) / fill in % of the far part's notional
  (end = the stop print or the last print inside the cap): the money a held far part gives away / wins against a take at the touch (sum + count, signs split);
  the stop overshoot: stop print above fill x 1,06 (how far the market-exit stop crosses: the MAE tail).
NATR of the setup (the engine's take unit, `fz` is in NATR x 1000 below the entry): fill price minus the first ladder take price (`t_low` 1 NATR) in the base cell's short-orders.csv, lot 0;
`fz` level in % = N x NATR %: the table gives, per N, the level quantiles and the reach before the stop.
Only exposure of the base trades is counted; nothing here reads what a lever would earn.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python mfe_mae53.py <trades.csv> <out dir>   (one process, systemd-run; reads tick days <= 14.11.2026 only)
"""
import csv
import json
import os
import sys

import numpy as np

import ceiling as C
import ev_tape as T

RUN = "/data/tk1024/run"
BASE = "x_e25_cn"
H24 = 24 * 3_600_000
R_PCT = 2.5
S_PCT = 6.0
K_GRID = (4, 5, 6, 8)
N_GRID = (8, 10, 12, 15, 20, 25, 30, 40)       # `fz` in NATR (take unit) below the fill
MONTHS = {"2025": 5.0, "2026": 11.0}


def natr_of_window(w):
    """(sym, level, sig_rel) -> NATR % of the fill (lot 0): (fill - first ladder take) / fill; ladder `t_low 1` = 1 NATR."""
    fill, tk1 = {}, {}
    for r in csv.DictReader(open(f"{RUN}/{w}/{BASE}/short-orders.csv")):
        if r["lot"] != "0":
            continue
        k = (r["sym"], r["level"], r["sig_ms"])
        if r["role"] == "e1" and r["event"] == "fill":
            fill[k] = int(r["px_e8"])
        elif r["role"] == "take1" and r["event"] == "place":
            tk1[k] = int(r["px_e8"])
    return {k: 100.0 * (fill[k] - tk1[k]) / fill[k] for k in fill if k in tk1 and fill[k] > 0}


def first_idx(pl, thr, ge, lo=0, hi=None):
    seg = pl[lo:hi]
    m = (seg >= thr) if ge else (seg <= thr)
    return lo + int(np.argmax(m)) if m.any() else -1


def first_idx_lt(pl, thr, lo=0, hi=None):
    seg = pl[lo:hi]
    m = seg < thr
    return lo + int(np.argmax(m)) if m.any() else -1


def one(pl, tl, a, e, natr):
    """pl, tl: prints from the fill to fill + 24 h. Returns the record of one setup."""
    if len(pl) == 0:
        return None
    i_s = first_idx(pl, e * (1 + S_PCT / 100), True)
    i_end = i_s if i_s >= 0 else len(pl) - 1
    life = pl[: i_end + 1]
    rec = dict(stopped=int(i_s >= 0), mfe=100.0 * (1 - life.min() / e), mae=100.0 * (pl[i_end] / e - 1) if i_s >= 0 else 100.0 * (life.max() / e - 1),
               life_min=(int(tl[i_end]) - a) / 60000.0, end_px=int(pl[i_end]))
    for k in K_GRID:
        rec[f"k{k}"] = _touch(pl, tl, a, e, e * (1 - k * R_PCT / 100), i_end)
    if natr:
        rec["natr"] = natr
        for N in N_GRID:
            lv = N * natr / 100.0
            rec[f"N{N}"] = _touch(pl, tl, a, e, e * (1 - lv), i_end) if lv < 0.95 else None
            if rec[f"N{N}"] is not None:
                rec[f"N{N}"]["lvl"] = 100.0 * lv
    return rec


def _touch(pl, tl, a, e, lo, i_end):
    it = first_idx(pl, lo, False, 0, i_end + 1)
    if it < 0:
        return None
    its = first_idx_lt(pl, lo, 0, i_end + 1)
    px_t = int(pl[it])
    post = pl[it: i_end + 1]
    return dict(t_min=(int(tl[it]) - a) / 60000.0, strict=int(its >= 0), strict_t_min=((int(tl[its]) - a) / 60000.0 if its >= 0 else None),
                more=100.0 * (px_t - post.min()) / e,                 # further fall beyond the touch print, % of fill
                reb=100.0 * (post.max() / px_t - 1),                  # rebound from the touch print
                hold_minus_take=100.0 * (px_t - int(pl[i_end])) / e,  # held to the end (stop print / cap print) minus take at the touch print, % of the far part's notional
                ended_stop=int(pl[i_end] >= e * (1 + S_PCT / 100)))


def q(a, ps=(5, 25, 50, 75, 90, 95)):
    a = np.asarray(a, float)
    return [float(np.percentile(a, p)) for p in ps] if len(a) else [float("nan")] * len(ps)


def main(trades_csv, out):
    os.makedirs(out, exist_ok=True)
    rows = list(csv.DictReader(open(trades_csv)))
    ncache, res = {}, []
    for j, r in enumerate(rows):
        w = r["w"]
        if w not in ncache:
            ncache[w] = natr_of_window(w)
        key = (r["sym"], r["level"], str(int(r["sig"]) - T.ms_of(T.WINDOWS[w][0])))
        a, e = int(r["ent"]), int(r["e8"])
        base = dict(j=j, per=r["period"], mo=r["mo"], sym=r["sym"], kind=r["kind"], pnl=float(r["pnl_pct"]), full=int(r["h24_full"]))
        st = C.STORES[r["period"]]
        tt, pp, _v, _b, _okd = st.span(r["sym"], a, a + H24)
        i0 = int(np.searchsorted(tt, a, "left"))
        rec = one(pp[i0:], tt[i0:], a, e, ncache[w].get(key)) if len(tt) else None
        base["rec"] = rec
        res.append(base)
    json.dump(res, open(os.path.join(out, "mfe_mae_raw.json"), "w"), default=float)
    report(res, out)


def report(res, out):
    P_ = []
    P = P_.append
    full = [x for x in res if x["full"] and x["rec"]]
    P("# TK-1053 pre-run count: MFE / MAE of the far part under the F-structure (fzf -1, own stop 6 %, 24 h cap, no take) on the 615 base trades (descriptive, seen data, no lever P&L)\n")
    P(f"Base trades {len(res)}; complete 24 h windows with prints {len(full)} (2025 {sum(1 for x in full if x['per'] == '2025')}, 2026 {sum(1 for x in full if x['per'] == '2026')}). "
      f"NATR joined for {sum(1 for x in full if 'natr' in x['rec'])} of them. R = 2,5 % of the lot-0 fill. Percent = of the fill (the far part's own notional).\n")
    P("## A. MFE / MAE of the far part (% of the fill; quantiles p5 / p25 / p50 / p75 / p90 / p95)\n")
    P("| year | n | stopped at 6 % n (share) | cap n | MFE quantiles | MAE quantiles | stop print above 6 % overshoot (stopped; p50 / p90 / max, pp over 6 %) | life min (p25 / p50 / p75) |")
    P("|---|---|---|---|---|---|---|---|")
    for per in ("2025", "2026", "all"):
        X = [x["rec"] for x in full if per == "all" or x["per"] == per]
        st = [x for x in X if x["stopped"]]
        ov = [x["mae"] - S_PCT for x in st]
        P(f"| {per} | {len(X)} | {len(st)} ({100 * len(st) / max(1, len(X)):.0f} %) | {len(X) - len(st)} | " + " / ".join(f"{v:.1f}" for v in q([x['mfe'] for x in X])) +
          " | " + " / ".join(f"{v:.1f}" for v in q([x['mae'] for x in X])) + " | " + (f"{np.percentile(ov, 50):.2f} / {np.percentile(ov, 90):.2f} / {max(ov):.1f}" if ov else "-") +
          " | " + " / ".join(f"{v:.0f}" for v in q([x['life_min'] for x in X], (25, 50, 75))) + " |")
    P("\nThe tail asymmetry (В-293): MFE is capped by the path's own dump, MAE is capped only by the stop; MFE >= 15 % n vs stopped n above.\n")
    P("## B. Reach of the +kR take under the structure (touch before the stop and the cap), by year; strict = a print strictly through the level exists (a resting far take needs it)\n")
    P("| k | level % of fill | reach n | 2025 · 2026 | per year (x12/16) | strict-through n | median touch min after fill (p25 / p75) | hold-to-end minus take at the touch: sum % of far notional (n up · n down) 2025 / 2026 | further fall beyond the touch p50 / p90 | rebound from the touch p50 / p90 | ended by stop after the touch n |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    for k in K_GRID:
        key = f"k{k}"
        T_ = [(x["per"], x["rec"][key]) for x in full if x["rec"].get(key)]
        y = {p: [t for pp_, t in T_ if pp_ == p] for p in ("2025", "2026")}
        n = len(T_)
        allt = [t for _, t in T_]
        hm = {p: [t["hold_minus_take"] for t in y[p]] for p in y}
        def sg(v):
            return f"{sum(v):+.1f} ({sum(1 for z in v if z > 0)} · {sum(1 for z in v if z <= 0)})"
        P(f"| {k} | {k * R_PCT:.1f} | {n} | {len(y['2025'])} · {len(y['2026'])} | {n * 12 / 16:.1f} | {sum(t['strict'] for t in allt)} | "
          f"{np.median([t['t_min'] for t in allt]):.0f} ({np.percentile([t['t_min'] for t in allt], 25):.0f} / {np.percentile([t['t_min'] for t in allt], 75):.0f}) | {sg(hm['2025'])} / {sg(hm['2026'])} | "
          f"{np.percentile([t['more'] for t in allt], 50):.1f} / {np.percentile([t['more'] for t in allt], 90):.1f} | {np.percentile([t['reb'] for t in allt], 50):.1f} / {np.percentile([t['reb'] for t in allt], 90):.1f} | {sum(t['ended_stop'] for t in allt)} |")
    P("\n## C. The engine's own far take `fz` (NATR x 1000 below the fill): level % = N x NATR %, reach under the structure\n")
    nat = [x["rec"]["natr"] for x in full if "natr" in x["rec"]]
    P(f"NATR % of the fill (n {len(nat)}): p5 / p25 / p50 / p75 / p90 / p95 = " + " / ".join(f"{v:.2f}" for v in q(nat)) + "\n")
    P("| N (NATR) | level % of fill p10 / p50 / p90 | reach n | 2025 · 2026 | per year (x12/16) | strict-through n | median touch min |")
    P("|---|---|---|---|---|---|---|")
    for N in N_GRID:
        key = f"N{N}"
        L = [x["rec"][key]["lvl"] for x in full if x["rec"].get(key)]
        T_ = [(x["per"], x["rec"][key]) for x in full if x["rec"].get(key) and "t_min" in x["rec"][key]]
        y = {p: [t for pp_, t in T_ if pp_ == p] for p in ("2025", "2026")}
        n = len(T_)
        allt = [t for _, t in T_]
        # level quantiles over ALL setups with natr (the level every setup would have), not only the touched
        allL = [N * x["rec"]["natr"] for x in full if "natr" in x["rec"]]
        P(f"| {N} | {np.percentile(allL, 10):.1f} / {np.percentile(allL, 50):.1f} / {np.percentile(allL, 90):.1f} | {n} | {len(y['2025'])} · {len(y['2026'])} | {n * 12 / 16:.1f} | {sum(t['strict'] for t in allt)} | "
          f"{(np.median([t['t_min'] for t in allt]) if allt else float('nan')):.0f} |")
    open(os.path.join(out, "mfe_mae.md"), "w").write("\n".join(P_) + "\n")
    print("\n".join(P_))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
