"""TK-1124: reconcile the 639 trades, fit the three-vessel month model, calibrate it against the 17 measured months.

python tools/p42/tk1124/fit_model.py [H]      (default H = 20000 histories, seed 1124)
Writes kb/task/TK-1124/report.txt and kb/task/TK-1124/params.json (the page builder reads params.json).
"""
import json
import os
import sys

import numpy as np
from scipy.stats import binom

sys.path.insert(0, os.path.dirname(__file__))
from vmodel import (FIT_KEYS, KEYS, LENS, ROW_NAMES, ROOT, Params, band, calibrate, calibrate_figures, gen_figures, measured_figures, gen_day_blocks, gen_fixed, gen_trade_bootstrap,
                    gen_vessels, load, measured_rows, rows_of)

H = int(sys.argv[1]) if len(sys.argv) > 1 else 20000
SEED = 1124
OUT = os.path.join(ROOT, "kb", "task", "TK-1124")
os.makedirs(OUT, exist_ok=True)
lines = []


def say(s=""):
    print(s)
    lines.append(s)


d = load()
tm, tc, tx = d["t_m"], d["t_c"], d["t_x"]
R17 = np.bincount(tm, weights=tx, minlength=17)
N17 = np.bincount(tm, minlength=17)
S17 = np.bincount(tm[tc == 2], minlength=17)

# ------------------------------------------------------------------ 1. reconcile
say("== 1. Reconcile: trades -> months -> total")
say(f"trades: {len(tx)} (expected 639) | classes win/small/stop: {[(int((tc == k).sum())) for k in range(3)]} (342/251/46)")
diff = np.abs(R17 - d["month_csv"])
say(f"sum per month vs month.csv: 17 months, max |diff| = {diff.max():.5f} pp (the csv is rounded to 4 decimals)")
say(f"total: trades {tx.sum():.4f} | month.csv {d['month_csv'].sum():.4f} | card +45.11")
assert len(tx) == 639 and diff.max() < 1e-3 and abs(tx.sum() - 45.11) < 0.01
obs = measured_rows(R17, S17)

# ------------------------------------------------------------------ 2. fitted values and their sources
say("\n== 2. Fitted values (every one counted on the 639 trades / 17 months)")
full = slice(0, 16)
fit = {
    "n0": (len(tx) / LENS.sum(), "639 trades / 16.32 months (16 full + 10 days of 2026-12)"),
    "sd_n": (float(N17[full].std(ddof=1)), "sd of the number of trades over the 16 full months (21 ... 76)"),
    "stop": (float((tc == 2).mean()), "46 stops / 639 trades"),
    "small": (float((tc == 1).mean()), "251 small minuses / 639 trades"),
    "W": (float(tx[tc == 0].mean()), "mean of the 342 wins, % of deposit"),
    "S": (float(-tx[tc == 1].mean()), "mean of the 251 small minuses"),
    "L": (float(-tx[tc == 2].mean()), "mean of the 46 stops"),
    "cvW": (float(tx[tc == 0].std(ddof=1) / tx[tc == 0].mean()), "sd / mean inside the wins"),
    "cvS": (float(tx[tc == 1].std(ddof=1) / -tx[tc == 1].mean()), "sd / mean inside the small minuses"),
    "cvL": (float(tx[tc == 2].std(ddof=1) / -tx[tc == 2].mean()), "sd / mean inside the stops"),
}
for k, (v, src) in fit.items():
    say(f"  {k:5s} = {v:9.4f}   {src}")
P = Params(**{k: round(v[0], 4) for k, v in fit.items()})
edge = tx.mean()
se = tx.std(ddof=1) / np.sqrt(len(tx))
say(f"  edge a trade = {edge:.4f} % (se {se:.4f}); a full month at n0 = {edge * P.n0:.2f} %; sd of one trade = {tx.std(ddof=1):.4f}")

# ------------------------------------------------------------------ 3. regime: can the data tell it?
say("\n== 3. Regime of bad months (higher stop share): is it in the data?")
pbar = S17.sum() / N17.sum()
ll0 = binom.logpmf(S17, N17, pbar).sum()


def mix_ll(S, N, q, sb, pb):
    g = (pb - q * sb) / (1 - q)
    if g < 0 or g >= sb:
        return -np.inf
    return np.log(q * binom.pmf(S, N, sb) + (1 - q) * binom.pmf(S, N, g)).sum()


def mle(S, N, qs, sbs):
    pb = S.sum() / N.sum()
    best = (binom.logpmf(S, N, pb).sum(), 0.0, pb)
    for q in qs:
        for sb in sbs:
            l = mix_ll(S, N, q, sb, pb)
            if l > best[0]:
                best = (l, q, sb)
    return best


Q_GRID = np.linspace(0.05, 0.95, 19)
SB_GRID = np.linspace(0.05, 0.40, 71)
b = mle(S17, N17, Q_GRID, SB_GRID)
lr = 2 * (b[0] - ll0)
rng = np.random.default_rng(SEED)
lrs = []
for _ in range(1500):
    Sb = rng.binomial(N17, pbar)
    bb = mle(Sb, N17, Q_GRID[::2], SB_GRID[::2])
    lrs.append(2 * (bb[0] - binom.logpmf(Sb, N17, Sb.sum() / N17.sum()).sum()))
p_lr = float(np.mean(np.array(lrs) >= lr))
chi2_16 = float((((S17[:16] - N17[:16] * pbar) ** 2) / (N17[:16] * pbar * (1 - pbar))).sum())
say(f"  one stop share {pbar:.4f}: log-lik {ll0:.3f}; best two-state fit q={b[1]:.2f}, bad share {b[2]:.3f}: log-lik {b[0]:.3f}")
say(f"  likelihood-ratio {lr:.2f}, parametric bootstrap p = {p_lr:.2f} (1500 draws): the stop counts of the 17 months do not need a bad-month state")
say(f"  16 full months: chi-square of stop counts around one share = {chi2_16:.1f} on 15 df (expected 15): no extra spread; the single odd month is 2026-12 (4 stops in 13 trades)")
edge_q = 0.30
sb_edge = max(s for s in np.linspace(pbar, 0.45, 400)
              if mix_ll(S17, N17, edge_q, s, pbar) >= ll0 - 1.92)
sg_edge = (pbar - edge_q * sb_edge) / (1 - edge_q)
say(f"  strongest regime the data still allow (log-lik within 1.92 of the single share), with {edge_q:.0%} bad months: bad-month stop share {sb_edge:.3f}, good-month {sg_edge:.3f}")
say(f"  window 2025-08 ... 10: 16 stops in 147 trades, 10.6 expected: chance of >= 16 for that one window named after looking = {1 - binom.cdf(15, 147, pbar):.3f}")
regime_edge = Params(**{**P.__dict__, "q": edge_q, "s_bad": round(float(sb_edge), 4)})

# ------------------------------------------------------------------ 4. calibration
say(f"\n== 4. Calibration: 17-period histories, {H} per generator, seed {SEED}")
say("measured: " + ", ".join(f"{k} {obs[k]:.3f}" for k in ROW_NAMES))
say("band 5-95 % = values with both tails >= 5 %; 'match' = measured inside the band; tails = share of model histories <= / >= measured")
LAB = {"neg": "negative months (of 17)", "ge3": "months >= 3 % (of 17)", "worst_month": "worst month, %",
       "worst_quarter": "worst quarter (5 full), %", "sd": "spread of months (sd), pp",
       "run": "longest run of negative months", "total": "total, % (fitted)", "stops_q": "most stops in a quarter"}


def table(name, R, S=None, o=obs):
    c = calibrate(R, o, S)
    nok = sum(c[k]["ok"] for k in c)
    say(f"\n[{name}]  rows matching: {nok} of {len(c)}")
    say("  row                                measured   model band         model mean   tails (<= / >=)   verdict")
    for k in c:
        r = c[k]
        say(f"  {LAB[k]:34s} {r['obs']:8.2f}   {r['lo']:7.2f} .. {r['hi']:6.2f}   {r['mean']:9.2f}   {r['p_le']:.3f} / {r['p_ge']:.3f}   {'matches' if r['ok'] else 'FAILS'}")
    return c


rng = np.random.default_rng(SEED)
own = Params(n0=32, sd_n=0, stop=0.053, small=0.38, W=0.42, S=0.12, L=1.6)
res = {}
R, S = gen_vessels(rng, Params(**{**own.__dict__, "cvW": 0, "cvS": 0, "cvL": 0}), H, True)
res["owner page (his defaults, fixed sizes, Poisson trades)"] = table("A. owner page: his defaults, fixed sizes", R, S)
R, S = gen_vessels(rng, Params(**{**P.__dict__, "cvW": 0, "cvS": 0, "cvL": 0, "sd_n": 0}), H, True)
res["fitted shares, fixed sizes"] = table("B. fitted shares and sizes, one fixed size per vessel, Poisson trades", R, S)
R, S = gen_vessels(rng, P, H, True)
res["DEFAULT: fitted three vessels + spread of sizes + spread of flow"] = table("C. DEFAULT: fitted three vessels, spread of sizes, spread of the flow, no regime", R, S)
default_cal = res["DEFAULT: fitted three vessels + spread of sizes + spread of flow"]
R, S = gen_vessels(rng, regime_edge, H, True)
res["+ regime at the edge of the data"] = table(f"D. C + regime at the edge the data allow (q {edge_q:.0%}, bad stop share {sb_edge:.3f})", R, S)
Rb = gen_trade_bootstrap(rng, d, H, P)
res["real trades drawn one by one"] = table("E. real trades drawn independently (flow as in C)", Rb, None, {k: v for k, v in obs.items() if k != "stops_q"})
Rd = gen_day_blocks(rng, d, H, 7)
res["real days in blocks of 7"] = table("F. real calendar in blocks of 7 days", Rd, None, {k: v for k, v in obs.items() if k != "stops_q"})

# robustness: the 16 full months only (drop the 10-day month)
say("\n[G. DEFAULT generator against the 16 full months only (the 10-day month removed)]")
o16 = measured_rows(R17[:16])
R, S = gen_vessels(rng, P, H, True)
c16 = calibrate(R[:, :16], o16, None)
for k, r in c16.items():
    say(f"  {LAB[k].replace('of 17', 'of 16'):34s} {r['obs']:8.2f}   {r['lo']:7.2f} .. {r['hi']:6.2f}   {r['mean']:9.2f}   {r['p_le']:.3f} / {r['p_ge']:.3f}   {'matches' if r['ok'] else 'FAILS'}")

# parameter uncertainty: the edge is known to +-se * sqrt(n); shift the win mean by +-1 se of the per-trade mean
say("\n[H. DEFAULT with the edge moved by +-1 standard error of the mean trade (0.0267 %): rows matching]")
for sgn in (-1, +1):
    sh = sgn * se / (P.n0 and 1) / max(1 - P.stop - P.small, 1e-9)
    Pm = Params(**{**P.__dict__, "W": P.W + sh})
    R, S = gen_vessels(rng, Pm, H, True)
    c = calibrate(R, obs, S)
    say(f"  edge {sgn:+d} se (win mean {Pm.W:.3f}): matches {sum(v['ok'] for v in c.values())} of {len(c)}; failing: " +
        (", ".join(LAB[k] for k, v in c.items() if not v["ok"]) or "none"))

# ------------------------------------------------------------------ 5. normal or not
say("\n== 5. Normal or not (full months)")


def moments(x):
    z = (x - x.mean()) / x.std(ddof=0)
    return float((z ** 3).mean()), float((z ** 4).mean() - 3)


rng = np.random.default_rng(SEED + 1)
R, _ = gen_vessels(rng, P, H, True)
mm = R[:, :16].ravel()
sk, ku = moments(mm)
m_mu, m_sd = mm.mean(), mm.std()
q05, q01 = np.quantile(mm, 0.05), np.quantile(mm, 0.01)
n05, n01 = m_mu - 1.645 * m_sd, m_mu - 2.326 * m_sd
lo2 = float((mm <= m_mu - 2 * m_sd).mean()) / 0.02275
hi2 = float((mm >= m_mu + 2 * m_sd).mean()) / 0.02275
say(f"  model month: mean {m_mu:.2f}, sd {m_sd:.2f}, skew {sk:.2f}, excess kurtosis {ku:.2f}; 1-in-20 worst {q05:.2f} (normal curve {n05:.2f}); 1-in-100 worst {q01:.2f} (normal {n01:.2f})")
say(f"  tail beyond 2 sd, model / normal: left x{lo2:.2f}, right x{hi2:.2f}")
mr = R17[:16]
skm, kum = moments(mr)
say(f"  measured 16 full months: mean {mr.mean():.2f}, sd {mr.std(ddof=1):.2f}, skew {skm:.2f}, excess kurtosis {kum:.2f}; worst {mr.min():.2f}; (16 numbers: skew and kurtosis are loose, se of skew about 0.6)")
Rg = R
qs = np.stack([Rg[:, a:a + 3].sum(1) for a in (0, 3, 6, 9, 12)], 1).ravel()
sk3, ku3 = moments(qs)
say(f"  model quarter: mean {qs.mean():.2f}, sd {qs.std():.2f}, skew {sk3:.2f}, excess kurtosis {ku3:.2f}")
tt = Rg.sum(1)
sk17, ku17 = moments(tt)
say(f"  model total (17 periods): mean {tt.mean():.2f}, sd {tt.std():.2f}, skew {sk17:.2f}, excess kurtosis {ku17:.2f}")


# ------------------------------------------------------------------ 6. three vessels or four?
say("\n== 6. Three vessels or four? (owner: why three) The 4th vessel = big wins split from the wins")
from scipy.optimize import minimize
from scipy.stats import gamma as gam
w = np.sort(tx[tc == 0])[::-1]
cut = float(np.quantile(w, 0.9))
big = w[w >= cut]
ordw = w[w < cut]
say(f"  cut: a win >= {cut:.3f} % of the deposit (the 90th percentile of the 342 wins; about the size of one stop, median stop {-np.median(tx[tc == 2]):.3f}); "
    f"{len(big)} big wins = {big.sum():.2f} of {w.sum():.2f} win money ({big.sum() / w.sum():.1%}); the other {len(ordw)} wins: mean {ordw.mean():.4f}, cv {ordw.std(ddof=1) / ordw.mean():.3f}; big wins: mean {big.mean():.4f}, cv {big.std(ddof=1) / big.mean():.3f}")
P4 = Params(**{**P.__dict__, "big": round(len(big) / len(tx), 4), "B": round(float(big.mean()), 4), "cvB": round(float(big.std(ddof=1) / big.mean()), 4),
               "W": round(float(ordw.mean()), 4), "cvW": round(float(ordw.std(ddof=1) / ordw.mean()), 4)})
# does one gamma already carry the money of the top tenth? 342 wins from the 3-vessel win vessel, 20000 times
g3 = np.random.default_rng(SEED + 2).gamma(1 / P.cvW ** 2, P.W * P.cvW ** 2, (20000, len(w)))
g3.sort(1)
top_share = g3[:, -len(big):].sum(1) / g3.sum(1)
mx = g3[:, -1]
for nm, v, o in (("share of win money in the top tenth", top_share, big.sum() / w.sum()), ("largest win, %", mx, w[0])):
    bb = band(v, o)
    say(f"  3 vessels, one gamma for the wins: {nm}: measured {o:.3f}, model band {bb['lo']:.3f} .. {bb['hi']:.3f}, tails {bb['p_le']:.3f} / {bb['p_ge']:.3f} -> {'matches' if bb['ok'] else 'FAILS'}")
# the same for the maximum-likelihood gamma (shape fitted to the sizes, not to the mean and spread)
a_ml, _, sc_ml = gam.fit(w, floc=0)
g_ml = np.random.default_rng(SEED + 4).gamma(a_ml, sc_ml, (20000, len(w)))
g_ml.sort(1)
bb = band(g_ml[:, -len(big):].sum(1) / g_ml.sum(1), big.sum() / w.sum())
say(f"  3 vessels, maximum-likelihood gamma (shape {a_ml:.3f}, cv {1 / np.sqrt(a_ml):.2f}): share of win money in the top tenth: measured {big.sum() / w.sum():.3f}, model band {bb['lo']:.3f} .. {bb['hi']:.3f} -> {'matches' if bb['ok'] else 'FAILS'} (the model keeps the mean-and-spread gamma, cv {P.cvW:.2f})")
# log-likelihood of the 342 win sizes: gamma by mean and spread (the model), gamma by likelihood, lognormal, mixture of two gammas
from scipy.stats import lognorm
ll_mom = gam.logpdf(w, 1 / P.cvW ** 2, scale=P.W * P.cvW ** 2).sum()
ll_ml = gam.logpdf(w, a_ml, scale=sc_ml).sum()
sl_, _, scl = lognorm.fit(w, floc=0)
ll_ln = lognorm.logpdf(w, sl_, scale=scl).sum()


def nll2(th):
    pw = 1 / (1 + np.exp(-th[0]))
    k1, k2, s1, s2 = np.exp(th[1:5])
    return -np.log(pw * gam.pdf(w, k1, scale=s1) + (1 - pw) * gam.pdf(w, k2, scale=s2) + 1e-300).sum()


best = None
for st in ([2, np.log(0.8), np.log(8), np.log(0.4), np.log(0.1)], [-2, np.log(0.8), np.log(8), np.log(0.4), np.log(0.1)], [0, np.log(1), np.log(1), np.log(0.5), np.log(0.5)]):
    r = minimize(nll2, st, method="Nelder-Mead", options={"maxiter": 4000, "xatol": 1e-6, "fatol": 1e-9})
    if best is None or r.fun < best.fun:
        best = r
ll2 = -best.fun
n = len(w)
say("  win sizes, the 342 wins (log-lik / AIC / BIC):")
for nm, ll, k in (("one gamma by mean and spread (the model's)", ll_mom, 2), ("one gamma by likelihood", ll_ml, 2), ("one lognormal", ll_ln, 2), ("two gammas mixed (a 4th vessel, 5 parameters)", ll2, 5)):
    say(f"    {nm:48s} {ll:8.2f} / {2 * k - 2 * ll:6.1f} / {k * np.log(n) - 2 * ll:6.1f}")
# calibration: 3 vs 4 vessels on the 8 rows + the best month (the right tail the big wins would move)
obs_x = measured_rows(R17, S17, True)
rg = np.random.default_rng(SEED + 3)
R3, S3 = gen_vessels(rg, P, H, True)
R4, S4 = gen_vessels(rg, P4, H, True)
LAB["best_month"] = "best month, % (extra row)"
c3 = calibrate(R3, obs_x, S3, True)
c4 = calibrate(R4, obs_x, S4, True)
say(f"  rows matching: 3 vessels {sum(v['ok'] for v in c3.values())} of {len(c3)}, 4 vessels {sum(v['ok'] for v in c4.values())} of {len(c4)}   (the 9th row: best month)")
say("  row                                measured   3 vessels: band        tails            4 vessels: band        tails")
for k in c3:
    a, b4 = c3[k], c4[k]
    say(f"  {LAB[k]:34s} {a['obs']:8.2f}   {a['lo']:7.2f} .. {a['hi']:6.2f} {a['p_le']:.3f}/{a['p_ge']:.3f} {'ok ' if a['ok'] else 'NO '}  {b4['lo']:7.2f} .. {b4['hi']:6.2f} {b4['p_le']:.3f}/{b4['p_ge']:.3f} {'ok' if b4['ok'] else 'NO'}")
m3 = R3[:, :16].ravel()
m4 = R4[:, :16].ravel()
say(f"  model month, 3 vessels: skew {moments(m3)[0]:.2f}, excess kurtosis {moments(m3)[1]:.2f}, sd {m3.std():.2f}; 4 vessels: skew {moments(m4)[0]:.2f}, excess kurtosis {moments(m4)[1]:.2f}, sd {m4.std():.2f}")
say(f"  4-vessel values: big share {P4.big:.4f}, big mean {P4.B}, big cv {P4.cvB}, ordinary win mean {P4.W}, ordinary win cv {P4.cvW}")


# ------------------------------------------------------------------ 7. third tier: the 21 figures, trade by trade
say(f"\n== 7. Third tier: 21 figures of a 17-period history, simulated trade by trade ({H} histories, seed {SEED + 5})")
FLAB = {"expect": "expectancy a trade, %", "avgWin": "average win, %", "avgLoss": "average loss (small + stop), %", "rr": "risk / reward (avg win / avg loss)",
        "pf": "profit factor", "maxWin": "largest win, %", "maxLoss": "largest loss, %", "lossRun": "most losing trades in a row",
        "sharpe": "Sharpe (monthly, annualised, 16 full months)", "total": "total, %", "maxDD": "max drawdown (closed trades), % of deposit",
        "wait": "longest wait for a new high, months", "plusM": "months in plus (of 17)", "ge3": "months >= 3 % (of 17)", "plusQ": "quarters in plus (of 5)",
        "worstM": "worst month, %", "worstQ": "worst quarter, %", "q05": "1-in-20 worst month (5th pct of 16), %", "sd": "spread of months (sd), pp",
        "runNeg": "longest run of negative months", "stopsQ": "most stops in a quarter"}
obsF = measured_figures(d)


def ftable(name, cal):
    tst = [k for k in KEYS if k not in FIT_KEYS]
    nok = sum(cal[k]["ok"] for k in tst)
    say(f"\n[{name}]  checks matching: {nok} of {len(tst)} (the other {len(FIT_KEYS)} figures follow from the fitted means and are not checks)")
    say("  figure                                              kind   measured   model band          model mean   tails (<= / >=)   verdict")
    for k in KEYS:
        r = cal[k]
        say(f"  {FLAB[k]:50s} {'fit ' if k in FIT_KEYS else 'test'} {r['obs']:9.3f}   {r['lo']:8.3f} .. {r['hi']:8.3f}   {r['mean']:9.3f}   {r['p_le']:.3f} / {r['p_ge']:.3f}   {'matches' if r['ok'] else 'FAILS'}")


rngf = np.random.default_rng(SEED + 5)
Fd = gen_figures(rngf, P, H)
calF = calibrate_figures(Fd, obsF)
ftable("DEFAULT: fitted three vessels, spread of sizes and flow, no clusters", calF)
for nm, pp in (("owner page: his defaults, fixed sizes", Params(**{**own.__dict__, "cvW": 0, "cvS": 0, "cvL": 0})),
               ("fitted shares and sizes, fixed size per vessel, Poisson trades", Params(**{**P.__dict__, "cvW": 0, "cvS": 0, "cvL": 0, "sd_n": 0})),
               (f"clusters at the edge of the data (q {edge_q:.0%}, bad stop share {sb_edge:.3f})", regime_edge)):
    c = calibrate_figures(gen_figures(rngf, pp, H), obsF)
    tst = [k for k in KEYS if k not in FIT_KEYS]
    say(f"\n[{nm}]  checks matching {sum(c[k]['ok'] for k in tst)} of {len(tst)}; failing: " + (", ".join(FLAB[k] for k in tst if not c[k]["ok"]) or "none"))
# leverage x2 on both sides: the figures scale, the verdicts must not move
F2 = gen_figures(np.random.default_rng(SEED + 6), Params(**{**P.__dict__, "lev": 2.0}), H)
c2 = calibrate_figures(F2, measured_figures(d, 2.0))
say(f"\n[leverage 2 on model and measured]  checks matching {sum(c2[k]['ok'] for k in KEYS if k not in FIT_KEYS)} of {len(KEYS) - len(FIT_KEYS)}; expectancy model {c2['expect']['mean']:.3f} / measured {c2['expect']['obs']:.3f}; max drawdown model {c2['maxDD']['mean']:.1f} / measured {c2['maxDD']['obs']:.1f}")

say("\n== Labels: every number above is measured on the stored trades (измерено) or simulated from the fitted model (модель); nothing here is a trading verdict.")
open(os.path.join(OUT, "report.txt"), "w", encoding="utf-8").write("\n".join(lines) + "\n")

params = {
    "fit": {k: {"value": round(v[0], 4), "source": v[1]} for k, v in fit.items()},
    "edge_se": round(float(se), 4),
    "regime": {"q_edge": edge_q, "s_bad_edge": round(float(sb_edge), 4), "lr": round(lr, 2), "p_lr": round(p_lr, 2)},
    "owner": {"n0": 32, "sd_n": 0, "stop": 0.053, "small": 0.38, "W": 0.42, "S": 0.12, "L": 1.6, "cvW": 0, "cvS": 0, "cvL": 0},
    "measured": {"months": [round(float(x), 4) for x in R17], "trades": [int(x) for x in N17], "stops": [int(x) for x in S17],
                 "rows": {k: round(v, 4) for k, v in obs.items()}},
    "default_rows": {k: {kk: (round(vv, 4) if isinstance(vv, float) else vv) for kk, vv in v.items()} for k, v in default_cal.items()},
    "normal": {"month_skew": round(sk, 3), "month_kurt": round(ku, 3), "meas_skew": round(skm, 3), "meas_kurt": round(kum, 3)},
}
json.dump(params, open(os.path.join(OUT, "params.json"), "w", encoding="utf-8"), indent=1)
print("written", OUT)
