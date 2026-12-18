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

# ---- 1a / 1b: by depth bin and by rung, PER COIN in % of the coin's one capital; the parts are counts of coins; no pooled averages, $ last
bins = [0, 1, 2, 3, 5, 10, 1000]
lab = ["< 1 %", "1 - 2 %", "2 - 3 %", "3 - 5 %", "5 - 10 %", ">= 10 %"]
f["bin"] = pd.cut(f.depth_pct, bins, labels=lab, right=False).astype(str)
CAP = b.capital


def part(g, cap):
    """One part (a depth bin or a rung) of one coin's fills: counts and % of the coin's capital; best / worst = % of one position."""
    if g.empty:
        return dict(fills=0, net_pct=0.0, gp_pct=0.0, gl_pct=0.0, win_pct=np.nan, best_trade_pct=np.nan, worst_trade_pct=np.nan, depth_pct_med=np.nan, net_usd=0.0)
    u = g.usd
    return dict(fills=len(g), net_pct=100 * u.sum() / cap, gp_pct=100 * u[u > 0].sum() / cap, gl_pct=100 * u[u < 0].sum() / cap, win_pct=100 * (u > 0).mean(),
                best_trade_pct=g.net_bps.max() / 100, worst_trade_pct=g.net_bps.min() / 100, depth_pct_med=g.depth_pct.median(), net_usd=u.sum())


def split(col, keys):
    rows = []
    for c in r0.COINS:
        gc = f[f.coin == c]
        for k in keys:
            rows.append(dict(coin=c.replace("USDT", ""), part=k, capital_usd=CAP[c], **part(gc[gc[col] == k], CAP[c])))
    return pd.DataFrame(rows)


DC = split("bin", lab)
RC = split("rung", list(range(10)))
DC.to_csv(os.path.join(OUT, "r0b-depth-per-coin.csv"), index=False, float_format="%.4g")
RC.to_csv(os.path.join(OUT, "r0b-rung-per-coin.csv"), index=False, float_format="%.4g")
bigset = {c.replace("USDT", "") for c in b.index[b.trades >= 30]}


def parts_table(PC_, keys, name):
    rows = []
    for k in keys:
        g = PC_[(PC_.part == k) & (PC_.fills > 0)]
        w, bst = g.loc[g.net_pct.idxmin()], g.loc[g.net_pct.idxmax()]
        gb = g[g.coin.isin(bigset)]
        r = dict(part=k, fills=int(g.fills.sum()), share_fills=100 * g.fills.sum() / len(f), coins=len(g), up=int((g.net_usd > 0.5).sum()), down=int((g.net_usd < -0.5).sum()),
                 flat=int((g.net_usd.abs() <= 0.5).sum()), big=len(gb), big_up=int((gb.net_usd > 0.5).sum()), big_down=int((gb.net_usd < -0.5).sum()),
                 worst=f"{w.net_pct:.2f} ({w.coin})", best=f"{bst.net_pct:.2f} ({bst.coin})", net_usd=g.net_usd.sum())
        if name == "rung":
            r["own_med_under3"] = int((g.depth_pct_med < SH).sum())
        rows.append(r)
    return pd.DataFrame(rows)


PD = parts_table(DC, lab, "depth")
PR = parts_table(RC, list(range(10)), "rung")
PD.to_csv(os.path.join(OUT, "r0b-depth-parts.csv"), index=False, float_format="%.4g")
PR.to_csv(os.path.join(OUT, "r0b-rung-parts.csv"), index=False, float_format="%.4g")
PH = ["fills", "share of fills %", "coins with fills", "coins part > 0", "coins part < 0", "coins part = 0 (|$| <= 0.5)", "of the 17 coins >= 30 trades: with fills", "up", "down",
      "worst coin part % of its capital (coin)", "best coin part % of its capital (coin)", "net $ (last; sum of the coins)"]
PC_ = ["fills", "share_fills", "coins", "up", "down", "flat", "big", "big_up", "big_down", "worst", "best", "net_usd"]
FMT = {"fills": "{:.0f}", "share_fills": "{:.0f}", "coins": "{:.0f}", "up": "{:.0f}", "down": "{:.0f}", "flat": "{:.0f}", "big": "{:.0f}", "big_up": "{:.0f}", "big_down": "{:.0f}", "net_usd": "{:.0f}", "own_med_under3": "{:.0f}"}
P("## R0b-1. Fills of the base by depth in % of the price (|entry - centre| / centre); 1 998 fills, 56 coins — parts as counts of coins, each coin's part in % of ITS capital\n")
P("A coin's part = its net $ in the depth bin / its one capital. No pooled average of bps or %; the pooled $ is the last column only. Per coin: `r0b-depth-per-coin.csv` (net %, gross profit / loss %, win %, best / worst trade %, $ last) and `r0b-per-coin-tables.md`.\n")
P(md(PD, ["part"] + PC_, ["depth"] + PH, FMT))
sh = f[f.shallow]
shc = DC[DC.part.isin(lab[:3])].groupby("coin").agg(fills=("fills", "sum"), net_usd=("net_usd", "sum"))
P("")
P(f"Under {SH:.0f} % of the price: {len(sh)} of {len(f)} fills ({100*len(sh)/len(f):.0f} %), {sh.coin.nunique()} of {f.coin.nunique()} coins; the coin's shallow part is below zero on {int((shc.net_usd < -0.5).sum())} coins and above zero on {int((shc.net_usd > 0.5).sum())} "
  f"(per coin in %: the table below). Pooled $, last: net {sh.usd.sum():.0f} of {f.usd.sum():.0f}; ex-UAI {sh.usd[sh.coin != r0.UAI].sum():.0f} of {f.usd[f.coin != r0.UAI].sum():.0f}.\n")
P("### By rung index (0 = the shallowest of the 10 of a side), same form; «own median depth under 3 %» = coins whose own fills at that rung have a median depth under 3 % of the price\n")
P(md(PR, ["part"] + PC_ + ["own_med_under3"], ["rung"] + PH + ["coins with own median depth < 3 %"], FMT))
P("")
# per-coin matrices (all 56 coins): net % of the coin's capital (fills)
def matrix(PC_, keys, first):
    rows = []
    for c, g in PC_.groupby("coin", sort=False):
        r = {"coin": c, "fills": int(g.fills.sum()), "capital": g.capital_usd.iloc[0]}
        for k in keys:
            x = g[g.part == k].iloc[0]
            r[str(k)] = f"{x.net_pct:.2f} ({int(x.fills)})" if x.fills else ""
        r["net_pct"] = g.net_pct.sum()
        r["net_usd"] = g.net_usd.sum()
        rows.append(r)
    M_ = pd.DataFrame(rows).sort_values("fills", ascending=False)
    return md(M_, ["coin", "fills"] + [str(k) for k in keys] + ["net_pct", "capital", "net_usd"], ["coin", "fills"] + [first + str(k) for k in keys] + ["net % (whole)", "capital $", "net $ (last)"],
              {"fills": "{:.0f}", "net_pct": "{:.2f}", "capital": "{:.0f}", "net_usd": "{:.0f}"})
open(os.path.join(OUT, "r0b-per-coin-tables.md"), "w", encoding="utf-8").write(
    "# R0b per coin: net % of the coin's one capital in each depth bin and each rung, (fills) in brackets; 56 coins sorted by fills; $ last\n\n## By depth in % of the price\n\n" + matrix(DC, lab, "depth ")
    + "\n\n## By rung index (0 = the shallowest)\n\n" + matrix(RC, list(range(10)), "rung ") + "\n")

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
  f"Of the 17 coins with >= 30 trades the shallow rungs are at least half of the fills on {int((PC[PC.coin.isin(bigc)].shallow_share_fills >= 50).sum())}, under a tenth on {int((PC[PC.coin.isin(bigc)].shallow_share_fills < 10).sum())}.\n")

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
h["short25"] = h.v2r_a25 < 500 - 1e-9
rows = []
pcrows = []
for nm, g0 in (("all 830 fills (two months)", h), ("month 14.10 - 13.11", h[h.month])):
    for k, g in g0.groupby("bin", observed=True):
        cc = g.groupby("coin").agg(n=("net", "size"), short=("short_of_500", "sum"), zero=("zero", "sum"))
        for c, r in cc.iterrows():
            pcrows.append(dict(set=nm, depth=k, coin=c, fills=int(r.n), short=int(r.short), zero=int(r.zero)))
        big = cc[cc.n >= 5]
        rows.append(dict(set=nm, depth=k, fills=len(g), coins=len(cc), short=int(g.short_of_500.sum()), zero=int(g.zero.sum()), short25=int(g.short25.sum()),
                         coins_big=len(big), coins_big_half=int((big.short / big.n >= 0.5).sum()), coins_big_none=int((big.short == 0).sum())))
H = pd.DataFrame(rows)
H.to_csv(os.path.join(OUT, "r0b-printed-size-h7.csv"), index=False, float_format="%.4g")
pd.DataFrame(pcrows).to_csv(os.path.join(OUT, "r0b-printed-size-h7-per-coin.csv"), index=False)
P("## R0b-2. Printed size at the level against the 500 $ of a rung — ONLY the older v2 headline ladder (H7, 830 fills, 66 coins), NOT the 1 998 fills of the base\n")
P("P = notional printed at or through the level within 1 s of the touch; counted size = min(500 $, 10 % x P), under 50 $ it does not count (H7 rule, fixed before its run). 25 % share as the sensitivity. "
  "Parts as counts of fills and of coins; no pooled median or mean of P or of the size. Per coin and depth: `r0b-printed-size-h7-per-coin.csv` (fills, fills counted under 500 $, not counted at all).\n")
P(md(H, ["set", "depth", "fills", "coins", "short", "zero", "short25", "coins_big", "coins_big_half", "coins_big_none"],
     ["set", "depth in % of the price", "fills", "coins with fills", "fills counted under 500 $", "of them: not counted at all (< 50 $)", "fills under 500 $ at a 25 % share", "coins with >= 5 fills here", "of them: half or more of the coin's fills under 500 $", "of them: none under 500 $"],
     {"fills": "{:.0f}", "coins": "{:.0f}", "short": "{:.0f}", "zero": "{:.0f}", "short25": "{:.0f}", "coins_big": "{:.0f}", "coins_big_half": "{:.0f}", "coins_big_none": "{:.0f}"}))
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
P(f"- the 35 coins of A9 (cell `1tick` = the base ladder as it runs): {w:.0f} messages in the month; keep share per coin {M.keep_share.min():.1f} - {M.keep_share.max():.1f} ({int((M.keep_share < 1).sum())} of the {len(M)} coins lose at least one rung); modelled total {M.msgs_model.sum():.0f} = {100*ratio:.0f} % of the measured.")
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
