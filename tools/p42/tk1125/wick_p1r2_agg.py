#!/usr/bin/env python3
"""TK-1125 round-2 P1 (turbo-critic record spec v3 §6): the R2 base and R0's gate cell at the four grid phases (0 / 250 / 500 / 750 ms) of the 1-s clock, one capital per coin, read with the record's §1.2 tail rule and its null. Tables stage.

Inputs  <run dir>: run-grid-ph<P>.npz (wick_r2.py: cells W10-p15-none = the ungated reference = the E1 base, W60-f2-a0.33@5/30 = the R2 base) and run-ph<P>.npz (wick_r3.py: nogate-capnone-reoff, gate0.33-capnone-reoff = R0's gate cell),
        <wick-only dir>/e1-exit-grid/base-per-coin.csv (the one capital per coin: the E1 base's, phase 0), <wick-only dir>/r0-one-capital/per-coin-one-capital.csv.gz (the stored four phases of the E1 base, a cross-check).
Usage:  python wick_p1r2_agg.py <run dir> <wick-only dir> <out dir>      (numpy + pandas; a minute)

Definitions (fixed here BEFORE the numbers were read; every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered)
  capital       one per coin: the E1 base's (most positions open at one instant across windows x 500 $, 56 coins); a coin outside the base's 56 keeps its own capital (column cap_src). All % are of it.
  ex-UAI money  the pooled net $ of all coins but UAIUSDT; the cost column of a trade-off only. Two denominators: the ungated reference of the SAME phase (paired) and the E1 base at phase 0 (the spec's 2 836 $).
  episode       a fill opens one when no earlier fill of the coin is still open; its net in % of the coin's capital (the record's §1.1).
  book          all coins; capital = the most positions open at one instant x 500 $; drawdown = the largest fall of the running realised $ in the order of exit, in % of that capital.
  The tail rule (record §1.2, verbatim in short): per cell, against the ungated reference of the same phase AND the episode-level random refusal at the cell's own fill share q = 1 - fills(cell) / fills(reference):
     (i) episodes worse than -2 % of the coin's capital, with and without UAI (the reference's worst coin);  (ii) the sum of the ten worst episodes (a loss, pp), the same two ways;  (iii) the book's drawdown in % of the book's own capital.
     «Lower» = below the null's p5 on (i) or (ii) WITHOUT UAI.  The cost column: the ex-UAI money against the same null's p95.  The null: 1 000 draws, seed 7, each reference episode kept with probability 1 - q (a second reading drops fills, not episodes).
  Apart (mine, written before the numbers): two cells are APART on a statistic if the paired differences (R2 base minus R0 gate cell at the same phase) have one sign at all four phases and the smallest |difference| is larger than the larger of the two cells' own phase ranges (max - min over the four phases).
"""
import os
import sys
import gzip
import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wick_e1_metrics import coin_metrics, POS, MS0, MS1, DAY, GMT4

RUND, ROOT, OUT = sys.argv[1:4] if __name__ == "__main__" else (None, None, None)       # importable as a library without arguments (TK-1125 P4 reuses Ref / null_draws / per_coin_table / book_dd; `wick_p7_agg.py` reuses Ref / episodes / book_dd / per_coin_table / null_draws)
if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
PH = tuple(int(x) for x in os.environ.get("P1_PHASES", "0,250,500,750").split(","))        # all four; fewer only to test the script
UAI = "UAIUSDT"
HEAVY6 = ("AGTUSDT", "AINUSDT", "BULLAUSDT", "UAIUSDT", "QUSDT", "SIRENUSDT")
CELLS = ("ref", "r2", "r0")
CELL_LABEL = {"ref": "ungated reference (E1 base)", "r2": "R2 base (W60 / floor 2 % / share >= 0.33 on 5 / 30 s)", "r0": "R0 gate cell (W10 / own p15 floor / share >= 0.33 on 10 / 60 s)"}
NDRAW, SEED = int(os.environ.get("P1_NDRAW", "1000")), 7
COLS = ("trades", "net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct", "sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct")


def frame(F, cols, syms, ci, ti, to, ni, mi, ai, si):
    d = pd.DataFrame({"sym": [str(syms[int(c)]) for c in F[:, cols.index(ci)]], "t_in": F[:, cols.index(ti)], "t_out": F[:, cols.index(to)], "net": F[:, cols.index(ni)],
                      "mfe": F[:, cols.index(mi)], "mae": F[:, cols.index(ai)], "sd": F[:, cols.index(si)]})
    d = d[(d.t_in >= MS0) & (d.t_in < MS1)].reset_index(drop=True)
    return d


def load():
    runs, meta = {}, {}
    for ph in PH:
        z = np.load(f"{RUND}/run-grid-ph{ph}.npz", allow_pickle=True)
        assert int(z["phase"][0]) == ph
        cf = [str(x) for x in z["cfgs"]]
        cols = [str(c) for c in z["fcols"]]
        for name, key in (("ref", "W10-p15-none"), ("r2", "W60-f2-a0.33@5/30")):
            F = z["F"][z["F"][:, 0] == cf.index(key)]
            runs[(ph, name)] = frame(F, cols, z["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
        z3 = np.load(f"{RUND}/run-ph{ph}.npz", allow_pickle=True)
        assert int(z3["phase"][0]) == ph
        cf3 = [str(x) for x in z3["cfgs"]]
        cols3 = [str(c) for c in z3["fcols"]]
        for name, key in (("ref3", "nogate-capnone-reoff"), ("r0", "gate0.33-capnone-reoff")):
            F = z3["F"][z3["F"][:, 0] == cf3.index(key)]
            runs[(ph, name)] = frame(F, cols3, z3["syms"], "coin", "t_in", "t_out", "net", "mfe", "mae", "sd")
    return runs


def keyset(d):
    return sorted(zip(d.sym, d.t_in.round(0), d.t_out.round(0), d.net.round(6)))


def episodes(d, cap):
    """[(sym, t_start, net % of capital, n fills)] over the coin's fills sorted by entry; an episode ends when every fill of it has exited."""
    out = []
    for sym, g in d.groupby("sym"):
        g = g.sort_values("t_in", kind="stable")
        usd = (POS * g.net / 1e4).to_numpy()
        ti, to = g.t_in.to_numpy(), g.t_out.to_numpy()
        end, cur, n, t0 = -1.0, 0.0, 0, 0.0
        for k in range(len(g)):
            if ti[k] >= end and n:
                out.append((sym, t0, cur / cap[sym] * 100, n))
                cur, n = 0.0, 0
            if n == 0:
                t0 = ti[k]
            cur += usd[k]
            n += 1
            end = max(end, to[k]) if n > 1 else to[k]
        if n:
            out.append((sym, t0, cur / cap[sym] * 100, n))
    return out


def book_dd(t_in, t_out, usd):
    """(book capital $, drawdown $) of all fills: capital = the most positions open at one instant x POS; drawdown in the order of exit."""
    if len(t_in) == 0:
        return 0.0, 0.0
    ev = np.concatenate([np.column_stack([t_in, np.ones(len(t_in))]), np.column_stack([t_out, -np.ones(len(t_out))])])
    o = np.lexsort((ev[:, 1], ev[:, 0]))
    capital = float(np.cumsum(ev[o, 1]).max()) * POS
    oo = np.argsort(t_out, kind="stable")
    cum = np.concatenate([[0.0], np.cumsum(usd[oo])])
    return capital, float((np.maximum.accumulate(cum) - cum).max())


def per_coin_table(d, cap, cap_src):
    """Result-table rows per coin on the fixed capital (rescaled exactly from the coin's own-capital metrics)."""
    rows = []
    for sym, g in d.groupby("sym"):
        m = coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy(), g.mfe.to_numpy(), g.mae.to_numpy())
        f = m["capital"] / cap[sym]
        r = {"coin": sym, "trades": m["trades"]}
        for k in ("net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct"):
            r[k] = m[k] * f
        for k in ("sharpe", "best_pct", "worst_pct", "max_losses_row", "win_pct", "mfe_med_pct", "mfe_min_pct", "mae_med_pct", "mae_worst_pct"):
            r[k] = m[k]
        r["capital"], r["cap_own"], r["cap_src"], r["net_usd"] = cap[sym], m["capital"], cap_src[sym], m["net_usd"]
        rows.append(r)
    return pd.DataFrame(rows).sort_values("coin").reset_index(drop=True)


class Ref:
    """The ungated reference of one phase prepared for the null: per coin the fills in exit order with their episode ids; the global arrays for the book."""

    def __init__(self, d, cap):
        self.cap = cap
        self.coins = sorted(d.sym.unique())
        self.t_in_all, self.t_out_all, self.usd_all, self.epi_all, self.coin_all = [], [], [], [], []
        base = 0
        for sym in self.coins:
            g = d[d.sym == sym].sort_values("t_in", kind="stable").reset_index(drop=True)
            eid = np.zeros(len(g), np.int64)
            end, cur = -1.0, -1
            for k in range(len(g)):
                if g.t_in[k] >= end:
                    cur += 1
                    end = g.t_out[k]
                else:
                    end = max(end, g.t_out[k])
                eid[k] = cur
            o = np.argsort(g.t_out.to_numpy(), kind="stable")
            usd = (POS * g.net / 1e4).to_numpy()
            self.t_in_all.append(g.t_in.to_numpy())
            self.t_out_all.append(g.t_out.to_numpy())
            self.usd_all.append(usd)
            self.epi_all.append(eid + base)
            self.coin_all.append(np.full(len(g), self.coins.index(sym)))
            base += cur + 1
        self.t_in_all, self.t_out_all, self.usd_all = map(np.concatenate, (self.t_in_all, self.t_out_all, self.usd_all))
        self.epi_all, self.coin_all = np.concatenate(self.epi_all), np.concatenate(self.coin_all)
        self.n_epi = base
        self.oo = np.argsort(self.t_out_all, kind="stable")
        ev = np.concatenate([np.column_stack([self.t_in_all, np.ones(len(self.t_in_all))]), np.column_stack([self.t_out_all, -np.ones(len(self.t_out_all))])])
        self.evo = np.lexsort((ev[:, 1], ev[:, 0]))
        self.evw = ev[:, 1]
        self.n = len(self.t_in_all)
        self.cidx = [np.where(self.coin_all == i)[0][np.argsort(self.t_out_all[self.coin_all == i], kind="stable")] for i in range(len(self.coins))]
        self.capc = np.array([self.cap[sy] for sy in self.coins])
        self.iuai = self.coins.index(UAI) if UAI in self.coins else -1

    def stat(self, keep):
        """keep: bool over the global fill order. -> [largest dd %, largest dd % ex-UAI, n eps < -2 %, n eps < -2 % ex-UAI, sum10 loss pp, sum10 loss pp ex-UAI, ex-UAI money $, book dd %]."""
        usd = self.usd_all * keep
        dd = {}
        for i, sym in enumerate(self.coins):
            cum = np.concatenate([[0.0], np.cumsum(usd[self.cidx[i]])])
            dd[sym] = float((np.maximum.accumulate(cum) - cum).max()) / self.cap[sym] * 100
        ep = np.bincount(self.epi_all, weights=usd, minlength=self.n_epi)
        ecoin = np.zeros(self.n_epi, np.int64)
        ecoin[self.epi_all] = self.coin_all
        epp = ep / self.capc[ecoin] * 100
        eu = ecoin != self.iuai
        s_all, s_u = np.sort(epp), np.sort(epp[eu])
        w = self.evw * np.concatenate([keep, keep])
        bcap = float(np.cumsum(w[self.evo]).max()) * POS
        cum = np.concatenate([[0.0], np.cumsum(usd[self.oo])])
        bdd = float((np.maximum.accumulate(cum) - cum).max())
        ddv = np.array(list(dd.values()))
        ddu = np.array([v for k, v in dd.items() if self.iuai < 0 or k != self.coins[self.iuai]])        # the excluded coin (UAI by default; `wick_p7_agg.py` sets `iuai` to another)
        mon = float(usd[self.coin_all != self.iuai].sum())
        return [ddv.max(), ddu.max(), float((s_all < -2).sum()), float((s_u < -2).sum()), -float(s_all[:10].sum()), -float(s_u[:10].sum()), mon, bdd / bcap * 100 if bcap > 0 else np.nan]


STAT = ("largest dd %", "largest dd % ex-UAI", "episodes < -2 %", "episodes < -2 % ex-UAI", "ten worst episodes, loss pp", "ten worst episodes, loss pp ex-UAI", "ex-UAI money $", "book dd % of book capital")


def null_draws(ref, q, mode):
    rng = np.random.default_rng(SEED)
    S = []
    for _ in range(NDRAW):
        if mode == "episode":
            keep = (rng.random(ref.n_epi) >= q)[ref.epi_all]
        else:
            keep = rng.random(ref.n) >= q
        S.append(ref.stat(keep.astype(float)))
    return np.array(S)


def main():
    runs = load()
    base = pd.read_csv(f"{ROOT}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    cap_base = base.capital.astype(float).to_dict()
    big = {c for c in base.index if base.trades[c] >= 30}
    # --- reproduction checks (blind): ref of both drivers equal; the four phases of the E1 base equal the stored R0 / P1a file
    chk = []
    for ph in PH:
        a, b = runs[(ph, "ref")], runs[(ph, "ref3")]
        chk.append((ph, len(a), len(b), keyset(a) == keyset(b)))
    r0f = pd.read_csv(f"{ROOT}/r0-one-capital/per-coin-one-capital.csv.gz")
    allcoins = sorted(set().union(*[set(runs[(ph, c)].sym.unique()) for ph in PH for c in ("ref", "r2", "r0", "ref3")]))
    cap, cap_src = {}, {}
    for s in allcoins:
        if s in cap_base:
            cap[s], cap_src[s] = cap_base[s], "base"
        else:
            own = 0.0
            for ph in PH:
                for c in ("ref", "r2", "r0"):
                    g = runs[(ph, c)]
                    g = g[g.sym == s]
                    if len(g):
                        own = max(own, coin_metrics(g.t_in.to_numpy(), g.t_out.to_numpy(), g.net.to_numpy())["capital"])
            cap[s], cap_src[s] = own, "own"
    # --- per-coin tables, summaries
    PC, SUM, EPS = [], [], []
    refobj = {}
    for ph in PH:
        refobj[ph] = Ref(runs[(ph, "ref")], cap)
    def ex_uai_money(d):
        return float(d.net[d.sym != UAI].sum() * POS / 1e4)

    ref0_money = ex_uai_money(runs[(0, "ref")])
    for ph in PH:
        for cell in CELLS:
            d = runs[(ph, cell)]
            t = per_coin_table(d, cap, cap_src)
            t.insert(0, "cell", cell)
            t.insert(0, "phase_ms", ph)
            PC.append(t)
            ep = episodes(d, cap)
            for sym, t0, pct, n in ep:
                EPS.append((ph, cell, sym, t0, pct, n))
            usd = POS * d.net.to_numpy() / 1e4
            bcap, bdd = book_dd(d.t_in.to_numpy(), d.t_out.to_numpy(), usd)
            eu = d.sym != UAI
            ex6 = ~d.sym.isin(HEAVY6)
            bcap_u, bdd_u = book_dd(d.t_in[eu].to_numpy(), d.t_out[eu].to_numpy(), usd[eu.to_numpy()])
            tt = t.set_index("coin")
            top = tt.max_dd_pct.sort_values(ascending=False)
            tu = tt.drop(index=UAI, errors="ignore").max_dd_pct.sort_values(ascending=False)
            epa = np.array([e[2] for e in ep])
            epu = np.array([e[2] for e in ep if e[0] != UAI])
            refm = ex_uai_money(runs[(ph, "ref")])
            money_u = float(usd[eu.to_numpy()].sum())
            ref_d = runs[(ph, "ref")]
            ex6_ref = float((POS * ref_d.net[~ref_d.sym.isin(HEAVY6)] / 1e4).sum())
            SUM.append(dict(phase_ms=ph, cell=cell, fills=len(d), coins=d.sym.nunique(), dd_max=top.iloc[0], dd_coin=top.index[0], dd_2=top.iloc[1], dd_2_coin=top.index[1], dd_3=top.iloc[2], dd_5_sum=top.iloc[:5].sum(),
                            dd_max_exUAI=tu.iloc[0], dd_exUAI_coin=tu.index[0], coins_dd_gt10=int((top > 10).sum()),
                            money_usd=float(usd.sum()), money_exUAI_usd=money_u, money_pct_ref_same_phase=money_u / refm * 100, money_pct_ref_phase0=money_u / ref0_money * 100,
                            money_ex6_usd=float(usd[ex6.to_numpy()].sum()), money_ex6_pct_ref_ex6=float(usd[ex6.to_numpy()].sum()) / ex6_ref * 100 if ex6_ref else np.nan,
                            eps=len(ep), eps_lt2=int((epa < -2).sum()), eps_lt2_exUAI=int((epu < -2).sum()), eps_lt5=int((epa < -5).sum()), eps_lt1=int((epa < -1).sum()),
                            worst10_loss_pp=-float(np.sort(epa)[:10].sum()), worst10_loss_pp_exUAI=-float(np.sort(epu)[:10].sum()), worst_ep_pct=float(epa.min()),
                            book_cap_usd=bcap, book_dd_usd=bdd, book_dd_pct=bdd / bcap * 100, book_dd_pct_exUAI=bdd_u / bcap_u * 100 if bcap_u else np.nan,
                            dd_lower_than_ref_coins=np.nan, dd_higher_than_ref_coins=np.nan, dd_lower_big=np.nan, dd_higher_big=np.nan))
    PC = pd.concat(PC, ignore_index=True)
    SUM = pd.DataFrame(SUM)
    # paired per-coin dd against the same-phase reference
    for i, r in SUM.iterrows():
        if r.cell == "ref":
            continue
        a = PC[(PC.phase_ms == r.phase_ms) & (PC.cell == r.cell)].set_index("coin").max_dd_pct
        b = PC[(PC.phase_ms == r.phase_ms) & (PC.cell == "ref")].set_index("coin").max_dd_pct
        al = a.reindex(b.index.union(a.index)).fillna(0.0)
        bl = b.reindex(al.index).fillna(0.0)
        SUM.loc[i, "dd_lower_than_ref_coins"] = int((al < bl - 1e-9).sum())
        SUM.loc[i, "dd_higher_than_ref_coins"] = int((al > bl + 1e-9).sum())
        bg = [c for c in al.index if c in big]
        SUM.loc[i, "dd_lower_big"] = int((al[bg] < bl[bg] - 1e-9).sum())
        SUM.loc[i, "dd_higher_big"] = int((al[bg] > bl[bg] + 1e-9).sum())
    # --- the null (episode-level and fill-level) for the two cells at each phase
    NL, TR = [], []
    for ph in PH:
        ref = refobj[ph]
        nref = len(runs[(ph, "ref")])
        for cell in ("r2", "r0"):
            d = runs[(ph, cell)]
            q = 1.0 - len(d) / nref
            obs = Ref(d, cap)
            o = obs.stat(np.ones(obs.n))
            for mode in ("episode", "fill"):
                S = null_draws(ref, q, mode)
                for j, nm in enumerate(STAT):
                    col = S[:, j]
                    better = (col >= o[j]).mean() if nm == "ex-UAI money $" else (col <= o[j]).mean()
                    NL.append(dict(phase_ms=ph, cell=cell, mode=mode, q=q, stat=nm, obs=o[j], p5=np.percentile(col, 5), p50=np.percentile(col, 50), p95=np.percentile(col, 95), share_draws_at_least_as_good=better))
    NL = pd.DataFrame(NL)
    # --- apart
    AP = []
    stats_ap = [("largest dd %", "dd_max"), ("largest dd % ex-UAI", "dd_max_exUAI"), ("ex-UAI money, % of the same-phase reference", "money_pct_ref_same_phase"), ("ex-UAI money, % of the E1 base at phase 0", "money_pct_ref_phase0"),
                ("episodes < -2 % ex-UAI", "eps_lt2_exUAI"), ("ten worst episodes loss pp ex-UAI", "worst10_loss_pp_exUAI"), ("book dd % of book capital", "book_dd_pct")]
    for nm, col in stats_ap:
        v2 = SUM[SUM.cell == "r2"].set_index("phase_ms")[col]
        v0 = SUM[SUM.cell == "r0"].set_index("phase_ms")[col]
        vr = SUM[SUM.cell == "ref"].set_index("phase_ms")[col]
        d = v2 - v0
        same = bool((d > 0).all() or (d < 0).all())
        rng2, rng0, rngr = v2.max() - v2.min(), v0.max() - v0.min(), vr.max() - vr.min()
        AP.append(dict(stat=nm, r2_by_phase=" / ".join(f"{x:.1f}" for x in v2), r0_by_phase=" / ".join(f"{x:.1f}" for x in v0), ref_by_phase=" / ".join(f"{x:.1f}" for x in vr), diff_by_phase=" / ".join(f"{x:+.1f}" for x in d),
                       r2_range=rng2, r0_range=rng0, ref_range=rngr, same_sign=same, min_abs_diff=float(d.abs().min()), apart=bool(same and d.abs().min() > max(rng2, rng0)), apart_vs_ref_range=bool(same and d.abs().min() > rngr)))
    AP = pd.DataFrame(AP)
    # --- cross-check (blind): the reference of this run against the stored P1a phases of the E1 base (R0 one-capital file), per coin: trades and net $
    XC = []
    for ph in PH:
        st = r0f[(r0f.table == "P1a step / phase") & (r0f.cell == f"step1000-phase+{ph}")].set_index("coin")
        mine = runs[(ph, "ref")].groupby("sym").agg(trades=("net", "size"), net_usd=("net", lambda x: float(x.sum() * POS / 1e4)))
        extra = [c for c in mine.index if c not in st.index]                # coins the stored table leaves out: no E1 base capital (R0 README)
        idx = [c for c in st.index if c in mine.index or True]
        a = st.reindex(idx)[["trades", "net_usd"]].fillna(0.0)
        b = mine.reindex(idx).fillna(0.0)
        eq = int(((a.trades - b.trades).abs() < 0.5).__and__((a.net_usd - b.net_usd).abs() < 0.06).sum())            # the stored $ are rounded to 0.1
        XC.append(dict(phase_ms=ph, coins_in_stored_table=len(idx), coins_equal_trades_and_net=eq, fills_stored=int(a.trades.sum()), fills_mine_same_coins=int(b.trades.sum()),
                       money_exUAI_stored=float(a.net_usd.drop(index=UAI, errors="ignore").sum()), money_exUAI_mine_same_coins=float(b.net_usd.drop(index=UAI, errors="ignore").sum()),
                       coins_only_mine=" ".join(extra), fills_only_mine=int(mine.reindex(extra).trades.sum()) if extra else 0, money_only_mine=float(mine.reindex(extra).net_usd.sum()) if extra else 0.0,
                       reference_equal_in_both_drivers=bool(chk[PH.index(ph)][3])))
    XC = pd.DataFrame(XC)
    print("reference cross-check\n", XC.round(2).to_string())
    PC.to_csv(f"{OUT}/per-coin-phase-cell.csv", index=False, float_format="%.4f")
    SUM.to_csv(f"{OUT}/summary-phase-cell.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{OUT}/null-phase-cell.csv", index=False, float_format="%.4f")
    AP.to_csv(f"{OUT}/apart.csv", index=False, float_format="%.4f")
    pd.DataFrame(EPS, columns=["phase_ms", "cell", "coin", "t_start_ms", "episode_pct_of_capital", "fills"]).to_csv(f"{OUT}/episodes.csv.gz", index=False, float_format="%.4f", compression="gzip")
    XC.to_csv(f"{OUT}/reference-cross-check.csv", index=False, float_format="%.4f")
    FL = []
    for ph in PH:
        for cell in CELLS:
            d = runs[(ph, cell)].copy()
            d.insert(0, "cell", cell)
            d.insert(0, "phase_ms", ph)
            FL.append(d)
    pd.concat(FL, ignore_index=True).to_csv(f"{OUT}/fills-by-phase-cell.csv.gz", index=False, float_format="%.6f", compression="gzip")
    global base_trades
    base_trades = base.trades.to_dict()
    EPSDF = pd.DataFrame(EPS, columns=["phase_ms", "cell", "coin", "t_start_ms", "episode_pct_of_capital", "fills"])
    return PC, SUM, NL, AP, big, cap, runs, EPSDF


def f1(v):
    return "" if v != v else f"{v:.1f}"


def f2(v):
    return "" if v != v else f"{v:.2f}"


def md(df, cols, fmt=None):
    fmt = fmt or {}
    out = ["| " + " | ".join(cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(fmt.get(c, lambda v: str(v))(r[c]) for c in cols) + " |")
    return "\n".join(out)


def write_tables(PC, SUM, NL, AP, big, EPSDF):
    lab = {"ref": "ungated reference (E1 base)", "r2": "R2 base", "r0": "R0 gate cell"}
    with open(f"{OUT}/per-coin-tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P1: per-coin tables, % of the coin's one capital (the E1 base's), $ last\n\nOne section per grid phase and cell; every coin with at least one fill. Columns: trades; net %; gross profit % / gross loss %; max drawdown % (largest fall of the running realised $, fills in the order of exit); Sharpe (daily returns of the coin's equity); best / worst trade % (of its 500 $); max losses in a row; win rate %; MFE % / MAE % (median / worst); capital $ (cap_src: base = the E1 base's, own = the run's own); net $.\n\n")
        for ph in PH:
            for cell in CELLS:
                t = PC[(PC.phase_ms == ph) & (PC.cell == cell)].copy()
                t["gp_gl"] = t.gross_profit_pct.map(f2) + " / " + t.gross_loss_pct.map(f2)
                t["bw"] = t.best_pct.map(f2) + " / " + t.worst_pct.map(f2)
                t["mfe"] = t.mfe_med_pct.map(f2) + " / " + t.mfe_min_pct.map(f2)
                t["mae"] = t.mae_med_pct.map(f2) + " / " + t.mae_worst_pct.map(f2)
                t["capc"] = t.capital.map(lambda v: f"{v:.0f}") + t.cap_src.map(lambda v: "" if v == "base" else "*")
                f.write(f"## phase +{ph} ms, {lab[cell]}\n\n")
                f.write(md(t, ["coin", "trades", "net_pct", "gp_gl", "max_dd_pct", "sharpe", "bw", "max_losses_row", "win_pct", "mfe", "mae", "capc", "net_usd"],
                           {"net_pct": f2, "max_dd_pct": f2, "sharpe": f2, "win_pct": f1, "net_usd": f1, "trades": lambda v: str(int(v)), "max_losses_row": lambda v: str(int(v))}).replace("gp_gl", "gross profit / loss %").replace("| bw ", "| best / worst % ").replace("| mfe ", "| MFE % med / worst ").replace("| mae ", "| MAE % med / worst ").replace("capc", "capital $ (* own)") + "\n\n")
    with open(f"{OUT}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P1: summary tables (% of the coin's one capital; ex-UAI money $ is the cost column only)\n\n## A. per phase and cell\n\n")
        S = SUM.copy()
        S["cellname"] = S.cell.map(lab)
        S["dd1"] = S.dd_max.map(f1) + " (" + S.dd_coin.str.replace("USDT", "") + ")"
        S["dd1u"] = S.dd_max_exUAI.map(f1) + " (" + S.dd_exUAI_coin.str.replace("USDT", "") + ")"
        S["mon"] = S.money_exUAI_usd.map(lambda v: f"{v:.0f}")
        S["eps"] = S.eps.astype(int).astype(str) + " / " + S.eps_lt2.astype(int).astype(str) + " / " + S.eps_lt2_exUAI.astype(int).astype(str) + " / " + S.eps_lt5.astype(int).astype(str)
        S["w10"] = S.worst10_loss_pp.map(f1) + " / " + S.worst10_loss_pp_exUAI.map(f1)
        S["book"] = S.book_dd_pct.map(f1) + " / " + S.book_dd_pct_exUAI.map(f1)
        S["pair"] = S.dd_lower_than_ref_coins.map(lambda v: "" if v != v else str(int(v))) + " / " + S.dd_higher_than_ref_coins.map(lambda v: "" if v != v else str(int(v))) + " (big " + S.dd_lower_big.map(lambda v: "" if v != v else str(int(v))) + " / " + S.dd_higher_big.map(lambda v: "" if v != v else str(int(v))) + ")"
        S["mon6"] = S.money_ex6_pct_ref_ex6.map(f1)
        S["fills"] = S.fills.astype(int)
        S["coins"] = S.coins.astype(int)
        S["ph"] = S.phase_ms.astype(int)
        f.write(md(S, ["ph", "cellname", "fills", "coins", "dd1", "dd1u", "book", "eps", "w10", "pair", "mon", "money_pct_ref_same_phase", "money_pct_ref_phase0", "mon6"],
                   {"money_pct_ref_same_phase": f1, "money_pct_ref_phase0": f1}).replace("| ph |", "| phase ms |").replace("dd1u", "largest dd % ex-UAI").replace("dd1", "largest dd %").replace("book", "book dd % of book capital (all / ex-UAI)").replace("eps", "episodes: all / < -2 % / < -2 % ex-UAI / < -5 %").replace("w10", "ten worst episodes, loss pp (all / ex-UAI)").replace("pair", "coins with a lower / higher dd than the reference").replace("| mon |", "| ex-UAI money $ |").replace("money_pct_ref_same_phase", "ex-UAI money % of the same-phase reference").replace("money_pct_ref_phase0", "% of the E1 base at phase 0").replace("mon6", "money % with the six heaviest out") + "\n\n")
        f.write("## B. the tail rule against the episode-level random refusal at the cell's own fill share (1 000 draws, seed 7)\n\n")
        N = NL[NL["mode"] == "episode"].copy()
        N = N[N.stat.isin(["largest dd % ex-UAI", "episodes < -2 % ex-UAI", "ten worst episodes, loss pp ex-UAI", "book dd % of book capital", "ex-UAI money $", "episodes < -2 %", "ten worst episodes, loss pp", "largest dd %"])]
        N["ph"] = N.phase_ms.astype(int)
        N["cellname"] = N.cell.map(lab)
        N["nullr"] = N.p5.map(f1) + " / " + N.p50.map(f1) + " / " + N.p95.map(f1)
        N["lower"] = [("below p5" if (o < p5 - 1e-12) else "inside") if st != "ex-UAI money $" else ("above p95" if o > p95 + 1e-12 else "inside") for o, p5, p95, st in zip(N.obs, N.p5, N.p95, N.stat)]
        N["q"] = N.q.map(lambda v: f"{v*100:.1f} %")
        f.write(md(N.sort_values(["stat", "ph", "cell"]), ["stat", "ph", "cellname", "q", "obs", "nullr", "share_draws_at_least_as_good", "lower"], {"obs": f1, "share_draws_at_least_as_good": lambda v: f"{v*100:.1f} %"}).replace("| ph |", "| phase ms |").replace("nullr", "null p5 / p50 / p95").replace("| q |", "| refused fills |").replace("share_draws_at_least_as_good", "draws at least as good").replace("| lower |", "| reading |").replace("| obs |", "| observed |") + "\n\n")
        f.write("## C. apart? (paired by phase, R2 base minus R0 gate cell; the rule is in the script's docstring)\n\n")
        f.write(md(AP, ["stat", "r2_by_phase", "r0_by_phase", "ref_by_phase", "diff_by_phase", "r2_range", "r0_range", "ref_range", "same_sign", "min_abs_diff", "apart", "apart_vs_ref_range"],
                   {"r2_range": f1, "r0_range": f1, "ref_range": f1, "min_abs_diff": f1}) + "\n\n")
        f.write("## D. the tail rule read per phase and cell («lower» = below the null's p5 on (i) or (ii) WITHOUT UAI; the cost: money above the null's p95)\n\n")
        rows = []
        for ph in PH:
            for cell in ("r2", "r0"):
                for mode in ("episode", "fill"):
                    g = NL[(NL.phase_ms == ph) & (NL.cell == cell) & (NL["mode"] == mode)].set_index("stat")
                    i_, ii_, bk, mo = g.loc["episodes < -2 % ex-UAI"], g.loc["ten worst episodes, loss pp ex-UAI"], g.loc["book dd % of book capital"], g.loc["ex-UAI money $"]
                    li, lii = bool(i_.obs < i_.p5 - 1e-12), bool(ii_.obs < ii_.p5 - 1e-12)
                    rows.append({"phase ms": ph, "cell": lab[cell], "null": mode, "refused": f"{i_.q*100:.1f} %", "(i) episodes < -2 % ex-UAI: obs / null p5 / p50": f"{i_.obs:.0f} / {i_.p5:.0f} / {i_.p50:.0f}", "(i) below p5": "yes" if li else "no",
                                 "(ii) ten worst ex-UAI, pp: obs / p5 / p50": f"{ii_.obs:.1f} / {ii_.p5:.1f} / {ii_.p50:.1f}", "(ii) below p5": "yes" if lii else "no", "LOWER by the rule": "yes" if (li or lii) else "no",
                                 "(iii) book dd %: obs / p5 / p50": f"{bk.obs:.1f} / {bk.p5:.1f} / {bk.p50:.1f}", "money ex-UAI $: obs / p95": f"{mo.obs:.0f} / {mo.p95:.0f}", "money above p95": "yes" if mo.obs > mo.p95 + 1e-9 else "no"})
        E = pd.DataFrame(rows)
        f.write(md(E, list(E.columns)) + "\n\n")
        f.write("## E. the five worst episodes of every cell and phase (net of the episode in % of the coin's capital; a fill opens an episode when no earlier fill of the coin is open)\n\n")
        rows = []
        for ph in PH:
            for cell in CELLS:
                e = EPSDF[(EPSDF.phase_ms == ph) & (EPSDF.cell == cell)].sort_values("episode_pct_of_capital").head(5)
                txt = "; ".join(f"{r.coin.replace('USDT', '')} {pd.to_datetime(r.t_start_ms, unit='ms').strftime('%d.%m %H:%M')} {r.episode_pct_of_capital:.1f} % ({int(r.fills)})" for r in e.itertuples())
                rows.append({"phase ms": ph, "cell": lab[cell], "five worst episodes: coin, start UTC, net % (fills)": txt})
        f.write(md(pd.DataFrame(rows), ["phase ms", "cell", "five worst episodes: coin, start UTC, net % (fills)"]) + "\n\n")
        f.write("## F. per coin, by phase (0 / 250 / 500 / 750 ms): largest drawdown % of the coin's capital, net %, episodes < -2 %\n\n")
        lead = set(SUM.dd_coin) | set(SUM.dd_exUAI_coin) | {UAI}
        coins = sorted(set(big) | lead)
        rows = []
        for c in coins:
            r = {"coin": c.replace("USDT", ""), "E1 trades": int(base_trades.get(c, 0))}
            for cell in CELLS:
                dd, nt, ne = [], [], []
                for ph in PH:
                    x = PC[(PC.phase_ms == ph) & (PC.cell == cell) & (PC.coin == c)]
                    dd.append(f1(x.max_dd_pct.iloc[0]) if len(x) else "-")
                    nt.append(f1(x.net_pct.iloc[0]) if len(x) else "-")
                    e = EPSDF[(EPSDF.phase_ms == ph) & (EPSDF.cell == cell) & (EPSDF.coin == c)]
                    ne.append(str(int((e.episode_pct_of_capital < -2).sum())))
                r[f"dd {cell}"], r[f"net {cell}"], r[f"eps<-2 {cell}"] = " / ".join(dd), " / ".join(nt), " / ".join(ne)
            rows.append(r)
        D = pd.DataFrame(rows)
        f.write(md(D, list(D.columns)).replace("dd ref", "dd %: reference").replace("dd r2", "dd %: R2 base").replace("dd r0", "dd %: R0 gate").replace("net ref", "net %: reference").replace("net r2", "net %: R2 base").replace("net r0", "net %: R0 gate").replace("eps<-2 ref", "ep < -2 %: reference").replace("eps<-2 r2", "ep < -2 %: R2 base").replace("eps<-2 r0", "ep < -2 %: R0 gate") + "\n")


if __name__ == "__main__":
    PC, SUM, NL, AP, big, cap, runs, EPSDF = main()
    write_tables(PC, SUM, NL, AP, big, EPSDF)
    pd.set_option("display.width", 250, "display.max_columns", 60, "display.max_rows", 200)
    print(SUM[["phase_ms", "cell", "fills", "coins", "dd_max", "dd_coin", "dd_max_exUAI", "dd_exUAI_coin", "money_exUAI_usd", "money_pct_ref_same_phase", "money_pct_ref_phase0", "eps_lt2", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "book_dd_pct"]].round(1).to_string())
    print(AP.round(2).to_string())
