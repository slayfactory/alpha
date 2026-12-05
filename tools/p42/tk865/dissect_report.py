#!/usr/bin/env python3
"""TK-865 phase 1 report: tables from <dir>/lots.csv (dissect.py). Money at lev 5 (2 500 $ position): engine $ × 5; % of the 500 $ margin = $ / 5.

  /data/tk592/venv/bin/python dissect_report.py <dir> [F %]       prints markdown (the far part = F % of each lot's notional, default 25)
"""
from __future__ import annotations

import sys

import numpy as np
import pandas as pd

LEV = 5.0
FEE_T, FEE_M, REFUND = 3.5e-4, 1.4e-4, 0.9
NATR_X = [5.0, 7.5, 10.0, 15.0, 20.0, 25.0]
PCT_X = [5.0, 8.0, 10.0, 15.0, 20.0]


def q(s, ps=(0.1, 0.25, 0.5, 0.75, 0.9, 0.99)):
    return " · ".join(f"p{int(p * 100)} {s.quantile(p):.2f}" for p in ps) + f" · max {s.max():.2f}"


def far_delta(L, col, e_ref_x, F, mode):
    """Δ net $ (engine, lev 1) per lot of moving the far part f = min(F·N, exit leg) from the base final leg to the far rule.
    mode 'life': X reached inside the base life -> exits at X (maker); else unchanged.
    mode 'run' : the far part is free of the base exit: X reached before the stop within H -> X (maker); else the stop was hit -> stop price; else the horizon price."""
    f = np.minimum(F * L["size"], L["exit_sz"])
    exit_s = (L["exit_ms"] - L["ent_ms"]) / 1000.0
    t = L[col]
    reached = t >= 0
    if mode == "life":
        use = reached & (t <= exit_s) & (f > 0)
        far_px = e_ref_x
        fee_far = FEE_M
    else:
        use = f > 0
        stop_px = L["e_ref"] * (1 + L["stop_pct"] / 100.0)
        far_px = np.where(reached, e_ref_x, np.where(L["stop_hit"] == 1, stop_px, L["end_px"]))
        fee_far = np.where(reached, FEE_M, FEE_T)
    d = f * (L["exit_px"] - far_px) / L["e_px"] + f * REFUND * (FEE_T - fee_far)
    return np.where(use, d, 0.0), use


def main(d, F=25.0):
    F = F / 100.0
    L = pd.read_csv(f"{d}/lots.csv")
    L["exit_s"] = (L["exit_ms"] - L["ent_ms"]) / 1000.0
    L["natr_mfe"] = L["mfe_life_pct"] / L["natr_pct"]
    L["natr_full"] = L["mfe_full_pct"] / L["natr_pct"]
    T = L.groupby("trade").agg(net=("net", "sum"), month=("month", "first"), sym=("sym", "first"), lots=("lot", "count"), stop=("kind", lambda s: int((s == "stop").any())),
                               trail=("kind", lambda s: int((s == "trail").any())), mfe=("mfe_life_pct", "max"), natr=("natr_pct", "first")).reset_index()
    T["cls"] = np.where(T["stop"] == 1, "stop", np.where(T["net"] > 0, "win", "loss"))
    L = L.merge(T[["trade", "cls"]], on="trade")
    out = []
    P = out.append
    P(f"## Base (engine rows /data/tk861/b25, 01.01–05.12), lev 5\n\n{len(T)} trades, {len(L)} lots; Σ ${T.net.sum() * LEV:,.2f} ({T.net.sum() * LEV / 5:.1f} % of margin).\n")
    P("| class | n | Σ $ | avg $ |\n|---|---|---|---|")
    for c in ("stop", "win", "loss"):
        s = T[T.cls == c]
        P(f"| {c} | {len(s)} | {s.net.sum() * LEV:+.2f} | {s.net.mean() * LEV:+.2f} |")
    P(f"| all | {len(T)} | {T.net.sum() * LEV:+.2f} | {T.net.mean() * LEV:+.2f} |\n")
    P("Exit kind per lot: " + ", ".join(f"{k} {v}" for k, v in L.kind.value_counts().items()) + ".\n")
    P("Base ladder: lots by number of takes filled (0…8 of 8; take 8 = 5 NATR, 6.25 % of the lot each):\n")
    P("| takes | " + " | ".join(str(k) for k in range(9)) + " |\n|" + "---|" * 10)
    c = L.takes.value_counts()
    P("| lots | " + " | ".join(str(int(c.get(k, 0))) for k in range(9)) + " |\n")
    P(f"NATR of the lots: {q(L.natr_pct)} (%). Stop distance 2.5 % = {2.5 / L.natr_pct.median():.1f} NATR at the median NATR; base far take 5 NATR = {5 * L.natr_pct.median():.2f} % (median), {q(5 * L.natr_pct)}.\n")
    P("### МПП inside the base life (per lot)\n")
    for c_ in ("all", "win", "loss", "stop"):
        s = L if c_ == "all" else L[L.cls == c_]
        P(f"- {c_} (n lots {len(s)}): МПП % {q(s.mfe_life_pct)}; in NATR {q(s.natr_mfe)}; time to МПП, s: {q(s.t_mfe_life_s)}")
    P(f"\nLife of a lot, s: {q(L.exit_s)}; trade duration p90 {L.exit_s.quantile(0.9) / 60:.1f} min.\n")
    P("### МПП over the full horizon (until the hard stop hit or 24 h; the stop hit is excluded), per lot\n")
    P(f"- all: % {q(L.mfe_full_pct)}; NATR {q(L.natr_full)}; time to max, min: {q(L.t_mfe_full_s / 60)}")
    P(f"- hard stop hit within 24 h: {int(L.stop_hit.sum())} of {len(L)} lots ({L.stop_hit.mean() * 100:.0f} %); after the exit of the lot: МПП after the base exit, %: {q(L.post_mfe_pct)}\n")
    # reach table
    P("### Far target X: how many lots reach it (first passage of the tape from the lot entry; reach strictly through, before the hard stop, ≤ 24 h)\n")
    P(f"Far part = {F * 100:.0f} % of the lot (min with the final leg). Δ$ at lev 5 vs the base; 'life' = X inside the base life, the far part leaves at X (maker), else the base exit; 'run' = the far part is free of the base exit, "
      "X (maker) / the stop price / the horizon price.\n")
    P("| X | dist % (median) | reach in life | reach after exit | stop first | horizon | Δ$ life | months ± | Δ$ run | months ± | run w/o best trade |\n|---|---|---|---|---|---|---|---|---|---|---|")
    rows = [(f"{x:g} NATR" + (" (base take 8)" if x == 5 else f" (×{x / 5:g})"), f"tN{x:g}_s", L["e_ref"] * (1 - x * L["natr_pct"] / 100.0), x * L["natr_pct"].median()) for x in NATR_X]
    rows += [(f"{x:g} %", f"tP{x:g}_s", L["e_ref"] * (1 - x / 100.0), x) for x in PCT_X]
    best = {}
    for lab, col, xpx, dist in rows:
        t = L[col]
        inlife = ((t >= 0) & (t <= L.exit_s)).sum()
        after = ((t > L.exit_s)).sum()
        stopf = ((t < 0) & (L.stop_hit == 1)).sum()
        hor = ((t < 0) & (L.stop_hit == 0)).sum()
        dl, ul = far_delta(L, col, xpx, F, "life")
        dr, ur = far_delta(L, col, xpx, F, "run")
        L["_dl"], L["_dr"] = dl, dr
        mt = L.groupby("trade")[["_dl", "_dr"]].sum().join(T.set_index("trade")["month"])
        mm = mt.groupby("month")[["_dl", "_dr"]].sum()
        sl = f"{(mm._dl > 0).sum()}+ / {(mm._dl < 0).sum()}− / {(mm._dl == 0).sum()}0"
        sr = f"{(mm._dr > 0).sum()}+ / {(mm._dr < 0).sum()}−"
        wb = (mt._dr.sum() - mt._dr.max()) * LEV
        P(f"| {lab} | {dist:.2f} | {inlife} | {after} | {stopf} | {hor} | {dl.sum() * LEV:+.1f} | {sl} | {dr.sum() * LEV:+.1f} | {sr} | {wb:+.1f} |")
        best[lab] = (L["_dr"].copy())
    # by class
    P("\n### Reach by trade class (lots), X in NATR\n")
    P("| class | lots | " + " | ".join(f"≥{x:g} in life / ever" for x in NATR_X) + " |\n|---|---|" + "---|" * len(NATR_X))
    for c_ in ("win", "loss", "stop"):
        s = L[L.cls == c_]
        cells = []
        for x in NATR_X:
            t = s[f"tN{x:g}_s"]
            cells.append(f"{int(((t >= 0) & (t <= s.exit_s)).sum())} / {int((t >= 0).sum())}")
        P(f"| {c_} | {len(s)} | " + " | ".join(cells) + " |")
    # not reached
    P("\n### Lots that do NOT reach X (before the stop within 24 h): what the price did\n")
    P("| X | lots | max reach NATR (p50 / p90 / max) | time to max, min (p50 / p90) | giveback МПП→base exit, NATR (p50 / p90) | base exit kind |\n|---|---|---|---|---|---|")
    for x in (5.0, 10.0, 15.0, 25.0):
        s = L[L[f"tN{x:g}_s"] < 0]
        gb = ((s.exit_px - s.e_ref * (1 - s.mfe_life_pct / 100.0)) / s.e_ref * 100.0) / s.natr_pct
        P(f"| {x:g} NATR | {len(s)} | {s.natr_full.quantile(.5):.2f} / {s.natr_full.quantile(.9):.2f} / {s.natr_full.max():.2f} | {(s.t_mfe_full_s / 60).quantile(.5):.1f} / {(s.t_mfe_full_s / 60).quantile(.9):.1f} | "
          f"{gb.quantile(.5):.2f} / {gb.quantile(.9):.2f} | " + ", ".join(f"{k} {v}" for k, v in s.kind.value_counts().items()) + " |")
    # per-month base
    P("\n### Base per month (trades, Σ $ lev 5)\n")
    mm = T.groupby("month").agg(n=("net", "size"), s=("net", "sum"))
    P("| month | n | Σ $ |\n|---|---|---|")
    for m, r in mm.iterrows():
        P(f"| {m} | {int(r.n)} | {r.s * LEV:+.1f} |")
    print("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 25.0)
