#!/usr/bin/env python3
"""TK-1125 round-2 P9 (turbo-critic record spec v3 §6 row P9): R6's selector cells on R0's gate cell (approach share >= 0.33 on 10 / 60 s, the E1 centre exit, live), at the four grid phases (0 / 250 / 500 / 750 ms), one capital per coin, read with the record's §1.2 tail rule and its null. Tables stage.

Inputs  <p9 dir>:  run-grid-p9.npz (`wick_p9.py`: cells `ph<P>|top<N>-natr<H>h-gate0.33` = the selector's list under R0's gate, `ph<P>|top<N>-natr<H>h-nogate` = the SAME list ungated, P3's 1-s marks),
        <p7b dir>: runs/run-grid-p7-ph<P>.npz of P7b (the references L0 = the E1 base ungated and L1 = R0's gate cell, with their marks; P7b's own control: both equal P1's stored cells fill by fill at 4 of 4 phases),
        <r6 dir>:  fills-all-cells.csv.gz of R6 (the blind check: the ungated cell at phase 0 is R6's stored cell fill by fill),
        <wick-only dir>/e1-exit-grid/base-per-coin.csv (the one capital per coin: the E1 base's, phase 0).
Usage:  python wick_p9_agg.py <p9 dir> <p7b dir> <r6 dir> <wick-only dir> <out dir>      (numpy + pandas; the library pieces are `wick_p1r2_agg.py`'s, `wick_p7_agg.py`'s and `wick_p7b_agg.py`'s)

Definitions (fixed here BEFORE the numbers were read; every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered)
  cells       SG = a selector's list (R6: top N by the H-h NATR, no wick memory, re-ranked every hour, windows <= 2 h) under R0's gate (share >= 0.33 on 10 / 60 s); SU = the same list ungated (R6's cell at the phase, the §1.2 reference of the same month);
              L1 = R0's gate cell on the old selector (armed 24 h after a wick, >= 5 known wicks: 1 357 fills at phase 0); L0 = the E1 base (ungated, old selector).
  capital     one per coin: the E1 base's (phase 0, 56 coins); a coin outside it keeps the largest own capital over all cells and phases (column cap_src, `own`). All % are of it; a new coin's % rests on a small own capital (500 $ per position open at once), so the base coins and the new coins are shown apart.
  marks       P3: every open position marked at each 1-s close; the largest drawdown of the marked equity and of the realised equity on the same grid, per coin, in % of the capital.
  tail rule   (record §1.2) per cell and phase, against the reference of the SAME phase and the episode-level random refusal of it at the cell's own fill share q = 1 - fills(cell) / fills(reference) (1 000 draws, seed 7; a second reading drops fills): (i) episodes worse than -2 % of the coin's capital,
              (ii) the sum of the ten worst episodes (a loss, pp), without the excluded coin, (iii) the book's drawdown in % of the book's own capital. The excluded coin: UAI AND the reference's worst coin of that phase by realised drawdown. «LOWER» = below the null's p5 on (i) or (ii).
              The cost column: ex-UAI money against the same null's p95. The references are SU (the ungated list of the same selector: the null this row can build, q > 0 where the gate refuses fills), L1 and L0 (the old list: a cell with MORE fills than its reference has q <= 0, no null: tabled against the
              reference, marked «no null»).
  Reading (mine, written before the numbers) per selector cell SG, counts over the four phases:
              TAIL BELOW R0'S           realised AND marked largest drawdown strictly below L1's at 4 of 4 phases;     TAIL ABOVE R0'S   the same above L1's at 4 of 4;     otherwise «mixed against R0's tail».
              MONEY                     ex-UAI money in % of L1 of the same phase, and whether it stays >= 90 % at all four phases (R3's bar, a comparison line, not a pass bar).
              LOWER THAN ITS OWN LIST   by the §1.2 rule against SU's null, counted without UAI and without SU's worst coin (n of 4): whether the gate cuts the selector's own list below a random refusal of it.
              «SELECTOR LOWERS THE TAIL»          = TAIL BELOW R0'S and money >= 90 % of L1 at 4 of 4;     «BELOW R0'S TAIL, money < 90 %» = TAIL BELOW R0'S only;     «GATE ALONE IS NOT BEATEN» = TAIL ABOVE R0'S at 4 of 4 or mixed.
  Looks: 5 selector cells x 4 phases x 3 references x 2 exclusions x 2 statistics against a one-sided p5: a chance LOWER is expected in about 5 % of looks. A count on one month, a direction, not a closure.
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as P1
import wick_p7_agg as P7
import wick_p7b_agg as P7B
from wick_e1_metrics import coin_metrics, POS, MS0, MS1

P9D, P7BD, R6D, ROOT, OUT = sys.argv[1:6] if __name__ == "__main__" else (None,) * 5
PH = P7.PH
UAI = "UAIUSDT"
L0, L1 = P7.L0, P7.L1
f1, f2, md, short = P7.f1, P7.f2, P7.md, P7.short
SELS = (("top20-natr3h", "top 20 / 3 h (asked)"), ("top10-natr3h", "top 10 / 3 h"), ("top40-natr3h", "top 40 / 3 h"), ("top20-natr1h", "top 20 / 1 h"), ("top20-natr6h", "top 20 / 6 h"))
SG = {s: f"{s}-gate0.33" for s, _ in SELS}
SU = {s: f"{s}-nogate" for s, _ in SELS}
GATED = list(SG.values())


def load_p9():
    """Every run file `run-grid-<P9_TAG glob>.npz` in the p9 dir (one file per selector unit, or one for all five): cells by name, the windows table with the cell's name."""
    import glob
    files = sorted(glob.glob(f"{P9D}/run-grid-{os.environ.get('P9_TAG', 'p9*')}.npz"))
    assert files, f"no run files in {P9D}"
    runs, mtm, wins = {}, {}, []
    for fn in files:
        z = np.load(fn, allow_pickle=True)
        cf = [str(x) for x in z["cfgs"]]
        cols = [str(c) for c in z["fcols"]]
        mc = [str(c) for c in z["mcols"]]
        syms = [str(s) for s in z["syms"]]
        for k, name in enumerate(cf):
            ph, key = name.split("|", 1)
            ph = int(ph[2:])
            assert (ph, key) not in runs, f"{name} is in two run files"
            F = z["F"][z["F"][:, 0] == k]
            d = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
            d["how"] = F[(F[:, cols.index("t_in")] >= MS0) & (F[:, cols.index("t_in")] < MS1), cols.index("how")]
            runs[(ph, key)] = d
            M = z["M"][z["M"][:, mc.index("cfg")] == k]
            mtm[(ph, key)] = {syms[int(r[mc.index("coin")])]: (float(r[mc.index("dd_mtm_usd")]), float(r[mc.index("dd_real_usd")])) for r in M}
        Wd = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
        Wd["cellname"] = [cf[int(c)] for c in Wd.cfg]
        wins.append(Wd)
    present = {key[:-len("-gate0.33")] for (_ph, key) in runs if key.endswith("-gate0.33")}
    return runs, mtm, sorted(present), pd.concat(wins, ignore_index=True), files


def load_p7b():
    runs, mtm = {}, {}
    for ph in PH:
        f = f"{P7BD}/runs/run-grid-p7-ph{ph}.npz"
        z = np.load(f if os.path.exists(f) else f"{P7BD}/run-grid-p7-ph{ph}.npz", allow_pickle=True)
        cf = [str(x) for x in z["cfgs"]]
        cols = [str(c) for c in z["fcols"]]
        mc = [str(c) for c in z["mcols"]]
        syms = [str(s) for s in z["syms"]]
        for key in (L0, L1):
            k = cf.index(key)
            F = z["F"][z["F"][:, 0] == k]
            d = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
            d["how"] = F[(F[:, cols.index("t_in")] >= MS0) & (F[:, cols.index("t_in")] < MS1), cols.index("how")]
            runs[(ph, key)] = d
            M = z["M"][z["M"][:, mc.index("cfg")] == k]
            mtm[(ph, key)] = {syms[int(r[mc.index("coin")])]: (float(r[mc.index("dd_mtm_usd")]), float(r[mc.index("dd_real_usd")])) for r in M}
    return runs, mtm


def control_r6(runs):
    """The blind check: the ungated cell at phase 0 against R6's stored fills of the same selector, fill by fill (coin, entry ms, exit ms, net rounded to 1e-4 bps)."""
    r6 = pd.read_csv(f"{R6D}/fills-all-cells.csv.gz")
    out = []
    for s, _ in SELS:
        g = r6[r6.cell == s]
        g = g[(g.t_in >= MS0) & (g.t_in < MS1)]
        a = sorted(zip(g.sym, g.t_in.round(0), g.t_out.round(0), g.net.round(4)))
        d = runs.get((0, SU[s]))
        b = sorted(zip(d.sym, d.t_in.round(0), d.t_out.round(0), d.net.round(4))) if d is not None else []
        sa, sb = set(a), set(b)
        out.append(dict(selector=s, fills_r6=len(a), fills_p9_phase0_ungated=len(b), only_in_r6=len(sa - sb), only_in_p9=len(sb - sa), equal_fill_by_fill=a == b))
    return pd.DataFrame(out)


def control_l(runs, ctrl):
    """P7b's L0 / L1 against the P1 stored cells at the four phases (P7b's own check, repeated here on the files this table reads)."""
    out = []
    for ph in PH:
        for nm, key in (("L0", L0), ("L1", L1)):
            a, b = runs[(ph, key)], ctrl[(ph, nm)]
            out.append(dict(phase_ms=ph, control=nm, fills_p7b=len(a), fills_p1=len(b), equal_fill_by_fill=P1.keyset(a) == P1.keyset(b)))
    return pd.DataFrame(out)


def nulls(runs, cfgs, cap, SUM):
    """P7b's null, with the references of a selector cell: its own ungated list (SU), then L1, then L0."""
    NL = []
    for ph in PH:
        for key in [SG[s_] for s_, _ in SELS]:
            sel = key[:-len("-gate0.33")]
            for ref_key in (SU[sel], L1, L0):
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


def lower_count(NL, SUM, key, ref_key, mode, exk):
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
    return cnt, tot


def read_rules(SUM, NL):
    rows = []
    for s, label in SELS:
        key, ukey = SG[s], SU[s]
        r = dict(selector=label, cell=key)
        a = SUM[SUM.cell == key].set_index("phase_ms")
        u = SUM[SUM.cell == ukey].set_index("phase_ms")
        l1 = SUM[SUM.cell == L1].set_index("phase_ms")
        l0 = SUM[SUM.cell == L0].set_index("phase_ms")
        for ref_key, tag in ((ukey, "SU"), (L1, "L1"), (L0, "L0")):
            for mode in ("episode", "fill"):
                for exk in ("UAI", "worst"):
                    cnt, tot = lower_count(NL, SUM, key, ref_key, mode, exk)
                    r[f"lower_{tag}_{mode}_{exk}"] = f"{cnt} of {tot}" if tot else "no null"
        mc, mt = 0, 0
        for ph in PH:
            g = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL.ref == ukey) & (NL["mode"] == "episode") & (NL.excl == UAI) & (NL.stat == "ex-UAI money $")]
            if len(g):
                mt += 1
                mc += int(g.obs.iloc[0] > g.p95.iloc[0] + 1e-9)
        r["money_above_p95_SU"] = f"{mc} of {mt}" if mt else "no null"
        below_r = int((a.dd_max < l1.dd_max - 1e-9).sum())
        below_m = int((a.dd_mtm_max < l1.dd_mtm_max - 1e-9).sum())
        above_r = int((a.dd_max > l1.dd_max + 1e-9).sum())
        above_m = int((a.dd_mtm_max > l1.dd_mtm_max + 1e-9).sum())
        r["dd_real_below_L1"], r["dd_mtm_below_L1"] = f"{below_r} of {len(PH)}", f"{below_m} of {len(PH)}"
        r["dd_real_by_phase"] = " / ".join(f"{x:.1f}" for x in a.dd_max)
        r["dd_mtm_by_phase"] = " / ".join(f"{x:.1f}" for x in a.dd_mtm_max)
        r["dd_real_L1_by_phase"] = " / ".join(f"{x:.1f}" for x in l1.dd_max)
        r["dd_mtm_L1_by_phase"] = " / ".join(f"{x:.1f}" for x in l1.dd_mtm_max)
        r["dd_real_base_coins_by_phase"] = " / ".join(f"{x:.1f}" for x in a.dd_base_coins)
        r["dd_real_new_coins_by_phase"] = " / ".join(f"{x:.1f}" for x in a.dd_new_coins)
        r["dd_real_SU_by_phase"] = " / ".join(f"{x:.1f}" for x in u.dd_max)
        r["worst_coin_by_phase"] = " / ".join(short(x) for x in a.dd_coin)
        r["money_pct_L1_by_phase"] = " / ".join(f"{x:.0f}" for x in a.money_pct_L1_same_phase)
        r["fills_by_phase"] = " / ".join(str(int(x)) for x in a.fills)
        r["money_ge_90_all_phases"] = "yes" if (a.money_pct_L1_same_phase >= 90).all() else "no"
        below4 = below_r == len(PH) and below_m == len(PH)
        above4 = above_r == len(PH) and above_m == len(PH)
        mon4 = bool((a.money_pct_L1_same_phase >= 90).all())
        if below4 and mon4:
            lab = "SELECTOR LOWERS THE TAIL (below R0's at 4 of 4, money >= 90 % of L1 at 4 of 4)"
        elif below4:
            lab = "BELOW R0'S TAIL, money < 90 % of L1 at some phase"
        elif above4:
            lab = "GATE ALONE IS NOT BEATEN: tail above R0's at 4 of 4"
        else:
            lab = "GATE ALONE IS NOT BEATEN: mixed against R0's tail"
        r["reading"] = lab
        r["dd_real_at_or_below_L0"] = f"{int((a.dd_max <= l0.dd_max + 1e-9).sum())} of {len(PH)}"
        rows.append(r)
    return pd.DataFrame(rows)


def write_all(PC, SUM, NL, CHK_R6, CHK_L, big, cap, runs, EPS, cap_src, cfgs, base_trades, W):
    os.makedirs(OUT, exist_ok=True)
    EPSDF = pd.DataFrame(EPS, columns=["phase_ms", "cell", "coin", "t_start_ms", "episode_pct_of_capital", "fills"])
    RD = read_rules(SUM, NL)
    PC.to_csv(f"{OUT}/per-coin-phase-cell.csv", index=False, float_format="%.4f")
    SUM.to_csv(f"{OUT}/summary-phase-cell.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{OUT}/null-phase-cell.csv", index=False, float_format="%.4f")
    CHK_R6.to_csv(f"{OUT}/control-check-r6.csv", index=False)
    CHK_L.to_csv(f"{OUT}/control-check-l.csv", index=False)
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
    S["ddb"] = S.dd_base_coins.map(f1) + " / " + S.dd_new_coins.map(f1)
    S["ddo"] = S.dd_own_max.map(f1) + " (" + S.dd_own_coin.map(short) + ")"
    S["dd1u"] = S.dd_max_exUAI.map(f1) + " (" + S.dd_exUAI_coin.map(short) + ")"
    S["eps"] = S.eps.astype(int).astype(str) + " / " + S.eps_lt2.astype(int).astype(str) + " / " + S.eps_lt2_exUAI.astype(int).astype(str) + " / " + S.eps_lt5.astype(int).astype(str)
    S["w10"] = S.worst10_loss_pp.map(f1) + " / " + S.worst10_loss_pp_exUAI.map(f1)
    S["book"] = S.book_dd_pct.map(f1)
    S["fills"] = S.fills.astype(int)
    S["coins"] = S.coins.astype(int)
    S["mon"] = S.money_exUAI_usd.map(lambda v: f"{v:.0f}")
    order = {k: i for i, k in enumerate(cfgs)}
    with open(f"{OUT}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P9: R6's selector on R0's gate cell (live centre exit), four grid phases (% of the coin's one capital, the E1 base's; a coin outside it on its own capital; $ last)\n\n")
        f.write("Cells: `live-nogate-capnone-reoff` = L0 the E1 base (old selector, ungated; P7b's run); `live-gate0.33-capnone-reoff` = L1 R0's gate cell (old selector, the reference of this row; P7b's run); `topN-natrHh-gate0.33` = the selector's list (top N by the H-h NATR, no wick memory) under R0's gate;"
                " `topN-natrHh-nogate` = the SAME list ungated (R6's cell at the phase; the §1.2 reference of the selector's cell).\n\n")
        f.write("## A. per phase and cell: tail (realised, marked, own capital), episodes, book, money\n\n")
        f.write(md(S.sort_values(["ph", "cell"], key=lambda c: c.map(order) if c.name == "cell" else c),
                   ["ph", "cell", "fills", "coins", "dd1", "ddm", "ddb", "ddo", "dd1u", "book", "eps", "w10", "money_pct_L1_same_phase", "money_pct_L0_same_phase", "mon"],
                   {"money_pct_L1_same_phase": f1, "money_pct_L0_same_phase": f1},
                   {"ph": "phase ms", "dd1": "largest dd % realised (coin)", "ddm": "largest dd % marked 1 s (coin)", "ddb": "realised dd %: coins of the E1 base / new coins", "ddo": "largest dd % of the cell's own capital (coin)", "dd1u": "largest dd % without UAI (coin)",
                    "book": "book dd % of book capital", "eps": "episodes: all / < -2 % / < -2 % without UAI / < -5 %", "w10": "ten worst episodes, loss pp (all / without UAI)", "money_pct_L1_same_phase": "money without UAI, % of L1 same phase",
                    "money_pct_L0_same_phase": "money without UAI, % of L0 same phase", "mon": "money without UAI $"}) + "\n\n")
        f.write("## B. the reading by selector cell (rule in the script's docstring; counts over the four phases; the reference is L1 unless the column says SU = the same list ungated, or L0)\n\n")
        cols = ["selector", "reading", "dd_real_by_phase", "dd_real_L1_by_phase", "dd_mtm_by_phase", "dd_mtm_L1_by_phase", "dd_real_below_L1", "dd_mtm_below_L1", "dd_real_base_coins_by_phase", "dd_real_new_coins_by_phase", "dd_real_SU_by_phase", "worst_coin_by_phase",
                "money_pct_L1_by_phase", "money_ge_90_all_phases", "fills_by_phase", "lower_SU_episode_UAI", "lower_SU_episode_worst", "lower_SU_fill_UAI", "lower_SU_fill_worst", "money_above_p95_SU", "lower_L1_episode_UAI", "dd_real_at_or_below_L0"]
        f.write(md(RD, cols, None, {"dd_real_by_phase": "realised dd % by phase 0/250/500/750", "dd_real_L1_by_phase": "L1 realised dd %", "dd_mtm_by_phase": "marked dd % by phase", "dd_mtm_L1_by_phase": "L1 marked dd %", "dd_real_below_L1": "realised dd below L1", "dd_mtm_below_L1": "marked dd below L1",
                                    "dd_real_base_coins_by_phase": "realised dd %, E1-base coins only", "dd_real_new_coins_by_phase": "realised dd %, new coins only", "dd_real_SU_by_phase": "the same list ungated: realised dd %", "worst_coin_by_phase": "largest-dd coin by phase",
                                    "money_pct_L1_by_phase": "money without UAI % of L1 by phase", "money_ge_90_all_phases": "money >= 90 % of L1 at 4 of 4", "fills_by_phase": "fills by phase", "lower_SU_episode_UAI": "LOWER than its ungated list (episode null), without UAI",
                                    "lower_SU_episode_worst": "LOWER than its ungated list (episode null), without that list's worst coin", "lower_SU_fill_UAI": "LOWER than its ungated list (fill null), without UAI", "lower_SU_fill_worst": "LOWER than its ungated list (fill null), without that list's worst coin",
                                    "money_above_p95_SU": "money above the ungated list's null p95", "lower_L1_episode_UAI": "LOWER than L1 (episode null), without UAI", "dd_real_at_or_below_L0": "realised dd <= L0"}) + "\n\n")
        f.write("## C. the tail rule per phase and cell (episode-level null; «LOWER» = below the null's p5 on (i) or (ii) without the coin named; reference SU = the same list ungated, then L1, then L0)\n\n")
        rows = []
        for ph in PH:
            for key in [SG[s_] for s_, _ in SELS]:
                sel = key[:-len("-gate0.33")]
                for ref_key, tag in ((SU[sel], "SU"), (L1, "L1"), (L0, "L0")):
                    g0 = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL.ref == ref_key) & (NL["mode"] == "episode")]
                    for excl in dict.fromkeys(g0.excl):
                        g = g0[g0.excl == excl].set_index("stat")
                        i_, ii_, bk, mo = g.loc["episodes < -2 % ex-UAI"], g.loc["ten worst episodes, loss pp ex-UAI"], g.loc["book dd % of book capital"], g.loc["ex-UAI money $"]
                        li, lii = bool(i_.obs < i_.p5 - 1e-12), bool(ii_.obs < ii_.p5 - 1e-12)
                        rows.append({"phase ms": ph, "cell": key, "reference": tag, "without": short(excl), "refused": f"{i_.q * 100:.1f} %", "(i) episodes < -2 %: obs / p5 / p50": f"{i_.obs:.0f} / {i_.p5:.0f} / {i_.p50:.0f}",
                                     "(ii) ten worst, pp: obs / p5 / p50": f"{ii_.obs:.1f} / {ii_.p5:.1f} / {ii_.p50:.1f}", "LOWER": "yes" if (li or lii) else "no", "(iii) book dd %: obs / p5 / p50": f"{bk.obs:.1f} / {bk.p5:.1f} / {bk.p50:.1f}",
                                     "money $: obs / p95": f"{mo.obs:.0f} / {mo.p95:.0f}", "money above p95": "yes" if mo.obs > mo.p95 + 1e-9 else "no"})
                    if not len(g0):
                        rows.append({"phase ms": ph, "cell": key, "reference": tag, "without": "-", "refused": "no null (no fewer fills than the reference)"})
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
        f.write("## E. per coin, by phase (0 / 250 / 500 / 750 ms): largest drawdown % realised / marked, net %, for L1 and the asked selector cell (top 20 / 3 h) under the gate; the coins of the E1 base with >= 30 trades and the coins holding a phase's largest drawdown\n\n")
        lead = set(SUM.dd_coin) | set(SUM.dd_exUAI_coin) | set(SUM.dd_mtm_coin) | {UAI}
        keys = [L1, SG["top20-natr3h"], SU["top20-natr3h"]]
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
        f.write(md(D, list(D.columns)) + "\n\n")
        f.write("## F. windows and the tape (all phases of a window share one decode; counts of the run's window rows, per cell of phase 0)\n\n")
        rows = []
        for s, label in SELS:
            for g, gk in (("gated", SG[s]), ("ungated", SU[s])):
                x = W[W.cellname == f"ph0|{gk}"]
                rows.append({"selector": label, "gate": g, "windows": len(x), "ran (status 0)": int((x.status == 0).sum()), "no armed second (5)": int((x.status == 5).sum()), "tape missing / short (1 / 2)": f"{int((x.status == 1).sum())} / {int((x.status == 2).sum())}",
                             "own floor / pooled": f"{int((x.fl_src == 1).sum())} / {int((x.fl_src == 0).sum())}", "rejected by the gate": int(x.rej_gate.sum()), "fills": int(x.n_fills.sum())})
        f.write(md(pd.DataFrame(rows), ["selector", "gate", "windows", "ran (status 0)", "no armed second (5)", "tape missing / short (1 / 2)", "own floor / pooled", "rejected by the gate", "fills"]) + "\n")
    with open(f"{OUT}/per-coin-tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P9: per-coin tables, % of the coin's one capital (the E1 base's; * = a coin outside it, on its own), $ last\n\nOne section per grid phase and cell; every coin with at least one fill. Columns: trades; net %; gross profit % / gross loss %; max drawdown % realised (largest fall of the running realised $, fills in the order of exit); "
                "max drawdown % marked at 1-s closes; Sharpe (daily returns of the coin's equity); best / worst trade %; max losses in a row; win %; MFE % and MAE % (median / worst); capital $; net $ last.\n\n")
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
    global SELS
    runs9, mtm9, present, Wdf, files = load_p9()
    SELS = tuple(x for x in SELS if x[0] in present)
    print("run files:", files, "selectors:", [x[0] for x in SELS])
    runs7, mtm7 = load_p7b()
    runs = {**runs7, **runs9}
    mtm = {**mtm7, **mtm9}
    cfgs = [L0, L1] + [k for s, _ in SELS for k in (SU[s], SG[s])]
    for ph in PH:
        for key in cfgs:
            assert (ph, key) in runs, f"missing {(ph, key)}"
    P7.P1D = os.environ.get("P1_DIR", "")
    ctrl = P7.load_p1_controls() if os.path.exists(f"{P7.P1D}/run-ph0.npz") else None
    base = pd.read_csv(f"{ROOT}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    CHK_R6 = control_r6(runs)
    print(CHK_R6.to_string())
    if ctrl is not None:
        CHK_L = control_l(runs, ctrl)
    else:
        CHK_L = pd.DataFrame([dict(phase_ms=ph, control="L0/L1", note="P1 files not given (P1_DIR); P7b's own control-check.csv holds the check: 8 of 8 equal") for ph in PH])
    print(CHK_L.to_string())
    cap, cap_src = P7B.capital(runs, base)
    PC, SUM, EPS = P7B.summarise(runs, mtm, cfgs, cap, cap_src)
    ddb, ddn = [], []
    for ph, key in zip(SUM.phase_ms, SUM.cell):
        t = PC[(PC.phase_ms == ph) & (PC.cell == key)]
        ddb.append(float(t[t.cap_src == "base"].max_dd_pct.max()) if (t.cap_src == "base").any() else np.nan)
        ddn.append(float(t[t.cap_src == "own"].max_dd_pct.max()) if (t.cap_src == "own").any() else np.nan)
    SUM["dd_base_coins"], SUM["dd_new_coins"] = ddb, ddn
    NL = nulls(runs, cfgs, cap, SUM)
    RD = write_all(PC, SUM, NL, CHK_R6, CHK_L, big, cap, runs, EPS, cap_src, cfgs, base.trades.to_dict(), Wdf)
    pd.set_option("display.width", 250, "display.max_columns", 60, "display.max_rows", 300)
    print(SUM[["phase_ms", "cell", "fills", "coins", "dd_max", "dd_coin", "dd_mtm_max", "dd_mtm_coin", "dd_base_coins", "dd_new_coins", "money_pct_L1_same_phase", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "book_dd_pct"]].round(1).to_string())
    print(RD[["selector", "reading", "dd_real_by_phase", "dd_real_L1_by_phase", "dd_mtm_by_phase", "dd_mtm_L1_by_phase", "money_pct_L1_by_phase", "lower_SU_episode_UAI", "lower_SU_episode_worst", "money_above_p95_SU"]].to_string())


if __name__ == "__main__":
    main()
