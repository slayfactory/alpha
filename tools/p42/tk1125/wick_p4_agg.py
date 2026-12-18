#!/usr/bin/env python3
"""TK-1125 round-2 P4 and P5 tables (critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md` §6 P4 / P5, §1.2 tail rule). Tables stage; the runs are `wick_p3.py` (P4, mark-to-market column) and `wick_p5.py` (P5).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Usage:  python wick_p4_agg.py p4 <run dir: run-grid-ph<P>a|b.npz (R2 engine), run-grid-r3ph<P>.npz (R3 engine)> <wick-only dir> <out dir>
        python wick_p4_agg.py p5 <run dir: run-r2-ph<P>.npz, run-r3-ph<P>.npz of wick_p5.py> <wick-only dir> <out dir> <p4 out dir>        (numpy + pandas on srv; minutes)

Definitions (fixed here BEFORE the numbers were read; every number is a count on one month 14.10-13.11.2026 by UTC entry date, nothing registered; the tail rule, the null, the capital, the episodes and the book are `wick_p1r2_agg.py`'s, verbatim):
  capital       one per coin: the E1 base's (most positions open at one instant across windows x 500 $, 56 coins); a coin outside it keeps its own (the most open at one instant over every phase and cell of this run), marked `*`. All % are of it.
  cells         ref = the ungated E1 base (W10 / own p15 floor / no gate); r2 = the R2 base (W60 / floor 2 % / share >= 0.33 on 5 / 30 s); r0 = R0's gate cell (W10 / own p15 floor / share >= 0.33 on 10 / 60 s, the gate on the fill, the R3 engine);
                the four P4 cells (R2 engine, p15 floor, the gate as a per-second mask): W10s5 = W10 / 5 / 30, W10s10 = W10 / 10 / 60, W60s5 = W60 / 5 / 30, W60s10 = W60 / 10 / 60, all with share >= 0.33.
  tail rule     per cell and phase against the ungated reference of the same phase AND the episode-level random refusal at the cell's own fill share q = 1 - fills(cell) / fills(reference), 1 000 draws, seed 7 (the §1.2 rule):
                (i) episodes worse than -2 % of the coin's capital, without UAI (the reference's worst coin); (ii) the sum of the ten worst episodes, without UAI; (iii) the book's drawdown in % of the book's own capital.
                «Lower» = below the null's p5 on (i) or (ii) without UAI. The cost column: the ex-UAI money against the same null's p95.
  best P4 cell  the P4 cell with the most phases «lower» (of 4); ties: the higher mean ex-UAI money in % of the same-phase reference; ties: the lower mean MTM largest drawdown. It is the base of P5 next to r0. Written before the numbers were read.
  mark to market  every open position marked at each 1-s close (`wick_p3_kernel.py`); the drawdown of the MTM equity of a coin, in % of its capital. The realised drawdown is the largest fall of the running realised $ in the order of exit.
  new bad episode  an episode (a fill opens it when no earlier fill of the coin is still open; it ends when the last of its fills exits) of a P4 cell with net below -2 % of the coin's capital that no episode of r0 at the same phase below -2 % of the coin's capital overlaps in time (same coin).
"""
import os
import sys
import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p1r2_agg as p1
from wick_e1_metrics import coin_metrics, POS, MS0, MS1

UAI, HEAVY6 = p1.UAI, p1.HEAVY6
PH = tuple(int(x) for x in os.environ.get("P4_PHASES", "0,250,500,750").split(","))
NEW = ("W10s5", "W10s10", "W60s5", "W60s10")
CELLS = ("ref", "r2") + NEW + ("r0",)
R2_CELL = {"ref": "W10-p15-none", "r2": "W60-f2-a0.33@5/30", "W10s5": "W10-p15-a0.33@5/30", "W10s10": "W10-p15-a0.33@10/60", "W60s5": "W60-p15-a0.33@5/30", "W60s10": "W60-p15-a0.33@10/60"}
R3_CELL = {"r0": "gate0.33-capnone-reoff", "ref3": "nogate-capnone-reoff"}
LABEL = {"ref": "ungated reference (E1 base)", "r2": "R2 base (W60 / floor 2 % / share >= 0.33 on 5 / 30 s)", "r0": "R0 gate cell (W10 / p15 / share >= 0.33 on 10 / 60 s, the R3 engine)",
         "W10s5": "P4: W10 / p15 / share 5 / 30 s", "W10s10": "P4: W10 / p15 / share 10 / 60 s (R0's gate as a per-second mask)", "W60s5": "P4: W60 / p15 / share 5 / 30 s", "W60s10": "P4: W60 / p15 / share 10 / 60 s"}
EXTRA = ("rung", "p_in", "level", "centre", "unit", "depth_pct", "sh_5_30", "sh_10_60", "how", "D")


def f1(v):
    return "" if v != v else f"{v:.1f}"


def f2(v):
    return "" if v != v else f"{v:.2f}"


def mkframe(F, cols, syms):
    """Rows of one cell -> DataFrame (month by UTC entry date)."""
    c = {k: i for i, k in enumerate(cols)}
    g = lambda k: F[:, c[k]] if k in c else np.full(len(F), np.nan)
    d = pd.DataFrame({"sym": [str(syms[int(x)]) for x in g("coin")], "t_in": g("t_in"), "t_out": g("t_out"), "net": g("net"), "mfe": g("mfe"), "mae": g("mae"), "sd": g("sd"),
                      "rung": g("rung"), "p_in": g("p_in"), "level": g("level"), "centre": g("centre"), "unit": g("unit"), "depth_pct": g("depth_pct"), "sh_5_30": g("sh_5_30"), "sh_10_60": g("sh_10_60"), "how": g("how"), "D": g("D")})
    return d[(d.t_in >= MS0) & (d.t_in < MS1)].reset_index(drop=True)


def mtm_of(z, k):
    mc = [str(c) for c in z["mcols"]]
    M = z["M"][z["M"][:, mc.index("cfg")] == k]
    syms = [str(s) for s in z["syms"]]
    i_c, i_m, i_r, i_f = mc.index("coin"), mc.index("dd_mtm_usd"), mc.index("dd_real_usd"), mc.index("float_min_usd")
    return {syms[int(r[i_c])]: (float(r[i_m]), float(r[i_r]), float(r[i_f])) for r in M}


def load_p4(rund):
    runs, mtm = {}, {}
    for ph in PH:
        for g in ("a", "b"):
            z = np.load(f"{rund}/run-grid-ph{ph}{g}.npz", allow_pickle=True)
            cf = [str(x) for x in z["cfgs"]]
            cols = [str(c) for c in z["fcols"]]
            for cell, key in R2_CELL.items():
                if key in cf:
                    k = cf.index(key)
                    runs[(ph, cell)] = mkframe(z["F"][z["F"][:, 0] == k], cols, z["syms"])
                    mtm[(ph, cell)] = mtm_of(z, k)
        z = np.load(f"{rund}/run-grid-r3ph{ph}.npz", allow_pickle=True)
        cf = [str(x) for x in z["cfgs"]]
        cols = [str(c) for c in z["fcols"]]
        for cell, key in R3_CELL.items():
            k = cf.index(key)
            runs[(ph, cell)] = mkframe(z["F"][z["F"][:, 0] == k], cols, z["syms"])
            mtm[(ph, cell)] = mtm_of(z, k)
    return runs, mtm


def keyset(d):
    return sorted(zip(d.sym, d.t_in.round(0), d.t_out.round(0), d.net.round(3)))


def same_fills(a, b, tol=2e-6):
    """Fill by fill equal: the same (coin, entry ms, exit ms) in the same order and the net within the 6-decimal rounding of a stored csv."""
    if len(a) != len(b):
        return False
    a = a.sort_values(["sym", "t_in", "t_out"], kind="stable").reset_index(drop=True)
    b = b.sort_values(["sym", "t_in", "t_out"], kind="stable").reset_index(drop=True)
    return bool((a.sym == b.sym).all() and (a.t_in.round(0) == b.t_in.round(0)).all() and (a.t_out.round(0) == b.t_out.round(0)).all() and ((a.net - b.net).abs() < tol).all())


def episodes_full(d, cap):
    """Episodes of one cell with their span and shape: dict(sym, t0, t1, pct of the coin's capital, n fills, sd, rung range, depth %, share, mae % worst, hows)."""
    out = []
    for sym, g in d.groupby("sym"):
        g = g.sort_values("t_in", kind="stable").reset_index(drop=True)
        usd = (POS * g.net / 1e4).to_numpy()
        ti, to = g.t_in.to_numpy(), g.t_out.to_numpy()
        start, end = 0, -1.0
        for k in range(len(g) + 1):
            if k == len(g) or (k > start and ti[k] >= end):
                if k > start:
                    s = g.iloc[start:k]
                    out.append(dict(sym=sym, t0=float(ti[start]), t1=float(end), pct=float(usd[start:k].sum() / cap[sym] * 100), n=int(k - start), sd=int(s.sd.iloc[0]) if s.sd.nunique() == 1 else 9,
                                    rung_lo=float(s.rung.min()), rung_hi=float(s.rung.max()), depth_pct=float(s.depth_pct.mean()), sh_5_30=float(s.sh_5_30.mean()), sh_10_60=float(s.sh_10_60.mean()),
                                    mae_worst_bps=float(s.mae.min()), hows=",".join(f"{int(h)}:{int((s.how == h).sum())}" for h in sorted(s.how.dropna().unique())), D=float(s.D.iloc[0]) if s.D.notna().any() else np.nan))
                start = k
                if k == len(g):
                    break
                end = to[k]
            else:
                end = max(end, to[k])
    return pd.DataFrame(out)


def utc(ms):
    return "" if ms != ms else pd.Timestamp(ms, unit="ms", tz="UTC").strftime("%d.%m %H:%M")


def capitals(runs, base, extra_syms=()):
    cap_base = base.capital.astype(float).to_dict()
    allcoins = sorted(set().union(*[set(d.sym.unique()) for d in runs.values()]) | set(extra_syms))
    cap, src = {}, {}
    for s in allcoins:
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


def summarize(d, cap, cap_src, refd, ref0_money, big, mtm_cell, ph, cell, tag):
    """One row of the phase-cell summary and the per-coin table with the MTM column."""
    t = p1.per_coin_table(d, cap, cap_src)
    t["mtm_dd_pct"] = [mtm_cell.get(s, (np.nan,) * 3)[0] / cap[s] * 100 for s in t.coin]
    t["float_min_pct"] = [mtm_cell.get(s, (np.nan,) * 3)[2] / cap[s] * 100 for s in t.coin]
    t.insert(0, "cell", tag)
    t.insert(0, "phase_ms", ph)
    ep = episodes_full(d, cap)
    epa = ep.pct.to_numpy()
    epu = ep.pct[ep.sym != UAI].to_numpy()
    usd = POS * d.net.to_numpy() / 1e4
    eu = (d.sym != UAI).to_numpy()
    ex6 = (~d.sym.isin(HEAVY6)).to_numpy()
    bcap, bdd = p1.book_dd(d.t_in.to_numpy(), d.t_out.to_numpy(), usd)
    bcap_u, bdd_u = p1.book_dd(d.t_in[eu].to_numpy(), d.t_out[eu].to_numpy(), usd[eu])
    tt = t.set_index("coin")
    top = tt.max_dd_pct.sort_values(ascending=False)
    tu = tt.drop(index=UAI, errors="ignore").max_dd_pct.sort_values(ascending=False)
    mt = tt.mtm_dd_pct.sort_values(ascending=False)
    mu = tt.drop(index=UAI, errors="ignore").mtm_dd_pct.sort_values(ascending=False)
    refm = float(refd.net[refd.sym != UAI].sum() * POS / 1e4)
    ex6_ref = float((POS * refd.net[~refd.sym.isin(HEAVY6)] / 1e4).sum())
    money_u = float(usd[eu].sum())
    row = dict(phase_ms=ph, cell=tag, fills=len(d), coins=d.sym.nunique(), dd_max=top.iloc[0], dd_coin=top.index[0], dd_max_exUAI=tu.iloc[0], dd_exUAI_coin=tu.index[0],
               mtm_max=mt.iloc[0], mtm_coin=mt.index[0], mtm_2=mt.iloc[1], mtm_2_coin=mt.index[1], mtm_max_exUAI=mu.iloc[0], mtm_exUAI_coin=mu.index[0],
               book_dd_pct=bdd / bcap * 100 if bcap else np.nan, book_dd_pct_exUAI=bdd_u / bcap_u * 100 if bcap_u else np.nan,
               eps=len(ep), eps_lt2=int((epa < -2).sum()), eps_lt2_exUAI=int((epu < -2).sum()), eps_lt5=int((epa < -5).sum()), worst10_loss_pp=-float(np.sort(epa)[:10].sum()), worst10_loss_pp_exUAI=-float(np.sort(epu)[:10].sum()),
               money_usd=float(usd.sum()), money_exUAI_usd=money_u, money_pct_ref_same_phase=money_u / refm * 100, money_pct_ref_phase0=money_u / ref0_money * 100,
               money_ex6_pct_ref_ex6=float(usd[ex6].sum()) / ex6_ref * 100 if ex6_ref else np.nan)
    if tag != "ref":
        a = t.set_index("coin").max_dd_pct
        rb = RefPC.get(ph)
        if rb is not None:
            al = a.reindex(rb.index.union(a.index)).fillna(0.0)
            bl = rb.reindex(al.index).fillna(0.0)
            bg = [c for c in al.index if c in big]
            row.update(dd_lower_than_ref_coins=int((al < bl - 1e-9).sum()), dd_higher_than_ref_coins=int((al > bl + 1e-9).sum()), dd_lower_big=int((al[bg] < bl[bg] - 1e-9).sum()), dd_higher_big=int((al[bg] > bl[bg] + 1e-9).sum()))
    return row, t, ep


RefPC = {}                                                 # phase -> the reference's max_dd_pct per coin (set by the stage before the other cells are summarised)


def null_rows(ref, obs_d, cap, q, ph, tag):
    """The §1.2 null for one cell: the episode-level and the fill-level random refusal of the reference at q."""
    obs = p1.Ref(obs_d, cap)
    o = obs.stat(np.ones(obs.n))
    NL = []
    for mode in ("episode", "fill"):
        S = p1.null_draws(ref, q, mode)
        for j, nm in enumerate(p1.STAT):
            col = S[:, j]
            better = (col >= o[j]).mean() if nm == "ex-UAI money $" else (col <= o[j]).mean()
            NL.append(dict(phase_ms=ph, cell=tag, mode=mode, q=q, stat=nm, obs=o[j], p5=np.percentile(col, 5), p50=np.percentile(col, 50), p95=np.percentile(col, 95), share_draws_at_least_as_good=better))
    return NL


def rule_rows(NL):
    """One row per phase and cell: the §1.2 reading from the episode-level null (and the fill-level null for the money)."""
    out = []
    for (ph, tag), g in NL.groupby(["phase_ms", "cell"], sort=False):
        e = g[g["mode"] == "episode"].set_index("stat")
        f = g[g["mode"] == "fill"].set_index("stat")
        i_, ii_ = e.loc["episodes < -2 % ex-UAI"], e.loc["ten worst episodes, loss pp ex-UAI"]
        bk, mn = e.loc["book dd % of book capital"], e.loc["ex-UAI money $"]
        lowI, lowII = bool(i_.obs < i_.p5), bool(ii_.obs < ii_.p5)
        out.append(dict(phase_ms=ph, cell=tag, q=float(e.q.iloc[0]), eps_lt2_exUAI=float(i_.obs), eps_p5=float(i_.p5), eps_p50=float(i_.p50), eps_p95=float(i_.p95), worst10_exUAI=float(ii_.obs), worst10_p5=float(ii_.p5), worst10_p50=float(ii_.p50), worst10_p95=float(ii_.p95),
                        book_dd=float(bk.obs), book_p5=float(bk.p5), book_p50=float(bk.p50), book_p95=float(bk.p95), money_usd=float(mn.obs), money_p5=float(mn.p5), money_p95=float(mn.p95), money_fill_p95=float(f.loc["ex-UAI money $"].p95),
                        low_i=lowI, low_ii=lowII, lower=lowI or lowII, book_below_p5=bool(bk.obs < bk.p5), money_above_p95=bool(mn.obs > mn.p95), money_above_fill_p95=bool(mn.obs > f.loc["ex-UAI money $"].p95)))
    return pd.DataFrame(out)


def md(df, cols, fmt=None, heads=None):
    fmt = fmt or {}
    heads = heads or {}
    out = ["| " + " | ".join(heads.get(c, c) for c in cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(fmt.get(c, lambda v: str(v))(r[c]) for c in cols) + " |")
    return "\n".join(out)


def per_coin_md(PC, labels, path, title):
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# {title}\n\nOne section per grid phase and cell; every coin with at least one fill. Columns: trades; net %; gross profit % / gross loss %; max drawdown % (largest fall of the running realised $, fills in the order of exit); MTM drawdown % (every open position marked at each 1-s close); Sharpe (daily returns of the coin's equity, 14.10 – 13.11 GMT+4); best / worst trade % (of one position); max losses in a row; win rate %; MFE / MAE % (median / worst); the capital in $ (* = the coin's own, outside the E1 base's 56); net $ last. All % of the coin's one capital (the E1 base's).\n\n")
        for (ph, tag), t in PC.groupby(["phase_ms", "cell"], sort=False):
            t = t.copy()
            t["gp_gl"] = t.gross_profit_pct.map(f2) + " / " + t.gross_loss_pct.map(f2)
            t["bw"] = t.best_pct.map(f2) + " / " + t.worst_pct.map(f2)
            t["mfe"] = t.mfe_med_pct.map(f2) + " / " + t.mfe_min_pct.map(f2)
            t["mae"] = t.mae_med_pct.map(f2) + " / " + t.mae_worst_pct.map(f2)
            t["capc"] = t.capital.map(lambda v: f"{v:.0f}") + t.cap_src.map(lambda v: "" if v == "base" else "*")
            f.write(f"## phase +{ph} ms, {labels.get(tag, tag)}\n\n")
            f.write(md(t, ["coin", "trades", "net_pct", "gp_gl", "max_dd_pct", "mtm_dd_pct", "sharpe", "bw", "max_losses_row", "win_pct", "mfe", "mae", "capc", "net_usd"],
                       {"net_pct": f2, "max_dd_pct": f2, "mtm_dd_pct": f2, "sharpe": f2, "win_pct": f1, "net_usd": f1, "trades": lambda v: str(int(v)), "max_losses_row": lambda v: str(int(v))},
                       {"net_pct": "net %", "gp_gl": "gross profit / loss %", "max_dd_pct": "max dd %", "mtm_dd_pct": "MTM dd %", "sharpe": "Sharpe", "bw": "best / worst %", "max_losses_row": "max losses in a row", "win_pct": "win %", "mfe": "MFE % med / worst",
                        "mae": "MAE % med / worst", "capc": "capital $", "net_usd": "net $"}) + "\n\n")


SUMCOLS = ["phase_ms", "cell", "fills", "coins", "dd_max", "dd_coin", "dd_max_exUAI", "mtm_max", "mtm_coin", "mtm_max_exUAI", "book_dd_pct", "eps_lt2", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "money_exUAI_usd", "money_pct_ref_same_phase", "money_pct_ref_phase0", "money_ex6_pct_ref_ex6"]
SUMHEAD = {"phase_ms": "phase ms", "dd_max": "largest dd % (realised)", "dd_coin": "coin", "dd_max_exUAI": "ex-UAI", "mtm_max": "largest MTM dd %", "mtm_coin": "coin ", "mtm_max_exUAI": "MTM ex-UAI", "book_dd_pct": "book dd % of book capital", "eps_lt2": "episodes < -2 %", "eps_lt2_exUAI": "ex-UAI",
           "worst10_loss_pp_exUAI": "ten worst episodes, loss pp ex-UAI", "money_exUAI_usd": "ex-UAI money $", "money_pct_ref_same_phase": "% of the same-phase reference", "money_pct_ref_phase0": "% of the E1 base at phase 0", "money_ex6_pct_ref_ex6": "% with the six heaviest out"}


def compact(S, RU, key="cell"):
    """One row per cell: «lower» phases, and the four numbers by phase (largest dd %, largest MTM dd %, ten worst ex-UAI pp, ex-UAI money % of the same-phase reference), with their range over the phases."""
    rows = []
    for c, g in S.groupby(key, sort=False):
        g = g.sort_values("phase_ms")
        r = RU[RU.cell == c].sort_values("phase_ms")
        rows.append({"cell": c, "lower": f"{int(r.lower.sum())} of {len(r)}" if len(r) else "", "dd": " / ".join(f1(v) for v in g.dd_max), "dd_rng": f1(g.dd_max.max() - g.dd_max.min()), "mtm": " / ".join(f1(v) for v in g.mtm_max), "mtm_rng": f1(g.mtm_max.max() - g.mtm_max.min()),
                     "w10": " / ".join(f1(v) for v in g.worst10_loss_pp_exUAI), "money": " / ".join(f1(v) for v in g.money_pct_ref_same_phase), "money_rng": f1(g.money_pct_ref_same_phase.max() - g.money_pct_ref_same_phase.min())})
    return pd.DataFrame(rows)


COMPACT_HEAD = {"lower": "«lower» phases (§1.2 rule)", "dd": "largest dd % at +0 / +250 / +500 / +750", "dd_rng": "range pp", "mtm": "largest MTM dd %", "mtm_rng": "range pp ", "w10": "ten worst episodes ex-UAI, loss pp", "money": "ex-UAI money % of the same-phase reference", "money_rng": "range pp  "}


def sum_md(S, labels):
    t = S.copy()
    t["cell"] = t.cell.map(lambda c: labels.get(c, c))
    return md(t, SUMCOLS, {"dd_max": f1, "dd_max_exUAI": f1, "mtm_max": f1, "mtm_max_exUAI": f1, "book_dd_pct": f1, "money_exUAI_usd": lambda v: f"{v:.0f}", "money_pct_ref_same_phase": f1, "money_pct_ref_phase0": f1, "money_ex6_pct_ref_ex6": f1}, SUMHEAD)


def new_bad_episodes(EPS, runs, cap, cells, phases=None):
    """The autopsy rows: an episode of one of `cells` below -2 % of the coin's capital that no r0 episode below -2 % (same coin, same phase) overlaps in time, with r0's and the reference's net over the same span."""
    AUT = []
    for ph in (PH if phases is None else phases):
        r0e = EPS[(ph, "r0")]
        r0bad = r0e[r0e.pct < -2]
        for cell in cells:
            e = EPS[(ph, cell)]
            bad = e[e.pct < -2]
            for _, x in bad.iterrows():
                ov = r0bad[(r0bad.sym == x.sym) & (r0bad.t0 <= x.t1) & (r0bad.t1 >= x.t0)]
                if len(ov):
                    continue
                r0f = runs[(ph, "r0")]
                r0s = r0f[(r0f.sym == x.sym) & (r0f.t_in >= x.t0 - 600_000) & (r0f.t_in <= x.t1)]
                r2f = runs[(ph, "ref")]
                rs = r2f[(r2f.sym == x.sym) & (r2f.t_in >= x.t0 - 600_000) & (r2f.t_in <= x.t1)]
                AUT.append(dict(phase_ms=ph, cell=cell, coin=x.sym, start_utc=utc(x.t0), end_utc=utc(x.t1), hold_min=(x.t1 - x.t0) / 60000.0, net_pct=x.pct, fills=x.n, side="long" if x.sd == 1 else ("short" if x.sd == -1 else "both"), rung=f"{x.rung_lo:.0f}-{x.rung_hi:.0f}",
                                depth_pct=x.depth_pct, share_5_30=x.sh_5_30, share_10_60=x.sh_10_60, mae_worst_pct=x.mae_worst_bps / 100.0, hows=x.hows, r0_fills_same_span=len(r0s), r0_net_pct_same_span=float(POS * r0s.net.sum() / 1e4 / cap[x.sym] * 100) if len(r0s) else 0.0,
                                ref_fills_same_span=len(rs), ref_net_pct_same_span=float(POS * rs.net.sum() / 1e4 / cap[x.sym] * 100) if len(rs) else 0.0, t0=x.t0))
    return pd.DataFrame(AUT)


def merge_events(AUT):
    """The same event at several phases and cells is one event: rows of one coin whose starts lie within 15 min of the first start of the cluster."""
    EVT = []
    if len(AUT):
        A = AUT.sort_values(["coin", "t0"]).reset_index(drop=True)
        cid, first, prev = [], 0.0, None
        n = -1
        for _, x in A.iterrows():
            if x.coin != prev or x.t0 - first > 15 * 60_000:
                n += 1
                first, prev = x.t0, x.coin
            cid.append(n)
        A["event"] = cid
        for e, g in A.groupby("event"):
            cells = {c: int(len(h)) for c, h in g.groupby("cell")}
            EVT.append(dict(coin=g.coin.iloc[0], start_utc=utc(g.t0.min()), rows=len(g), cells=" ".join(f"{c}x{k}" for c, k in sorted(cells.items())), phases=int(g.phase_ms.nunique()), side=g.side.mode().iloc[0], fills_median=float(g.fills.median()),
                            net_pct_median=float(g.net_pct.median()), net_pct_worst=float(g.net_pct.min()), depth_pct_median=float(g.depth_pct.median()), share_5_30_median=float(g.share_5_30.median()), share_10_60_median=float(g.share_10_60.median()),
                            hold_min_median=float(g.hold_min.median()), r0_net_pct_median=float(g.r0_net_pct_same_span.median()), r0_fills_median=float(g.r0_fills_same_span.median()), ref_net_pct_median=float(g.ref_net_pct_same_span.median()), t0=float(g.t0.min())))
    return pd.DataFrame(EVT).sort_values("rows", ascending=False) if EVT else pd.DataFrame()


# ----------------------------------------------------------------------------------------------------- P4
def stage_p4(rund, root, out):
    os.makedirs(out, exist_ok=True)
    runs, mtm = load_p4(rund)
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    cap, cap_src = capitals(runs, base)
    pd.DataFrame({"coin": list(cap), "capital": [cap[k] for k in cap], "cap_src": [cap_src[k] for k in cap]}).to_csv(f"{out}/capitals.csv", index=False)
    # ---- blind checks before any cell is read: the reference and the other stored cells reproduce P1's fills; the two drivers' references equal
    p1f = pd.read_csv(f"{root}/p1-phases-r2/fills-by-phase-cell.csv.gz")
    chk = []
    for ph in PH:
        for cell, pc in (("ref", "ref"), ("r2", "r2"), ("r0", "r0")):
            a = runs[(ph, cell)]
            b = p1f[(p1f.phase_ms == ph) & (p1f.cell == pc)]
            chk.append(dict(phase_ms=ph, check=f"{cell} reproduces P1's stored fills", mine=len(a), stored=len(b), equal=same_fills(a, b)))
        chk.append(dict(phase_ms=ph, check="reference equal in both drivers", mine=len(runs[(ph, 'ref')]), stored=len(runs[(ph, 'ref3')]), equal=same_fills(runs[(ph, "ref")], runs[(ph, "ref3")], 1e-9)))
        # the two implementations of R0's gate: the R2 engine mask (W10s10) against the R3 engine's gate on the fill (r0)
        ka, kb = set(keyset(runs[(ph, "W10s10")])), set(keyset(runs[(ph, "r0")]))
        chk.append(dict(phase_ms=ph, check="W10s10 (the gate as a per-second mask) vs r0 (the gate on the fill): fills in both | only W10s10 | only r0", mine=len(ka & kb), stored=f"{len(ka - kb)} | {len(kb - ka)}", equal=ka == kb))
    CK = pd.DataFrame(chk)
    CK.to_csv(f"{out}/reproduction-checks.csv", index=False)
    print(CK.to_string())
    # ---- summaries and per-coin tables
    ref0_money = float(runs[(0, "ref")].net[runs[(0, "ref")].sym != UAI].sum() * POS / 1e4) if 0 in PH else np.nan
    SUM, PC, EPS = [], [], {}
    for ph in PH:
        refd = runs[(ph, "ref")]
        for cell in CELLS:
            row, t, ep = summarize(runs[(ph, cell)], cap, cap_src, refd, ref0_money, big, mtm[(ph, cell)], ph, cell, cell)
            if cell == "ref":
                RefPC[ph] = t.set_index("coin").max_dd_pct
            SUM.append(row)
            PC.append(t)
            ep.insert(0, "cell", cell)
            ep.insert(0, "phase_ms", ph)
            EPS.setdefault((ph, cell), ep)
    SUM = pd.DataFrame(SUM)
    PCd = pd.concat(PC, ignore_index=True)
    # ---- the null and the rule
    NL = []
    for ph in PH:
        ref = p1.Ref(runs[(ph, "ref")], cap)
        nref = len(runs[(ph, "ref")])
        for cell in CELLS:
            if cell == "ref":
                continue
            d = runs[(ph, cell)]
            NL += null_rows(ref, d, cap, 1.0 - len(d) / nref, ph, cell)
    NL = pd.DataFrame(NL)
    RU = rule_rows(NL)
    SUM.to_csv(f"{out}/summary-phase-cell.csv", index=False, float_format="%.4f")
    PCd.to_csv(f"{out}/per-coin-phase-cell.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{out}/null-phase-cell.csv", index=False, float_format="%.4f")
    RU.to_csv(f"{out}/tail-rule.csv", index=False, float_format="%.4f")
    per_coin_md(PCd, LABEL, f"{out}/per-coin-tables.md", "TK-1125 round-2 P4: per-coin tables, % of the coin's one capital (the E1 base's), $ last")
    # ---- the best cell (rule fixed in the docstring)
    R = RU[RU.cell.isin(NEW)].merge(SUM[["phase_ms", "cell", "money_pct_ref_same_phase", "mtm_max"]], on=["phase_ms", "cell"])
    agg = R.groupby("cell").agg(phases_lower=("lower", "sum"), mean_money=("money_pct_ref_same_phase", "mean"), mean_mtm=("mtm_max", "mean")).reset_index()
    agg = agg.sort_values(["phases_lower", "mean_money", "mean_mtm"], ascending=[False, False, True]).reset_index(drop=True)
    agg.to_csv(f"{out}/best-cell.csv", index=False, float_format="%.3f")
    best = agg.cell.iloc[0]
    print("best P4 cell:", best)
    print(agg.round(2).to_string())
    # ---- the autopsy of the new bad episodes
    AUT = new_bad_episodes(EPS, runs, cap, NEW)
    AUT.to_csv(f"{out}/autopsy-new-bad-episodes.csv", index=False, float_format="%.3f")
    EVT = merge_events(AUT)
    EVT.to_csv(f"{out}/autopsy-events.csv", index=False, float_format="%.3f")
    # ---- the markdown tables
    with open(f"{out}/tables.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P4 tables (generated by `wick_p4_agg.py p4`)\n\n## A. Per phase and cell (one capital per coin; largest drawdown % of the coin's capital, realised and at 1-s marks; money in $ is the cost column)\n\n")
        CP = compact(SUM.assign(cell=SUM.cell), RU)
        CP["cell"] = CP.cell.map(lambda c: LABEL.get(c, c))
        f.write("## 0. By cell, over the four phases\n\n" + md(CP, ["cell", "lower", "dd", "dd_rng", "mtm", "mtm_rng", "w10", "money", "money_rng"], {}, COMPACT_HEAD) + "\n\n")
        f.write(sum_md(SUM, LABEL) + "\n\n## B. The §1.2 tail rule against its null (episode-level random refusal of the same phase's reference at the cell's own fill share, 1 000 draws, seed 7)\n\n")
        RUt = RU.copy()
        RUt["cell"] = RUt.cell.map(lambda c: LABEL.get(c, c))
        for c in ("eps_lt2_exUAI",):
            RUt[c] = RUt[c].map(lambda v: f"{v:.0f}")
        RUt["i"] = RUt.eps_lt2_exUAI + " vs p5 " + RUt.eps_p5.map(f1) + " / p95 " + RUt.eps_p95.map(f1)
        RUt["ii"] = RUt.worst10_exUAI.map(f1) + " vs p5 " + RUt.worst10_p5.map(f1) + " / p95 " + RUt.worst10_p95.map(f1)
        RUt["iii"] = RUt.book_dd.map(f1) + " vs p5 " + RUt.book_p5.map(f1) + " / p95 " + RUt.book_p95.map(f1)
        RUt["mon"] = RUt.money_usd.map(lambda v: f"{v:.0f}") + " vs p95 " + RUt.money_p95.map(lambda v: f"{v:.0f}") + " (fill null " + RUt.money_fill_p95.map(lambda v: f"{v:.0f}") + ")"
        RUt["q"] = RUt.q.map(lambda v: f"{v:.3f}")
        f.write(md(RUt, ["phase_ms", "cell", "q", "i", "ii", "iii", "lower", "book_below_p5", "mon", "money_above_p95"], {}, {"phase_ms": "phase ms", "q": "refused share q", "i": "(i) episodes < -2 % ex-UAI", "ii": "(ii) ten worst ex-UAI, loss pp", "iii": "(iii) book dd % of book capital", "lower": "«lower» (i) or (ii)", "book_below_p5": "(iii) below p5", "mon": "ex-UAI money $", "money_above_p95": "money above p95"}) + "\n\n")
        f.write("## C. Phases «lower» (of 4), mean money, mean MTM largest drawdown per P4 cell (the rule for the best cell)\n\n")
        f.write(md(agg, ["cell", "phases_lower", "mean_money", "mean_mtm"], {"mean_money": f1, "mean_mtm": f1, "phases_lower": lambda v: str(int(v))}, {"phases_lower": "phases «lower» of 4", "mean_money": "mean ex-UAI money % of the same-phase reference", "mean_mtm": "mean largest MTM dd %"}) + f"\n\nBest P4 cell by the rule: **{best}**.\n\n")
        f.write("## D. Reproduction checks (blind, before the cells were read)\n\n" + md(CK, ["phase_ms", "check", "mine", "stored", "equal"]) + "\n")
    # autopsy md
    with open(f"{out}/autopsy.md", "w", encoding="utf-8") as f:
        f.write("# TK-1125 round-2 P4: the new bad episodes (generated)\n\nA new bad episode = an episode of a P4 cell below -2 % of the coin's capital that no r0 episode below -2 % (same coin, same phase) overlaps in time. One row per episode; % of the coin's one capital.\n\n")
        if len(AUT):
            A = AUT.sort_values(["cell", "net_pct"])
            f.write(md(A, ["cell", "phase_ms", "coin", "start_utc", "end_utc", "hold_min", "net_pct", "fills", "side", "rung", "depth_pct", "share_5_30", "share_10_60", "mae_worst_pct", "hows", "r0_fills_same_span", "r0_net_pct_same_span", "ref_fills_same_span", "ref_net_pct_same_span"],
                       {"hold_min": f1, "net_pct": f2, "depth_pct": f2, "share_5_30": f2, "share_10_60": f2, "mae_worst_pct": f1, "r0_net_pct_same_span": f2, "ref_net_pct_same_span": f2, "fills": lambda v: str(int(v)), "r0_fills_same_span": lambda v: str(int(v)), "ref_fills_same_span": lambda v: str(int(v))},
                       {"phase_ms": "phase ms", "hold_min": "hold min", "net_pct": "net %", "depth_pct": "depth %", "share_5_30": "share 5/30", "share_10_60": "share 10/60", "mae_worst_pct": "worst MAE %", "hows": "exits how:count", "r0_fills_same_span": "r0 fills same span", "r0_net_pct_same_span": "r0 net % same span",
                        "ref_fills_same_span": "reference fills same span", "ref_net_pct_same_span": "reference net % same span"}) + "\n")
        else:
            f.write("None.\n")
        if len(EVT):
            f.write("\n## The same events, merged over phases and cells (rows of one coin starting within 15 min)\n\n")
            f.write(md(EVT, ["coin", "start_utc", "rows", "phases", "cells", "side", "fills_median", "net_pct_median", "net_pct_worst", "depth_pct_median", "share_5_30_median", "share_10_60_median", "hold_min_median", "r0_fills_median", "r0_net_pct_median", "ref_net_pct_median"],
                       {"fills_median": f1, "net_pct_median": f2, "net_pct_worst": f2, "depth_pct_median": f2, "share_5_30_median": f2, "share_10_60_median": f2, "hold_min_median": f1, "r0_fills_median": f1, "r0_net_pct_median": f2, "ref_net_pct_median": f2},
                       {"rows": "episode rows (cell x phase)", "phases": "phases", "fills_median": "fills (median)", "net_pct_median": "net % (median)", "net_pct_worst": "worst", "depth_pct_median": "depth %", "share_5_30_median": "share 5/30", "share_10_60_median": "share 10/60", "hold_min_median": "hold min",
                        "r0_fills_median": "r0 fills same span", "r0_net_pct_median": "r0 net % same span", "ref_net_pct_median": "reference net % same span"}) + "\n")
    print("wrote", out)


# ----------------------------------------------------------------------------------------------------- P5
def stage_p5(rund, root, out, p4out):
    os.makedirs(out, exist_ok=True)
    base = pd.read_csv(f"{root}/e1-exit-grid/base-per-coin.csv").set_index("coin")
    big = {c for c in base.index if base.trades[c] >= 30}
    capdf = pd.read_csv(f"{p4out}/capitals.csv").set_index("coin")
    cap, cap_src = capdf.capital.to_dict(), capdf.cap_src.to_dict()
    best = pd.read_csv(f"{p4out}/best-cell.csv").cell.iloc[0]
    p4f = pd.read_csv(f"{root}/p1-phases-r2/fills-by-phase-cell.csv.gz")                    # the reference of each phase (the null's pool): P1's stored fills equal this run's reference (checked in P4)
    runs, mtm, ctrl = {}, {}, []
    for ph in PH:
        for eng, tag, fn in (("r2", best, f"run-r2-ph{ph}.npz"), ("r3", "r0", f"run-r3-ph{ph}.npz"), ("r2", "r2base", f"run-r2-r2base-ph{ph}.npz")):
            if not os.path.exists(f"{rund}/{fn}"):
                continue
            z = np.load(f"{rund}/{fn}", allow_pickle=True)
            cols = [str(c) for c in z["fcols"]]
            names = [str(c) for c in z["cfgs"]]
            for k, nm in enumerate(names):
                F = z["F"][z["F"][:, 0] == k]
                c = {x: i for i, x in enumerate(cols)}
                d = pd.DataFrame({"sym": [str(z["syms"][int(x)]) for x in F[:, c["coin"]]], "t_in": F[:, c["t_in"]], "t_out": F[:, c["t_out"]], "net": F[:, c["net"]], "mfe": F[:, c["mfe"]], "mae": F[:, c["mae"]], "sd": F[:, c["sd"]], "how": F[:, c["how"]],
                                  "D": F[:, c["D"]], "t_out0": F[:, c["t_out0"]], "net0": F[:, c["net0"]], "rung": F[:, c["rung"]], "ie": F[:, c["ie"]], "coin_i": F[:, c["coin"]]})
                d = d[(d.t_in >= MS0) & (d.t_in < MS1)].reset_index(drop=True)
                d["depth_pct"] = d["sh_5_30"] = d["sh_10_60"] = np.nan
                runs[(ph, tag, nm)] = d
                mtm[(ph, tag, nm)] = mtm_of(z, k)
                if nm == "ctrl-live":
                    ctrl.append(dict(phase_ms=ph, base=tag, fills=len(d), t_out_equal=int((np.abs(d.t_out - d.t_out0) < 0.5).sum()), net_equal=int((np.abs(d.net - d.net0) < 1e-6).sum())))
    CT = pd.DataFrame(ctrl)
    CT.to_csv(f"{out}/reconcile-ctrl-live.csv", index=False)
    print(CT.to_string())
    refs = {ph: p4f[(p4f.phase_ms == ph) & (p4f.cell == "ref")][["sym", "t_in", "t_out", "net", "mfe", "mae", "sd"]].reset_index(drop=True) for ph in PH}
    ref0_money = float(refs[0].net[refs[0].sym != UAI].sum() * POS / 1e4) if 0 in PH else np.nan
    SUM, PC, NL, EP = [], [], [], {}
    for ph in PH:
        refd = refs[ph]
        RefPC[ph] = p1.per_coin_table(refd, cap, cap_src).set_index("coin").max_dd_pct
        ref = p1.Ref(refd, cap)
        for tag in [t for t in (best, "r0", "r2base") if (ph, t, "ctrl-live") in runs]:
            nbase = len(runs[(ph, tag, "ctrl-live")])
            q = 1.0 - nbase / len(refd)
            nl_done = False
            for (ph2, tag2, nm), d in runs.items():
                if ph2 != ph or tag2 != tag:
                    continue
                cell = f"{tag} + {nm}"
                row, t, ep = summarize(d, cap, cap_src, refd, ref0_money, big, mtm[(ph, tag, nm)], ph, cell, cell)
                row["base"] = tag
                row["stack_cell"] = nm
                row["stops"] = int(d.how.isin([8, 9, 17]).sum())
                row["takes"] = int((d.how == 7).sum())
                stop = d[d.how.isin([8, 9, 17])]
                if len(stop):
                    first = stop.groupby(["sym", "D", "sd"]).t_out.min()
                    tf = np.array([first.get(k, np.inf) for k in zip(d.sym, d.D, d.sd)])
                    row["fills_after_a_stop"] = int((d.t_in.to_numpy() > tf).sum())
                else:
                    row["fills_after_a_stop"] = 0
                SUM.append(row)
                PC.append(t)
                EP[(ph, tag, nm)] = ep
                NL += null_rows(ref, d, cap, q, ph, cell)
    SUM = pd.DataFrame(SUM)
    NL = pd.DataFrame(NL)
    RU = rule_rows(NL)
    PCd = pd.concat(PC, ignore_index=True)
    # paired against the same base without a stop (ctrl-live) and against the reference
    ctrl_rows = SUM[SUM.stack_cell == "ctrl-live"].set_index(["phase_ms", "base"])
    for i, r in SUM.iterrows():
        c = ctrl_rows.loc[(int(r.phase_ms), r.base)]
        SUM.loc[i, "dd_vs_ctrl_pp"] = r.dd_max - c.dd_max
        SUM.loc[i, "mtm_vs_ctrl_pp"] = r.mtm_max - c.mtm_max
        SUM.loc[i, "money_vs_ctrl_pct"] = r.money_exUAI_usd / c.money_exUAI_usd * 100 if c.money_exUAI_usd else np.nan
    SUM.to_csv(f"{out}/summary-phase-base-stack.csv", index=False, float_format="%.4f")
    PCd.to_csv(f"{out}/per-coin-phase-base-stack.csv", index=False, float_format="%.4f")
    NL.to_csv(f"{out}/null-phase-base-stack.csv", index=False, float_format="%.4f")
    RU.to_csv(f"{out}/tail-rule-p5.csv", index=False, float_format="%.4f")
    labels = {c: c for c in PCd.cell.unique()}
    # the compact reading: one row per base and stack cell, the four phases side by side, against the null of the base's own fill share
    RUi = RU.set_index(["phase_ms", "cell"])
    CP = []
    for (b, nm), g in SUM.groupby(["base", "stack_cell"], sort=False):
        g = g.sort_values("phase_ms")
        rr = [RUi.loc[(int(r.phase_ms), r.cell)] for _, r in g.iterrows()]
        CP.append(dict(base=b, stack_cell=nm, dd=" / ".join(f1(v) for v in g.dd_max), mtm=" / ".join(f1(v) for v in g.mtm_max), w10=" / ".join(f1(v) for v in g.worst10_loss_pp_exUAI),
                       eps=" / ".join(f"{int(x.eps_lt2_exUAI)}" for x in rr), eps_hi=sum(1 for x in rr if x.eps_lt2_exUAI > x.eps_p95), money=" / ".join(f1(v) for v in g.money_pct_ref_same_phase), money_lo=sum(1 for x in rr if x.money_usd < x.money_p5),
                       money_hi=sum(1 for x in rr if x.money_usd > x.money_p95), vs_ctrl=" / ".join(f1(v) for v in g.money_vs_ctrl_pct), lower=sum(1 for x in rr if x.lower), book_lo=sum(1 for x in rr if x.book_below_p5),
                       stops=" / ".join(str(int(v)) for v in g.stops), after=" / ".join(str(int(v)) for v in g.fills_after_a_stop)))
    CP = pd.DataFrame(CP)
    CP.to_csv(f"{out}/p5-compact.csv", index=False)
    cp_md = md(CP, ["base", "stack_cell", "dd", "mtm", "w10", "eps", "eps_hi", "money", "money_lo", "vs_ctrl", "lower", "book_lo", "stops", "after"], {}, {"stack_cell": "stack cell", "dd": "largest dd % (realised) at +0 / +250 / +500 / +750", "mtm": "largest MTM dd %", "w10": "ten worst ex-UAI, loss pp", "eps": "episodes < -2 % ex-UAI", "eps_hi": "above the null's p95 (of 4)",
               "money": "ex-UAI money % of the same-phase reference", "money_lo": "money below the null's p5 (of 4)", "vs_ctrl": "money % of the same base without a stop", "lower": "«lower» (§1.2) (of 4)", "book_lo": "book dd below the null's p5 (of 4)", "stops": "stack stops", "after": "fills entered after a stop"})
    per_coin_md(PCd, labels, f"{out}/per-coin-tables.md", "TK-1125 round-2 P5: per-coin tables of the stack cells, % of the coin's one capital (the E1 base's), $ last")
    with open(f"{out}/tables.md", "w", encoding="utf-8") as f:
        f.write(f"# TK-1125 round-2 P5 tables (generated by `wick_p4_agg.py p5`); bases: the best P4 cell **{best}**, R0's gate cell **r0** (the R3 engine) and the R2 base **r2base** (R5's own base); stack cells walk the SAME fills\n\n## 0. By base and stack cell, the four phases side by side\n\n" + cp_md + "\n\n## A. Per phase, base and stack cell\n\n")
        S = SUM.copy()
        f.write(md(S, ["phase_ms", "cell", "fills", "stops", "takes", "fills_after_a_stop", "dd_max", "dd_coin", "dd_max_exUAI", "mtm_max", "mtm_coin", "mtm_max_exUAI", "book_dd_pct", "eps_lt2_exUAI", "worst10_loss_pp_exUAI", "money_exUAI_usd", "money_pct_ref_same_phase", "money_vs_ctrl_pct"],
                   {"dd_max": f1, "dd_max_exUAI": f1, "mtm_max": f1, "mtm_max_exUAI": f1, "book_dd_pct": f1, "money_exUAI_usd": lambda v: f"{v:.0f}", "money_pct_ref_same_phase": f1, "money_vs_ctrl_pct": f1, "stops": lambda v: str(int(v)), "takes": lambda v: str(int(v)), "fills_after_a_stop": lambda v: str(int(v))},
                   {"phase_ms": "phase ms", "dd_max": "largest dd % (realised)", "dd_coin": "coin", "dd_max_exUAI": "ex-UAI", "mtm_max": "largest MTM dd %", "mtm_coin": "coin ", "mtm_max_exUAI": "MTM ex-UAI", "book_dd_pct": "book dd %", "eps_lt2_exUAI": "episodes < -2 % ex-UAI", "worst10_loss_pp_exUAI": "ten worst ex-UAI pp",
                    "money_exUAI_usd": "ex-UAI money $", "money_pct_ref_same_phase": "% of the same-phase reference", "money_vs_ctrl_pct": "% of the base without a stop", "stops": "stack stops", "takes": "stack takes", "fills_after_a_stop": "fills after a stop"}) + "\n\n## B. The §1.2 tail rule against the null of the base's own fill share\n\n")
        RUt = RU.copy()
        RUt["i"] = RUt.eps_lt2_exUAI.map(lambda v: f"{v:.0f}") + " vs p5 " + RUt.eps_p5.map(f1)
        RUt["ii"] = RUt.worst10_exUAI.map(f1) + " vs p5 " + RUt.worst10_p5.map(f1)
        RUt["iii"] = RUt.book_dd.map(f1) + " vs p5 " + RUt.book_p5.map(f1)
        RUt["mon"] = RUt.money_usd.map(lambda v: f"{v:.0f}") + " vs p95 " + RUt.money_p95.map(lambda v: f"{v:.0f}")
        f.write(md(RUt, ["phase_ms", "cell", "i", "ii", "iii", "lower", "book_below_p5", "mon", "money_above_p95"], {}, {"phase_ms": "phase ms", "i": "(i) episodes < -2 % ex-UAI", "ii": "(ii) ten worst ex-UAI pp", "iii": "(iii) book dd %", "lower": "«lower»", "book_below_p5": "(iii) below p5", "mon": "ex-UAI money $", "money_above_p95": "money above p95"}) + "\n\n## C. Reconcile: the walker with every parameter 0 against the engine's own exit\n\n")
        f.write(md(CT, ["phase_ms", "base", "fills", "t_out_equal", "net_equal"]) + "\n")
    print("wrote", out)


if __name__ == "__main__":
    st = sys.argv[1]
    if st == "p4":
        stage_p4(sys.argv[2], sys.argv[3], sys.argv[4])
    elif st == "p5":
        stage_p5(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5])
    else:
        raise SystemExit(f"unknown stage {st}")
