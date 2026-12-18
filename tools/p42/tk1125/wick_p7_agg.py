#!/usr/bin/env python3
"""TK-1125 round-2 P7 (turbo-critic record spec v3 §6): R3's cap and the arm A3 on the frozen-centre base at the four grid phases (0 / 250 / 500 / 750 ms), one capital per coin, read with the record's §1.2 tail rule and its null. Tables stage.

Inputs  <p7 dir>: run-grid-p7-ph<P>.npz (`wick_p7.py` with P3's 1-s marks: the cells of `wick_p7.default_cells()`),
        <p1 dir>: run-ph<P>.npz of P1 (`wick_r3.py` cells nogate-capnone-reoff = the E1 base, gate0.33-capnone-reoff = R0's gate cell, at the same phase: the blind check of the two live-centre control cells),
        <wick-only dir>/e1-exit-grid/base-per-coin.csv (the one capital per coin: the E1 base's, phase 0).
Usage:  python wick_p7_agg.py <p7 dir> <p1 dir> <wick-only dir> <out dir>      (numpy + pandas; the library pieces are `wick_p1r2_agg.py`'s: Ref, episodes, book_dd, per_coin_table, null_draws)

Definitions (fixed here BEFORE the numbers were read; every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered)
  base          the frozen-centre base F0 = the E1 ladder (W10 s, own p15 floor, no gate, no cap, no re-entry, one order per price across windows) with the exit at the centre FROZEN at the leg start, 30 s before the decision second (E2's ctrfrz30s);
                no stop, no time-out, a position the target never reaches is closed at the end of the window's tape. L0 = the same ladder with the live centre exit (the E1 base), L1 = R0's gate cell (L0 + share >= 0.33 on 10 / 60 s): the reference.
  capital       one per coin: the E1 base's (phase 0, 56 coins); a coin outside it keeps the largest own capital over all cells and phases (column cap_src). All % are of it; «own» columns are of the cell's own capital.
  marks         P3: every open position marked at each 1-s close; the largest drawdown of the marked equity and of the realised equity on the same grid, per coin, in % of the capital.
  episode, book, ex-UAI money as in `wick_p1r2_agg.py`. The excluded coin of the «without» columns is UAI (comparable with P1) AND the worst coin of F0 at that phase by realised drawdown (when it is not UAI).
  The tail rule (record §1.2): per cell and phase, against F0 of the SAME phase and the episode-level random refusal of F0 at the cell's own fill share q = 1 - fills(cell) / fills(F0) (1 000 draws, seed 7; a second reading drops fills):
     (i) episodes worse than -2 % of the coin's capital without the excluded coin;  (ii) the sum of the ten worst episodes (a loss, pp) without it;  (iii) the book's drawdown in % of the book's own capital.
     «LOWER» = below the null's p5 on (i) or (ii).  The cost column: the money without the excluded coin against the null's p95.  A cell with MORE fills than F0 (q <= 0: re-entry, the 72-h arm) has no null: its numbers are tabled against F0 and marked «no null».
  Reading (mine, written before the numbers): a cell CHANGES THE TAIL if it is LOWER at 4 of 4 phases by the episode-level null on both exclusions AND its largest realised and marked drawdown are below F0's at 4 of 4 phases; it ONLY ADDS MONEY if its money is above the null's p95 at >= 3 of 4 phases and it is not LOWER at >= 3 of 4;
  anything between is «mixed». A cell REACHES R0's TAIL if its largest drawdown, realised and marked, is at or below L1's at the same phase at 4 of 4 phases. A count on one month, a direction, not a closure.
"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as P1
from wick_e1_metrics import coin_metrics, POS, MS0, MS1

P7D, P1D, ROOT, OUT = sys.argv[1:5] if __name__ == "__main__" else (None,) * 4
PH = tuple(int(x) for x in os.environ.get("P7_PHASES", "0,250,500,750").split(","))
UAI = "UAIUSDT"
L0, L1, F0 = "live-nogate-capnone-reoff", "live-gate0.33-capnone-reoff", "frz30-nogate-capnone-reoff"
HEAVY6 = P1.HEAVY6


def load():
    runs, mtm, cfgs = {}, {}, None
    for ph in PH:
        z = np.load(f"{P7D}/run-grid-p7-ph{ph}.npz", allow_pickle=True)
        cf = [str(x) for x in z["cfgs"]]
        if cfgs is None:
            cfgs = cf
        assert cf == cfgs, "the cells differ between the phases"
        cols = [str(c) for c in z["fcols"]]
        mc = [str(c) for c in z["mcols"]]
        syms = [str(s) for s in z["syms"]]
        for k, name in enumerate(cf):
            F = z["F"][z["F"][:, 0] == k]
            d = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
            d["how"] = F[(F[:, cols.index("t_in")] >= MS0) & (F[:, cols.index("t_in")] < MS1), cols.index("how")]
            runs[(ph, name)] = d
            M = z["M"][z["M"][:, mc.index("cfg")] == k]
            mtm[(ph, name)] = {syms[int(r[mc.index("coin")])]: (float(r[mc.index("dd_mtm_usd")]), float(r[mc.index("dd_real_usd")])) for r in M}
    return runs, mtm, cfgs


def load_p1_controls():
    out = {}
    for ph in PH:
        z = np.load(f"{P1D}/run-ph{ph}.npz", allow_pickle=True)
        assert int(z["phase"][0]) == ph
        cf = [str(x) for x in z["cfgs"]]
        cols = [str(c) for c in z["fcols"]]
        for name, key in (("L0", "nogate-capnone-reoff"), ("L1", "gate0.33-capnone-reoff")):
            F = z["F"][z["F"][:, 0] == cf.index(key)]
            out[(ph, name)] = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
    return out


def short(c):
    return c.replace("USDT", "")


def main():
    runs, mtm, cfgs = load()
    ctrl = load_p1_controls()
    base = pd.read_csv(f"{ROOT}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    cap_base = base.capital.astype(float).to_dict()
    big = {c for c in base.index if base.trades[c] >= 30}
    # --- blind check: the two live-centre control cells are P1's stored cells fill by fill, at every phase
    chk = []
    for ph in PH:
        for nm, key in (("L0", L0), ("L1", L1)):
            a, b = runs[(ph, key)], ctrl[(ph, nm)]
            chk.append(dict(phase_ms=ph, control=nm, cell=key, fills_p7=len(a), fills_p1=len(b), equal_fill_by_fill=P1.keyset(a) == P1.keyset(b)))
    CHK = pd.DataFrame(chk)
    print(CHK.to_string())
    allcoins = sorted(set().union(*[set(d.sym.unique()) for d in runs.values()]))
    cap, cap_src = {}, {}
    for s in allcoins:
        if s in cap_base:
            cap[s], cap_src[s] = cap_base[s], "base"
        else:
            own = 0.0
            for d in runs.values():
                g = d[d.sym == s]
                if len(g):
                    own = max(own, coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
            cap[s], cap_src[s] = own, "own"
    PC, SUM, EPS = [], [], []
    for ph in PH:
        refF = runs[(ph, F0)]
        refL = runs[(ph, L0)]
        ex_f = float((POS * refF.net[refF.sym != UAI] / 1e4).sum())
        ex_l = float((POS * refL.net[refL.sym != UAI] / 1e4).sum())
        ex6_f = float((POS * refF.net[~refF.sym.isin(HEAVY6)] / 1e4).sum())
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
            for sym, t0, pct, n in ep:
                EPS.append((ph, key, sym, t0, pct, n))
            usd = POS * d.net.to_numpy() / 1e4
            bcap, bdd = P1.book_dd(d.t_in.to_numpy(), d.t_out.to_numpy(), usd)
            eu = (d.sym != UAI).to_numpy()
            ex6 = ~d.sym.isin(HEAVY6)
            tt = t.set_index("coin")
            top = tt.max_dd_pct.sort_values(ascending=False)
            tu = tt.drop(index=UAI, errors="ignore").max_dd_pct.sort_values(ascending=False)
            tm = tt.dd_mtm_pct.sort_values(ascending=False)
            to = tt.dd_own_pct.sort_values(ascending=False)
            epa = np.array([e[2] for e in ep])
            epu = np.array([e[2] for e in ep if e[0] != UAI])
            money_u = float(usd[eu].sum())
            SUM.append(dict(phase_ms=ph, cell=key, fills=len(d), coins=d.sym.nunique(), tape_end_share_pct=float((d.how == 3).mean() * 100) if len(d) else np.nan,
                            dd_max=top.iloc[0], dd_coin=top.index[0], dd_2=top.iloc[1], dd_2_coin=top.index[1], dd_5_sum=top.iloc[:5].sum(), dd_max_exUAI=tu.iloc[0], dd_exUAI_coin=tu.index[0],
                            dd_mtm_max=tm.iloc[0], dd_mtm_coin=tm.index[0], dd_own_max=to.iloc[0], dd_own_coin=to.index[0], coins_dd_gt10=int((top > 10).sum()),
                            money_usd=float(usd.sum()), money_exUAI_usd=money_u, money_pct_F0_same_phase=money_u / ex_f * 100, money_pct_L0_same_phase=money_u / ex_l * 100,
                            money_ex6_usd=float(usd[ex6.to_numpy()].sum()), money_ex6_pct_F0_ex6=float(usd[ex6.to_numpy()].sum()) / ex6_f * 100 if ex6_f else np.nan,
                            eps=len(ep), eps_lt2=int((epa < -2).sum()), eps_lt2_exUAI=int((epu < -2).sum()), eps_lt5=int((epa < -5).sum()), worst10_loss_pp=-float(np.sort(epa)[:10].sum()), worst10_loss_pp_exUAI=-float(np.sort(epu)[:10].sum()),
                            worst_ep_pct=float(epa.min()), book_cap_usd=bcap, book_dd_usd=bdd, book_dd_pct=bdd / bcap * 100 if bcap else np.nan, net_total_pct_of_capital=float(tt.net_pct.sum())))
    PC = pd.concat(PC, ignore_index=True)
    SUM = pd.DataFrame(SUM)
    # --- the null: each cell against F0 of the same phase (L1 against L0, as P1)
    NL = []
    for ph in PH:
        worstF = SUM[(SUM.phase_ms == ph) & (SUM.cell == F0)].dd_coin.iloc[0]
        worstL = SUM[(SUM.phase_ms == ph) & (SUM.cell == L0)].dd_coin.iloc[0]
        for key in cfgs:
            if key in (F0, L0):
                continue
            ref_key = L0 if key.startswith("live") else F0
            refd, d = runs[(ph, ref_key)], runs[(ph, key)]
            q = 1.0 - len(d) / len(refd)
            if q <= 0 or len(d) == 0:
                NL.append(dict(phase_ms=ph, cell=key, ref=ref_key, excl="-", mode="none", q=q, stat="no null (more fills than the reference)", obs=np.nan, p5=np.nan, p50=np.nan, p95=np.nan, share_draws_at_least_as_good=np.nan))
                continue
            ref = P1.Ref(refd, cap)
            obs = P1.Ref(d, cap)
            worst = worstL if ref_key == L0 else worstF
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
    NL = pd.DataFrame(NL)
    return PC, SUM, NL, CHK, big, cap, runs, EPS, cap_src


def read_rules(SUM, NL, cfgs_order):
    """One row per cell: the rule of the docstring, counted over the phases."""
    rows = []
    for key in cfgs_order:
        if key in (F0, L0):
            continue
        refk = L0 if key.startswith("live") else F0
        r = dict(cell=key, ref=refk)
        lowers = {}
        for mode in ("episode", "fill"):
            for exk in ("UAI", "worst"):
                cnt, tot = 0, 0
                for ph in PH:
                    g = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL["mode"] == mode)]
                    if not len(g):
                        continue
                    worst = SUM[(SUM.phase_ms == ph) & (SUM.cell == refk)].dd_coin.iloc[0]
                    ex = UAI if exk == "UAI" else worst
                    g = g[g.excl == ex].set_index("stat")
                    if not len(g):
                        continue
                    i_, ii_ = g.loc["episodes < -2 % ex-UAI"], g.loc["ten worst episodes, loss pp ex-UAI"]
                    tot += 1
                    cnt += int(bool(i_.obs < i_.p5 - 1e-12) or bool(ii_.obs < ii_.p5 - 1e-12))
                lowers[(mode, exk)] = (cnt, tot)
        for (mode, exk), (cnt, tot) in lowers.items():
            r[f"lower_{mode}_{exk}"] = f"{cnt} of {tot}" if tot else "no null"
        mon_cnt, mon_tot = 0, 0
        for ph in PH:
            g = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL["mode"] == "episode") & (NL.excl == UAI) & (NL.stat == "ex-UAI money $")]
            if len(g):
                mon_tot += 1
                mon_cnt += int(g.obs.iloc[0] > g.p95.iloc[0] + 1e-9)
        r["money_above_p95"] = f"{mon_cnt} of {mon_tot}" if mon_tot else "no null"
        s = SUM[SUM.cell == key].set_index("phase_ms")
        sr = SUM[SUM.cell == refk].set_index("phase_ms")
        s1 = SUM[SUM.cell == L1].set_index("phase_ms")
        r["dd_real_below_ref"] = f"{int((s.dd_max < sr.dd_max - 1e-9).sum())} of {len(PH)}"
        r["dd_mtm_below_ref"] = f"{int((s.dd_mtm_max < sr.dd_mtm_max - 1e-9).sum())} of {len(PH)}"
        r["dd_real_at_or_below_R0gate"] = f"{int((s.dd_max <= s1.dd_max + 1e-9).sum())} of {len(PH)}"
        r["dd_mtm_at_or_below_R0gate"] = f"{int((s.dd_mtm_max <= s1.dd_mtm_max + 1e-9).sum())} of {len(PH)}"
        r["dd_real_by_phase"] = " / ".join(f"{x:.1f}" for x in s.dd_max)
        r["dd_mtm_by_phase"] = " / ".join(f"{x:.1f}" for x in s.dd_mtm_max)
        r["money_exUAI_pct_ref_by_phase"] = " / ".join(f"{x:.0f}" for x in (s.money_pct_L0_same_phase if refk == L0 else s.money_pct_F0_same_phase))
        r["fills_by_phase"] = " / ".join(str(int(x)) for x in s.fills)
        # the rule
        ep_ok = all(v[1] > 0 and v[0] == v[1] for (m, _), v in lowers.items() if m == "episode")
        r["_ep_ok"] = ep_ok
        r["_below4"] = bool((s.dd_max < sr.dd_max - 1e-9).all() and (s.dd_mtm_max < sr.dd_mtm_max - 1e-9).all())
        r["_low3"] = all(v[1] > 0 and v[0] >= 3 for (m, _), v in lowers.items() if m == "episode")
        r["_mon3"] = mon_tot > 0 and mon_cnt >= 3
        r["_r0tail"] = bool((s.dd_max <= s1.dd_max + 1e-9).all() and (s.dd_mtm_max <= s1.dd_mtm_max + 1e-9).all())
        if r["_ep_ok"] and r["_below4"]:
            lab = "CHANGES THE TAIL"
        elif r["_mon3"] and not r["_low3"]:
            lab = "ONLY ADDS MONEY"
        else:
            lab = "mixed"
        if refk == F0 and not any(v[1] for v in lowers.values()):
            lab = "no null: " + ("tail below F0 at 4 of 4" if r["_below4"] else "tail not below F0 at 4 of 4")
        r["reading"] = lab
        r["reaches_R0_tail"] = "yes" if r["_r0tail"] else "no"
        rows.append(r)
    return pd.DataFrame(rows).drop(columns=[c for c in ("_ep_ok", "_below4", "_low3", "_mon3", "_r0tail")])


def f1(v):
    return "" if v != v else f"{v:.1f}"


def f2(v):
    return "" if v != v else f"{v:.2f}"


def md(df, cols, fmt=None, heads=None):
    fmt = fmt or {}
    heads = heads or {}
    out = ["| " + " | ".join(heads.get(c, c) for c in cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(fmt.get(c, lambda v: str(v))(r[c]) for c in cols) + " |")
    return "\n".join(out)


def write_all(PC, SUM, NL, CHK, big, cap, runs, EPS, cap_src, cfgs):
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
    S["mon"] = S.money_exUAI_usd.map(lambda v: f"{v:.0f}")
    with open(f"{OUT}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P7: R3's cap and the arm A3 on the frozen-centre base (% of the coin's one capital, the E1 base's; $ last)\n\n")
        f.write("Cells: `live-*` = the live centre exit (L0 the E1 base, L1 R0's gate cell); `frz30-*` = the centre frozen 30 s before the decision second (F0 = the frozen-centre base); `cap N` = N same-side positions of the coin open across windows, the refused rung re-armed; `reon` = re-entry (a), a measured column; `armWmKk` = the A3 arm: W minutes, K known wicks.\n\n")
        f.write("## A. per phase and cell: tail (realised, marked, own capital), episodes, book, money\n\n")
        f.write(md(S.sort_values(["ph", "cell"], key=lambda c: c.map({k: i for i, k in enumerate(cfgs)}) if c.name == "cell" else c),
                   ["ph", "cell", "fills", "coins", "tape_end_share_pct", "dd1", "ddm", "ddo", "dd1u", "book", "eps", "w10", "money_pct_F0_same_phase", "money_pct_L0_same_phase", "money_ex6_pct_F0_ex6", "mon"],
                   {"tape_end_share_pct": f1, "money_pct_F0_same_phase": f1, "money_pct_L0_same_phase": f1, "money_ex6_pct_F0_ex6": f1},
                   {"ph": "phase ms", "tape_end_share_pct": "closed at tape end %", "dd1": "largest dd % realised (coin)", "ddm": "largest dd % marked 1 s (coin)", "ddo": "largest dd % of the cell's own capital (coin)", "dd1u": "largest dd % without UAI (coin)",
                    "book": "book dd % of book capital", "eps": "episodes: all / < -2 % / < -2 % without UAI / < -5 %", "w10": "ten worst episodes, loss pp (all / without UAI)", "money_pct_F0_same_phase": "money without UAI, % of F0 same phase",
                    "money_pct_L0_same_phase": "money without UAI, % of E1 base same phase", "money_ex6_pct_F0_ex6": "money without the 6 heaviest, % of F0", "mon": "money without UAI $"}) + "\n\n")
        f.write("## B. the reading by cell (rule in the script's docstring; counts over the four phases)\n\n")
        cols = ["cell", "ref", "reading", "reaches_R0_tail", "lower_episode_UAI", "lower_episode_worst", "lower_fill_UAI", "lower_fill_worst", "money_above_p95", "dd_real_below_ref", "dd_mtm_below_ref", "dd_real_at_or_below_R0gate", "dd_mtm_at_or_below_R0gate",
                "dd_real_by_phase", "dd_mtm_by_phase", "money_exUAI_pct_ref_by_phase", "fills_by_phase"]
        f.write(md(RD, cols, None, {"lower_episode_UAI": "LOWER (episode null), without UAI", "lower_episode_worst": "LOWER (episode null), without the reference's worst coin", "lower_fill_UAI": "LOWER (fill null), without UAI",
                                    "lower_fill_worst": "LOWER (fill null), without the worst coin", "money_above_p95": "money above the null's p95", "dd_real_below_ref": "realised dd below the reference", "dd_mtm_below_ref": "marked dd below the reference",
                                    "dd_real_at_or_below_R0gate": "realised dd <= R0 gate cell", "dd_mtm_at_or_below_R0gate": "marked dd <= R0 gate cell", "dd_real_by_phase": "realised dd % by phase 0/250/500/750", "dd_mtm_by_phase": "marked dd % by phase",
                                    "money_exUAI_pct_ref_by_phase": "money without UAI % of the reference by phase", "fills_by_phase": "fills by phase"}) + "\n\n")
        f.write("## C. the tail rule per phase and cell (episode-level null; «LOWER» = below the null's p5 on (i) or (ii) without the coin named)\n\n")
        rows = []
        for ph in PH:
            for key in cfgs:
                g0 = NL[(NL.phase_ms == ph) & (NL.cell == key) & (NL["mode"] == "episode")]
                for excl in dict.fromkeys(g0.excl):
                    g = g0[g0.excl == excl].set_index("stat")
                    i_, ii_, bk, mo = g.loc["episodes < -2 % ex-UAI"], g.loc["ten worst episodes, loss pp ex-UAI"], g.loc["book dd % of book capital"], g.loc["ex-UAI money $"]
                    li, lii = bool(i_.obs < i_.p5 - 1e-12), bool(ii_.obs < ii_.p5 - 1e-12)
                    rows.append({"phase ms": ph, "cell": key, "reference": g.iloc[0].ref if "ref" in g.columns else "", "without": short(excl), "refused": f"{i_.q*100:.1f} %", "(i) episodes < -2 %: obs / p5 / p50": f"{i_.obs:.0f} / {i_.p5:.0f} / {i_.p50:.0f}",
                                 "(ii) ten worst, pp: obs / p5 / p50": f"{ii_.obs:.1f} / {ii_.p5:.1f} / {ii_.p50:.1f}", "LOWER": "yes" if (li or lii) else "no", "(iii) book dd %: obs / p5 / p50": f"{bk.obs:.1f} / {bk.p5:.1f} / {bk.p50:.1f}",
                                 "money $: obs / p95": f"{mo.obs:.0f} / {mo.p95:.0f}", "money above p95": "yes" if mo.obs > mo.p95 + 1e-9 else "no"})
                if not len(g0) and key not in (F0, L0):
                    rows.append({"phase ms": ph, "cell": key, "reference": "F0", "without": "-", "refused": "no null (more fills than the reference)"})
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
        f.write("## E. per coin, by phase (0 / 250 / 500 / 750 ms) for the reference cells and the frozen base: largest drawdown % realised / marked, net %\n\n")
        lead = set(SUM.dd_coin) | set(SUM.dd_exUAI_coin) | set(SUM.dd_mtm_coin) | {UAI}
        rows = []
        for c in sorted(set(big) | lead):
            r = {"coin": short(c), "E1 trades": int(base_trades.get(c, 0))}
            for key in (L0, L1, F0):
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
        f.write("# TK-1125 round-2 P7: per-coin tables, % of the coin's one capital (the E1 base's), $ last\n\nOne section per grid phase and cell; every coin with at least one fill. Columns: trades; net %; gross profit % / gross loss %; max drawdown % realised (largest fall of the running realised $, fills in the order of exit); max drawdown % marked at 1-s closes; Sharpe (daily returns of the coin's equity); best / worst trade % (of its 500 $); max losses in a row; win rate %; MFE % median / worst; MAE % median / worst; capital $ (* = own, the coin is outside the E1 base); net $.\n\n")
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


if __name__ == "__main__":
    PC, SUM, NL, CHK, big, cap, runs, EPS, cap_src = main()
    base_trades = pd.read_csv(f"{ROOT}/e1-exit-grid/base-per-coin.csv").set_index("coin").trades.to_dict()
    cfgs = list(dict.fromkeys(SUM.cell))
    RD = write_all(PC, SUM, NL, CHK, big, cap, runs, EPS, cap_src, cfgs)
    pd.set_option("display.width", 250, "display.max_columns", 60, "display.max_rows", 300)
    print(SUM[["phase_ms", "cell", "fills", "dd_max", "dd_coin", "dd_mtm_max", "dd_mtm_coin", "money_pct_F0_same_phase", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "book_dd_pct"]].round(1).to_string())
    print(RD[["cell", "reading", "reaches_R0_tail", "lower_episode_UAI", "lower_episode_worst", "money_above_p95", "dd_real_by_phase", "dd_mtm_by_phase"]].to_string())
