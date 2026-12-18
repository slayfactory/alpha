#!/usr/bin/env python3
"""TK-1125 round-2 P7b (turbo-critic record spec v3 §6 row P7, read on the GATED base): R3's cap and the arm A3 on R0's gate cell (approach share >= 0.33 on 10 / 60 s, the E1 centre exit, live), at the four grid phases (0 / 250 / 500 / 750 ms), one capital per coin, read with the record's §1.2 tail rule and its null. Tables stage.

Inputs  <p7b dir>: run-grid-p7-ph<P>.npz (`wick_p7.py` with P7_CELLS = the gated cells of `cells.txt`, P3's 1-s marks),
        <p1 dir>: run-ph<P>.npz of P1 (the blind check: L0 / L1 are P1's stored E1 base and R0's gate cell fill by fill),
        <wick-only dir>/e1-exit-grid/base-per-coin.csv (the one capital per coin: the E1 base's, phase 0).
Usage:  python wick_p7b_agg.py <p7b dir> <p1 dir> <wick-only dir> <out dir>      (numpy + pandas; the library pieces are `wick_p1r2_agg.py`'s and `wick_p7_agg.py`'s)

Definitions (fixed here BEFORE the numbers were read; every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered)
  base        L1 = R0's gate cell = the E1 ladder (W10 s, own p15 floor, one order per price across windows, the live centre exit) with the gate share >= 0.33 on 10 / 60 s; L0 = the same ladder without the gate (the E1 base).
              A cell = L1 + the cap (n same-side positions of the coin open across windows; `cap N` = the refused rung re-armed at the next decision second, `capdrop` = the refused fill dropped, R3's flag model) or + re-entry (a) (`reon`, a MEASURED column only,
              never a recommended cell) or + the arm A3 (`armWmKk` = armed W minutes after K known wicks, the selector's own knob).
  capital     one per coin: the E1 base's (phase 0, 56 coins); a coin outside it keeps the largest own capital over all cells and phases (column cap_src). All % are of it; «own» columns are of the cell's own capital.
  marks       P3: every open position marked at each 1-s close; the largest drawdown of the marked equity and of the realised equity on the same grid, per coin, in % of the capital.
  tail rule   (record §1.2) per cell and phase, against L1 of the SAME phase and the episode-level random refusal of L1 at the cell's own fill share q = 1 - fills(cell) / fills(L1) (1 000 draws, seed 7; a second reading drops fills): (i) episodes worse than -2 % of the
              coin's capital, (ii) the sum of the ten worst episodes (a loss, pp), without the excluded coin, (iii) the book's drawdown in % of the book's own capital. The excluded coin: UAI (comparable with P1) AND L1's worst coin of that phase by realised drawdown
              (LYN / PTB / Q / PTB). «LOWER» = below the null's p5 on (i) or (ii). The cost column: ex-UAI money against the same null's p95. The same rule against L0 (the ungated reference of the record: «against the ungated reference of the same month AND against
              the episode-level random refusal») is a second reading. A cell with MORE fills than its reference (q <= 0: re-entry, the 72-h arm) has no null: tabled against the reference, marked «no null».
  Reading (mine, written before the numbers) per cell, counts over the four phases:
              BELOW R0'S TAIL      realised AND marked largest drawdown strictly below L1's at 4 of 4 phases (the thesis: the tail below the gate cell's 13.7 - 15.7 %);
              CUTS THE TAIL        BELOW R0'S TAIL AND LOWER by the episode null against L1 at 4 of 4 phases on both exclusions (below a random refusal of the gated base, not only fewer fills);
              ONLY ADDS MONEY      money above the null's p95 at >= 3 of 4 phases and not LOWER at >= 3;  EQUAL TO L1 = the same fills as L1 at all four phases (the cap / arm never binds);  otherwise «mixed».
              The money column beside it (never a gate): ex-UAI money in % of L1 of the same phase, and whether it stays >= 90 % at all four phases (R3's bar, a comparison line, not a pass bar).
  Looks: 17 non-control cells x 4 phases x 2 exclusions x 2 statistics against a one-sided p5: a chance LOWER is expected in about 5 % of looks; a count of 1 - 2 of 4 is inside that. A count on one month, a direction, not a closure.
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as P1
import wick_p7_agg as P7
from wick_e1_metrics import coin_metrics, POS, MS0, MS1

P7D, P1D, ROOT, OUT = sys.argv[1:5] if __name__ == "__main__" else (None,) * 4
P7.P7D, P7.P1D, P7.ROOT = P7D, P1D, ROOT
PH = P7.PH
UAI = "UAIUSDT"
L0, L1 = P7.L0, P7.L1
HEAVY6 = P1.HEAVY6
f1, f2, md, short = P7.f1, P7.f2, P7.md, P7.short


def capital(runs, base):
    cap_base = base.capital.astype(float).to_dict()
    cap, src = {}, {}
    for s in sorted(set().union(*[set(d.sym.unique()) for d in runs.values()])):
        if s in cap_base:
            cap[s], src[s] = cap_base[s], "base"
        else:
            own = 0.0
            for d in runs.values():
                g = d[d.sym == s]
                if len(g):
                    own = max(own, coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
            cap[s], src[s] = own, "own"
    return cap, src


def summarise(runs, mtm, cfgs, cap, cap_src):
    PC, SUM, EPS = [], [], []
    for ph in PH:
        ex1 = float((POS * runs[(ph, L1)].net[runs[(ph, L1)].sym != UAI] / 1e4).sum())
        ex0 = float((POS * runs[(ph, L0)].net[runs[(ph, L0)].sym != UAI] / 1e4).sum())
        for key in cfgs:
            d = runs[(ph, key)]
            t = P1.per_coin_table(d, cap, cap_src)
            m = mtm[(ph, key)]
            t["dd_mtm_pct"] = [m[c][0] / cap[c] * 100 if c in m else np.nan for c in t.coin]
            t["dd_real_grid_pct"] = [m[c][1] / cap[c] * 100 if c in m else np.nan for c in t.coin]
            t["dd_own_pct"] = [coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["max_dd_pct"] for _, g in d.groupby("sym")]
            t.insert(0, "cell", key)
            t.insert(0, "phase_ms", ph)
            PC.append(t)
            ep = P1.episodes(d, cap)
            EPS += [(ph, key, sym, t0, pct, n) for sym, t0, pct, n in ep]
            usd = POS * d.net.to_numpy() / 1e4
            bcap, bdd = P1.book_dd(d.t_in.to_numpy(), d.t_out.to_numpy(), usd)
            eu = (d.sym != UAI).to_numpy()
            tt = t.set_index("coin")
            top = tt.max_dd_pct.sort_values(ascending=False)
            tu = tt.drop(index=UAI, errors="ignore").max_dd_pct.sort_values(ascending=False)
            tm = tt.dd_mtm_pct.sort_values(ascending=False)
            to = tt.dd_own_pct.sort_values(ascending=False)
            epa = np.array([e[2] for e in ep])
            epu = np.array([e[2] for e in ep if e[0] != UAI])
            money_u = float(usd[eu].sum())
            SUM.append(dict(phase_ms=ph, cell=key, fills=len(d), coins=d.sym.nunique(), same_fills_as_L1=bool(P1.keyset(d) == P1.keyset(runs[(ph, L1)])),
                            dd_max=top.iloc[0], dd_coin=top.index[0], dd_2=top.iloc[1], dd_2_coin=top.index[1], dd_max_exUAI=tu.iloc[0], dd_exUAI_coin=tu.index[0],
                            dd_mtm_max=tm.iloc[0], dd_mtm_coin=tm.index[0], dd_own_max=to.iloc[0], dd_own_coin=to.index[0], coins_dd_gt10=int((top > 10).sum()),
                            money_usd=float(usd.sum()), money_exUAI_usd=money_u, money_pct_L1_same_phase=money_u / ex1 * 100, money_pct_L0_same_phase=money_u / ex0 * 100,
                            eps=len(ep), eps_lt2=int((epa < -2).sum()), eps_lt2_exUAI=int((epu < -2).sum()), eps_lt5=int((epa < -5).sum()),
                            worst10_loss_pp=-float(np.sort(epa)[:10].sum()), worst10_loss_pp_exUAI=-float(np.sort(epu)[:10].sum()), worst_ep_pct=float(epa.min()),
                            book_cap_usd=bcap, book_dd_usd=bdd, book_dd_pct=bdd / bcap * 100 if bcap else np.nan, net_total_pct_of_capital=float(tt.net_pct.sum())))
    return pd.concat(PC, ignore_index=True), pd.DataFrame(SUM), EPS


def nulls(runs, cfgs, cap, SUM):
    NL = []
    for ph in PH:
        for key in cfgs:
            if key in (L0, L1):
                continue
            for ref_key in (L1, L0):
                refd, d = runs[(ph, ref_key)], runs[(ph, key)]
                q = 1.0 - len(d) / len(refd)
                if q <= 1e-12 or len(d) == 0:
                    NL.append(dict(phase_ms=ph, cell=key, ref=ref_key, excl="-", mode="none", q=q, stat="no null (no fewer fills than the reference)", obs=np.nan, p5=np.nan, p50=np.nan, p95=np.nan, share_draws_at_least_as_good=np.nan))
                    continue
                ref, obs = P1.Ref(refd, cap), P1.Ref(d, cap)
                worst = SUM[(SUM.phase_ms == ph) & (SUM.cell == ref_key)].dd_coin.iloc[0]
                for excl in dict.fromkeys([UAI, worst]):
                    ref.iuai = ref.coins.index(excl) if excl in ref.coins else -1
                    obs.iuai = obs.coins.index(excl) if excl in obs.coins else -1
                    o = obs.stat(np.ones(obs.n))
                    for mode in ("episode", "fill"):
                        S = P1.null_draws(ref, q, mode)
                        for j, nm in enumerate(P1.STAT):
                            col = S[:, j]
                            better = (col >= o[j]).mean() if nm == "ex-UAI money $" else (col <= o[j]).mean()
                            NL.append(dict(phase_ms=ph, cell=key, ref=ref_key, excl=excl, mode=mode, q=q, stat=nm, obs=o[j], p5=np.percentile(col, 5), p50=np.percentile(col, 50), p95=np.percentile(col, 95), share_draws_at_least_as_good=better))
    return pd.DataFrame(NL)


def lower_counts(NL, SUM, key, ref_key, mode):
    out = {}
    for exk in ("UAI", "worst"):
        cnt, tot = 0, 0
        for ph in PH:
            g = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL.ref == ref_key) & (NL["mode"] == mode)]
            if not len(g):
                continue
            ex = UAI if exk == "UAI" else SUM[(SUM.phase_ms == ph) & (SUM.cell == ref_key)].dd_coin.iloc[0]
            g = g[g.excl == ex].set_index("stat")
            if not len(g):
                continue
            i_, ii_ = g.loc["episodes < -2 % ex-UAI"], g.loc["ten worst episodes, loss pp ex-UAI"]
            tot += 1
            cnt += int(bool(i_.obs < i_.p5 - 1e-12) or bool(ii_.obs < ii_.p5 - 1e-12))
        out[exk] = (cnt, tot)
    return out


def read_rules(SUM, NL, cfgs):
    rows = []
    for key in cfgs:
        if key in (L0, L1):
            continue
        r = dict(cell=key)
        s = SUM[SUM.cell == key].set_index("phase_ms")
        s1 = SUM[SUM.cell == L1].set_index("phase_ms")
        s0 = SUM[SUM.cell == L0].set_index("phase_ms")
        low = {}
        for ref_key, tag in ((L1, "L1"), (L0, "L0")):
            for mode in ("episode", "fill"):
                for exk, (cnt, tot) in lower_counts(NL, SUM, key, ref_key, mode).items():
                    low[(tag, mode, exk)] = (cnt, tot)
                    r[f"lower_{tag}_{mode}_{exk}"] = f"{cnt} of {tot}" if tot else "no null"
        mc, mt = 0, 0
        for ph in PH:
            g = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL.ref == L1) & (NL["mode"] == "episode") & (NL.excl == UAI) & (NL.stat == "ex-UAI money $")]
            if len(g):
                mt += 1
                mc += int(g.obs.iloc[0] > g.p95.iloc[0] + 1e-9)
        r["money_above_p95_L1"] = f"{mc} of {mt}" if mt else "no null"
        r["dd_real_below_L1"] = f"{int((s.dd_max < s1.dd_max - 1e-9).sum())} of {len(PH)}"
        r["dd_mtm_below_L1"] = f"{int((s.dd_mtm_max < s1.dd_mtm_max - 1e-9).sum())} of {len(PH)}"
        r["dd_real_by_phase"] = " / ".join(f"{x:.1f}" for x in s.dd_max)
        r["dd_mtm_by_phase"] = " / ".join(f"{x:.1f}" for x in s.dd_mtm_max)
        r["dd_real_L1_by_phase"] = " / ".join(f"{x:.1f}" for x in s1.dd_max)
        r["dd_mtm_L1_by_phase"] = " / ".join(f"{x:.1f}" for x in s1.dd_mtm_max)
        r["worst_coin_by_phase"] = " / ".join(short(x) for x in s.dd_coin)
        r["money_pct_L1_by_phase"] = " / ".join(f"{x:.0f}" for x in s.money_pct_L1_same_phase)
        r["fills_by_phase"] = " / ".join(str(int(x)) for x in s.fills)
        r["money_ge_90_all_phases"] = "yes" if (s.money_pct_L1_same_phase >= 90).all() else "no"
        same = bool(s.same_fills_as_L1.all())
        below4 = bool((s.dd_max < s1.dd_max - 1e-9).all() and (s.dd_mtm_max < s1.dd_mtm_max - 1e-9).all())
        ep_ok = all(v[1] > 0 and v[0] == v[1] for (tag, mode, _), v in low.items() if tag == "L1" and mode == "episode")
        low3 = all(v[1] > 0 and v[0] >= 3 for (tag, mode, _), v in low.items() if tag == "L1" and mode == "episode")
        mon3 = mt > 0 and mc >= 3
        nonull = not any(v[1] for (tag, mode, _), v in low.items() if tag == "L1")
        if same:
            lab = "EQUAL TO L1 (the cell never binds)"
        elif nonull:
            lab = "no null (more fills than L1): " + ("BELOW R0'S TAIL" if below4 else "tail not below R0's at 4 of 4")
        elif ep_ok and below4:
            lab = "CUTS THE TAIL"
        elif below4:
            lab = "BELOW R0'S TAIL, not LOWER than a random refusal"
        elif mon3 and not low3:
            lab = "ONLY ADDS MONEY"
        else:
            lab = "mixed"
        r["reading"] = lab
        r["dd_real_at_or_below_L0"] = f"{int((s.dd_max <= s0.dd_max + 1e-9).sum())} of {len(PH)}"
        rows.append(r)
    return pd.DataFrame(rows)


def write_all(PC, SUM, NL, CHK, big, cap, runs, EPS, cap_src, cfgs, base_trades):
    os.makedirs(OUT, exist_ok=True)
    EPSDF = pd.DataFrame(EPS, columns=["phase_ms", "cell", "coin", "t_start_ms", "episode_pct_of_capital", "fills"])
    RD = read_rules(SUM, NL, cfgs)
    PC.to_csv(f"{OUT}/per-coin-phase-cell.csv", index=False, float_format="%.4f")
    SUM.to_csv(f"{OUT}/summary-phase-cell.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{OUT}/null-phase-cell.csv", index=False, float_format="%.4f")
    CHK.to_csv(f"{OUT}/control-check.csv", index=False)
    RD.to_csv(f"{OUT}/reading-by-cell.csv", index=False)
    EPSDF.to_csv(f"{OUT}/episodes.csv.gz", index=False, float_format="%.4f", compression="gzip")
    FL = []
    for ph in PH:
        for key in cfgs:
            d = runs[(ph, key)].copy()
            d.insert(0, "cell", key)
            d.insert(0, "phase_ms", ph)
            FL.append(d)
    pd.concat(FL, ignore_index=True).to_csv(f"{OUT}/fills-by-phase-cell.csv.gz", index=False, float_format="%.6f", compression="gzip")
    S = SUM.copy()
    S["ph"] = S.phase_ms.astype(int)
    S["dd1"] = S.dd_max.map(f1) + " (" + S.dd_coin.map(short) + ")"
    S["ddm"] = S.dd_mtm_max.map(f1) + " (" + S.dd_mtm_coin.map(short) + ")"
    S["ddo"] = S.dd_own_max.map(f1) + " (" + S.dd_own_coin.map(short) + ")"
    S["dd1u"] = S.dd_max_exUAI.map(f1) + " (" + S.dd_exUAI_coin.map(short) + ")"
    S["eps"] = S.eps.astype(int).astype(str) + " / " + S.eps_lt2.astype(int).astype(str) + " / " + S.eps_lt2_exUAI.astype(int).astype(str) + " / " + S.eps_lt5.astype(int).astype(str)
    S["w10"] = S.worst10_loss_pp.map(f1) + " / " + S.worst10_loss_pp_exUAI.map(f1)
    S["book"] = S.book_dd_pct.map(f1)
    S["fills"] = S.fills.astype(int)
    S["coins"] = S.coins.astype(int)
    S["same"] = S.same_fills_as_L1.map(lambda v: "yes" if v else "")
    S["mon"] = S.money_exUAI_usd.map(lambda v: f"{v:.0f}")
    order = {k: i for i, k in enumerate(cfgs)}
    with open(f"{OUT}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P7b: R3's cap and the arm A3 on R0's gate cell (live centre exit), four grid phases (% of the coin's one capital, the E1 base's; $ last)\n\n")
        f.write("Cells: `live-nogate-capnone-reoff` = L0 the E1 base (control); `live-gate0.33-capnone-reoff` = L1 R0's gate cell (control, the reference); `capN` = N same-side positions of the coin open across windows, the refused rung re-armed; `capdrop` = the refused fill dropped (R3's flag model); `reon` = re-entry (a), a MEASURED column, never a recommended cell; `armWmKk` = the A3 arm: W minutes, K known wicks.\n\n")
        f.write("## A. per phase and cell: tail (realised, marked, own capital), episodes, book, money\n\n")
        f.write(md(S.sort_values(["ph", "cell"], key=lambda c: c.map(order) if c.name == "cell" else c),
                   ["ph", "cell", "fills", "same", "coins", "dd1", "ddm", "ddo", "dd1u", "book", "eps", "w10", "money_pct_L1_same_phase", "money_pct_L0_same_phase", "mon"],
                   {"money_pct_L1_same_phase": f1, "money_pct_L0_same_phase": f1},
                   {"ph": "phase ms", "same": "same fills as L1", "dd1": "largest dd % realised (coin)", "ddm": "largest dd % marked 1 s (coin)", "ddo": "largest dd % of the cell's own capital (coin)", "dd1u": "largest dd % without UAI (coin)",
                    "book": "book dd % of book capital", "eps": "episodes: all / < -2 % / < -2 % without UAI / < -5 %", "w10": "ten worst episodes, loss pp (all / without UAI)", "money_pct_L1_same_phase": "money without UAI, % of L1 same phase",
                    "money_pct_L0_same_phase": "money without UAI, % of L0 same phase", "mon": "money without UAI $"}) + "\n\n")
        f.write("## B. the reading by cell (rule in the script's docstring; counts over the four phases; the reference is L1 unless the column says L0)\n\n")
        cols = ["cell", "reading", "lower_L1_episode_UAI", "lower_L1_episode_worst", "lower_L1_fill_UAI", "lower_L1_fill_worst", "money_above_p95_L1", "dd_real_below_L1", "dd_mtm_below_L1", "dd_real_by_phase", "dd_real_L1_by_phase", "dd_mtm_by_phase", "dd_mtm_L1_by_phase",
                "worst_coin_by_phase", "money_pct_L1_by_phase", "money_ge_90_all_phases", "fills_by_phase", "lower_L0_episode_UAI", "lower_L0_episode_worst", "dd_real_at_or_below_L0"]
        f.write(md(RD, cols, None, {"lower_L1_episode_UAI": "LOWER than L1 (episode null), without UAI", "lower_L1_episode_worst": "LOWER than L1 (episode null), without L1's worst coin", "lower_L1_fill_UAI": "LOWER than L1 (fill null), without UAI",
                                    "lower_L1_fill_worst": "LOWER than L1 (fill null), without L1's worst coin", "money_above_p95_L1": "money above the null's p95", "dd_real_below_L1": "realised dd below L1", "dd_mtm_below_L1": "marked dd below L1",
                                    "dd_real_by_phase": "realised dd % by phase 0/250/500/750", "dd_real_L1_by_phase": "L1 realised dd %", "dd_mtm_by_phase": "marked dd % by phase", "dd_mtm_L1_by_phase": "L1 marked dd %", "worst_coin_by_phase": "largest-dd coin by phase",
                                    "money_pct_L1_by_phase": "money without UAI % of L1 by phase", "money_ge_90_all_phases": "money >= 90 % of L1 at 4 of 4", "fills_by_phase": "fills by phase",
                                    "lower_L0_episode_UAI": "LOWER than L0 (episode null), without UAI", "lower_L0_episode_worst": "LOWER than L0 (episode null), without L0's worst coin", "dd_real_at_or_below_L0": "realised dd <= L0"}) + "\n\n")
        f.write("## C. the tail rule per phase and cell (episode-level null; «LOWER» = below the null's p5 on (i) or (ii) without the coin named; reference L1 then L0)\n\n")
        rows = []
        for ph in PH:
            for key in cfgs:
                if key in (L0, L1):
                    continue
                for ref_key in (L1, L0):
                    g0 = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL.ref == ref_key) & (NL["mode"] == "episode")]
                    for excl in dict.fromkeys(g0.excl):
                        g = g0[g0.excl == excl].set_index("stat")
                        i_, ii_, bk, mo = g.loc["episodes < -2 % ex-UAI"], g.loc["ten worst episodes, loss pp ex-UAI"], g.loc["book dd % of book capital"], g.loc["ex-UAI money $"]
                        li, lii = bool(i_.obs < i_.p5 - 1e-12), bool(ii_.obs < ii_.p5 - 1e-12)
                        rows.append({"phase ms": ph, "cell": key, "reference": "L1" if ref_key == L1 else "L0", "without": short(excl), "refused": f"{i_.q * 100:.1f} %", "(i) episodes < -2 %: obs / p5 / p50": f"{i_.obs:.0f} / {i_.p5:.0f} / {i_.p50:.0f}",
                                     "(ii) ten worst, pp: obs / p5 / p50": f"{ii_.obs:.1f} / {ii_.p5:.1f} / {ii_.p50:.1f}", "LOWER": "yes" if (li or lii) else "no", "(iii) book dd %: obs / p5 / p50": f"{bk.obs:.1f} / {bk.p5:.1f} / {bk.p50:.1f}",
                                     "money $: obs / p95": f"{mo.obs:.0f} / {mo.p95:.0f}", "money above p95": "yes" if mo.obs > mo.p95 + 1e-9 else "no"})
                    if not len(g0):
                        rows.append({"phase ms": ph, "cell": key, "reference": "L1" if ref_key == L1 else "L0", "without": "-", "refused": "no null (no fewer fills than the reference)"})
        E = pd.DataFrame(rows).fillna("")
        f.write(md(E, list(E.columns)) + "\n\n")
        f.write("## D. the five worst episodes of every cell and phase (net of the episode in % of the coin's capital, start UTC, fills)\n\n")
        rows = []
        for ph in PH:
            for key in cfgs:
                e = EPSDF[(EPSDF.phase_ms == ph) & (EPSDF.cell == key)].sort_values("episode_pct_of_capital").head(5)
                txt = "; ".join(f"{short(r.coin)} {pd.to_datetime(r.t_start_ms, unit='ms').strftime('%d.%m %H:%M')} {r.episode_pct_of_capital:.1f} % ({int(r.fills)})" for r in e.itertuples())
                rows.append({"phase ms": ph, "cell": key, "five worst episodes": txt})
        f.write(md(pd.DataFrame(rows), ["phase ms", "cell", "five worst episodes"]) + "\n\n")
        f.write("## E. per coin, by phase (0 / 250 / 500 / 750 ms): largest drawdown % realised / marked, net %, for L0, L1 and the gate + cap 2 cell\n\n")
        lead = set(SUM.dd_coin) | set(SUM.dd_exUAI_coin) | set(SUM.dd_mtm_coin) | {UAI}
        c2 = "live-gate0.33-cap2-reoff"
        keys = [L0, L1] + ([c2] if c2 in cfgs else [])
        rows = []
        for c in sorted(set(big) | lead):
            r = {"coin": short(c), "E1 trades": int(base_trades.get(c, 0))}
            for key in keys:
                dd, ddm, nt = [], [], []
                for ph in PH:
                    x = PC[(PC.phase_ms == ph) & (PC.cell == key) & (PC.coin == c)]
                    dd.append(f1(x.max_dd_pct.iloc[0]) if len(x) else "-")
                    ddm.append(f1(x.dd_mtm_pct.iloc[0]) if len(x) else "-")
                    nt.append(f1(x.net_pct.iloc[0]) if len(x) else "-")
                r[f"dd {key}"], r[f"mtm {key}"], r[f"net {key}"] = " / ".join(dd), " / ".join(ddm), " / ".join(nt)
            rows.append(r)
        D = pd.DataFrame(rows)
        f.write(md(D, list(D.columns)) + "\n")
    with open(f"{OUT}/per-coin-tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P7b: per-coin tables, % of the coin's one capital (the E1 base's), $ last\n\nOne section per grid phase and cell; every coin with at least one fill. Columns: trades; net %; gross profit % / gross loss %; max drawdown % realised (largest fall of the running realised $, fills in the order of exit); "
                "max drawdown % marked at 1-s closes; Sharpe (daily returns of the coin's equity); best / worst trade %; max losses in a row; win %; MFE % and MAE % (median / worst); capital $ (* = the coin's own, outside the E1 base); net $ last.\n\n")
        for ph in PH:
            for key in cfgs:
                t = PC[(PC.phase_ms == ph) & (PC.cell == key)].copy()
                t["gp_gl"] = t.gross_profit_pct.map(f2) + " / " + t.gross_loss_pct.map(f2)
                t["bw"] = t.best_pct.map(f2) + " / " + t.worst_pct.map(f2)
                t["mfe"] = t.mfe_med_pct.map(f2) + " / " + t.mfe_min_pct.map(f2)
                t["mae"] = t.mae_med_pct.map(f2) + " / " + t.mae_worst_pct.map(f2)
                t["capc"] = t.capital.map(lambda v: f"{v:.0f}") + t.cap_src.map(lambda v: "" if v == "base" else "*")
                f.write(f"## phase +{ph} ms, {key}\n\n")
                f.write(md(t, ["coin", "trades", "net_pct", "gp_gl", "max_dd_pct", "dd_mtm_pct", "sharpe", "bw", "max_losses_row", "win_pct", "mfe", "mae", "capc", "net_usd"],
                           {"net_pct": f2, "max_dd_pct": f2, "dd_mtm_pct": f2, "sharpe": f2, "win_pct": f1, "net_usd": f1, "trades": lambda v: str(int(v)), "max_losses_row": lambda v: str(int(v))},
                           {"net_pct": "net %", "gp_gl": "gross profit / loss %", "max_dd_pct": "max dd % realised", "dd_mtm_pct": "max dd % marked", "bw": "best / worst %", "max_losses_row": "max losses in a row", "win_pct": "win %", "mfe": "MFE % med / worst",
                            "mae": "MAE % med / worst", "capc": "capital $ (* own)", "net_usd": "net $"}) + "\n\n")
    return RD


def main():
    runs, mtm, cfgs = P7.load()
    ctrl = P7.load_p1_controls()
    base = pd.read_csv(f"{ROOT}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    assert L0 in cfgs and L1 in cfgs, "the control cells L0 / L1 are missing"
    chk = []
    for ph in PH:
        for nm, key in (("L0", L0), ("L1", L1)):
            a, b = runs[(ph, key)], ctrl[(ph, nm)]
            chk.append(dict(phase_ms=ph, control=nm, cell=key, fills_p7b=len(a), fills_p1=len(b), equal_fill_by_fill=P1.keyset(a) == P1.keyset(b)))
    CHK = pd.DataFrame(chk)
    print(CHK.to_string())
    cap, cap_src = capital(runs, base)
    PC, SUM, EPS = summarise(runs, mtm, cfgs, cap, cap_src)
    NL = nulls(runs, cfgs, cap, SUM)
    RD = write_all(PC, SUM, NL, CHK, big, cap, runs, EPS, cap_src, cfgs, base.trades.to_dict())
    pd.set_option("display.width", 250, "display.max_columns", 60, "display.max_rows", 300)
    print(SUM[["phase_ms", "cell", "fills", "dd_max", "dd_coin", "dd_mtm_max", "dd_mtm_coin", "money_pct_L1_same_phase", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "book_dd_pct"]].round(1).to_string())
    print(RD[["cell", "reading", "lower_L1_episode_UAI", "lower_L1_episode_worst", "money_above_p95_L1", "dd_real_by_phase", "dd_mtm_by_phase", "money_pct_L1_by_phase"]].to_string())


if __name__ == "__main__":
    main()
