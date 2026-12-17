#!/usr/bin/env python3
"""TK-1125 turbo-critic: read-only counts on the stored lever tables (casebook fills / episodes, the exit-family episode files, the changed fills, the wick catalogue). No tape, no new fills.
Usage: python critic_levers.py <kb/task/TK-1125/data>"""
import glob
import sys

import numpy as np
import pandas as pd

D = sys.argv[1]
pd.set_option("display.width", 250, "display.max_columns", 40, "display.max_rows", 200)
F = pd.read_csv(f"{D}/levers/casebook-fills.csv")
F["ep"] = F["coin"] + "|" + F["episode_start"]
F["dur"] = (F["t_out_ms"] - F["t_in_ms"]) / 1000.0
F["month"] = pd.to_datetime(F["t_in_ms"] + 4 * 3600_000, unit="ms").dt.strftime("%Y-%m")
F["to"] = F["exit_kind"].str.contains("time-out")
tot = F["usd"].sum()
print(f"A0 fills {len(F)} usd {tot:.0f} coins {F.coin.nunique()} episodes with fill {F.ep.nunique()}")


def conc(s, name):
    s = s.sort_values(ascending=False)
    cs = s.cumsum().to_numpy()
    k = int(np.argmax(cs >= tot)) + 1 if (cs >= tot).any() else -1
    up, dn = s[s > 0], s[s <= 0]
    print(f"{name}: n {len(s)} up {len(up)} +{up.sum():.0f} / down {len(dn)} {dn.sum():.0f}; top 3 {s.head(3).sum():.0f}, top 10 {s.head(10).sum():.0f}, top 20 {s.head(20).sum():.0f}, top 50 {s.head(50).sum():.0f}; "
          f"the best {k} alone sum to the total; worst 3 {s.tail(3).sum():.0f}, worst 10 {s.tail(10).sum():.0f}, worst 20 {s.tail(20).sum():.0f}; median {s.median():.1f}")
    return s


pc = conc(F.groupby("coin")["usd"].sum(), "A1 by coin")
print(pc.head(10).round(0).to_string())
print(pc.tail(6).round(0).to_string())
pe = conc(F.groupby("ep")["usd"].sum(), "A2 by episode")
print(pe.head(12).round(0).to_string())
print(pe.tail(8).round(0).to_string())
g = F.groupby("month").agg(fills=("usd", "size"), usd=("usd", "sum"), eps=("ep", "nunique"), coins=("coin", "nunique"), to_neg=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x < 0)].sum()))
print("A3 by month of the fill\n", g.round(0).to_string())
# months without the best episode / coin of the month
print("A3b month usd without its best 3 episodes:", F.groupby(["month", "ep"])["usd"].sum().groupby(level=0).apply(lambda x: round(x.sum() - x.nlargest(3).sum())).to_dict())

print("B1 by rung\n", F.groupby("rung").agg(fills=("usd", "size"), usd=("usd", "sum"), wins=("usd", lambda x: (x > 0).sum()), win_usd=("usd", lambda x: x[x > 0].sum()), to_n=("to", "sum"),
                                              to_neg_usd=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x < 0)].sum()), med_pct=("pct_from_centre", "median"), le1=("dur", lambda x: (x <= 1).sum()), le1_usd=("usd", lambda x: x[F.loc[x.index, "dur"] <= 1].sum())).round(1).to_string())
print("B2 by side\n", F.groupby("side").agg(fills=("usd", "size"), usd=("usd", "sum"), coins_up=("usd", lambda x: 0)).round(0).to_string())
print("B3 by exit kind\n", F.groupby("exit_kind").agg(fills=("usd", "size"), usd=("usd", "sum"), pos=("usd", lambda x: x[x > 0].sum()), neg=("usd", lambda x: x[x <= 0].sum())).round(0).to_string())
print("B4 pct_from_centre of the fill (abs %), quantiles:", F["pct_from_centre"].abs().quantile([.1, .25, .5, .75, .9]).round(2).to_dict())
b = pd.cut(F["pct_from_centre"].abs(), [0, .5, 1, 2, 3, 5, 10, 100])
print(F.groupby(b, observed=True).agg(fills=("usd", "size"), usd=("usd", "sum"), to_neg=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x < 0)].sum()), le1_usd=("usd", lambda x: x[F.loc[x.index, "dur"] <= 1].sum())).round(0).to_string())

# distance of the fill to the nearest catalogue wick extreme of the coin
E = pd.read_csv(f"{D}/setups/events.csv", usecols=["sym", "tx_ms", "side", "minute", "half_s", "depth_c"])
out = []
for coin, gf in F.groupby("coin"):
    ev = E[E.sym == coin].sort_values("tx_ms")
    tx = ev["tx_ms"].to_numpy(float)
    sdv = ev["side"].to_numpy()
    t = gf["t_in_ms"].to_numpy()
    if len(tx) == 0:
        out.append(pd.DataFrame(dict(i=gf.index, dt=np.nan, same=False, since=np.nan)))
        continue
    j = np.searchsorted(tx, t)
    jl, jr = np.clip(j - 1, 0, len(tx) - 1), np.clip(j, 0, len(tx) - 1)
    dl, dr = t - tx[jl], t - tx[jr]
    use_r = np.abs(dr) < np.abs(dl)
    dt = np.where(use_r, dr, dl) / 1000.0
    sside = np.where(use_r, sdv[jr], sdv[jl])
    since = np.where(j > 0, (t - tx[jl]) / 1000.0, np.nan)
    out.append(pd.DataFrame(dict(i=gf.index, dt=dt, same=sside == gf["sd"].to_numpy(), since=since)))
o = pd.concat(out).set_index("i")
F["dt"], F["same"], F["since"] = o["dt"], o["same"], o["since"]
bins = [-1e9, -3600, -600, -60, -2, 2, 60, 600, 3600, 6 * 3600, 1e9]
lab = ["> 1 h before", "10-60 min before", "1-10 min before", "2-60 s before", "within 2 s", "2-60 s after", "1-10 min after", "10-60 min after", "1-6 h after", "> 6 h after"]
F["wb"] = pd.cut(F["dt"], bins, labels=lab)
print("C1 fills by the time from the NEAREST catalogue wick extreme of the coin (either side)\n",
      F.groupby("wb", observed=True).agg(fills=("usd", "size"), usd=("usd", "sum"), same_side=("same", "sum"), wins=("usd", lambda x: (x > 0).sum()), to_neg=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x < 0)].sum()), coins=("coin", "nunique"), eps=("ep", "nunique")).round(0).to_string())
near = F["dt"].abs() <= 60
print(f"C2 fills within 60 s of a catalogue wick extreme: {near.sum()} usd {F.usd[near].sum():.0f} (same side {(near & F.same).sum()} usd {F.usd[near & F.same].sum():.0f}; other side {(near & ~F.same).sum()} usd {F.usd[near & ~F.same].sum():.0f}); "
      f"within 10 min: {(F.dt.abs() <= 600).sum()} usd {F.usd[F.dt.abs() <= 600].sum():.0f}; farther than 10 min: {(F.dt.abs() > 600).sum()} usd {F.usd[F.dt.abs() > 600].sum():.0f}; farther than 1 h: {(F.dt.abs() > 3600).sum()} usd {F.usd[F.dt.abs() > 3600].sum():.0f}")
far = F[F.dt.abs() > 600]
print("C3 far (> 10 min) fills by rung\n", far.groupby("rung").agg(fills=("usd", "size"), usd=("usd", "sum")).round(0).to_string())
print("C3b near (<= 60 s) fills by rung\n", F[near].groupby("rung").agg(fills=("usd", "size"), usd=("usd", "sum"), le1=("dur", lambda x: (x <= 1).sum())).round(0).to_string())
x = far.groupby("coin")["usd"].sum()
y = F[F.dt.abs() <= 600].groupby("coin")["usd"].sum()
print(f"C4 coins: far-from-wick money up {int((x > 0).sum())} / down {int((x <= 0).sum())}; at-the-wick (<= 10 min) money up {int((y > 0).sum())} / down {int((y <= 0).sum())} of {len(y)} coins with such a fill")
xe, ye = far.groupby("ep")["usd"].sum(), F[F.dt.abs() <= 600].groupby("ep")["usd"].sum()
print(f"C4b episodes: far up {int((xe > 0).sum())} / down {int((xe <= 0).sum())}; at the wick up {int((ye > 0).sum())} / down {int((ye <= 0).sum())}")
print("C5 return time of the wins, at the wick (<= 60 s) vs far (> 10 min):")
for nm, m in (("<= 60 s of a wick", near), ("> 10 min from a wick", F.dt.abs() > 600)):
    w = F[m & (F.usd > 0)]
    print(f"  {nm}: wins {len(w)} +{w.usd.sum():.0f}; <= 1 s {int((w.dur <= 1).sum())} +{w.usd[w.dur <= 1].sum():.0f}; 1-10 s {int(((w.dur > 1) & (w.dur <= 10)).sum())} +{w.usd[(w.dur > 1) & (w.dur <= 10)].sum():.0f}; "
          f"10-600 s {int(((w.dur > 10) & ~w.to).sum())} +{w.usd[(w.dur > 10) & ~w.to].sum():.0f}; at the time-out {int(w.to.sum())} +{w.usd[w.to].sum():.0f}; tails (time-out < 0) {int((F[m].to & (F[m].usd < 0)).sum())} {F[m].usd[F[m].to & (F[m].usd < 0)].sum():.0f}")

# the 600-s hold per episode
ep = F.groupby("ep").agg(usd=("usd", "sum"), fills=("usd", "size"), to_pos=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x > 0)].sum()), to_neg=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x <= 0)].sum()),
                         slow=("usd", lambda x: x[(~F.loc[x.index, "to"]) & (F.loc[x.index, "dur"] > 10)].sum()), fast=("usd", lambda x: x[(~F.loc[x.index, "to"]) & (F.loc[x.index, "dur"] <= 10)].sum()))
ep["hold"] = ep.slow + ep.to_pos + ep.to_neg
print(f"D1 per episode, money that exists only because of the hold beyond 10 s (slow maker wins + time-out exits above zero + time-out exits below zero): episodes {len(ep)}; hold part > 0 on {int((ep.hold > 0).sum())} (+{ep.hold[ep.hold > 0].sum():.0f}), < 0 on {int((ep.hold < 0).sum())} ({ep.hold[ep.hold < 0].sum():.0f}), = 0 on {int((ep.hold == 0).sum())}; "
      f"sum slow wins +{ep.slow.sum():.0f}, time-out above zero +{ep.to_pos.sum():.0f}, time-out below zero {ep.to_neg.sum():.0f}, fast (<= 10 s) part {ep.fast.sum():.0f}")
print(f"D1b episodes with a tail money (time-out < 0): {int((ep.to_neg < 0).sum())}; of them with slow wins too: {int(((ep.to_neg < 0) & (ep.slow > 0)).sum())}; episodes with slow wins and no time-out loss: {int(((ep.to_neg == 0) & (ep.slow > 0)).sum())} (+{ep.slow[(ep.to_neg == 0)].sum():.0f}); "
      f"fast part alone > 0 on {int((ep.fast > 0).sum())} episodes")
t = ep.sort_values("to_neg")
print("D1c the 10 episodes with the largest time-out loss:\n", t.head(10).round(0).to_string())
cs = t.to_neg.cumsum()
print(f"D1d time-out loss {t.to_neg.sum():.0f}: the worst 10 episodes {t.to_neg.head(10).sum():.0f}, 20 {t.to_neg.head(20).sum():.0f}, 50 {t.to_neg.head(50).sum():.0f}, 100 {t.to_neg.head(100).sum():.0f}")
cf_ = F.groupby("coin").agg(usd=("usd", "sum"), to_neg=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x <= 0)].sum()), slow=("usd", lambda x: x[(~F.loc[x.index, "to"]) & (F.loc[x.index, "dur"] > 10)].sum()), to_pos=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x > 0)].sum()),
                            fast=("usd", lambda x: x[(~F.loc[x.index, "to"]) & (F.loc[x.index, "dur"] <= 10)].sum()), wins=("usd", lambda x: (x > 0).sum()), w1=("usd", lambda x: ((x > 0) & (F.loc[x.index, "dur"] <= 1)).sum()))
cf_["hold"] = cf_.slow + cf_.to_pos + cf_.to_neg
print(f"D2 per coin: the hold part (beyond 10 s) > 0 on {int((cf_.hold > 0).sum())} coins (+{cf_.hold[cf_.hold > 0].sum():.0f}), < 0 on {int((cf_.hold < 0).sum())} ({cf_.hold[cf_.hold < 0].sum():.0f}); fast part > 0 on {int((cf_.fast > 0).sum())} coins, sum {cf_.fast.sum():.0f}; "
      f"coins where >= half of the wins return within 1 s: {int((cf_.w1 >= 0.5 * cf_.wins).sum())} of {len(cf_)}; coins with fast > hold: {int((cf_.fast > cf_.hold).sum())}")

# the exit rules per episode and per coin (the stored episode files)
print("E1 exit rules: per episode and per coin (rule - base), split by the sign of the base episode")
for fn in sorted(glob.glob(f"{D}/levers/exit-family/*-episodes.csv")):
    R = pd.read_csv(fn)
    nm = fn.replace("\\", "/").split("/")[-1][:60]
    up, dn = R[R.delta_usd > 0], R[R.delta_usd < 0]
    bc = R.groupby("coin").agg(d=("delta_usd", "sum"), b=("base_usd", "sum"), r=("rule_usd", "sum"))
    bu, bd = R[R.base_usd > 0], R[R.base_usd <= 0]
    print(f"  {nm}: eps changed {len(R)}; better {len(up)} +{up.delta_usd.sum():.0f} / worse {len(dn)} {dn.delta_usd.sum():.0f}; on base-up episodes {bu.delta_usd.sum():.0f} ({len(bu)}), on base-down/zero {bd.delta_usd.sum():.0f} ({len(bd)}); "
          f"coins better {int((bc.d > 0).sum())} +{bc.d[bc.d > 0].sum():.0f} / worse {int((bc.d < 0).sum())} {bc.d[bc.d < 0].sum():.0f}; coins up under the rule {int((bc.r > 0).sum())} / down {int((bc.r < 0).sum())}; "
          f"rule fills {int(R.rule_fills.sum())} vs base {int(R.base_fills.sum())}; episodes with rule_fills = 0 and base fills: {int(((R.rule_fills == 0) & (R.base_fills > 0)).sum())} (base {R.base_usd[(R.rule_fills == 0) & (R.base_fills > 0)].sum():.0f}); "
          f"episodes with base_fills = 0 and rule fills: {int(((R.base_fills == 0) & (R.rule_fills > 0)).sum())} (rule {R.rule_usd[(R.base_fills == 0) & (R.rule_fills > 0)].sum():.0f})")

# same-fill reading per coin (the changed fills of the rules stored in the repository)
print("E2 same-fill per coin (changed fills)")
for fn in sorted(glob.glob(f"{D}/levers/exit-family/*-fills-changed.csv.gz")):
    C = pd.read_csv(fn)
    nm = fn.replace("\\", "/").split("/")[-1][:50]
    S = C[C.same_fill == "yes"]
    print(f"  {nm}: rows {len(C)}; same fill {len(S)} delta {S.delta_usd.sum():.0f} (base tails {S.delta_usd[S.base_vessel == 'tail'].sum():.0f} on {int((S.base_vessel == 'tail').sum())}, base wins {S.delta_usd[S.base_vessel == 'win'].sum():.0f} on {int((S.base_vessel == 'win').sum())}); "
          f"not same: base only {int(((C.same_fill != 'yes') & C.base_usd.notna() & C.rule_usd.isna()).sum())} usd {C.base_usd[(C.same_fill != 'yes') & C.rule_usd.isna()].sum():.0f}; rule only {int(((C.same_fill != 'yes') & C.rule_usd.notna() & C.base_usd.isna()).sum())} usd {C.rule_usd[(C.same_fill != 'yes') & C.base_usd.isna()].sum():.0f}")
    pcs = S.groupby("coin").agg(net=("delta_usd", "sum"), tails=("delta_usd", lambda x: x[S.loc[x.index, "base_vessel"] == "tail"].sum()), wins=("delta_usd", lambda x: x[S.loc[x.index, "base_vessel"] == "win"].sum()))
    print(f"    per coin, same fills only: net > 0 on {int((pcs.net > 0).sum())} coins (+{pcs.net[pcs.net > 0].sum():.0f}), < 0 on {int((pcs.net < 0).sum())} ({pcs.net[pcs.net < 0].sum():.0f}); coins where the tails cut exceed the wins lost: {int((pcs.tails > -pcs.wins).sum())} of {len(pcs)}")
    pr = S.groupby("rung").agg(n=("delta_usd", "size"), net=("delta_usd", "sum"), tails=("delta_usd", lambda x: x[S.loc[x.index, "base_vessel"] == "tail"].sum()), wins=("delta_usd", lambda x: x[S.loc[x.index, "base_vessel"] == "win"].sum()))
    print("    same fills by rung:", pr.round(0).to_dict("index"))
    if "coin_p90_s" in C:
        q = C.drop_duplicates(["coin", "window_ms"])
        print(f"    coin p50 s over windows: at the 1-s floor {int((q.coin_p50_s <= 1.0).sum())} of {len(q)}, median {q.coin_p50_s.median():.1f}, p90 of it {q.coin_p50_s.quantile(.9):.1f}; coin p90 s: median {q.coin_p90_s.median():.1f}, quartiles {q.coin_p90_s.quantile(.25):.1f} / {q.coin_p90_s.quantile(.75):.1f}, at 600 s (no rule) {int((q.coin_p90_s >= 600).sum())}, at the floor {int((q.coin_p90_s <= 1.0).sum())}")

# ---------------------------------------------------------------- second pass
print("\nX1 fills within 2 s of a catalogue wick extreme (the limit at the wick itself)")
N2 = F[F.dt.abs() <= 2]
w = N2[N2.usd > 0]
print(f"  fills {len(N2)} usd {N2.usd.sum():.0f} coins {N2.coin.nunique()} (up {int((N2.groupby('coin').usd.sum() > 0).sum())} / down {int((N2.groupby('coin').usd.sum() <= 0).sum())}) episodes {N2.ep.nunique()} (up {int((N2.groupby('ep').usd.sum() > 0).sum())} / down {int((N2.groupby('ep').usd.sum() <= 0).sum())}); same side {int(N2.same.sum())}; before the extreme {int((N2.dt < 0).sum())} at / after {int((N2.dt >= 0).sum())}")
print(f"  wins {len(w)} +{w.usd.sum():.0f}: <= 1 s {int((w.dur <= 1).sum())} +{w.usd[w.dur <= 1].sum():.0f}; 1-10 s {int(((w.dur > 1) & (w.dur <= 10)).sum())} +{w.usd[(w.dur > 1) & (w.dur <= 10)].sum():.0f}; 10-60 s {int(((w.dur > 10) & (w.dur <= 60)).sum())} +{w.usd[(w.dur > 10) & (w.dur <= 60)].sum():.0f}; "
      f"60-600 s {int(((w.dur > 60) & ~w.to).sum())} +{w.usd[(w.dur > 60) & ~w.to].sum():.0f}; at the time-out {int(w.to.sum())} +{w.usd[w.to].sum():.0f}; losses {int((N2.usd <= 0).sum())} {N2.usd[N2.usd <= 0].sum():.0f}")
print("  by rung:", N2.groupby("rung").agg(n=("usd", "size"), usd=("usd", "sum")).round(0).to_dict("index"))
print("  by month:", N2.groupby("month").usd.sum().round(0).to_dict())
t3 = N2.groupby("coin").usd.sum().sort_values(ascending=False)
print(f"  best 3 coins {t3.head(3).round(0).to_dict()} = {t3.head(3).sum():.0f}; best 10 {t3.head(10).sum():.0f}")
# catalogue wicks inside the armed time of an episode with a fill: caught or not is not in the tables; the fills' own episodes
eps_near = F[F.dt.abs() <= 60].groupby("ep").usd.sum()
print(f"  episodes with a fill within 60 s of a wick: {len(eps_near)} of {F.ep.nunique()}, money of those fills {eps_near.sum():.0f}")

print("X2 hours since the last catalogue wick extreme BEFORE the fill")
hb = pd.cut(F["since"] / 3600.0, [-1, 2 / 3600, 1 / 60, 1, 3, 6, 12, 24, 1e9], labels=["<= 2 s", "2-60 s", "1-60 min", "1-3 h", "3-6 h", "6-12 h", "12-24 h", "> 24 h"])
print(F.groupby(hb, observed=True).agg(fills=("usd", "size"), usd=("usd", "sum"), tails=("usd", lambda x: x[(F.loc[x.index, "to"]) & (x < 0)].sum()), coins=("coin", "nunique"), eps=("ep", "nunique"),
                                       eps_up=("usd", lambda x: 0)).round(0).to_string())
for nm, m in (("<= 1 h", F.since <= 3600), ("1-6 h", (F.since > 3600) & (F.since <= 6 * 3600)), ("6-24 h", (F.since > 6 * 3600) & (F.since <= 86400)), ("> 24 h", F.since > 86400)):
    s = F[m].groupby("coin").usd.sum()
    e = F[m].groupby("ep").usd.sum()
    mo = F[m].groupby("month").usd.sum()
    print(f"  since the last wick {nm}: fills {int(m.sum())} usd {F.usd[m].sum():.0f}; coins up {int((s > 0).sum())} / down {int((s <= 0).sum())}; episodes up {int((e > 0).sum())} / down {int((e <= 0).sum())}; months up {int((mo > 0).sum())} / down {int((mo <= 0).sum())}; best 3 coins {s.nlargest(3).sum():.0f}")

print("X3 stops against the coin's own ladder (rung depths in sigma of the fill's window), one row per window")
Wn = F.drop_duplicates(["coin", "window_ms"])[["r0", "r1", "r2", "r3", "r4", "sg0", "c0"]].dropna()
print(f"  windows {len(Wn)}; median rung depths in sigma {Wn[['r0', 'r1', 'r2', 'r3', 'r4']].median().round(1).tolist()}; sigma in bps of the centre median {(Wn.sg0 / Wn.c0 * 1e4).median():.1f}; rung 1 in % of the centre median {(Wn.r0 * Wn.sg0 / Wn.c0 * 100).median():.2f}, rung 5 {(Wn.r4 * Wn.sg0 / Wn.c0 * 100).median():.2f}")
for K in (4, 8, 16):
    print(f"  hard stop {K} sigma past the fill: above (inside) rung 2 on {int((Wn.r0 + K < Wn.r1).sum())} windows for rung 1; rung-1 stop inside the ladder (shallower than rung 5) on {int((Wn.r0 + K < Wn.r4).sum())} of {len(Wn)}; rung-3 stop inside the ladder on {int((Wn.r2 + K < Wn.r4).sum())}")
for k in (1, 2):
    print(f"  price stop {k} x the fill's distance: rung-1 stop shallower than rung 5 on {int(((1 + k) * Wn.r0 < Wn.r4).sum())} of {len(Wn)} windows, shallower than rung 3 on {int(((1 + k) * Wn.r0 < Wn.r2).sum())}; rung-2 stop shallower than rung 5 on {int(((1 + k) * Wn.r1 < Wn.r4).sum())}")
print(f"  the moving gate of item 4 (60-s range >= 30 / 60 sigma): rung 1 is shallower than 30 sigma on {int((Wn.r0 < 30).sum())} of {len(Wn)} windows, rung 5 shallower than 30 sigma on {int((Wn.r4 < 30).sum())}; rung 1 shallower than 60 sigma on {int((Wn.r0 < 60).sum())}, rung 5 on {int((Wn.r4 < 60).sum())}")

print("X4 same-fill delta of the stored rules by the distance of the fill to the nearest catalogue wick")
Ek = {c: g.sort_values("tx_ms")["tx_ms"].to_numpy(float) for c, g in E.groupby("sym")}


def wick_dt(C):
    out = np.full(len(C), np.nan)
    for coin, gf in C.groupby("coin"):
        tx = Ek.get(coin)
        if tx is None or not len(tx):
            continue
        t = gf["t_in_ms"].to_numpy()
        j = np.searchsorted(tx, t)
        jl, jr = np.clip(j - 1, 0, len(tx) - 1), np.clip(j, 0, len(tx) - 1)
        out[C.index.get_indexer(gf.index)] = np.minimum(np.abs(t - tx[jl]), np.abs(t - tx[jr])) / 1000.0
    return out


for fn in sorted(glob.glob(f"{D}/levers/exit-family/*-fills-changed.csv.gz")):
    C = pd.read_csv(fn).reset_index(drop=True)
    nm = fn.replace("\\", "/").split("/")[-1][:50]
    C["wd"] = wick_dt(C)
    S = C[C.same_fill == "yes"]
    for lab_, m in (("<= 2 s of a wick", S.wd <= 2), ("2-60 s", (S.wd > 2) & (S.wd <= 60)), ("1-10 min", (S.wd > 60) & (S.wd <= 600)), ("> 10 min", S.wd > 600)):
        s = S[m]
        print(f"  {nm} | {lab_}: same fills changed {len(s)}; base tails {int((s.base_vessel == 'tail').sum())} delta +{s.delta_usd[s.base_vessel == 'tail'].sum():.0f}; base wins {int((s.base_vessel == 'win').sum())} delta {s.delta_usd[s.base_vessel == 'win'].sum():.0f} (became <= 0: {int(((s.base_vessel == 'win') & (s.rule_usd <= 0)).sum())}); net {s.delta_usd.sum():.0f}")
    ro = C[(C.same_fill != "yes") & C.base_usd.isna()]
    print(f"    rule-only fills: {len(ro)} usd {ro.rule_usd.sum():.0f}; of them within 60 s after a same-rung rule exit: not in the table; by wick distance <= 60 s {int((ro.wd <= 60).sum())} usd {ro.rule_usd[ro.wd <= 60].sum():.0f}, > 10 min {int((ro.wd > 600).sum())} usd {ro.rule_usd[ro.wd > 600].sum():.0f}")
    bo = C[(C.same_fill != "yes") & C.rule_usd.isna()]
    print(f"    base-only fills: {len(bo)} usd {bo.base_usd.sum():.0f}; windows with base-only fills and NO rule fill at all (the variant moved to stand aside or to a variant that did not fill): {bo[~bo.window_ms.isin(C[C.rule_usd.notna()].window_ms)].window_ms.nunique()} windows, {int((~bo.window_ms.isin(C[C.rule_usd.notna()].window_ms)).sum())} fills usd {bo.base_usd[~bo.window_ms.isin(C[C.rule_usd.notna()].window_ms)].sum():.0f}")

print("X5 does a coin keep its sign under a clock rule (delta of its changed episodes, earlier half against later half, coins with >= 4 changed episodes)")
for num in ("26", "28", "29", "31", "39", "44"):
    fn = glob.glob(f"{D}/levers/exit-family/{num}-*-episodes.csv")[0]
    R = pd.read_csv(fn)
    R["start"] = R["episode"].str.split("|").str[1].astype(int)
    same = diff = 0
    uu = ud = du = dd = 0
    for coin, gcoin in R.sort_values("start").groupby("coin"):
        if len(gcoin) < 4:
            continue
        h = len(gcoin) // 2
        a, b_ = gcoin.delta_usd.iloc[:h].sum(), gcoin.delta_usd.iloc[h:].sum()
        if a > 0 and b_ > 0:
            uu += 1
        elif a > 0:
            ud += 1
        elif b_ > 0:
            du += 1
        else:
            dd += 1
    print(f"  rule {num}: coins {uu + ud + du + dd}: better in both halves {uu}, better then worse {ud}, worse then better {du}, worse in both {dd}; of the coins better in the earlier half the later half is better on {uu} of {uu + ud}, of the coins worse earlier on {du} of {du + dd}")

print("X6 every lever row: the delta in the changed episodes whose fill COUNT is the same against those whose fill set changed (the variant of the window re-chosen on the lever's history money, or re-entries)")
for fn in sorted(glob.glob(f"{D}/levers/lever-*-episodes.csv")):
    R = pd.read_csv(fn)
    if "lever_fills" not in R:
        continue
    same = R.base_fills == R.lever_fills
    z1, z2 = (R.base_fills > 0) & (R.lever_fills == 0), (R.base_fills == 0) & (R.lever_fills > 0)
    print(f"  {fn.replace(chr(92), '/').split('/')[-1][6:46]:40s} changed eps {len(R):4d} delta {R.delta.sum():8.0f} | same fill count {int(same.sum()):4d} eps {R.delta[same].sum():8.0f} | other {int((~same).sum()):4d} eps {R.delta[~same].sum():8.0f} | "
          f"fills only in the base {int(z1.sum()):3d} eps {R.delta[z1].sum():7.0f} | only under the lever {int(z2.sum()):3d} eps {R.delta[z2].sum():7.0f} | fills {int(R.base_fills.sum())} -> {int(R.lever_fills.sum())}")
