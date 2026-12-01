"""TK-817 v2 step 3: causes of the 28 stops (grouped), structure tables (coin history, same level, same day, concurrency clusters, month and hour), stop-share tests.
  python3 v2_a3.py -> stdout. Input /data/p42-tk817/v2/table.csv. Found on these data (01.01-30.11)."""
import math
import numpy as np, pandas as pd
pd.set_option("display.width", 250); pd.set_option("display.max_columns", 40); pd.set_option("display.max_rows", 200)
t = pd.read_csv("/data/p42-tk817/v2/table.csv")
t["stop"] = t.kind == "stop"; N = len(t); NS = int(t.stop.sum())


def fisher_less_equal(k, n, K_, N_):
    """P(X >= k) hypergeometric: k stops among n cell trades, K_ stops in N_ trades."""
    from math import comb
    tot = comb(N_, n)
    return sum(comb(K_, i) * comb(N_ - K_, n - i) for i in range(k, min(n, K_) + 1)) / tot


def cause(name, m):
    m = np.asarray(m, dtype=bool); s = t[m]
    st = s[s.stop]; wn = s[(s.net > 0)]; sm = s[(s.net <= 0) & (~s.stop)]
    return dict(cause=name, n=len(s), S=round(s.net.sum(), 1), avg=round(s.net.mean(), 2) if len(s) else 0, stops=len(st), stopS=round(st.net.sum(), 1), stop_pct=round(100 * len(st) / max(1, len(s)), 1),
                p_stop=round(fisher_less_equal(len(st), len(s), NS, N), 3), wins=len(wn), winS=round(wn.net.sum(), 1), smallS=round(sm.net.sum(), 1))


rows = [
    cause("ALL", np.ones(N)),
    cause("sharp fall into level: app15 <= -4 %", t.app15 <= -4),
    cause("sharp fall into level: app15 <= -3 %", t.app15 <= -3),
    cause("fall 60 min <= -4 %", t.app60 <= -4),
    cause("coin collapsed 24 h: mv24 <= -12 %", t.mv24 <= -12),
    cause("wide hour: rng1h >= 8 %", t.rng1h >= 8),
    cause("wide hour: rng1h >= 6 %", t.rng1h >= 6),
    cause("thin 24 h turnover < 30 M$", t.t24 < 30e6),
    cause("thin 24 h turnover < 40 M$", t.t24 < 40e6),
    cause("1 h turnover < 1 M$", t.t1h < 1e6),
    cause("hour >= 16 UTC", t.hour >= 16),
    cause("level age (born->signal) >= 120 min", t.age_born_min >= 120),
    cause("entry >= 25 bps above level", t.lvl_e_bp >= 25),
    cause("entry < 5 bps from level", t.lvl_e_bp.abs() < 5),
    cause("natr <= 45 bps", t.natr_bp <= 45),
    cause("coin has prior R2 trade", t.coin_n >= 1),
    cause("coin prior stop >= 1", t.coin_stops >= 1),
    cause("coin last trade = stop", t.coin_last_kind == "stop"),
    cause("coin prior sum < 0", (t.coin_sum < 0) & (t.coin_n >= 1)),
    cause("same level re-entry (|dL|<0.5 %)", t.same_lv_prior >= 1),
    cause("same-day 3rd+ trade", t.day_n >= 2),
    cause("open positions >= 1 at entry", t.open_n >= 1),
    cause("open positions >= 2 at entry", t.open_n >= 2),
    cause("other entry in prev 30 min", t.prev30_n >= 1),
    cause("other entries in prev 60 min >= 2", t.prev60_n >= 2),
    cause("BTC 1 h <= -0.6 %", t.btc1h <= -0.6),
    cause("BTC 24 h <= -2 %", t.btc24 <= -2),
]
print("== CAUSE CELLS (n, Sigma, stops among cell, hypergeometric p of stop share >= observed; wins / small = removed-winner and small-loss parts)")
print(pd.DataFrame(rows).to_string(index=False))
# stop groups (union view)
st = t[t.stop].copy()
st["g"] = np.select([st.app15 <= -4, st.mv24 <= -12, st.rng1h >= 8, st.hold_min <= 20, st.hold_min >= 60], ["sharp fall", "coin collapsed", "wide hour", "fast (<=20 min)", "slow grind (>=60 min)"], "other")
print("\n== STOPS BY FIRST MATCHING CAUSE (sharp fall > collapsed > wide hour > fast > slow grind)")
print(st.groupby("g").net.agg(["count", "sum"]).round(1).to_string())
print("\n== STOPS BY MONTH / HOUR(4h) / dow")
print(t.groupby("month").agg(n=("net", "size"), S=("net", "sum"), stops=("stop", "sum"), stopS=("net", lambda x: x[t.loc[x.index, "stop"]].sum())).round(1).T.to_string())
print(t.groupby(t.hour // 4 * 4).agg(n=("net", "size"), S=("net", "sum"), stops=("stop", "sum")).round(1).T.to_string())
print(t.groupby("dow").agg(n=("net", "size"), S=("net", "sum"), stops=("stop", "sum")).round(1).T.to_string())
# concurrency / clusters
t = t.sort_values("abs_entry").reset_index(drop=True)
gap = t.abs_entry.diff().fillna(1e12) > 30 * 60000
t["cl"] = gap.cumsum()
cs = t.groupby("cl").agg(n=("net", "size"), S=("net", "sum"), stops=("stop", "sum"), coins=("sym", "nunique"))
print("\n== CLUSTERS of entries (gap <= 30 min between consecutive entries, any coin): by size")
print(cs.groupby(cs.n.clip(upper=4)).agg(clusters=("S", "size"), trades=("n", "sum"), S=("S", "sum"), stops=("stops", "sum")).round(1).to_string())
print("max cluster:", cs.sort_values("n").tail(3).to_dict("records"))
print("\n== CONCURRENCY at entry (other open R2 positions)")
print(t.groupby(t.open_n.clip(upper=2)).agg(n=("net", "size"), S=("net", "sum"), stops=("stop", "sum"), avg=("net", "mean")).round(2).to_string())
print("\n== COINS: R2 record, worst 12 (n>=3) and by number of trades")
cg = t.groupby("sym").agg(n=("net", "size"), S=("net", "sum"), stops=("stop", "sum")).round(1)
print(cg[cg.n >= 3].sort_values("S").head(12).T.to_string())
print("coins n>=3:", int((cg.n >= 3).sum()), " negative:", int(((cg.n >= 3) & (cg.S < 0)).sum()), " | coins with 1 trade:", int((cg.n == 1).sum()), "S", round(cg[cg.n == 1].S.sum(), 1))
print("\n== PRIOR COIN RECORD predicts next? trade after k prior coin trades: n, S, avg")
print(t.groupby(t.coin_n.clip(upper=5)).agg(n=("net", "size"), S=("net", "sum"), avg=("net", "mean"), stops=("stop", "sum")).round(2).to_string())
print("\n== DAY structure: trade index within day")
print(t.groupby(t.day_n.clip(upper=4)).agg(n=("net", "size"), S=("net", "sum"), avg=("net", "mean"), stops=("stop", "sum")).round(2).to_string())
print("\n== hold of stops (min): ", st.hold_min.round(0).sort_values().tolist())
print("fees share small losers:", round(t[(t.net <= 0) & (~t.stop)].fees.sum(), 1), "of", round(t[(t.net <= 0) & (~t.stop)].net.sum(), 1))
