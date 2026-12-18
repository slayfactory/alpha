#!/usr/bin/env python3
"""TK-1125 gap rows 7-8 (tables stage; runs: `wick_g78.py` = the P7 engine, `wick_p3.py run` with P3_ENGINE=r2 = the R2 grid engine with the R3 cap; `run_wick_g78.sh`): the choices read at grid phase +0 only, read again at +250 / +500 / +750 ms, and R3's cap on the R2 base and on P8's W120 cell.
Owner: «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!» · «повторный вход - не знаю» (re-entry is a measured column only, never a recommended cell).

Inputs  <g78 dir>: run-grid-g78-ph<P>.npz (engine cells), run-grid-g78r2ph<P>.npz (R2-engine cells with the cap);  <p7 dir>: P7's frozen-centre cells (E2);  <p7b dir>: P7b's L0 / L1 and the caps on R0's gate cell;  <p9 dir>: P9's top 20 / 3 h cells (R6);
        <p8 dir>: P8's W120 cell (control);  <p1 dir>: P1's stored R2 base and L0 / L1 (controls);  <wick-only dir>: e1-exit-grid/base-per-coin.csv (the one capital per coin), r4-return-features/features.csv.gz (the blind check of reln_30).
Usage:  python wick_g78_agg.py <g78 dir> <p7 dir> <p7b dir> <p9 dir> <p8 dir> <p1 dir> <wick-only dir> <out dir> [nproc]      (numpy + pandas; the library is `wick_p1r2_agg.py`, `wick_p7_agg.py`, `wick_p7b_agg.py`)

Definitions (fixed here BEFORE the numbers were read; one month 14.10-13.11.2026 by UTC entry date, seen data, nothing registered)
  capital     one per coin: the E1 base's (phase 0, 56 coins); a coin outside it keeps the largest own capital over all cells and phases (cap_src `own`). Every drawdown is % of it, realised and marked at 1-s closes (P3).
  money       ex-UAI money in % of R0's gate cell L1 of the SAME phase (the brief's denominator), and in % of the cell's own base (L0 or the cap-none cell) of the same phase. A cost column, never a result.
  base        the cell the choice was made on: L0 (the E1 base, ungated, live centre) for E1's rules, E2's frozen centre, R3's ungated caps, R4's cut and R6's list; L1 for R3's caps on the gate cell; the cap-none cell of the same base for R3's cap on R2's W60 base and on P8's W120 cell.
  tail rule   (record §1.2) per cell, phase and reference: the episode-level random refusal of the reference's fills at the cell's own fill share q = 1 - fills(cell) / fills(reference) (1 000 draws, seed 7; a second reading drops fills): (i) episodes worse than -2 % of the coin's capital,
              (ii) the sum of the ten worst episodes (a loss, pp), without the excluded coin, (iii) the book's drawdown in % of the book's own capital. The excluded coin: UAI AND the reference's worst coin of that phase. «LOWER» = below the null's p5 on (i) or (ii).
              The cost column: ex-UAI money against the same null's p95. A cell with no fewer fills than its reference has no such null (q <= 0): «no null».
  money-matched   for the exit cells (E1's rules, E2's frozen centre: an exit keeps the fills, so q = 0): the reference's fills are refused at random, episode level, at q_m = 1 - money(cell) / money(reference) (ex-UAI money, 0 < q_m <= 1; 1 000 draws, seed 7), so the null keeps the cell's money in
              expectation (P5b's supplement to the record's rule). «LOWER» as above.
  Reading by cell (mine, written before the numbers; counts over the four phases; base as above)
              BELOW BASE'S TAIL       realised AND marked largest drawdown strictly below the base's at 4 of 4 phases;
              CUTS THE TAIL           BELOW BASE'S TAIL AND LOWER than the random refusal of the base (episode null) at 4 of 4 phases on both exclusions;
              ONLY ADDS MONEY         money above the null's p95 at >= 3 of 4 phases and not LOWER at >= 3 of 4;  EQUAL TO BASE = the same fills as the base at all four phases (the cap never binds);  no null = more fills than the base;  otherwise «mixed».
  Does the +0 choice hold at the other phases (one line per check; the criterion is the check's own, from its README, counted at each phase)
              E1       the rule's coins above - coins below the centre exit (net $ per coin, |delta| <= 0.5 $ = equal): E1's reading «no rule beats the centre exit on more coins than it loses» HOLDS at a phase when above - below <= 0 for each of the four rules;
                       and the rule's cut of the UAI episode (the largest UAI episode's loss under the rule <= half the centre exit's) at the phase.
              E2       the frozen centre's coins above - coins below the live centre (same count): E2's reading «above > below» (37 / 38 / 37 above, 19 / 18 / 19 below at +0) HOLDS at a phase when above > below; «UAI is not cut» when the UAI episode's loss is more than half the live centre's.
              R3       the cap's tail below its base's at the phase (realised AND marked) and its money >= 90 % of the base's (R3's bar): a cell HOLDS when both at 4 of 4 phases; cap 2 on R0's gate cell is the +0 choice there, cap 4 (+ re-entry) the ungated one.
              R4       reln_30 (prints / s over the last 30 s against the last hour, before t_in - 4 ms) refused above R4's +0 cut 7.158 (the pooled 80th percentile at +0, 400 of 1 998): at the phase the refused set's lift (share of fills held over 120 s in it / in all fills) >= 1.5 AND
                       the share of the long-held fills' loss it refuses > the share of the rest's profit it refuses (R4's own two columns, +0: 1.81, 41.7 % against 27.8 %).
              R6       top 20 / 3 h on the E1 base's ungated list: the list's realised AND marked largest drawdown above L0's at the phase (R6 «not different» = no lower tail), money in % of L1.
  Looks: ~40 cells x 4 phases x 2 exclusions x 2 statistics against a one-sided p5: a chance LOWER is expected in about 5 % of looks. A count on one month, a direction, not a closure."""
import glob
import multiprocessing as mp
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as P1
import wick_p7_agg as P7
import wick_p7b_agg as P7B
from wick_e1_metrics import coin_metrics, POS, MS0, MS1

G78D, P7D, P7BD, P9D, P8D, P1D, ROOT, OUT = sys.argv[1:9] if __name__ == "__main__" else (None,) * 8
NPROC = int(sys.argv[9]) if __name__ == "__main__" and len(sys.argv) > 9 else 3
PH = P7.PH
UAI = "UAIUSDT"
L0, L1 = P7.L0, P7.L1
f1, f2, md, short = P7.f1, P7.f2, P7.md, P7.short

E1_RULES = ("stop4d", "stop1d", "tstop_a0_b0.25", "ttakeI4V")
E1C = [f"e1-{r}-nogate-capnone-reoff" for r in E1_RULES]
E2C = ["frz30-nogate-capnone-reoff", "frz10-nogate-capnone-reoff", "frz60-nogate-capnone-reoff"]
R3U = [f"live-nogate-cap{c}-reoff" for c in (6, 4, 2)] + ["live-nogate-capnone-reon"] + [f"live-nogate-cap{c}-reon" for c in (6, 4, 2)]
R3G = [f"live-gate0.33-cap{c}-reoff" for c in (6, 4, 2)] + ["live-gate0.33-capnone-reon"] + [f"live-gate0.33-cap{c}-reon" for c in (6, 4, 2)]
R4C = "r4-reln30gt7.158-live-nogate-capnone-reoff"
R4CUT = 7.158
R6U, R6G = "top20-natr3h-nogate", "top20-natr3h-gate0.33"
R2B, W120 = "W60-f2-a0.33@5/30", "W120-p15-a0.33@5/30"
CAPS = (2, 3, 5)
R2C = [f"{R2B}-cap{c}" for c in CAPS]
W120C = [f"{W120}-cap{c}" for c in CAPS]
# group -> (title, base, cells, null kinds)
GROUPS = [
    ("A", "E1's exit rules chosen at +0 (ungated base, live exit replaced by the rule; money-matched null: an exit keeps the fills)", L0, [L0] + E1C, ("share", "money")),
    ("B", "E2's frozen centre (P7's run, lag 10 / 30 / 60 s; the +0 choice is 30 s)", L0, [L0] + E2C, ("share", "money")),
    ("C1", "R3's cap and re-entry on the ungated base (the refused rung re-armed; re-entry a measured column)", L0, [L0] + R3U, ("share",)),
    ("C2", "R3's cap and re-entry on R0's gate cell (P7b's run)", L1, [L1] + R3G, ("share",)),
    ("D", "R4's reln_30 cut (fills above the +0 cut refused, post-hoc subset of L0's fills)", L0, [L0, R4C], ("share",)),
    ("E", "R6's top 20 / 3 h list (P9's run): ungated list and under R0's gate", L0, [L0, L1, R6U, R6G], ("share",)),
    ("F1", "R3's cap 2 / 3 / 5 on R2's W60 / 2 % / 5-30 s base (R2 grid engine)", R2B, [R2B] + R2C, ("share",)),
    ("F2", "R3's cap 2 / 3 / 5 on P8's W120 / p15 / 5-30 s cell (R2 grid engine)", W120, [W120] + W120C, ("share",)),
]
BASE = {c: g[2] for g in GROUPS for c in g[3] if c != g[2]}
BASE[R6G] = R6U
MONEYM = set(E1C) | set(E2C)                                 # exit cells: the money-matched null

RUNS, MTM = {}, {}


def read_file(fn, ph, only=None):
    z = np.load(fn, allow_pickle=True)
    cf = [str(x) for x in z["cfgs"]]
    cols = [str(c) for c in z["fcols"]]
    mc = [str(c) for c in z["mcols"]] if "M" in z else None
    syms = [str(s) for s in z["syms"]]
    got = []
    for k, name in enumerate(cf):
        key = name
        if "|" in name:
            p_, key = name.split("|", 1)
            if int(p_[2:]) != ph:                            # P9's files hold all four phases: keep the cells of this one
                continue
        if only is not None and key not in only:
            continue
        F = z["F"][z["F"][:, 0] == k]
        d = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
        msk = (F[:, cols.index("t_in")] >= MS0) & (F[:, cols.index("t_in")] < MS1)
        d["how"] = F[msk, cols.index("how")]
        if "reln30" in cols:
            d["reln30"] = F[msk, cols.index("reln30")]
        mt = None
        if mc is not None:
            M = z["M"][z["M"][:, mc.index("cfg")] == k]
            mt = {syms[int(r[mc.index("coin")])]: (float(r[mc.index("dd_mtm_usd")]), float(r[mc.index("dd_real_usd")])) for r in M}
        got.append((key, d, mt))
    return got


def find(dirs, names):
    for d in dirs:
        for n in names:
            if os.path.exists(f"{d}/{n}"):
                return f"{d}/{n}"
    return None


def load_all():
    """Every cell of the checks, by (phase, name); the first source wins (my own run), and the controls compare the others against it."""
    other = {}
    for ph in PH:
        srcs = [("g78", [f"{G78D}/run-grid-g78-ph{ph}.npz"], None), ("g78r2", [f"{G78D}/run-grid-g78r2ph{ph}.npz"], None),
                ("p7b", [f"{P7BD}/runs/run-grid-p7-ph{ph}.npz", f"{P7BD}/run-grid-p7-ph{ph}.npz"], {L0, L1} | set(R3G)),
                ("p7", [f"{P7D}/runs/run-grid-p7-ph{ph}.npz", f"{P7D}/run-grid-p7-ph{ph}.npz"], {L0, L1} | set(E2C)),
                ("p8", [f"{P8D}/runs/run-grid-p8ph{ph}.npz", f"{P8D}/run-grid-p8ph{ph}.npz"], {W120})]
        for tag, cands, only in srcs:
            fn = next((c for c in cands if os.path.exists(c)), None)
            if fn is None:
                if tag in ("g78", "g78r2", "p7b", "p7"):
                    print(f"missing {tag} phase {ph}: {cands}")
                continue
            for key, d, mt in read_file(fn, ph, only):
                if (ph, key) in RUNS:
                    other[(ph, key, tag)] = d
                else:
                    RUNS[(ph, key)] = d
                    MTM[(ph, key)] = mt
        for fn in sorted(glob.glob(f"{P9D}/runs/run-grid-p9*.npz") + glob.glob(f"{P9D}/run-grid-p9*.npz")):
            for key, d, mt in read_file(fn, ph, {R6U, R6G}):
                if (ph, key) not in RUNS:
                    RUNS[(ph, key)], MTM[(ph, key)] = d, mt
    return other


def controls(other):
    """Blind checks: (1) the cells present in two sources (L0 / L1, W120, P7b's, P7's) are equal fill by fill; (2) P1's stored cells (L0, L1, the R2 base) equal mine; (3) my cap-none cells of the R2 engine = P1's / P8's stored cells."""
    rows = []
    for (ph, key, tag), d in sorted(other.items()):
        a = RUNS[(ph, key)]
        rows.append(dict(phase_ms=ph, cell=key, against=f"{tag} run", fills_mine=len(a), fills_other=len(d), equal_fill_by_fill=P1.keyset(a) == P1.keyset(d)))
    for ph in PH:
        z = np.load(f"{P1D}/run-ph{ph}.npz", allow_pickle=True)
        cf, cols = [str(x) for x in z["cfgs"]], [str(c) for c in z["fcols"]]
        for key, nm in (("nogate-capnone-reoff", L0), ("gate0.33-capnone-reoff", L1)):
            F = z["F"][z["F"][:, 0] == cf.index(key)]
            b = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
            if (ph, nm) in RUNS:
                rows.append(dict(phase_ms=ph, cell=nm, against="P1 stored", fills_mine=len(RUNS[(ph, nm)]), fills_other=len(b), equal_fill_by_fill=P1.keyset(RUNS[(ph, nm)]) == P1.keyset(b)))
        fn = f"{P1D}/run-grid-ph{ph}.npz"
        if os.path.exists(fn):
            z = np.load(fn, allow_pickle=True)
            cf, cols = [str(x) for x in z["cfgs"]], [str(c) for c in z["fcols"]]
            if R2B in cf and (ph, R2B) in RUNS:
                F = z["F"][z["F"][:, 0] == cf.index(R2B)]
                b = P1.frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
                rows.append(dict(phase_ms=ph, cell=R2B, against="P1 stored", fills_mine=len(RUNS[(ph, R2B)]), fills_other=len(b), equal_fill_by_fill=P1.keyset(RUNS[(ph, R2B)]) == P1.keyset(b)))
    return pd.DataFrame(rows)


def r4_blind(base):
    """reln_30 of my L0 fills at +0 against R4's stored features (join on coin and entry ms); R4's 400 refused fills above its cut."""
    if (0, L0) not in RUNS:
        return pd.DataFrame([dict(note="phase 0 not in this run")])
    fe = pd.read_csv(f"{ROOT}/r4-return-features/features.csv.gz", usecols=["coin", "t_in", "reln_30"])
    d = RUNS[(0, L0)][["sym", "t_in", "reln30"]].copy()
    d["k"] = d.sym + "|" + d.t_in.round(0).astype(int).astype(str)
    fe["k"] = fe.coin + "|" + fe.t_in.round(0).astype(int).astype(str)
    m = d.merge(fe[["k", "reln_30"]], on="k", how="outer", indicator=True)
    both = m[m._merge == "both"]
    diff = (both.reln30 - both.reln_30).abs()
    same = ((both.reln30 == both.reln_30) | (both.reln30.isna() & both.reln_30.isna()) | (diff < 1e-9)).sum()
    return pd.DataFrame([dict(fills_mine_phase0=len(d), fills_r4=len(fe), joined=len(both), only_mine=int((m._merge == "left_only").sum()), only_r4=int((m._merge == "right_only").sum()), equal_reln30=int(same),
                              refused_above_cut_mine=int((d.reln30 > R4CUT).sum()), refused_above_cut_r4=int((fe.reln_30 > R4CUT).sum()))])


def r4_split(ph_list=PH):
    """R4's own columns on the fills of L0 at every phase: refused set above the cut, lift of the long-held (> 120 s), the share of the long-held loss and of the rest's profit it refuses, pooled AUC of reln_30 for the long label, and the phase's own cut for 20 %."""
    rows = []
    for ph in ph_list:
        d = RUNS[(ph, L0)].copy()
        d["usd"] = POS * d.net / 1e4
        d["long"] = (d.t_out - d.t_in) / 1000.0 > 120.0
        ref = d.reln30 > R4CUT
        n, nl = len(d), int(d.long.sum())
        nr, nrl = int(ref.sum()), int((ref & d.long).sum())
        lift = (nrl / nr) / (nl / n) if nr and nl else np.nan
        long_usd, rest_usd = float(d.usd[d.long].sum()), float(d.usd[~d.long].sum())
        cut = 100 * float(d.usd[ref & d.long].sum()) / long_usd if long_usd else np.nan
        give = 100 * float(d.usd[ref & ~d.long].sum()) / rest_usd if rest_usd else np.nan
        ok = d.reln30.notna()
        rk = d.reln30[ok].rank()
        n1, n0 = int(d.long[ok].sum()), int((~d.long[ok]).sum())
        auc = (rk[d.long[ok]].sum() - n1 * (n1 + 1) / 2) / (n1 * n0) if n1 and n0 else np.nan
        rows.append(dict(phase_ms=ph, fills=n, long_held=nl, refused=nr, refused_pct_of_fills=100 * nr / n, refused_long=nrl, lift=lift, long_loss_usd=long_usd, rest_profit_usd=rest_usd,
                         refused_share_of_long_loss_pct=cut, refused_share_of_rest_profit_pct=give, auc_reln30_long=auc, phase_own_80th_pct_of_reln30=float(d.reln30.quantile(0.8))))
    return pd.DataFrame(rows)


def coin_net(PC, ph, key):
    t = PC[(PC.phase_ms == ph) & (PC.cell == key)]
    return dict(zip(t.coin, t.net_usd))


def above_below(PC, ph, key, ref_key):
    a, b = coin_net(PC, ph, key), coin_net(PC, ph, ref_key)
    up = eq = dn = 0
    for c in set(a) | set(b):
        dlt = a.get(c, 0.0) - b.get(c, 0.0)
        if dlt > 0.5:
            up += 1
        elif dlt < -0.5:
            dn += 1
        else:
            eq += 1
    return up, eq, dn


def uai_worst(EPS, ph, key):
    e = EPS[(EPS.phase_ms == ph) & (EPS.cell == key) & (EPS.coin == UAI)]
    return float(e.episode_pct_of_capital.min()) if len(e) else 0.0


def null_job(args):
    ph, cell, ref_key, kind, excl, modes = args
    cap = CAPD
    refd, d = RUNS[(ph, ref_key)], RUNS[(ph, cell)]
    if kind == "share":
        q = 1.0 - len(d) / len(refd)
    else:
        mr = float((POS * refd.net[refd.sym != UAI] / 1e4).sum())
        mc = float((POS * d.net[d.sym != UAI] / 1e4).sum())
        q = 1.0 - mc / mr if mr > 0 else np.nan
    if not (q > 1e-12 and q <= 1.0) or len(d) == 0:
        return [dict(phase_ms=ph, cell=cell, ref=ref_key, kind=kind, excl="-", mode="none", q=q, stat="no null", obs=np.nan, p5=np.nan, p50=np.nan, p95=np.nan, share_draws_at_least_as_good=np.nan)]
    ref, obs = P1.Ref(refd, cap), P1.Ref(d, cap)
    ref.iuai = ref.coins.index(excl) if excl in ref.coins else -1
    obs.iuai = obs.coins.index(excl) if excl in obs.coins else -1
    o = obs.stat(np.ones(obs.n))
    out = []
    for mode in modes:
        S = P1.null_draws(ref, q, mode)
        for j, nm in enumerate(P1.STAT):
            col = S[:, j]
            better = (col >= o[j]).mean() if nm == "ex-UAI money $" else (col <= o[j]).mean()
            out.append(dict(phase_ms=ph, cell=cell, ref=ref_key, kind=kind, excl=excl, mode=mode, q=q, stat=nm, obs=o[j], p5=np.percentile(col, 5), p50=np.percentile(col, 50), p95=np.percentile(col, 95), share_draws_at_least_as_good=better))
    return out


CAPD = None


def run_nulls(SUM, cells_present):
    jobs = []
    for _g, _t, base, cells, kinds in GROUPS:
        for cell in cells:
            if cell == base or not all((ph, cell) in RUNS for ph in PH):
                continue
            refs = [(base, k) for k in kinds if k == "share" or cell in MONEYM]
            if base != L0 and L0 in cells_present:
                refs.append((L0, "share"))
            if cell == R6G:
                refs.append((R6U, "share"))
            for ph in PH:
                for ref_key, kind in dict.fromkeys(refs):
                    if (ph, ref_key) not in RUNS:
                        continue
                    worst = SUM[(SUM.phase_ms == ph) & (SUM.cell == ref_key)].dd_coin.iloc[0]
                    for excl in dict.fromkeys([UAI, worst]):
                        jobs.append((ph, cell, ref_key, kind, excl, ("episode", "fill") if kind == "share" else ("episode",)))
    jobs = list(dict.fromkeys(jobs))
    print(f"null jobs {len(jobs)}", flush=True)
    with mp.get_context("fork").Pool(NPROC) as pool:
        res = pool.map(null_job, jobs, chunksize=1)
    return pd.DataFrame([r for rr in res for r in rr])


def lower(NL, SUM, cell, ref_key, kind, mode, exk):
    cnt = tot = 0
    for ph in PH:
        g = NL[(NL.phase_ms == ph) & (NL.cell == cell) & (NL.ref == ref_key) & (NL.kind == kind) & (NL["mode"] == mode)]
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


def by4(S, col, fmt=f1):
    return " / ".join(fmt(x) for x in S.set_index("phase_ms").loc[list(PH), col])


def read_cell(SUM, NL, cell, base):
    s = SUM[SUM.cell == cell].set_index("phase_ms")
    sb = SUM[SUM.cell == base].set_index("phase_ms")
    r = dict(cell=cell, base=base)
    low = {}
    for ref_key in dict.fromkeys([base, L0]):
        for kind in ("share", "money"):
            for mode in ("episode", "fill"):
                for exk in ("UAI", "worst"):
                    cnt, tot = lower(NL, SUM, cell, ref_key, kind, mode, exk)
                    low[(ref_key, kind, mode, exk)] = (cnt, tot)
                    if tot:
                        r[f"lower_{'base' if ref_key == base else 'L0'}_{kind}_{mode}_{exk}"] = f"{cnt} of {tot}"
    mc = mt = 0
    for ph in PH:
        g = NL[(NL.phase_ms == ph) & (NL.cell == cell) & (NL.ref == base) & (NL.kind == ("money" if cell in MONEYM else "share")) & (NL["mode"] == "episode") & (NL.excl == UAI) & (NL.stat == "ex-UAI money $")]
        if len(g):
            mt += 1
            mc += int(g.obs.iloc[0] > g.p95.iloc[0] + 1e-9)
    r["money_above_p95_base"] = f"{mc} of {mt}" if mt else "no null"
    below_r, below_m = int((s.dd_max < sb.dd_max - 1e-9).sum()), int((s.dd_mtm_max < sb.dd_mtm_max - 1e-9).sum())
    r["dd_real_below_base"], r["dd_mtm_below_base"] = f"{below_r} of {len(PH)}", f"{below_m} of {len(PH)}"
    r["money_ge_90_of_base_all_phases"] = "yes" if (s.money_exUAI_usd / sb.money_exUAI_usd >= 0.9).all() else "no"
    r["money_pct_base_by_phase"] = " / ".join(f"{100 * a / b:.0f}" for a, b in zip(s.money_exUAI_usd, sb.money_exUAI_usd))
    below4 = below_r == len(PH) and below_m == len(PH)
    same = bool(all(P1.keyset(RUNS[(ph, cell)]) == P1.keyset(RUNS[(ph, base)]) for ph in PH))
    nkind = "money" if cell in MONEYM else "share"            # exit cells (E1, E2): the money-matched null, the fills are the base's
    r["null_kind"] = "money-matched" if nkind == "money" else "fill share"
    sh = {k: v for k, v in low.items() if k[0] == base and k[1] == nkind and k[2] == "episode"}
    nonull = not any(v[1] for v in sh.values())
    ep_ok = bool(sh) and all(v[1] > 0 and v[0] == v[1] for v in sh.values())
    low3 = bool(sh) and all(v[1] > 0 and v[0] >= 3 for v in sh.values())
    mon3 = mt > 0 and mc >= 3
    if same:
        lab = "EQUAL TO BASE (never binds)"
    elif nonull:
        lab = "no null (no fewer fills than the base, no money below it): " + ("BELOW BASE'S TAIL" if below4 else "tail not below the base's at 4 of 4")
    elif ep_ok and below4:
        lab = "CUTS THE TAIL"
    elif below4:
        lab = "BELOW BASE'S TAIL, not LOWER than a random refusal"
    elif mon3 and not low3:
        lab = "ONLY ADDS MONEY"
    else:
        lab = "mixed"
    r["reading"] = lab
    return r


def main():
    global CAPD
    other = load_all()
    for k in (L0, L1):
        assert all((ph, k) in RUNS for ph in PH), f"{k} missing"
    base = pd.read_csv(f"{ROOT}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    cells_present = [c for g in GROUPS for c in g[3] if all((ph, c) in RUNS for ph in PH)]
    cells_present = list(dict.fromkeys(cells_present))
    missing = [c for g in GROUPS for c in g[3] if c not in cells_present]
    print("cells present", len(cells_present), "missing", missing, flush=True)
    cap, cap_src = P7B.capital(RUNS, base)
    CAPD = cap
    with_marks = [c for c in cells_present if all(MTM.get((ph, c)) is not None for ph in PH)]
    PC, SUM, EPS = P7B.summarise(RUNS, MTM, with_marks, cap, cap_src)
    EPSDF = pd.DataFrame(EPS, columns=["phase_ms", "cell", "coin", "t_start_ms", "episode_pct_of_capital", "fills"])
    # blind checks
    CHK = controls(other)
    R4B, R4S = r4_blind(base), r4_split()
    print(CHK.to_string(), flush=True)
    NL = run_nulls(SUM, cells_present)
    rows = []
    for g, title, bse, cells, _k in GROUPS:
        for c in cells:
            if c != bse and c in with_marks:
                r = read_cell(SUM, NL, c, bse)
                r["group"] = g
                rows.append(r)
    RD = pd.DataFrame(rows)
    # the +0 choices at the phases: coins above / below, the UAI episode, the E2 tape-end share, R4's lift
    AB = []
    for ph in PH:
        for c in E1C + E2C:
            if c in with_marks:
                u, e, d = above_below(PC, ph, c, L0)
                how = RUNS[(ph, c)].how
                AB.append(dict(phase_ms=ph, cell=c, coins_above=u, coins_equal=e, coins_below=d, above_minus_below=u - d, uai_worst_episode_pct=uai_worst(EPSDF, ph, c), uai_worst_episode_L0_pct=uai_worst(EPSDF, ph, L0),
                               fills_closed_at_tape_end_pct=100 * float((how == 3).mean()) if len(how) else np.nan))
    AB = pd.DataFrame(AB)
    HD = holds_table(SUM, AB, R4S)
    os.makedirs(OUT, exist_ok=True)
    HD.to_csv(f"{OUT}/choice-holds-by-phase.csv", index=False)
    PC.to_csv(f"{OUT}/per-coin-phase-cell.csv", index=False, float_format="%.4f")
    SUM.to_csv(f"{OUT}/summary-phase-cell.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{OUT}/null-phase-cell.csv", index=False, float_format="%.4f")
    CHK.to_csv(f"{OUT}/control-check.csv", index=False)
    R4B.to_csv(f"{OUT}/control-check-r4-reln30.csv", index=False)
    R4S.to_csv(f"{OUT}/r4-split-by-phase.csv", index=False, float_format="%.4f")
    RD.to_csv(f"{OUT}/reading-by-cell.csv", index=False)
    AB.to_csv(f"{OUT}/coins-above-below-by-phase.csv", index=False, float_format="%.4f")
    EPSDF.to_csv(f"{OUT}/episodes.csv.gz", index=False, float_format="%.4f", compression="gzip")
    FL = []
    for ph in PH:
        for key in with_marks:
            d = RUNS[(ph, key)].copy()
            d.insert(0, "cell", key)
            d.insert(0, "phase_ms", ph)
            FL.append(d)
    pd.concat(FL, ignore_index=True).to_csv(f"{OUT}/fills-by-phase-cell.csv.gz", index=False, float_format="%.6f", compression="gzip")
    write_tables(PC, SUM, NL, RD, AB, R4S, R4B, CHK, EPSDF, cap, cap_src, with_marks, base, HD)
    pd.set_option("display.width", 250, "display.max_columns", 60, "display.max_rows", 400)
    print(SUM[["phase_ms", "cell", "fills", "dd_max", "dd_coin", "dd_mtm_max", "dd_mtm_coin", "money_pct_L1_same_phase", "eps_lt2_exUAI", "book_dd_pct"]].round(1).to_string())
    print(RD[["group", "cell", "reading", "dd_real_below_base", "dd_mtm_below_base", "money_pct_base_by_phase"]].to_string())
    print(AB.round(1).to_string())
    print(R4S.round(2).to_string())


def holds_table(SUM, AB, R4S):
    """Does the +0 choice hold at each phase: the check's own criterion (docstring), one row per cell and phase."""
    rows = []
    sm = SUM.set_index(["cell", "phase_ms"])
    for _, r in AB.iterrows():
        isE1 = r.cell in E1C
        l0u, cu = r.uai_worst_episode_L0_pct, r.uai_worst_episode_pct
        uai_cut = (cu >= 0.5 * l0u) if l0u < -0.5 else None
        if isE1:
            rows.append(dict(check="E1", cell=r.cell, phase_ms=r.phase_ms, criterion="coins above - below the centre exit <= 0 (E1's reading holds)", value=f"{int(r.coins_above)} / {int(r.coins_equal)} / {int(r.coins_below)}", holds="yes" if r.above_minus_below <= 0 else "no",
                             uai=("cut" if uai_cut else "not cut") if uai_cut is not None else "n/a"))
        else:
            rows.append(dict(check="E2", cell=r.cell, phase_ms=r.phase_ms, criterion="coins above > below the live centre (E2's reading holds)", value=f"{int(r.coins_above)} / {int(r.coins_equal)} / {int(r.coins_below)}", holds="yes" if r.above_minus_below > 0 else "no",
                             uai=("cut" if uai_cut else "not cut") if uai_cut is not None else "n/a"))
    for g, _t, bse, cells, _k in GROUPS:
        if g not in ("C1", "C2", "F1", "F2"):
            continue
        for c in cells:
            if c == bse or (c, PH[0]) not in sm.index:
                continue
            for ph in PH:
                a, b = sm.loc[(c, ph)], sm.loc[(bse, ph)]
                below = bool(a.dd_max < b.dd_max - 1e-9 and a.dd_mtm_max < b.dd_mtm_max - 1e-9)
                mp_ = 100 * a.money_exUAI_usd / b.money_exUAI_usd if b.money_exUAI_usd else np.nan
                rows.append(dict(check="R3 " + g, cell=c, phase_ms=ph, criterion="realised AND marked dd below the base's, money >= 90 % of the base's", value=f"{a.dd_max:.1f} / {a.dd_mtm_max:.1f} against {b.dd_max:.1f} / {b.dd_mtm_max:.1f}; money {mp_:.0f} %",
                                 holds="yes" if (below and mp_ >= 90) else "no", uai=""))
    for _, r in R4S.iterrows():
        rows.append(dict(check="R4", cell=R4C, phase_ms=int(r.phase_ms), criterion="lift >= 1.5 and the refused share of the long-held loss > the refused share of the rest's profit", value=f"lift {r.lift:.2f}; {r.refused_share_of_long_loss_pct:.1f} % against {r.refused_share_of_rest_profit_pct:.1f} %",
                         holds="yes" if (r.lift >= 1.5 and r.refused_share_of_long_loss_pct > r.refused_share_of_rest_profit_pct) else "no", uai=""))
    for c in (R6U, R6G):
        if (c, PH[0]) not in sm.index:
            continue
        for ph in PH:
            a, b = sm.loc[(c, ph)], sm.loc[(L0, ph)]
            above = bool(a.dd_max > b.dd_max + 1e-9 and a.dd_mtm_max > b.dd_mtm_max + 1e-9)
            rows.append(dict(check="R6", cell=c, phase_ms=ph, criterion="realised AND marked dd above the E1 base's (no lower tail)", value=f"{a.dd_max:.1f} / {a.dd_mtm_max:.1f} against {b.dd_max:.1f} / {b.dd_mtm_max:.1f}; money {a.money_pct_L1_same_phase:.0f} % of L1",
                             holds="yes" if above else "no", uai=""))
    return pd.DataFrame(rows)


def tab_a(S, cells, labels=None):
    rows = []
    for c in cells:
        s = S[S.cell == c]
        if not len(s):
            continue
        r = {"cell": c, "fills": by4(s, "fills", lambda v: str(int(v))), "coins": by4(s, "coins", lambda v: str(int(v)))}
        r["dd realised % (coin)"] = " / ".join(f"{a:.1f} ({short(b)})" for a, b in zip(s.set_index("phase_ms").loc[list(PH), "dd_max"], s.set_index("phase_ms").loc[list(PH), "dd_coin"]))
        r["dd marked % (coin)"] = " / ".join(f"{a:.1f} ({short(b)})" for a, b in zip(s.set_index("phase_ms").loc[list(PH), "dd_mtm_max"], s.set_index("phase_ms").loc[list(PH), "dd_mtm_coin"]))
        r["money % of L1"] = by4(s, "money_pct_L1_same_phase", lambda v: f"{v:.0f}")
        r["money % of L0"] = by4(s, "money_pct_L0_same_phase", lambda v: f"{v:.0f}")
        r["eps < -2 % ex-UAI"] = by4(s, "eps_lt2_exUAI", lambda v: str(int(v)))
        r["ten worst pp ex-UAI"] = by4(s, "worst10_loss_pp_exUAI")
        r["book dd %"] = by4(s, "book_dd_pct")
        r["money ex-UAI $"] = by4(s, "money_exUAI_usd", lambda v: f"{v:.0f}")
        rows.append(r)
    return pd.DataFrame(rows)


def write_tables(PC, SUM, NL, RD, AB, R4S, R4B, CHK, EPSDF, cap, cap_src, with_marks, base, HD):
    base_trades = base.trades.to_dict()
    with open(f"{OUT}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 gap rows 7-8: the +0 choices at four grid phases, R3's cap on R2's W60 base and on P8's W120 cell (% of the coin's one capital, the E1 base's; $ last)\n\n")
        f.write("Columns by phase +0 / +250 / +500 / +750 ms. `money % of L1` = ex-UAI money in % of R0's gate cell of the SAME phase (the brief's denominator); `money % of L0` = of the E1 base (ungated) of the same phase. The largest drawdowns are of the coin's one capital; (coin) = the coin that holds it.\n\n")
        for g, title, bse, cells, _k in GROUPS:
            f.write(f"## {g}. {title}\n\nBase: `{bse}`.\n\n")
            T = tab_a(SUM, cells)
            f.write(md(T, list(T.columns)) + "\n\n")
            r = RD[RD.group == g]
            if len(r):
                cols = ["cell", "null_kind", "reading", "lower_base_share_episode_UAI", "lower_base_share_episode_worst", "lower_base_share_fill_UAI", "lower_base_share_fill_worst", "lower_base_money_episode_UAI", "lower_base_money_episode_worst", "money_above_p95_base",
                        "dd_real_below_base", "dd_mtm_below_base", "money_ge_90_of_base_all_phases", "money_pct_base_by_phase"]
                cols = [c for c in cols if c in r.columns]
                f.write("Reading (the rule of the docstring; counts over the four phases; «LOWER» = below a random refusal of the base's episodes at the cell's fill share (share) or at its money share (money); `lower_L0_*` against the ungated reference in `reading-by-cell.csv`):\n\n")
                f.write(md(r.fillna(""), cols) + "\n\n")
        f.write("## Does the +0 choice hold at each phase (the check's own criterion, docstring)\n\n")
        H = HD.copy()
        H["phase"] = H.phase_ms.astype(int)
        f.write(md(H[["check", "cell", "phase", "criterion", "value", "holds", "uai"]], ["check", "cell", "phase", "criterion", "value", "holds", "uai"], None, {"uai": "UAI episode"}) + "\n\n")
        f.write("## +0 choices counted at each phase: coins above / equal / below the base (net $ per coin, |delta| <= 0.5 $ = equal), the UAI episode, fills closed at the tape end\n\n")
        A = AB.copy()
        A["phase"] = A.phase_ms.astype(int)
        A["coins above / equal / below L0"] = A.coins_above.astype(int).astype(str) + " / " + A.coins_equal.astype(int).astype(str) + " / " + A.coins_below.astype(int).astype(str)
        A["UAI worst episode %: cell / L0"] = A.uai_worst_episode_pct.map(f1) + " / " + A.uai_worst_episode_L0_pct.map(f1)
        A["tape-end %"] = A.fills_closed_at_tape_end_pct.map(f1)
        f.write(md(A.sort_values(["cell", "phase"]), ["cell", "phase", "coins above / equal / below L0", "above_minus_below", "UAI worst episode %: cell / L0", "tape-end %"], None, {"above_minus_below": "above - below"}) + "\n\n")
        f.write("## R4's split by phase (fills of L0; long = held over 120 s; the cut 7.158 = R4's +0 hi-20 % cut of reln_30)\n\n")
        X = R4S.copy()
        X["phase"] = X.phase_ms.astype(int)
        f.write(md(X, ["phase", "fills", "long_held", "refused", "refused_pct_of_fills", "refused_long", "lift", "refused_share_of_long_loss_pct", "refused_share_of_rest_profit_pct", "auc_reln30_long", "phase_own_80th_pct_of_reln30", "long_loss_usd", "rest_profit_usd"],
                   {"refused_pct_of_fills": f1, "lift": f2, "refused_share_of_long_loss_pct": f1, "refused_share_of_rest_profit_pct": f1, "auc_reln30_long": f2, "phase_own_80th_pct_of_reln30": f2, "long_loss_usd": f1, "rest_profit_usd": f1},
                   {"refused_share_of_long_loss_pct": "refused share of the long-held loss %", "refused_share_of_rest_profit_pct": "refused share of the rest's profit %", "phase_own_80th_pct_of_reln30": "phase's own 80th pct of reln_30", "auc_reln30_long": "AUC of reln_30 for long"}) + "\n\n")
        f.write("Blind check of reln_30 at +0 against R4's stored features:\n\n" + md(R4B, list(R4B.columns)) + "\n\n")
        f.write("## Controls (fill by fill: coin, entry ms, exit ms, net)\n\n" + md(CHK, list(CHK.columns)) + "\n\n")
        f.write("## The five worst episodes of every cell and phase (net of the episode in % of the coin's capital, start UTC, fills)\n\n")
        rows = []
        for key in with_marks:
            for ph in PH:
                e = EPSDF[(EPSDF.phase_ms == ph) & (EPSDF.cell == key)].sort_values("episode_pct_of_capital").head(5)
                txt = "; ".join(f"{short(r.coin)} {pd.to_datetime(r.t_start_ms, unit='ms').strftime('%d.%m %H:%M')} {r.episode_pct_of_capital:.1f} % ({int(r.fills)})" for r in e.itertuples())
                rows.append({"cell": key, "phase ms": ph, "five worst episodes": txt})
        f.write(md(pd.DataFrame(rows), ["cell", "phase ms", "five worst episodes"]) + "\n\n")
    with open(f"{OUT}/per-coin-tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 gap rows 7-8: per-coin tables, % of the coin's one capital (the E1 base's), $ last\n\nOne section per grid phase and cell; every coin with at least one fill. Columns: trades; net %; gross profit % / gross loss %; max drawdown % realised (largest fall of the running realised $, fills in the order of exit); "
                "max drawdown % marked at 1-s closes; Sharpe (daily returns of the coin's equity); best / worst trade %; max losses in a row; win %; MFE % and MAE % (median / worst); capital $ (* = the coin's own, outside the E1 base); net $ last.\n\n")
        for key in with_marks:
            for ph in PH:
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


if __name__ == "__main__":
    main()
