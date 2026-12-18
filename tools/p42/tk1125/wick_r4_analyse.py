#!/usr/bin/env python3
"""TK-1125 R4 analysis of the feature pass (`wick_r4_feats.py`): does anything visible on the tape BEFORE the entry separate the fills held over 120 s from the rest, on how many coins, and what would it keep / cut as an entry filter.

Usage: python wick_r4_analyse.py <in dir> <out dir> [B shuffles]
  in dir : r4-features.csv.gz (the feature pass), base-per-coin.csv (E1 composed base per coin: capital, trades, net_usd), noise-band.csv (P1a band per coin, pp)
  out dir: facts.md, separation-per-coin.csv, separation-by-feature.csv, filter-cells.csv, per-coin-long-vs-rest.csv, per-coin-filter-*.csv, halves.csv, label-threshold.csv

Definitions (written before the numbers)
  label     long = hold (exit print - entry print) > 120 s. Episode = a chain of the coin's fills with gaps <= 60 s; an episode is the unit of every significance count (its fills share the tape and the outcome), its label = its FIRST fill is held > 120 s, its features = the first fill's.
  separate  a coin separates a feature when its episodes (>= 5 long and >= 5 rest) give a two-sided Mann-Whitney p < 0.05; direction = AUC > 0.5 (the long-held episodes have the higher value) or < 0.5. Counted per feature: coins up / down of the coins eligible.
  null      the labels are shuffled WITHIN each coin B times; every count, every pooled mean AUC and the feature-family maximum are recomputed on each shuffle (direction chosen on the shuffle by its own pooled sign, so the choice after the look is inside the null).
  filter    a cell = (feature, side, q): refuse the fills whose value is in the highest (hi) or lowest (lo) q share of the pooled distribution of the 1 998 fills (q = 10 / 20 / 30 %), NaN is kept. Scale-free features only (the $ and print rates enter through their ratio to the coin's own hour).
            Every cell is measured on ONE capital per coin (the coin's capital of the base row), as the critic's record of the spec v2 asks. Rank: the largest drawdown subject to >= 90 % of the ex-UAI money; 'different' needs >= 3 more >= 30-trade coins outside the P1a band one way than the other,
            and the direction to hold without UAI and without the six heaviest coins (UAI AGT AIN BULLA Q SIREN)."""
import os
import sys

import numpy as np
import pandas as pd
from scipy import stats

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_e1_metrics as mt

IN, OUT = sys.argv[1], sys.argv[2]
B = int(sys.argv[3]) if len(sys.argv) > 3 else 300
os.makedirs(OUT, exist_ok=True)
POS = 500.0
HOLD = 120.0
MINN = 5
EX6 = ["UAIUSDT", "AGTUSDT", "AINUSDT", "BULLAUSDT", "QUSDT", "SIRENUSDT"]
RNG = np.random.default_rng(20261218)

f = pd.read_csv(f"{IN}/r4-features.csv.gz")
b = pd.read_csv(f"{IN}/base-per-coin.csv").set_index("coin")
nb = pd.read_csv(f"{IN}/noise-band.csv").set_index("coin").band_pp.reindex(b.index)
big = b.trades >= 30
f["usd"] = f.net_bps * POS / 1e4
f = f.sort_values(["coin", "t_in", "rung"]).reset_index(drop=True)
f["long"] = f.hold_s > HOLD
f["gap_prev"] = f.groupby("coin").t_in.diff().fillna(1e12)
f["ep"] = (f.gap_prev > 60_000).groupby(f.coin).cumsum()
f["first"] = f.gap_prev > 60_000

SPEED = ["n_1", "u_1", "n_5", "u_5", "n_30", "u_30", "n_300", "u_300", "rel_1", "rel_5", "rel_30", "reln_1", "reln_5", "reln_30"]
FADE = ["fade_n_1_5", "fade_n_5_30", "fade_n_30_300", "fade_u_1_5", "fade_u_5_30", "fade_u_30_300", "fade_peak", "peak_age"]
REPEAT = ["rep_5", "top_5", "repu_5", "rep_30", "top_30", "repu_30"]
FLOW = ["dir_1", "dir_5", "dir_30"]
APPR = ["ap_1", "ap_5", "ap_30", "gap_pct", "rng30", "share_10_60", "r10_pct", "r60_pct"]
LEG = ["depth_pct", "depth_V", "v_pct"]
OLD = ["age_h", "rung"]
FAMILY = {x: n for n, g in (("speed", SPEED), ("fade", FADE), ("repeat", REPEAT), ("flow", FLOW), ("approach", APPR), ("leg", LEG), ("old", OLD)) for x in g}
FEATS = SPEED + FADE + REPEAT + FLOW + APPR + LEG + OLD
RAW = {"n_1", "u_1", "n_5", "u_5", "n_30", "u_30", "n_300", "u_300"}
SCALEFREE = [x for x in FEATS if x not in RAW]
out_md = []


def say(s=""):
    print(s, flush=True)
    out_md.append(s)


# ------------------------------------------------------------------ 1. facts
say("# R4 facts (computed by wick_r4_analyse.py)")
say()
n_tot, usd_tot = len(f), f.usd.sum()
L, R = f[f.long], f[~f.long]
say(f"fills {n_tot}, coins {f.coin.nunique()}, net {usd_tot:.1f} $ (ex UAI {f[f.coin != 'UAIUSDT'].usd.sum():.1f} $)")
say(f"held > {HOLD:.0f} s: {len(L)} fills, {L.usd.sum():.0f} $ | the rest: {len(R)} fills, {R.usd.sum():.0f} $ (the critic's record: 564, -7 934 $, +8 210 $)")
say(f"hold seconds: median of all {f.hold_s.median():.1f}, of the long {L.hold_s.median():.0f}, of the rest {R.hold_s.median():.1f}; p90 of all {f.hold_s.quantile(.9):.0f}")
ne = f.groupby("coin").ep.nunique()
say(f"episodes (60-s chain): {int(f['first'].sum())}; first fills held > {HOLD:.0f} s: {int(f[f['first']].long.sum())}; fills of a long episode not first: {int((f.long & ~f['first']).sum())}")
cc = f.groupby("coin").agg(trades=("usd", "size"), n_long=("long", "sum"), usd=("usd", "sum"))
cc["n_rest"] = cc.trades - cc.n_long
cc["usd_long"] = L.groupby("coin").usd.sum()
cc["usd_rest"] = R.groupby("coin").usd.sum()
cc = cc.fillna(0)
fe = f[f["first"]].groupby("coin").agg(episodes=("long", "size"), ep_long=("long", "sum"))
cc = cc.join(fe)
cc["ep_rest"] = cc.episodes - cc.ep_long
cc["elig_fill"] = (cc.n_long >= MINN) & (cc.n_rest >= MINN)
cc["elig_ep"] = (cc.ep_long >= MINN) & (cc.ep_rest >= MINN)
cc["capital"] = b.capital
say(f"coins with >= {MINN} long and >= {MINN} rest FILLS: {int(cc.elig_fill.sum())}; with >= {MINN} long and >= {MINN} rest EPISODES: {int(cc.elig_ep.sum())} ({', '.join(cc.index[cc.elig_ep])})")
say(f"coins with at least one long fill: {int((cc.n_long > 0).sum())}; long-held net by coin (top 6 negative): " + ", ".join(f"{k} {v:.0f} $" for k, v in cc.usd_long.sort_values().head(6).items()))
say(f"long-held fills of the 6 heaviest coins {int(cc.loc[EX6, 'n_long'].sum())} of {len(L)}, their long-held net {cc.loc[EX6, 'usd_long'].sum():.0f} $ of {L.usd.sum():.0f} $; UAI alone {cc.loc['UAIUSDT', 'usd_long']:.0f} $")
cc.to_csv(f"{OUT}/coin-counts.csv", float_format="%.4f")


# ------------------------------------------------------------------ 2. separation per coin and feature
def auc_p(x, y):
    v = ~np.isnan(x)
    x, y = x[v], y[v]
    n1 = int(y.sum())
    n0 = len(y) - n1
    if n1 < MINN or n0 < MINN:
        return np.nan, np.nan
    r = stats.rankdata(x)
    U = r[y].sum() - n1 * (n1 + 1) / 2
    auc = U / (n1 * n0)
    N = n1 + n0
    _, c = np.unique(x, return_counts=True)
    var = n1 * n0 / 12.0 * ((N + 1) - (c ** 3 - c).sum() / (N * (N - 1)))
    if var <= 0:
        return auc, 1.0
    z = max((abs(U - n1 * n0 / 2) - 0.5) / np.sqrt(var), 0.0)
    return auc, float(2 * stats.norm.sf(z))


ADJ = {"none": (), "depth": ("depth_pct",), "depth+share": ("depth_pct", "share_10_60")}
ADJ_DROP = {"none": (), "depth": ("depth_pct", "depth_V"), "depth+share": ("depth_pct", "depth_V", "share_10_60")}


def residual_on(X, covs, drop):
    """Within one coin: the rank of every feature with its linear dependence on the ranks of the covariates removed (the covariates themselves -> NaN). Uses features only, never the label."""
    Xr = np.full_like(X, np.nan)
    Z = np.column_stack([X[:, FEATS.index(c)] for c in covs])
    ok_z = ~np.isnan(Z).any(axis=1)
    for j, x in enumerate(FEATS):
        if x in drop:
            continue
        v = ok_z & ~np.isnan(X[:, j])
        if v.sum() < 8:
            continue
        rx = stats.rankdata(X[v, j])
        Zr = np.column_stack([stats.rankdata(Z[v, k]) for k in range(Z.shape[1])])
        Zr = Zr - Zr.mean(axis=0)
        beta, *_ = np.linalg.lstsq(Zr, rx - rx.mean(), rcond=None)
        Xr[v, j] = rx - rx.mean() - Zr @ beta
    return Xr


def units(level, adjust="none"):
    d = f[f["first"]] if level == "episode" else f
    out = {}
    for c, g in d.groupby("coin"):
        X = g[FEATS].to_numpy(float)
        if adjust != "none":
            X = residual_on(X, ADJ[adjust], ADJ_DROP[adjust])
        out[c] = (X, g["long"].to_numpy(bool))
    return out


def sep_matrix(un, y_override=None):
    """-> AUC and p matrices (coins x features); NaN where a coin is not eligible for that feature."""
    coins = sorted(un)
    A = np.full((len(coins), len(FEATS)), np.nan)
    P = np.full_like(A, np.nan)
    for i, c in enumerate(coins):
        X, y = un[c]
        if y_override is not None:
            y = y_override[c]
        if y.sum() < MINN or (~y).sum() < MINN:
            continue
        for j in range(len(FEATS)):
            A[i, j], P[i, j] = auc_p(X[:, j], y)
    return coins, A, P


def summarise(A, P):
    elig = ~np.isnan(A)
    up = ((P < 0.05) & (A > 0.5)).sum(0)
    dn = ((P < 0.05) & (A < 0.5)).sum(0)
    mean = np.nanmean(np.where(elig, A, np.nan), axis=0)
    pos = (np.where(elig, A, np.nan) > 0.5).sum(0)
    n = elig.sum(0)
    same = np.where(mean >= 0.5, up, dn)
    opp = np.where(mean >= 0.5, dn, up)
    return n, mean, up, dn, pos, same, opp


rows_pc, rows_ft = [], []
REUSE = os.environ.get("R4_REUSE_SEP") == "1" and os.path.exists(f"{OUT}/separation-by-feature.csv")
for level in (() if REUSE else ("episode", "fill")):
    for adj in ("none", "depth", "depth+share"):
        un = units(level, adj)
        coins, A, P = sep_matrix(un)
        n, mean, up, dn, pos, same, opp = summarise(A, P)
        for i, c in enumerate(coins):
            for j, x in enumerate(FEATS):
                if not np.isnan(A[i, j]):
                    rows_pc.append(dict(level=level, adjusted=adj, coin=c, feature=x, auc=A[i, j], p=P[i, j]))
        # the null: shuffle the labels within coin, recompute everything
        nb_same = np.zeros((B, len(FEATS)))
        nb_opp = np.zeros((B, len(FEATS)))
        nb_mean = np.zeros((B, len(FEATS)))
        for k in range(B):
            yo = {c: RNG.permutation(un[c][1]) for c in un}
            _, Ab, Pb = sep_matrix(un, yo)
            nbk, meanb, upb, dnb, posb, sameb, oppb = summarise(Ab, Pb)
            nb_same[k], nb_opp[k], nb_mean[k] = sameb, oppb, meanb
        net_obs = same - opp
        net_null = nb_same - nb_opp
        fam_max = net_null[:, n > 0].max(1)
        for j, x in enumerate(FEATS):
            if n[j] == 0:
                continue
            rows_ft.append(dict(level=level, adjusted=adj, feature=x, family=FAMILY[x], coins_eligible=int(n[j]), mean_auc=mean[j], coins_auc_above_half=int(pos[j]), coins_up=int(up[j]), coins_down=int(dn[j]),
                                same_dir=int(same[j]), opposite=int(opp[j]), chance_each_dir=0.025 * n[j], null_same_p95=float(np.percentile(nb_same[:, j], 95)),
                                p_pooled_auc=float((np.abs(nb_mean[:, j] - 0.5) >= abs(mean[j] - 0.5)).mean()), p_net_count=float((net_null[:, j] >= net_obs[j]).mean()),
                                p_net_count_family=float((fam_max >= net_obs[j]).mean())))
        say()
        say(f"separation, level {level}, adjusted for {adj}: eligible coins per feature {int(np.nanmin(n[n > 0]))}-{int(np.nanmax(n))}; B = {B} within-coin shuffles")
if REUSE:
    pc = pd.read_csv(f"{OUT}/separation-per-coin.csv")
    ft = pd.read_csv(f"{OUT}/separation-by-feature.csv")
    say("(the separation tables are re-read from the stored csv, not recomputed)")
else:
    pc = pd.DataFrame(rows_pc)
    ft = pd.DataFrame(rows_ft)
    pc.to_csv(f"{OUT}/separation-per-coin.csv", index=False, float_format="%.4f")
    ft.to_csv(f"{OUT}/separation-by-feature.csv", index=False, float_format="%.4f")
for level in ("episode", "fill"):
    for adj in ("none", "depth", "depth+share"):
        t = ft[(ft.level == level) & (ft.adjusted == adj)].copy()
        t["net"] = t.same_dir - t.opposite
        say()
        say(f"### {level} level{'' if adj == 'none' else f', rank residual on {adj} removed'}{' (fills of one episode are not independent: the shuffle null is too narrow here)' if level == 'fill' else ''}: the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)")
        say("| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |")
        say("|---|---|---|---|---|---|---|---|---|---|")
        for _, r in t.sort_values(["net", "p_net_count"], ascending=[False, True]).head(10).iterrows():
            say(f"| {r.feature} | {r.family} | {r.coins_eligible} | {r.mean_auc:.3f} | {r.coins_up} | {r.coins_down} | {r.chance_each_dir:.1f} | {r.p_pooled_auc:.3f} | {r.p_net_count:.3f} | {r.p_net_count_family:.3f} |")

# ------------------------------------------------------------------ 3. entry filters on one capital per coin
base_usd = b.net_usd
cap = b.capital
usd_total = base_usd.sum()
usd_exU = base_usd.drop("UAIUSDT").sum()
ex6 = [c for c in EX6 if c in b.index]
fs = f.sort_values(["coin", "t_out"]).reset_index(drop=True)
g_idx = {c: np.flatnonzero((fs.coin == c).to_numpy()) for c in b.index}
usd_a = fs.usd.to_numpy()
long_a = fs.long.to_numpy()
coin_a = fs.coin.to_numpy()
exu = ~(b.index == "UAIUSDT")
ex6m = ~b.index.isin(ex6)
LONG_USD, REST_USD = usd_a[long_a].sum(), usd_a[~long_a].sum()
_t = pd.to_datetime(fs.t_in, unit="ms")
stack_a = ((fs.coin == "UAIUSDT") & (_t >= "2026-11-08 01:15") & (_t <= "2026-11-08 01:40")).to_numpy()   # the UAI 08.11 stack of the critic's record (10 fills that left at one instant)
say(f"the UAI 08.11 01:15-01:40 UTC stack: {int(stack_a.sum())} fills, {usd_a[stack_a].sum():.0f} $, their hold seconds median {fs.hold_s[stack_a].median():.0f}, long-held {int(long_a[stack_a].sum())}")


def cell_row(name, keep):
    """One row of the filter table on the base capital of every coin; keep = bool array over `fs`."""
    kept_usd = pd.Series(np.where(keep, usd_a, 0.0)).groupby(coin_a).sum().reindex(b.index).fillna(0.0)
    d = 100.0 * (kept_usd - base_usd) / cap
    dd = np.zeros(len(b))
    for i, c in enumerate(b.index):
        ix = g_idx[c]
        x = np.where(keep[ix], usd_a[ix], 0.0)
        cum = np.cumsum(x)
        dd[i] = (np.maximum.accumulate(np.maximum(cum, 0.0)) - cum).max() if len(x) else 0.0
    ddp = 100.0 * dd / cap.to_numpy()
    above, below = (d > nb).to_numpy(), (d < -nb).to_numpy()
    bg = big.to_numpy()
    r = dict(cell=name, kept=int(keep.sum()), refused=int((~keep).sum()), refused_long=int((~keep & long_a).sum()), refused_rest=int((~keep & ~long_a).sum()),
             refused_usd_long=float(usd_a[~keep & long_a].sum()), refused_usd_rest=float(usd_a[~keep & ~long_a].sum()),
             cut_share_of_long_loss_pct=float(100 * usd_a[~keep & long_a].sum() / LONG_USD),
             cut_share_ex_stack_pct=float(100 * usd_a[~keep & long_a & ~stack_a].sum() / (LONG_USD - usd_a[stack_a].sum())), given_up_share_of_rest_profit_pct=float(100 * usd_a[~keep & ~long_a].sum() / REST_USD),
             kept_usd=float(kept_usd.sum()), kept_share_exUAI_pct=100 * kept_usd.drop("UAIUSDT").sum() / usd_exU, kept_share_ex6_pct=100 * kept_usd.drop(ex6).sum() / base_usd.drop(ex6).sum(),
             coins_pos=int((kept_usd > 0.5).sum()), coins_neg=int((kept_usd < -0.5).sum()), above=int(above.sum()), below=int(below.sum()), above30=int((above & bg).sum()), below30=int((below & bg).sum()),
             maxdd_pct=float(ddp.max()), maxdd_exUAI_pct=float(ddp[exu].max()), worst_coin_pct=float((100 * kept_usd / cap).min()),
             UAI_pct=float(100 * kept_usd["UAIUSDT"] / cap["UAIUSDT"]), AGT_pct=float(100 * kept_usd["AGTUSDT"] / cap["AGTUSDT"]))
    r["uai_stack_refused"] = int((~keep & stack_a).sum())
    r["diff30"] = r["above30"] - r["below30"]
    r["diff30_exUAI"] = int((above & bg & exu).sum() - (below & bg & exu).sum())
    r["diff30_ex6"] = int((above & bg & ex6m).sum() - (below & bg & ex6m).sum())
    return r


def refuse_mask(v, side, thr):
    return ~np.isnan(v) & ((v >= thr) if side == "hi" else (v <= thr))


base_row = cell_row("base", np.ones(len(fs), bool))
base_rate = long_a.mean()
rows = [dict(base_row, feature="base", side="", q=0.0, threshold=np.nan, family="", on="none", precision_long_pct=np.nan, lift=np.nan, n_nan=0)]
# controls: the gates the spec already carries (the critic's record 1.3 gives their values: approach >= 0.33 keeps 1 363 fills, dd 13.7 %, ex-UAI 95 %; depth <= 10 V 1 794, 20.7 %, 95 %)
ctl = {"control approach share >= 0.2": fs.share_10_60.to_numpy(float) >= 0.2, "control approach share >= 0.33": fs.share_10_60.to_numpy(float) >= 0.33,
       "control depth <= 10 V": fs.depth_V.to_numpy(float) <= 10, "control depth <= 15 V": fs.depth_V.to_numpy(float) <= 15, "control wick age <= 6 h": fs.age_h.to_numpy(float) <= 6}
for nm, k in ctl.items():
    rows.append(dict(cell_row(nm, k), feature="control", side="", q=0.0, threshold=np.nan, family="control", on="none", precision_long_pct=100 * long_a[~k].mean(), lift=long_a[~k].mean() / base_rate, n_nan=0))
gate10 = fs.depth_V.to_numpy(float) <= 10
for on in ("none", "depth10"):
    pool = gate10 if on == "depth10" else np.ones(len(fs), bool)
    pool_rate = long_a[pool].mean()
    for x in SCALEFREE:
        if on == "depth10" and FAMILY[x] == "leg":
            continue
        v = fs[x].to_numpy(float)
        okv = ~np.isnan(v) & pool
        for side in ("hi", "lo"):
            for q in (0.1, 0.2, 0.3):
                thr = np.quantile(v[okv], 1 - q) if side == "hi" else np.quantile(v[okv], q)
                refuse = refuse_mask(v, side, thr) & pool
                if refuse.sum() == 0:
                    continue
                r = cell_row(f"{x} {side} {int(q * 100)}%" + (" | on depth<=10V" if on == "depth10" else ""), ~refuse & pool)
                prec = long_a[refuse].mean()
                rows.append(dict(r, feature=x, side=side, q=q, threshold=thr, family=FAMILY[x], on=on, precision_long_pct=100 * prec, lift=prec / pool_rate, n_nan=int((np.isnan(v) & pool).sum())))
cells = pd.DataFrame(rows)
# the money null: the same sizes refused at random (all fills): the largest drawdown, the ex-UAI money and the UAI % of a random refusal
NR = 300
nullm = {}
for q in (0.1, 0.2, 0.3):
    nref = int(round(q * len(fs)))
    res = []
    for _ in range(NR):
        k = np.ones(len(fs), bool)
        k[RNG.permutation(len(fs))[:nref]] = False
        r = cell_row("rand", k)
        res.append((r["maxdd_pct"], r["maxdd_exUAI_pct"], r["kept_share_exUAI_pct"], long_a[~k].mean() / base_rate))
    nullm[q] = np.array(res)
cells["dd_beats_random_pct"] = np.nan
cells["lift_p95_random"] = np.nan
for i, r in cells.iterrows():
    if r.q in nullm and r.on == "none":
        cells.loc[i, "dd_beats_random_pct"] = 100 * (nullm[r.q][:, 0] >= r.maxdd_pct).mean()
        cells.loc[i, "lift_p95_random"] = np.percentile(nullm[r.q][:, 3], 95)
cells["exUAI_ok"] = cells.kept_share_exUAI_pct >= 90
cells["different"] = (cells.diff30 >= 3) & (cells.diff30_exUAI > 0) & (cells.diff30_ex6 > 0)
cells.to_csv(f"{OUT}/filter-cells.csv", index=False, float_format="%.4f")
nc = cells[~cells.feature.isin(["base", "control"])]
say()
say(f"### filter cells: {int((nc.on == 'none').sum())} on the base ({len(SCALEFREE)} scale-free features x hi / lo x q 10 / 20 / 30 %) + {int((nc.on == 'depth10').sum())} on top of the depth <= 10 V gate; "
    f"base: {base_row['kept']} fills, largest dd {base_row['maxdd_pct']:.1f} % (ex-UAI coins {base_row['maxdd_exUAI_pct']:.1f} %), long-held share {100 * base_rate:.1f} %, net {usd_total:.0f} $, ex-UAI {usd_exU:.0f} $")
say("controls (the gates the spec carries; my machinery against the critic's record 1.3):")
for _, r in cells[cells.feature == "control"].iterrows():
    say(f"- {r.cell}: kept {r.kept}, largest dd {r.maxdd_pct:.1f} % (ex-UAI coins {r.maxdd_exUAI_pct:.1f} %), ex-UAI money {r.kept_share_exUAI_pct:.0f} %, UAI {r.UAI_pct:.1f} %, refused long {r.refused_long} (lift {r.lift:.2f}), cut {r.cut_share_of_long_loss_pct:.0f} % of the long-held loss, gave up {r.given_up_share_of_rest_profit_pct:.0f} % of the rest's profit")
for on in ("none", "depth10"):
    t = nc[nc.on == on]
    ok = t[t.exUAI_ok].sort_values("maxdd_pct")
    say()
    say(f"cells {'on the base' if on == 'none' else 'on top of depth <= 10 V (the reference: dd 20.7 %, ex-UAI 95 %)'}: {len(t)}; keep >= 90 % of the ex-UAI money: {len(ok)}; 'different' by the pre-written rule (among all): {int(t.different.sum())}")
    say("| cell | refused | refused long (of 564) | lift (random p95) | cut % of the long loss (without the UAI stack) | gave up % of the rest profit | ex-UAI money % | largest dd % (ex-UAI coins) | UAI % (stack fills refused of 10) | above30 / below30 | diff30 exUAI / ex6 | dd beats random % |")
    say("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for _, r in ok.head(12).iterrows():
        say(f"| {r.cell} | {r.refused} | {r.refused_long} | {r.lift:.2f} ({r.lift_p95_random:.2f}) | {r.cut_share_of_long_loss_pct:.0f} ({r.cut_share_ex_stack_pct:.0f}) | {r.given_up_share_of_rest_profit_pct:.0f} | {r.kept_share_exUAI_pct:.0f} | {r.maxdd_pct:.1f} ({r.maxdd_exUAI_pct:.1f}) | {r.UAI_pct:.1f} ({r.uai_stack_refused}) | {r.above30} / {r.below30} | {r.diff30_exUAI} / {r.diff30_ex6} | {r.dd_beats_random_pct:.0f} |")
say()
say("### the best cell of each family on the base by the same rule (>= 90 % ex-UAI money, then the lowest largest drawdown)")
for fam in ("speed", "fade", "repeat", "flow", "approach", "leg", "old"):
    t = nc[(nc.family == fam) & (nc.on == "none") & nc.exUAI_ok].sort_values("maxdd_pct")
    if len(t):
        r = t.iloc[0]
        say(f"- {fam}: {r.cell}: refused {r.refused} (long {r.refused_long}, lift {r.lift:.2f}), cut {r.cut_share_of_long_loss_pct:.0f} % of the long loss, gave up {r.given_up_share_of_rest_profit_pct:.0f} % of the rest profit, ex-UAI money {r.kept_share_exUAI_pct:.0f} %, largest dd {r.maxdd_pct:.1f} % ({r.maxdd_exUAI_pct:.1f} without UAI; base {base_row['maxdd_pct']:.1f} / {base_row['maxdd_exUAI_pct']:.1f}), above30 / below30 {r.above30} / {r.below30}, different: {'yes' if r.different else 'no'}")
    else:
        say(f"- {fam}: no cell keeps >= 90 % of the ex-UAI money")
say()
say("### the owner's three reactions and the leg, each feature on its own: the separation (fill and episode level, raw) and the filter cell on the side where the long-held fills concentrate (q 10 / 20 / 30 %; money against the base; the base cut / given-up shares are of -7 934 $ and +8 210 $)")
say("| feature | family | episode: AUC / up / down of 12 | fill: AUC / up / down of 19 | side | q | refused (long) | lift | cut % of the long loss (without the UAI stack) | gave up % of the rest profit | ex-UAI money % | largest dd % | UAI % (stack refused) |")
say("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
NAMED = ["reln_30", "reln_5", "rel_30", "rel_1", "fade_n_5_30", "fade_u_5_30", "fade_n_1_5", "fade_u_1_5", "fade_peak", "peak_age", "rep_5", "rep_30", "top_30", "repu_30", "dir_30", "dir_5", "ap_1", "ap_5", "ap_30", "gap_pct", "rng30", "share_10_60", "depth_pct", "depth_V", "v_pct"]
for x in NAMED:
    e = ft[(ft.level == "episode") & (ft.adjusted == "none") & (ft.feature == x)]
    fl_ = ft[(ft.level == "fill") & (ft.adjusted == "none") & (ft.feature == x)]
    if not len(fl_):
        continue
    side = "hi" if fl_.iloc[0].mean_auc >= 0.5 else "lo"
    es = f"{e.iloc[0].mean_auc:.2f} / {e.iloc[0].coins_up} / {e.iloc[0].coins_down}" if len(e) else "n/a"
    fs_ = f"{fl_.iloc[0].mean_auc:.2f} / {fl_.iloc[0].coins_up} / {fl_.iloc[0].coins_down}"
    for q in (0.1, 0.2, 0.3):
        c_ = nc[(nc.feature == x) & (nc.on == "none") & (nc.side == side) & (np.isclose(nc.q, q))]
        if len(c_):
            r = c_.iloc[0]
            say(f"| {x} | {FAMILY[x]} | {es} | {fs_} | {side} | {int(q * 100)} | {r.refused} ({r.refused_long}) | {r.lift:.2f} | {r.cut_share_of_long_loss_pct:.0f} ({r.cut_share_ex_stack_pct:.0f}) | {r.given_up_share_of_rest_profit_pct:.0f} | {r.kept_share_exUAI_pct:.0f} | {r.maxdd_pct:.1f} | {r.UAI_pct:.1f} ({r.uai_stack_refused}) |")
say()
say("### how much does a random refusal of the same size do? (300 random refusals per size, all fills)")
for q in (0.1, 0.2, 0.3):
    m = nullm[q]
    say(f"- refuse {int(q * 100)} % at random: lift p5 / p50 / p95 = {np.percentile(m[:, 3], 5):.2f} / {np.percentile(m[:, 3], 50):.2f} / {np.percentile(m[:, 3], 95):.2f}; largest dd p5 / p50 / p95 = {np.percentile(m[:, 0], 5):.1f} / {np.percentile(m[:, 0], 50):.1f} / {np.percentile(m[:, 0], 95):.1f} %; ex-UAI money p5 / p50 / p95 = {np.percentile(m[:, 2], 5):.0f} / {np.percentile(m[:, 2], 50):.0f} / {np.percentile(m[:, 2], 95):.0f} %; largest dd of the coins without UAI p5 / p50 / p95 = {np.percentile(m[:, 1], 5):.1f} / {np.percentile(m[:, 1], 50):.1f} / {np.percentile(m[:, 1], 95):.1f} %")
for q in (0.1, 0.2, 0.3):
    t = nc[(nc.q == q) & (nc.on == "none")]
    say(f"- cells of q {int(q * 100)} % with lift above the random p95: {int((t.lift > t.lift_p95_random).sum())} of {len(t)} (chance about {0.05 * len(t):.0f}); with a lower largest dd than 95 % of the random refusals: {int((t.dd_beats_random_pct >= 95).sum())}")

# ------------------------------------------------------------------ 4. per-coin tables in % (long-held against the rest; the base against the best cells) -> tables.md
COLS = list(mt.COLS)
out_tab = []


def tab(s=""):
    out_tab.append(s)


def fixed_cap_metrics(sub, capital):
    if len(sub) == 0:
        return dict(zip(COLS, [0] + [np.nan] * (len(COLS) - 1)))
    r = mt.coin_metrics(sub.t_in.to_numpy(float), sub.t_out.to_numpy(float), sub.net_bps.to_numpy(float), sub.mfe_bps.to_numpy(float), sub.mae_bps.to_numpy(float))
    k = r["capital"] / capital
    for c in ("net_pct", "gross_profit_pct", "gross_loss_pct", "max_dd_pct"):
        r[c] *= k
    r["capital"] = capital
    return r


HEAD = ("| coin | group | trades | net % | gross profit % | gross loss % | max dd % | Sharpe | best % | worst % | max losses in a row | win % | MFE med / min % | MAE med / worst % | capital $ | $ |\n"
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")


def mrow(c, name, r):
    return (f"| {c} | {name} | {int(r.trades)} | {r.net_pct:.1f} | {r.gross_profit_pct:.1f} | {r.gross_loss_pct:.1f} | {r.max_dd_pct:.1f} | {r.sharpe:.2f} | {r.best_pct:.1f} | {r.worst_pct:.1f} | "
            f"{int(r.max_losses_row)} | {r.win_pct:.0f} | {r.mfe_med_pct:.2f} / {r.mfe_min_pct:.2f} | {r.mae_med_pct:.2f} / {r.mae_worst_pct:.2f} | {int(r.capital)} | {r.net_usd:.0f} |")


rows = []
for c in b.index:
    g = f[f.coin == c]
    for name, sub in (("all", g), ("long", g[g.long]), ("rest", g[~g.long])):
        rows.append(dict(coin=c, group=name, **fixed_cap_metrics(sub, b.capital[c])))
pl = pd.DataFrame(rows)
pl.to_csv(f"{OUT}/per-coin-long-vs-rest.csv", index=False, float_format="%.3f")
tab("# R4 per-coin tables (all in % of the coin's base capital, one capital per coin; $ last; written by wick_r4_analyse.py)")
tab()
tab(f"## 1. Fills held over {HOLD:.0f} s against the rest, per coin (the 17 coins with >= 30 trades; all 56 in `per-coin-long-vs-rest.csv`)")
tab()
tab(HEAD)
for c in b.index[big.to_numpy()]:
    for name in ("all", "long", "rest"):
        r = pl[(pl.coin == c) & (pl.group == name)].iloc[0]
        if r.trades > 0:
            tab(mrow(c, name, r))
top = nc[(nc.on == "none") & nc.exUAI_ok].sort_values("maxdd_pct").head(3)
for _, cr in top.iterrows():
    v = f[cr.feature].to_numpy(float)
    refuse = refuse_mask(v, cr.side, cr.threshold)
    rows = []
    for c in b.index:
        g = f[(f.coin == c).to_numpy() & ~refuse]
        rows.append(dict(coin=c, **fixed_cap_metrics(g, b.capital[c])))
    pcf = pd.DataFrame(rows)
    nm = cr.cell.replace(" ", "_").replace("%", "pct")
    pcf.to_csv(f"{OUT}/per-coin-filter-{nm}.csv", index=False, float_format="%.3f")
    tab()
    tab(f"## 2. Entry filter `{cr.cell}` (threshold {cr.threshold:.4g}): the base against the filtered fills, per coin (17 coins with >= 30 trades)")
    tab()
    tab(HEAD)
    for c in b.index[big.to_numpy()]:
        r0 = pl[(pl.coin == c) & (pl.group == "all")].iloc[0]
        r1 = pcf[pcf.coin == c].iloc[0]
        tab(mrow(c, "base", r0))
        tab(mrow(c, "filtered", r1))
with open(f"{OUT}/tables.md", "w", encoding="utf-8") as fh:
    fh.write("\n".join(out_tab) + "\n")

# ------------------------------------------------------------------ 5. attacks: halves, label threshold, the stack
say()
say("### attack 1: the two halves of the month (14.10 - 29.10 / 30.10 - 13.11 UTC): the lift of the best cells in each half")
mid = 1_791_936_000_000 + 16 * 86_400_000
rows = []
for _, cr in nc[nc.on == "none"].iterrows():
    v = f[cr.feature].to_numpy(float)
    refuse = refuse_mask(v, cr.side, cr.threshold)
    h1 = (f.t_in < mid).to_numpy()
    r1 = f.long[refuse & h1].mean() / f.long[h1].mean() if (refuse & h1).sum() else np.nan
    r2 = f.long[refuse & ~h1].mean() / f.long[~h1].mean() if (refuse & ~h1).sum() else np.nan
    rows.append(dict(cell=cr.cell, lift_h1=r1, lift_h2=r2, lift_all=cr.lift, n_h1=int((refuse & h1).sum()), n_h2=int((refuse & ~h1).sum())))
hv = pd.DataFrame(rows)
hv.to_csv(f"{OUT}/halves.csv", index=False, float_format="%.3f")
both = hv[(hv.lift_h1 > 1.2) & (hv.lift_h2 > 1.2)]
say(f"cells with lift > 1.2 in BOTH halves: {len(both)} of {len(hv)}; with lift > 1.2 in all fills: {int((hv.lift_all > 1.2).sum())}; the same count of cells whose lift is < 0.83 (the opposite way) in both halves: {int(((hv.lift_h1 < 0.83) & (hv.lift_h2 < 0.83)).sum())}")
say("top by the smaller of the two halves: " + "; ".join(f"{r.cell} {r.lift_h1:.2f}/{r.lift_h2:.2f}" for _, r in hv.assign(m=hv[["lift_h1", "lift_h2"]].min(axis=1)).sort_values("m", ascending=False).head(6).iterrows()))
say()
say("### attack 2: the label threshold (episode level, pooled mean AUC of the top features, eligible coins as in the base label)")
rows = []
top_f = ft[(ft.level == "episode") & (ft.adjusted == "none")].assign(net=lambda d: d.same_dir - d.opposite).sort_values(["net", "p_net_count"], ascending=[False, True]).head(6).feature.tolist()
fe_ = f[f["first"]]
un = units("episode")
for th in (60.0, 120.0, 300.0):
    yo = {c: (fe_[fe_.coin == c].hold_s > th).to_numpy() for c in un}
    coins, A, P = sep_matrix(un, yo)
    n, mean, up, dn, pos, same, opp = summarise(A, P)
    for x in top_f:
        j = FEATS.index(x)
        rows.append(dict(threshold_s=th, feature=x, eligible=int(n[j]), mean_auc=mean[j], up=int(up[j]), down=int(dn[j])))
lt = pd.DataFrame(rows)
lt.to_csv(f"{OUT}/label-threshold.csv", index=False, float_format="%.4f")
for th in (60.0, 120.0, 300.0):
    t = lt[lt.threshold_s == th]
    say(f"- hold > {th:.0f} s: " + "; ".join(f"{r.feature} AUC {r.mean_auc:.3f} up {r.up} down {r.down} of {r.eligible}" for _, r in t.iterrows()))
say()
say("### attack 3: the stack. rung 0 of the first fill, share of long fills by the fill's place in its episode")
f["pos_in_ep"] = f.groupby(["coin", "ep"]).cumcount()
tp = f.groupby(f.pos_in_ep.clip(upper=4)).agg(fills=("long", "size"), long_share=("long", "mean"), usd=("usd", "sum"))
say(tp.round(3).to_string())
say()
say("### attack 4: the clock. The label 'held over 120 s' is a TIME: a slow tape stretches every hold. The same separation with the label 'the fill ends at a loss' (net < 0; first fill of the episode / every fill), raw features, B = 150")
rows = []
for level in ("episode", "fill"):
    d_ = f[f["first"]] if level == "episode" else f
    un = {c: (g[FEATS].to_numpy(float), (g.net_bps < 0).to_numpy(bool)) for c, g in d_.groupby("coin")}
    coins, A, P = sep_matrix(un)
    n, mean, up, dn, pos, same, opp = summarise(A, P)
    BL = 150
    net_null = np.zeros((BL, len(FEATS)))
    for k in range(BL):
        yo = {c: RNG.permutation(un[c][1]) for c in un}
        _, Ab, Pb = sep_matrix(un, yo)
        _, _, _, _, _, sameb, oppb = summarise(Ab, Pb)
        net_null[k] = sameb - oppb
    fam = net_null[:, n > 0].max(1)
    t = pd.DataFrame(dict(level=level, feature=FEATS, eligible=n, mean_auc=mean, up=up, down=dn, net=same - opp, p_net=[(net_null[:, j] >= (same - opp)[j]).mean() for j in range(len(FEATS))],
                          p_family=[(fam >= (same - opp)[j]).mean() for j in range(len(FEATS))]))
    rows.append(t)
    t = t[t.eligible > 0].sort_values(["net", "p_net"], ascending=[False, True]).head(8)
    say(f"- {level} level, label net < 0, eligible coins {int(np.nanmax(n))}: " + "; ".join(f"{r.feature} AUC {r.mean_auc:.2f} up {r.up} down {r.down} p_family {r.p_family:.2f}" for _, r in t.iterrows()))
pd.concat(rows).to_csv(f"{OUT}/separation-loss-label.csv", index=False, float_format="%.4f")
say()
say("### overlap with the gates the spec already carries: the median over coins (>= 20 fills) of the within-coin rank correlation of each feature with the approach share (share_10_60) and with depth (%)")
rows = []
for x in NAMED:
    cs, cd = [], []
    for c, g in f.groupby("coin"):
        if len(g) < 20:
            continue
        cs.append(g[[x, "share_10_60"]].corr(method="spearman").iloc[0, 1])
        cd.append(g[[x, "depth_pct"]].corr(method="spearman").iloc[0, 1])
    rows.append((x, np.nanmedian(cs), np.nanmedian(cd), len(cs)))
say("| feature | median rank corr with approach share | with depth % | coins |")
say("|---|---|---|---|")
for x, a_, b2, n_ in rows:
    say(f"| {x} | {a_:.2f} | {b2:.2f} | {n_} |")
with open(f"{OUT}/facts.md", "w", encoding="utf-8") as fh:
    fh.write("\n".join(out_md) + "\n")
print("done")
