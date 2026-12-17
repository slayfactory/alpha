#!/usr/bin/env python3
"""TK-1125 wick-only v3, lever 1 (the exit decided by the return reaction): the tables of the `agg` stage. One row per COIN; no total is a headline: the headline is a COUNT OF COINS on the bars of the critic record
(`docs/research/reviews/tk1125-critic-2026-12-17-wick-v2.md`): (i) the row up / down on its own coin, (ii) against the base's fills at the same depth (>= 38 sigma) on the same episodes, (iii) against the v2 exit (rule a) on exactly the
same fills; the shuffle null: 1 000 draws of k random fills of the coin cut at a random time of their own holding time (k = the fills the rule cut on that coin), the count of coins is compared with the null's p95; the same
for the last two months (fills from 14.09.2026).
Usage: python wick_v3.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir> <v2 kb dir (fills.csv.gz)>"""
import datetime as dt
import os
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_only_agg as wa
import wick_v3 as w3
from coin_fit import POS, DAY_MS, EPOCH

N_DRAWS = 1000
SEED = 11250
DEEP = 38.0                                                           # the critic's cut for the base's deep fills (sigma)
M2_START = float((dt.date(2026, 9, 14) - EPOCH).days * DAY_MS)       # the last two months: 14.09.2026 .. 13.11.2026
RULES_REACT = w3.RK[1:]
CUT_HOW = (7, 8, 9)
EPS = 0.005                                                           # $: a coin is above / below when the difference is more than half a cent


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=list(z["fcols"]))
    W = pd.DataFrame(z["W"], columns=list(z["wcols"]))
    for c in ("coin", "setting", "vid", "rung"):
        F[c] = F[c].astype(int)
    for k in w3.RK:
        F[f"usd_{k}"] = F[f"net_{k}"] * POS / 1e4
    return F, W, z["RN"]


def reconcile(F, v2):
    """Rule a of this run against the stored v2 fills of the same rows (settings 1 .. 11 are the v2 rule-a block) and the base setting of v2 against the 8 533 of the levers base."""
    a = v2[v2["setting"].between(1, w3.NB_ROWS)].copy()
    key = ["coin", "setting", "sd", "rung", "t_in"]
    m = F[key + ["t_out_a", "net_a"]].merge(a[key + ["t_out", "net"]], on=key, how="outer", indicator=True)
    both = m[m["_merge"] == "both"]
    rows = [dict(item="v2 fills of the rule-a block (settings 1 .. 11)", n=len(a), usd=float(a["net"].sum() * POS / 1e4)),
            dict(item="this run, rule a", n=len(F), usd=float(F["usd_a"].sum())),
            dict(item="matched on (coin, row, side, rung, entry time)", n=len(both), usd=float(both["net_a"].sum() * POS / 1e4)),
            dict(item="only in this run", n=int((m["_merge"] == "left_only").sum()), usd=float(m.loc[m["_merge"] == "left_only", "net_a"].sum() * POS / 1e4)),
            dict(item="only in v2", n=int((m["_merge"] == "right_only").sum()), usd=float(m.loc[m["_merge"] == "right_only", "net"].sum() * POS / 1e4)),
            dict(item="max |net bps difference| over the matched", n=len(both), usd=float((both["net_a"] - both["net"]).abs().max()) if len(both) else np.nan),
            dict(item="max |exit time difference| ms over the matched", n=len(both), usd=float((both["t_out_a"] - both["t_out"]).abs().max()) if len(both) else np.nan)]
    return pd.DataFrame(rows)


def coin_tables(Fh, RNh, B, rng):
    """Fh = the headline-row fills of one period (DataFrame, one row per fill), RNh = their random-cut nets (n, N_DRAWS), B = the base fills of the same episodes. -> (per-coin DataFrame, per-coin null arrays)."""
    rows, det = [], {}
    pos = np.arange(len(Fh))
    Bg = {s: g for s, g in B.groupby("sym")}
    for sym, g in Fh.groupby("sym"):
        ix = pos[Fh["sym"].to_numpy() == sym]
        n = len(ix)
        ua = Fh["usd_a"].to_numpy()[ix]
        Dm = RNh[ix].astype(np.float64) * POS / 1e4 - ua[:, None]
        rank = rng.random((n, N_DRAWS)).argsort(axis=0).argsort(axis=0)
        bg = Bg.get(sym)
        deep = bg[bg["d_sig"] >= DEEP] if bg is not None else None
        r = dict(coin=sym, episodes=int(g["k"].nunique()), fills=n, usd_a=float(ua.sum()), eps_up_a=int((g.groupby("k")["usd_a"].sum() > EPS).sum()),
                 base_fills=0 if bg is None else len(bg), base_usd=0.0 if bg is None else float(bg["usd"].sum()),
                 base_deep_fills=0 if deep is None else len(deep), base_deep_usd=0.0 if deep is None else float(deep["usd"].sum()))
        det[sym] = {}
        for key in RULES_REACT:
            ur = Fh[f"usd_{key}"].to_numpy()[ix]
            k = int(Fh[f"how_{key}"].isin(CUT_HOW).to_numpy()[ix].sum())
            dl_d = (Dm * (rank < k)).sum(axis=0) if k else np.zeros(N_DRAWS)
            cutm = Fh[f"how_{key}"].isin(CUT_HOW).to_numpy()[ix]
            dt_d = (Dm * cutm[:, None]).sum(axis=0) if k else np.zeros(N_DRAWS)             # the SAME fills the rule cut, cut at a random time of their own holding time
            d_obs = float(ur.sum() - ua.sum())
            r.update({f"{key}_cuts": k, f"{key}_usd": float(ur.sum()), f"{key}_delta": d_obs, f"{key}_null_p5": float(np.percentile(dl_d, 5)), f"{key}_null_p50": float(np.percentile(dl_d, 50)),
                      f"{key}_null_p95": float(np.percentile(dl_d, 95)), f"{key}_null_share_ge": float((dl_d >= d_obs - 1e-9).mean()) if k else np.nan})
            det[sym][key] = (dl_d, d_obs, k, float(ua.sum()), float(r["base_deep_usd"]), dt_d)
            r[f"{key}_tnull_p50"] = float(np.percentile(dt_d, 50))
            r[f"{key}_tnull_share_ge"] = float((dt_d >= d_obs - 1e-9).mean()) if k else np.nan
        rows.append(r)
    T = pd.DataFrame(rows).sort_values(["fills", "coin"], ascending=[False, True]).reset_index(drop=True)
    return T, det


def pc(a):
    return float(np.percentile(a, 5)), float(np.percentile(a, 50)), float(np.percentile(a, 95))


def counts(T, det):
    """Per rule: the counts of coins and their shuffle null (headline = beat the v2 exit on the same fills)."""
    out = []
    coins = list(det)
    for key in RULES_REACT:
        d = {c: det[c][key] for c in coins}
        cut_coins = [c for c in coins if d[c][2] > 0]
        beat = np.zeros(N_DRAWS, int)
        beat_t = np.zeros(N_DRAWS, int)
        below_t = np.zeros(N_DRAWS, int)
        below = np.zeros(N_DRAWS, int)
        up = np.zeros(N_DRAWS, int)
        bdeep = np.zeros(N_DRAWS, int)
        obs_beat = obs_below = obs_up = obs_bdeep = 0
        own_above = 0
        for c in coins:
            dl, d_obs, k, ua, bd, dt = d[c]
            beat_t += dt > EPS
            below_t += dt < -EPS
            beat += dl > EPS
            below += dl < -EPS
            up += (ua + dl) > EPS
            bdeep += (ua + dl) > bd + EPS
            obs_beat += d_obs > EPS
            obs_below += d_obs < -EPS
            obs_up += (ua + d_obs) > EPS
            obs_bdeep += (ua + d_obs) > bd + EPS
            if k and d_obs > np.percentile(dl, 95):
                own_above += 1
        ua_up = int((T["usd_a"] > EPS).sum())
        ua_bdeep = int((T["usd_a"] > T["base_deep_usd"] + EPS).sum())
        r = dict(rule=key, coins=len(coins), coins_with_cuts=len(cut_coins), fills=int(T["fills"].sum()), cuts=int(T[f"{key}_cuts"].sum()),
                 beat_a=obs_beat, below_a=obs_below, equal_a=len(coins) - obs_beat - obs_below,
                 beat_null_p5=pc(beat)[0], beat_null_p50=pc(beat)[1], beat_null_p95=pc(beat)[2], beat_draws_ge=int((beat >= obs_beat).sum()),
                 below_null_p5=pc(below)[0], below_null_p50=pc(below)[1], below_null_p95=pc(below)[2],
                 beat_tnull_p5=pc(beat_t)[0], beat_tnull_p50=pc(beat_t)[1], beat_tnull_p95=pc(beat_t)[2], beat_tnull_draws_ge=int((beat_t >= obs_beat).sum()), below_tnull_p50=pc(below_t)[1], below_tnull_draws_ge=int((below_t <= obs_below).sum()),
                 coins_above_own_p95=own_above, up_a=ua_up, up=obs_up, up_null_p5=pc(up)[0], up_null_p50=pc(up)[1], up_null_p95=pc(up)[2], up_draws_ge=int((up >= obs_up).sum()),
                 beat_base_deep_a=ua_bdeep, beat_base_deep=obs_bdeep, bdeep_null_p5=pc(bdeep)[0], bdeep_null_p50=pc(bdeep)[1], bdeep_null_p95=pc(bdeep)[2], bdeep_draws_ge=int((bdeep >= obs_bdeep).sum()))
        r["beat_above_p95"] = bool(r["beat_a"] > r["beat_null_p95"])
        out.append(r)
    return pd.DataFrame(out)


def cut_effects(Fh):
    """Per rule, the cut fills (how 7 / 8 / 9) of the headline row: how many, the holding time to the cut, the cut against rule a fill by fill (better / worse / equal), and by what rule a would have done with the fill (a win / a loss)."""
    rows = []
    for key in RULES_REACT:
        m = Fh[f"how_{key}"].isin(CUT_HOW)
        g = Fh[m]
        r = dict(rule=key, cuts=int(m.sum()), share_of_fills=float(m.mean()) if len(Fh) else np.nan)
        if len(g):
            hold = (g[f"t_out_{key}"] - g["t_in"]) / 1000.0
            d = g[f"usd_{key}"] - g["usd_a"]
            r.update(hold_p50_s=float(hold.median()), hold_p90_s=float(hold.quantile(0.9)), cut_better=int((d > EPS).sum()), cut_worse=int((d < -EPS).sum()), cut_equal=int((d.abs() <= EPS).sum()),
                     a_win_n=int((g["usd_a"] > EPS).sum()), a_win_delta=float(d[g["usd_a"] > EPS].sum()), a_loss_n=int((g["usd_a"] <= EPS).sum()), a_loss_delta=float(d[g["usd_a"] <= EPS].sum()),
                     a_end_of_tape_n=int((g["how_a"] == 3).sum()), a_end_of_tape_delta=float(d[g["how_a"] == 3].sum()))
        rows.append(r)
    return pd.DataFrame(rows)


def rows_by_rule(F, sym_of_ix=None):
    """For every row of the block (11 rows) and every rule: the coins with fills, coins up, coins above / below rule a on the same fills (counts only, no null)."""
    out = []
    for sid, g in F.groupby("setting"):
        c = g.groupby("sym")[[f"usd_{k}" for k in w3.RK]].sum()
        for key in RULES_REACT:
            d = c[f"usd_{key}"] - c["usd_a"]
            cuts = g[g[f"how_{key}"].isin(CUT_HOW)].groupby("sym").size()
            out.append(dict(setting=sid, setting_name=w3.S3[sid - 1]["name"], rule=key, coins=len(c), coins_up=int((c[f"usd_{key}"] > EPS).sum()), coins_up_a=int((c["usd_a"] > EPS).sum()),
                            beat_a=int((d > EPS).sum()), below_a=int((d < -EPS).sum()), equal_a=int((d.abs() <= EPS).sum()), coins_with_cuts=len(cuts), cuts=int(cuts.sum()), fills=len(g)))
    return pd.DataFrame(out)


def sign_p_loss(a, b):
    """One-sided binomial p (p = 1/2) of at most `a` coins above rule a among the a + b coins that changed."""
    from math import comb
    n = a + b
    return float(sum(comb(n, i) for i in range(0, a + 1)) / 2 ** n) if n else float("nan")


def tables_md(res):
    """The tables of the README: per period and rule the counts of coins (the headline), the shuffle null and the cut effects."""
    out = []
    for tag, (T, C, E) in res.items():
        out.append(f"### {tag}: {len(T)} coins with a headline fill, {int(T['fills'].sum())} fills\n")
        t = pd.DataFrame({"rule": C["rule"], "coins with a cut": C["coins_with_cuts"], "cuts (fills)": C["cuts"],
                          "above rule a / below / equal": [f"{a} / {b} / {c}" for a, b, c in zip(C["beat_a"], C["below_a"], C["equal_a"])],
                          "sign test, p(at most this many above)": [f"{sign_p_loss(a, b):.3f}" for a, b in zip(C["beat_a"], C["below_a"])],
                          "random-cut null of 'above', p5 / p50 / p95 (draws with at least this)": [f"{a:.0f} / {b:.0f} / {c:.0f} ({d})" for a, b, c, d in zip(C["beat_null_p5"], C["beat_null_p50"], C["beat_null_p95"], C["beat_draws_ge"])],
                          "same fills, random time: p5 / p50 / p95 (draws with at least this)": [f"{a:.0f} / {b:.0f} / {c:.0f} ({d})" for a, b, c, d in zip(C["beat_tnull_p5"], C["beat_tnull_p50"], C["beat_tnull_p95"], C["beat_tnull_draws_ge"])],
                          "coins above their own null p95": C["coins_above_own_p95"],
                          "coins up (rule a: " + str(int(C["up_a"].iloc[0])) + ") ; null p95": [f"{a} ; {c:.0f}" for a, c in zip(C["up"], C["up_null_p95"])],
                          "above the base's deep fills (rule a: " + str(int(C["beat_base_deep_a"].iloc[0])) + ") ; null p95": [f"{a} ; {c:.0f}" for a, c in zip(C["beat_base_deep"], C["bdeep_null_p95"])]})
        out.append(wa.md_table(t))
        out.append("")
        e = pd.DataFrame({"rule": E["rule"], "cut fills": E["cuts"], "share of the fills": [f"{x:.1%}" for x in E["share_of_fills"]], "hold to the cut p50 / p90, s": [f"{a:.0f} / {b:.0f}" for a, b in zip(E["hold_p50_s"], E["hold_p90_s"])],
                          "cut vs rule a, fill by fill: better / worse": [f"{a} / {b}" for a, b in zip(E["cut_better"], E["cut_worse"])],
                          "rule a would have won: n, $ given up": [f"{a}, {b:.0f}" for a, b in zip(E["a_win_n"], E["a_win_delta"])],
                          "rule a would have lost: n, $ saved": [f"{a}, {b:.0f}" for a, b in zip(E["a_loss_n"], E["a_loss_delta"])]})
        out.append(wa.md_table(e))
        out.append("")
    return "\n".join(out)


def main(argv):
    attrs_path, events_path, watch_path, outd, kb, v2kb = argv[:6]
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    F, W, RN = load(outd)
    assert len(RN) == int((F["setting"] == w3.HEAD_ID).sum())
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    head_pos = np.nonzero((F["setting"] == w3.HEAD_ID).to_numpy())[0]
    F["rn_row"] = -1
    F.loc[F.index[head_pos], "rn_row"] = np.arange(len(head_pos))
    F = wa.prep(F, EV, TX, sym_of, wo.W24_MS)
    v2 = pd.read_csv(f"{v2kb}/fills.csv.gz")
    v2["coin"] = v2["coin"].astype(int)
    rec = reconcile(F, v2)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    res = {}
    for tag, since in (("all", -1.0), ("last-2-months", M2_START)):
        Fp = F[F["t_in"] >= since]
        Fh = Fp[Fp["setting"] == w3.HEAD_ID].reset_index(drop=True)
        RNh = RN[Fp[Fp["setting"] == w3.HEAD_ID]["rn_row"].to_numpy()]
        B = v2[(v2["setting"] == 0) & (v2["t_in"] >= since)]
        eps = set(zip(Fh["sym"], Fh["k"]))
        B = B[[(s, k) in eps for s, k in zip(B["sym"], B["k"])]]
        T, det = coin_tables(Fh, RNh, B, np.random.default_rng(SEED + (1 if since > 0 else 0)))
        C = counts(T, det)
        E = cut_effects(Fh)
        sfx = "" if tag == "all" else "-last-2-months"
        T.to_csv(f"{kb}/per-coin{sfx}.csv", index=False)
        C.assign(period=tag).to_csv(f"{kb}/counts-{tag}.csv", index=False)
        E.assign(period=tag).to_csv(f"{kb}/cut-effects-{tag}.csv", index=False)
        rows_by_rule(Fp).assign(period=tag).to_csv(f"{kb}/rows-by-rule-{tag}.csv", index=False)
        res[tag] = (T, C, E)
        print(f"== {tag}: coins {len(T)}, headline fills {len(Fh)}", flush=True)
        print(C[["rule", "coins", "coins_with_cuts", "cuts", "beat_a", "below_a", "equal_a", "beat_null_p95", "beat_draws_ge", "coins_above_own_p95", "up_a", "up", "up_null_p95", "beat_base_deep_a", "beat_base_deep", "bdeep_null_p95"]].to_string(), flush=True)
        print(E.to_string(), flush=True)
    open(f"{kb}/tables.md", "w", encoding="utf-8").write(tables_md(res))
    pd.DataFrame([dict(key=k, kind=("none" if kd == 0 else {1: "stall", 2: "trail", 3: "tape"}[kd]), parameter=par, reason=why) for k, kd, par, why in w3.RULES]).to_csv(f"{kb}/rules.csv", index=False)
    Wr = W[W["status"] == 0]
    cov = pd.DataFrame([dict(windows_run=len(Wr), headline_x75_set=int(Wr["x75_head_ms"].notna().sum()), headline_x90_set=int(Wr["x90_head_ms"].notna().sum()), headline_g75_set=int(Wr["g75_head"].notna().sum()), g75_p50_sigma=float(np.nanpercentile(Wr["g75_head"], 50)), g90_p50_sigma=float(np.nanpercentile(Wr["g90_head"], 50)),
                             x75_p10_s=float(np.nanpercentile(Wr["x75_head_ms"] / 1000.0, 10)), x75_p50_s=float(np.nanpercentile(Wr["x75_head_ms"] / 1000.0, 50)), x75_p90_s=float(np.nanpercentile(Wr["x75_head_ms"] / 1000.0, 90)),
                             x90_p50_s=float(np.nanpercentile(Wr["x90_head_ms"] / 1000.0, 50)), coins_with_x75=int(Wr[Wr["x75_head_ms"].notna()]["coin"].nunique()), coins=int(Wr["coin"].nunique()))])
    cov.to_csv(f"{kb}/stall-coverage.csv", index=False)
    F.drop(columns=["rn_row", "ep_start"], errors="ignore").to_csv(f"{kb}/fills.csv.gz", index=False)
    W.to_csv(f"{kb}/windows.csv.gz", index=False)
    print(cov.to_string(), flush=True)
    print("agg done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
