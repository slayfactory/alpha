#!/usr/bin/env python3
"""TK-1125 R0b: the fill model on the STORED fills (no tape, no engine).

1. Depth of every fill of the composed base in % of the price (|entry - centre| / centre) and the share of fills and net of the rungs shallower than 3 %,
   pooled and PER COIN, in % of the one capital per coin (`r0_one_capital.py`); the base minus the shallow rungs is one more cell, judged by the same rule.
2. Printed size against the 500 $ per rung: the only stored printed size is layer H7 (`h7-printed-size/h7-fills.csv.gz`, the OLDER v2 headline ladder,
   830 fills); the base's 1 998 fills carry no printed size (it needs the tape on srv). H7 is read by depth in % as the nearest stored thing; label: another base.
3. Messages a minute with the shallow rungs removed: A9 counted messages per coin, NOT per rung (A9 README «Messages per rung were not counted»). Here a MODEL:
   messages uniform over the 10 rungs of a side, a rung shallow when the pooled median depth (in V) of the fills of its index times the coin's V in % is under 3 %.
   Label: модель / догадка. The exact count needs the A9 pass with a per-rung message class.

Usage:  python r0b_fill_model.py <data/wick-only dir> <out dir>
"""
import os
import sys
import numpy as np
import pandas as pd

ROOT, OUT = sys.argv[1], sys.argv[2]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r0_one_capital as r0          # same schema, same rule (it reads sys.argv[1:3] as ROOT, OUT)

SH = 3.0                              # % of the price: the rung is shallow under this
LO = r0.LO
b = r0.b
rd = r0.rd


def md(df, cols, heads=None, fmt=None):
    heads = heads or cols
    fmt = fmt or {}
    L = ["| " + " | ".join(heads) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        cs = []
        for k in cols:
            v = r[k]
            if isinstance(v, (float, np.floating, int, np.integer)) and not isinstance(v, bool):
                cs.append("" if (isinstance(v, (float, np.floating)) and np.isnan(v)) else fmt.get(k, "{:.1f}").format(v))
            else:
                cs.append(str(v).replace("|", "·"))
        L.append("| " + " | ".join(cs) + " |")
    return "\n".join(L)

f = rd("e1-exit-grid/fills-base.csv.gz")
f["usd"] = f.net_bps * 500 / 1e4
f["depth_pct"] = 100 * (f.p_in - f.centre).abs() / f.centre
f["v_pct"] = 100 * f.unit_V10 / f.p_in
f["shallow"] = f.depth_pct < SH
out = []
P = out.append

# ---- 1a: pooled by depth bin
bins = [0, 1, 2, 3, 5, 10, 1000]
lab = ["< 1 %", "1 - 2 %", "2 - 3 %", "3 - 5 %", "5 - 10 %", ">= 10 %"]
f["bin"] = pd.cut(f.depth_pct, bins, labels=lab, right=False)
rows = []
for k, g in f.groupby("bin", observed=True):
    gc = g.groupby("coin").usd.sum()
    rows.append(dict(depth=k, fills=len(g), share_fills=100 * len(g) / len(f), coins=g.coin.nunique(), coins_up=int((gc > 0.5).sum()), coins_down=int((gc < -0.5).sum()),
                     win=100 * (g.usd > 0).mean(), bps_mean=g.net_bps.mean(), bps_med=g.net_bps.median(),
                     bps_mean_xU=g.net_bps[g.coin != r0.UAI].mean(), net_usd=g.usd.sum(), net_usd_xU=g.usd[g.coin != r0.UAI].sum(), net_usd_x6=g.usd[~g.coin.isin(r0.HEAVY6)].sum()))
D = pd.DataFrame(rows)
tot_x = f.usd[f.coin != r0.UAI].sum()
D["share_net_xU"] = 100 * D.net_usd_xU / tot_x
D.to_csv(os.path.join(OUT, "r0b-depth-bins.csv"), index=False, float_format="%.4g")
P("## R0b-1. Fills of the base by depth in % of the price (|entry - centre| / centre); 1 998 fills, 56 coins\n")
P(md(D, ["depth", "fills", "share_fills", "coins", "coins_up", "coins_down", "win", "bps_mean", "bps_med", "bps_mean_xU", "net_usd", "net_usd_xU", "net_usd_x6", "share_net_xU"],
     ["depth", "fills", "share of fills %", "coins with fills", "coins net > 0", "coins net < 0", "win %", "net bps / fill, mean", "median", "mean ex-UAI", "net $ (last, pooled)", "net $ ex-UAI", "net $ ex six", "share of the ex-UAI net %"],
     {"fills": "{:.0f}", "coins": "{:.0f}", "coins_up": "{:.0f}", "coins_down": "{:.0f}", "net_usd": "{:.0f}", "net_usd_xU": "{:.0f}", "net_usd_x6": "{:.0f}", "share_fills": "{:.0f}", "share_net_xU": "{:.0f}"}))
sh = f[f.shallow]
P("")
P(f"Under {SH:.0f} % of the price: {len(sh)} of {len(f)} fills ({100*len(sh)/len(f):.0f} %), {sh.coin.nunique()} of {f.coin.nunique()} coins; net {sh.usd.sum():.0f} $ of {f.usd.sum():.0f} $ "
  f"(ex-UAI {sh.usd[sh.coin != r0.UAI].sum():.0f} of {tot_x:.0f} $ = {100*sh.usd[sh.coin != r0.UAI].sum()/tot_x:.0f} %); mean {sh.net_bps.mean():.1f} bps a fill against {f.net_bps[~f.shallow].mean():.1f} bps for the deeper ones. "
  f"Median of the shallow fills {sh.net_bps.median():.1f} bps (the mean is dragged by the losing tail: ex-UAI {sh.net_bps[sh.coin != r0.UAI].mean():.1f} bps).\n")

# ---- 1b: by rung index
rr = f.groupby("rung").apply(lambda x: pd.Series(dict(fills=len(x), depth_pct_med=x.depth_pct.median(), depth_V_med=x.depth_V.median(), shallow_share=100 * x.shallow.mean(),
                                                          bps_mean_xU=x.net_bps[x.coin != r0.UAI].mean(), net_usd_xU=x.usd[x.coin != r0.UAI].sum()))).reset_index()
rr.to_csv(os.path.join(OUT, "r0b-by-rung.csv"), index=False, float_format="%.4g")
P("### By rung index (0 = the shallowest of the 10 of a side)\n")
P(md(rr, ["rung", "fills", "depth_pct_med", "depth_V_med", "shallow_share", "bps_mean_xU", "net_usd_xU"],
     ["rung", "fills", "median depth % of price", "median depth in V", "share under 3 %", "net bps / fill ex-UAI", "net $ ex-UAI (last)"], {"rung": "{:.0f}", "fills": "{:.0f}", "net_usd_xU": "{:.0f}"}))
P("")

# ---- 1c: per coin, the base and the base without the shallow rungs, in % of the one capital
CAP = b.capital
def per_coin(g, cap):
    g = g.sort_values("t_out")
    if g.empty:
        return dict(trades=0, net_pct=0.0, gp=0.0, gl=0.0, dd=0.0, sharpe=np.nan, best=np.nan, worst=np.nan, maxloss=0, win=np.nan, net_usd=0.0)
    cum = g.usd.cumsum().values
    peak = np.maximum.accumulate(np.r_[0, cum])[1:]
    day = ((g.t_out - LO) // 86400000).astype(int)
    dly = pd.Series(g.usd.values / cap, index=day.values).groupby(level=0).sum().reindex(range(31), fill_value=0)
    sd = dly.std(ddof=1)
    run = mx = 0
    for u in g.usd.values:
        run = run + 1 if u < 0 else 0
        mx = max(mx, run)
    return dict(trades=len(g), net_pct=100 * g.usd.sum() / cap, gp=100 * g.usd[g.usd > 0].sum() / cap, gl=100 * g.usd[g.usd < 0].sum() / cap, dd=100 * (peak - cum).max() / cap,
                sharpe=dly.mean() / sd if sd > 0 else np.nan, best=g.net_bps.max() / 100, worst=g.net_bps.min() / 100, maxloss=mx, win=100 * (g.usd > 0).mean(), net_usd=g.usd.sum())
rows = []
for c in r0.COINS:
    g = f[f.coin == c]
    a, d_, s = per_coin(g, CAP[c]), per_coin(g[~g.shallow], CAP[c]), per_coin(g[g.shallow], CAP[c])
    rows.append(dict(coin=c.replace("USDT", ""), cap=CAP[c], fills=a["trades"], shallow_fills=s["trades"], shallow_share_fills=100 * s["trades"] / a["trades"] if a["trades"] else np.nan,
                     net_pct=a["net_pct"], net_pct_shallow=s["net_pct"], net_pct_deep=d_["net_pct"], dd_base=a["dd"], dd_deep=d_["dd"],
                     sign_flip=("yes" if (np.sign(a["net_usd"]) != np.sign(d_["net_usd"]) and abs(a["net_usd"]) > 0.5 and abs(d_["net_usd"]) > 0.5) else ""),
                     net_usd=a["net_usd"], net_usd_shallow=s["net_usd"], net_usd_deep=d_["net_usd"], trades_deep=d_["trades"], gp_deep=d_["gp"], gl_deep=d_["gl"], sharpe_deep=d_["sharpe"],
                     best_deep=d_["best"], worst_deep=d_["worst"], maxloss_deep=d_["maxloss"], win_deep=d_["win"], v_pct_med=g.v_pct.median()))
PC = pd.DataFrame(rows)
PC.to_csv(os.path.join(OUT, "r0b-per-coin-shallow.csv"), index=False, float_format="%.4g")
P("### Per coin: the shallow rungs (< 3 % of the price) as a share of fills and of the coin's net, in % of the coin's one capital\n")
P("net % = the coin's whole result; shallow % + deeper % = net %. «sign flip» = the sign of the net $ changes when the shallow rungs are removed.\n")
view = PC.sort_values("fills", ascending=False)
P(md(view, ["coin", "fills", "shallow_fills", "shallow_share_fills", "net_pct", "net_pct_shallow", "net_pct_deep", "dd_base", "dd_deep", "sign_flip", "cap", "net_usd", "net_usd_shallow"],
     ["coin", "fills", "shallow fills", "shallow share of fills %", "net %", "of it: shallow rungs %", "of it: deeper rungs %", "max dd % base", "max dd % deeper only", "sign flip", "capital $", "net $ (last)", "shallow net $"],
     {"fills": "{:.0f}", "shallow_fills": "{:.0f}", "shallow_share_fills": "{:.0f}", "net_pct": "{:.2f}", "net_pct_shallow": "{:.2f}", "net_pct_deep": "{:.2f}", "dd_base": "{:.2f}", "dd_deep": "{:.2f}", "cap": "{:.0f}", "net_usd": "{:.0f}", "net_usd_shallow": "{:.0f}"}))
P("")
big = b.trades >= 30
bigc = [c.replace("USDT", "") for c in b.index[big]]
P(f"Coins whose net $ changes sign without the shallow rungs: {int((PC.sign_flip == 'yes').sum())} of 56 ({', '.join(PC[PC.sign_flip == 'yes'].coin)}); coins with no shallow fill: {int((PC.shallow_fills == 0).sum())}; "
  f"coins whose shallow part is below zero: {int((PC.net_usd_shallow < -0.5).sum())}, above zero: {int((PC.net_usd_shallow > 0.5).sum())}. "
  f"The 17 coins with >= 30 trades: shallow share of fills {PC[PC.coin.isin(bigc)].shallow_share_fills.min():.0f} - {PC[PC.coin.isin(bigc)].shallow_share_fills.max():.0f} % (median {PC[PC.coin.isin(bigc)].shallow_share_fills.median():.0f} %).\n")

# ---- 1d: the base minus the shallow rungs as one cell, judged by the same rule
sub_rows = []
for c in r0.COINS:
    g = f[(f.coin == c) & ~f.shallow]
    r = per_coin(g, CAP[c])
    sub_rows.append(dict(coin=c, cell="base minus rungs < 3 %", family="", table="R0b", trades=r["trades"], cap=CAP[c], net_usd=r["net_usd"], net_pct=r["net_pct"], gp=r["gp"] if r["trades"] else 0.0,
                         gl=r["gl"] if r["trades"] else 0.0, dd=r["dd"], sharpe=r["sharpe"], best=r["best"], worst=r["worst"], maxloss=r["maxloss"], win=r["win"], mfe_med=np.nan, mfe_worst=np.nan, mae_med=np.nan, mae_worst=np.nan))
cur = r0.onecap(pd.DataFrame(sub_rows))[0]
basef = r0.onecap(pd.DataFrame([dict(coin=c, cell="base", family="", table="R0b", trades=int(b.trades[c]), cap=CAP[c], net_usd=b.net_usd[c], net_pct=b.net_pct[c], gp=b.gross_profit_pct[c], gl=b.gross_loss_pct[c],
                                      dd=b.max_dd_pct[c], sharpe=b.sharpe[c], best=b.best_pct[c], worst=b.worst_pct[c], maxloss=b.max_losses_row[c], win=b.win_pct[c], mfe_med=np.nan, mfe_worst=np.nan, mae_med=np.nan, mae_worst=np.nan) for c in r0.COINS]))[0]
ac, ar = r0.arr(cur), r0.arr(basef)
s_all, s_u, s_6, s_a6 = (r0.stats(ac, ar, r0.BAND1, r0.BIG, k) for k in (r0.K_ALL, r0.K_U, r0.K_6, r0.K_A6))
verdict = r0.judge(s_all, s_u, s_6)
res = dict(cell="base minus rungs < 3 % (a flag on the base, nothing re-armed)", trades=int(cur.trades.sum()), up=s_all["up"], eq=s_all["eq"], dn=s_all["dn"], outA=s_all["outA"], outB=s_all["outB"], outA30=s_all["outA30"], outB30=s_all["outB30"],
           outA30_xU=s_u["outA30"], outB30_xU=s_u["outB30"], outA30_x6=s_6["outA30"], outB30_x6=s_6["outB30"], ddlow=s_all["ddlow"], ddhigh=s_all["ddhigh"], maxdd=s_all["maxdd"], maxdd_coin=s_all["maxdd_coin"],
           maxdd_xU=s_u["maxdd"], worst=s_all["worst"], worst_coin=s_all["worst_coin"], money_xU_base=r0.money(ac, ar, r0.K_U), money_x6_base=r0.money(ac, ar, r0.K_6), differs=verdict,
           check_base_trades=int(basef.trades.sum()), check_dd_UAI=float(basef.loc[r0.UAI, "dd"]))
pd.DataFrame([res]).to_csv(os.path.join(OUT, "r0b-shallow-cell.csv"), index=False, float_format="%.4g")
P("### The base without the rungs under 3 %, judged by the critic's rule (one more cell on this month)\n")
P(f"- trades {res['trades']} of 1 998; coins above / equal / below the base by net $: {res['up']} / {res['eq']} / {res['dn']}.")
P(f"- outside the P1a band (one capital) above / below: all coins {res['outA']} / {res['outB']}; >= 30-trade coins {res['outA30']} / {res['outB30']}; UAI out {res['outA30_xU']} / {res['outB30_xU']}; six out {res['outA30_x6']} / {res['outB30_x6']}.")
P(f"- largest drawdown {res['maxdd']:.1f} % ({res['maxdd_coin'].replace('USDT', '')}) against the base's 53.6 %; ex-UAI {res['maxdd_xU']:.1f} %; worst coin {res['worst']:.1f} % ({res['worst_coin'].replace('USDT', '')}); dd lower on {res['ddlow']} coins, higher on {res['ddhigh']}.")
P(f"- ex-UAI money {res['money_xU_base']:.0f} % of the base's, ex-six {res['money_x6_base']:.0f} %. Rule: **{res['differs']}** (alt six: {r0.judge(s_all, s_u, s_a6)}).")
P("")

# ---- 2: printed size, H7 (the older ladder) by depth in %
h = rd("h7-printed-size/h7-fills.csv.gz")
h["depth_pct"] = 100 * (h.level - h.centre).abs() / h.centre
h["month"] = (h.t_in >= LO) & (h.t_in < r0.HI)
h["counted"] = h.v2r_a10
h["short_of_500"] = h.counted < 500 - 1e-9
h["zero"] = h.counted <= 0
h["bin"] = pd.cut(h.depth_pct, bins, labels=lab, right=False)
rows = []
for nm, g0 in (("all 830 fills (two months)", h), ("month 14.10 - 13.11", h[h.month])):
    for k, g in g0.groupby("bin", observed=True):
        rows.append(dict(set=nm, depth=k, fills=len(g), P_med=g.P.median(), P_p10=g.P.quantile(0.1), counted_med=g.counted.median(), share_short=100 * g.short_of_500.mean(), share_zero=100 * g.zero.mean(),
                         share_short_a25=100 * (g.v2r_a25 < 500 - 1e-9).mean()))
H = pd.DataFrame(rows)
H.to_csv(os.path.join(OUT, "r0b-printed-size-h7.csv"), index=False, float_format="%.4g")
P("## R0b-2. Printed size at the level against the 500 $ of a rung — ONLY the older v2 headline ladder (H7, 830 fills), NOT the 1 998 fills of the base\n")
P("P = notional printed at or through the level within 1 s of the touch; counted size = min(500 $, 10 % x P), under 50 $ it does not count (H7 rule, fixed before its run). 25 % share as the sensitivity.\n")
P(md(H, ["set", "depth", "fills", "P_med", "P_p10", "counted_med", "share_short", "share_zero", "share_short_a25"],
     ["set", "depth in % of the price", "fills", "median P $", "10th percentile of P $", "median counted size $", "share of fills counted under 500 $ %", "of them: not counted at all (< 50 $) %", "same at a 25 % share %"],
     {"fills": "{:.0f}", "P_med": "{:.0f}", "P_p10": "{:.0f}", "counted_med": "{:.0f}", "share_short": "{:.0f}", "share_zero": "{:.0f}", "share_short_a25": "{:.0f}"}))
P("")
P(f"H7 fills with depth under 3 % of the price: {int((h.depth_pct < SH).sum())} of {len(h)}; the base's shallow fills are 58 % of 1 998, so the 830 fills of the older ladder do not stand for them. "
  "The printed size for the base's 1 998 fills is NOT measured (no stored P; the tape is on srv).\n")

# ---- 3: messages a minute with the shallow rungs removed: a MODEL
a = rd("a9-order-flow/messages-fills-by-coin-step-month.csv")
a1 = a[a.step == "1tick"].copy()
a1["coin"] = a1.coin.astype(str) + "USDT"
dV = f.groupby("rung").depth_V.median()                   # pooled median depth in V of a fill of rung index r
vp = f.groupby("coin").v_pct.median()
rows = []
for _, r in a1.iterrows():
    c = r.coin
    if c not in vp.index:
        v = f.v_pct.median()
        src = "pooled V"
    else:
        v = vp[c]
        src = "own V"
    keep = sum(1 for k in range(10) if dV.get(k, np.nan) * v >= SH) / 10
    rows.append(dict(coin=c.replace("USDT", ""), msgs=r.msgs, place=r.place, amend=r.amend, cancel=r.cancel, v_pct=v, v_src=src, keep_share=keep, msgs_model=r.msgs * keep, peak_60s=r.peak_60s))
M = pd.DataFrame(rows)
M.to_csv(os.path.join(OUT, "r0b-messages-model.csv"), index=False, float_format="%.4g")
w = M.msgs.sum()
ratio = M.msgs_model.sum() / w
pk = rd("a9-order-flow/account-peaks-month.csv")
p60 = pk[(pk.step == "1tick") & (pk.counted == "all")].peak_60s.iloc[0]
P("## R0b-3. Messages a minute with the rungs under 3 % removed — a MODEL, not a count\n")
P("A9 counted messages per coin and class, never per rung (A9 README: «Messages per rung were not counted»). Model: the 10 rungs of a side carry equal message loads (placed and cancelled together with the gate; amends ignored); "
  "rung r is shallow for a coin when (pooled median depth in V of the fills of rung r) x (the coin's median V in % of the price) < 3 %. keep share = rungs kept / 10. Label: модель / догадка.\n")
P(f"- the 35 coins of A9 (cell `1tick` = the base ladder as it runs): {w:.0f} messages in the month; keep share per coin {M.keep_share.min():.1f} - {M.keep_share.max():.1f} (median {M.keep_share.median():.1f}); modelled total {M.msgs_model.sum():.0f} = {100*ratio:.0f} % of the measured.")
P(f"- the account's peak minute (all coins at once, as counted): {p60} messages against the 1 200 limit. The composition of that minute by coin is not stored, so the modelled peak is a range: "
  f"{p60*M.keep_share.min():.0f} (every coin at the lowest keep share) - {p60*M.keep_share.max():.0f}; at the month's message-weighted ratio {p60*ratio:.0f}.")
P(f"- NOT measured: whether the shallow rungs are most of the messages; the model says {100*(1-ratio):.0f} % of them under uniform load per rung. A9's own numbers: 97.8 - 99.7 % of the cancels are the gate going off, so the load follows the gate, not the rung depth.")
P("")
P(md(M.sort_values("msgs", ascending=False).head(15), ["coin", "msgs", "place", "amend", "cancel", "v_pct", "keep_share", "msgs_model", "peak_60s"],
     ["coin (top 15 by messages)", "messages (A9, measured)", "place", "amend", "cancel", "V % of price (median)", "keep share (model)", "messages kept (model)", "own peak 60 s (A9)"],
     {"msgs": "{:.0f}", "place": "{:.0f}", "amend": "{:.0f}", "cancel": "{:.0f}", "v_pct": "{:.2f}", "keep_share": "{:.1f}", "msgs_model": "{:.0f}", "peak_60s": "{:.0f}"}))
P("")
open(os.path.join(OUT, "r0b-tables.md"), "w", encoding="utf-8").write("\n".join(out))
print("r0b-tables.md", sum(len(x) for x in out))
