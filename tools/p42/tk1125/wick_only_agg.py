"""TK-1125 wick-only ladder v2: the tables of the `agg` stage (see `wick_only.py` for the settings and the five exit rules). One row per COIN; no total is a headline, no average is a result: the headline is a COUNT OF COINS.
Per coin and per exit rule (a no time-out, b75 / b90 the coin's own return time, c1 / c2 the burst has faded): the fills and $ of the headline row (ladder A, 1-s range >= 1.5 sigma), the fills closed by the rule (how 2 / 6) and by the
end of the tape (how 3), beside the stored base and the v1 headline (600-s exit); the null of a random live row of the SAME exit rule per episode (1 000 draws, p5 / p50 / p95); the same for the last two months (fills from 14.09.2026).
Usage: python wick_only.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir> [<v1 kb dir>]"""
import datetime as dt
import os
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
import levers as lv
import levers_agg as lva
import wick_only as wo
from coin_fit import POS, DAY_MS, EPOCH

N_DRAWS = 1000
SEED = 1125
M2_START = float((dt.date(2026, 9, 14) - EPOCH).days * DAY_MS)       # the last two months: 14.09.2026 .. 13.11.2026 (UTC days of the tick store)
WCN = ("at a wick (<= 2 s)", "near (2 s - 10 min)", "far (> 10 min)")
MIN_EP = 5                                                            # coins with at least this many episodes with a headline fill are listed first


def wick_class(d):
    """0 = within 2 s of a catalogue wick extreme of the coin, 1 = 2 s .. 10 min, 2 = farther (or no wick of the coin)."""
    d = np.asarray(d, dtype=float)
    return np.where(d <= 2.0, 0, np.where(d <= 600.0, 1, 2))


def md_table(df, fmt=None):
    fmt = fmt or {}
    cols = list(df.columns)
    out = ["| " + " | ".join(str(c) for c in cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        cells = []
        for c in cols:
            v = r[c]
            if isinstance(v, (float, np.floating)):
                cells.append("" if v != v else (fmt[c].format(v) if c in fmt else f"{v:g}"))
            else:
                cells.append(str(v))
        out.append("| " + " | ".join(cells) + " |")
    return "\n".join(out)


def long_table(F):
    """One row per (coin, episode, setting): fills, $, worst fill, fills / $ at a wick, near, far."""
    g = F.groupby(["sym", "k", "setting"])
    L = pd.DataFrame({"fills": g.size(), "usd": g["usd"].sum(), "worst_fill": g["usd"].min()})
    w = F.groupby(["sym", "k", "setting", "wc"])["usd"].agg(["size", "sum"]).unstack("wc", fill_value=0.0)
    for c in range(3):
        L[f"n{c}"] = w[("size", c)].reindex(L.index).fillna(0).astype(int) if ("size", c) in w.columns else 0
        L[f"u{c}"] = w[("sum", c)].reindex(L.index).fillna(0.0) if ("sum", c) in w.columns else 0.0
    return L


def chains_of(EV, sym):
    st, en = lva.chains(EV.get(sym, np.zeros(0, np.int64)), wo.W24_MS)
    return st


def chance_rows(EV, rank, widx, syms, since=None):
    """Per coin, over its armed starts (the start of a chain of wicks, each known within 24 h of the previous): how many were followed by a NEW wick within 24 h / 72 h of the start (a start whose 24 / 72 h run past 13.11.2026 is
    not counted: not observable); the same for the starts on the top-20 list at the start. -> DataFrame, one row per coin."""
    rows = []
    for s in syms:
        tk = EV.get(s, np.zeros(0, np.int64))
        st = chains_of(EV, s)
        if since is not None:
            st = st[st >= since]
        o24 = st + 24 * 3_600_000 <= wo.T_END_MS
        o72 = st + 72 * 3_600_000 <= wo.T_END_MS
        n24 = np.array([int(((tk > a) & (tk <= a + 24 * 3_600_000)).any()) for a in st], int)
        n72 = np.array([int(((tk > a) & (tk <= a + 72 * 3_600_000)).any()) for a in st], int)
        h = ((st - lv.T0_MS) // 3_600_000).astype(int)
        on = np.array([(s in widx) and 0 <= hh < lv.NH and 1 <= int(rank[hh, widx[s]]) <= 20 for hh in h], bool)
        rows.append(dict(coin=s, armed_starts=len(st), obs24=int(o24.sum()), new24=int(n24[o24].sum()), obs72=int(o72.sum()), new72=int(n72[o72].sum()),
                         list_starts=int(on.sum()), list_obs24=int((on & o24).sum()), list_new24=int(n24[on & o24].sum()), list_obs72=int((on & o72).sum()), list_new72=int(n72[on & o72].sum())))
    return pd.DataFrame(rows)


def coin_table(F, S, hid, rid, live_ids, rng, chance, L=None):
    """The per-coin table of the headline setting from the fills frame F (columns sym, k, setting, usd, wc, ...). -> (table, per-coin null arrays, per-coin per-setting long frame)."""
    L = long_table(F) if L is None else L
    rows, det, per_set = [], {}, []
    for sym, g in L.groupby(level=0):
        g = g.droplevel(0)
        ks = sorted(set(g.index.get_level_values(0)))
        kix = {k: i for i, k in enumerate(ks)}
        E = len(ks)
        U = np.zeros((E, S))
        NF = np.zeros((E, S), int)
        for (k, s), r in g.iterrows():
            U[kix[k], s] = r["usd"]
            NF[kix[k], s] = int(r["fills"])
        hh = g[g.index.get_level_values(1) == hid]
        hb = g[g.index.get_level_values(1) == 0]
        hr = g[g.index.get_level_values(1) == rid]
        u = U[:, hid]
        tr = NF[:, hid] > 0
        r = dict(coin=sym, episodes_any=E, episodes_base=int((NF[:, 0] > 0).sum()), episodes_headline=int(tr.sum()), fills_headline=int(NF[:, hid].sum()), usd_headline=float(u.sum()),
                 eps_up=int((u > 1e-9).sum()), eps_down=int((u < -1e-9).sum()), worst_episode=float(u[tr].min()) if tr.any() else np.nan, worst_fill=float(hh["worst_fill"].min()) if len(hh) else np.nan)
        for c in range(3):
            r[f"n{c}"] = int(hh[f"n{c}"].sum())
            r[f"u{c}"] = float(hh[f"u{c}"].sum())
        r.update(fills_base=int(NF[:, 0].sum()), usd_base=float(U[:, 0].sum()), fills_ref=int(NF[:, rid].sum()), usd_ref=float(U[:, rid].sum()), eps_ref=int((NF[:, rid] > 0).sum()))
        Pm = U[:, live_ids]
        idx = rng.integers(0, len(live_ids), (N_DRAWS, E))
        tot = Pm[np.arange(E)[None, :], idx].sum(axis=1)
        nfd = NF[:, live_ids][np.arange(E)[None, :], idx].sum(axis=1)                  # fills of each draw: an empty draw is not a row that traded
        r.update(null_p5=float(np.percentile(tot, 5)), null_p50=float(np.percentile(tot, 50)), null_p95=float(np.percentile(tot, 95)), null_share_ge=float((tot >= u.sum() - 1e-9).mean()),
                 null_share_fills=float((nfd > 0).mean()))
        rows.append(r)
        det[sym] = (tot, float(u.sum()), float(U[:, 0].sum()), bool(tr.any()), nfd)
        for s in range(S):
            m = NF[:, s] > 0
            if not m.any():
                continue
            gs = g[g.index.get_level_values(1) == s]
            per_set.append(dict(coin=sym, setting=s, episodes=int(m.sum()), fills=int(NF[:, s].sum()), usd=float(U[:, s].sum()), eps_up=int((U[:, s] > 1e-9).sum()), eps_down=int((U[:, s] < -1e-9).sum()),
                                worst_episode=float(U[m, s].min()), worst_fill=float(gs["worst_fill"].min()), n_at=int(gs["n0"].sum()), usd_at=float(gs["u0"].sum()), n_near=int(gs["n1"].sum()), usd_near=float(gs["u1"].sum()),
                                n_far=int(gs["n2"].sum()), usd_far=float(gs["u2"].sum())))
    T = pd.DataFrame(rows)
    if chance is not None:
        T = T.merge(chance, on="coin", how="left")
    T["listed_first"] = T["episodes_headline"] >= MIN_EP
    T = T.sort_values(["listed_first", "episodes_headline", "coin"], ascending=[False, False, True]).drop(columns="listed_first").reset_index(drop=True)
    return T, det, pd.DataFrame(per_set)


def null_counts(det):
    """The counts over coins and their null: coins with a headline fill whose $ > 0 / that beat the base; the same under a random setting of the grid per episode (N_DRAWS draws, p5 / p50 / p95).
    Like for like: a row (the observed headline or a draw) counts as «beat the base» only when it FILLS; an empty row (no fill, $ 0) is no beat even where the base lost money (before this fix an empty draw beat a losing base:
    about 1.55 coins per draw, the observed headline always has a fill)."""
    cs = [c for c in det]
    cs_h = [c for c in cs if det[c][3]]
    out = {}
    for tag, sel in (("all coins in the table", cs), ("coins with a headline fill", cs_h)):
        if not sel:
            out[tag] = None
            continue
        up_obs = sum(int(det[c][1] > 1e-9) for c in sel)
        beat_obs = sum(int(det[c][3] and det[c][1] > det[c][2] + 0.005) for c in sel)
        up = np.zeros(N_DRAWS, int)
        beat = np.zeros(N_DRAWS, int)
        for c in sel:
            tot, nfd = det[c][0], det[c][4]
            up += (tot > 1e-9)
            beat += (nfd > 0) & (tot > det[c][2] + 0.005)
        pc = lambda a: (float(np.percentile(a, 5)), float(np.percentile(a, 50)), float(np.percentile(a, 95)))
        out[tag] = dict(coins=len(sel), up_obs=up_obs, up_null=pc(up), up_draws_ge=int((up >= up_obs).sum()), beat_obs=beat_obs, beat_null=pc(beat), beat_draws_ge=int((beat >= beat_obs).sum()))
    return out


def fmt_null(d):
    if d is None:
        return "none"
    return (f"coins up {d['up_obs']} of {d['coins']} (null {d['up_null'][0]:.0f} / {d['up_null'][1]:.0f} / {d['up_null'][2]:.0f}, draws with at least this {d['up_draws_ge']} of {N_DRAWS}); "
            f"beat their base {d['beat_obs']} of {d['coins']} (null {d['beat_null'][0]:.0f} / {d['beat_null'][1]:.0f} / {d['beat_null'][2]:.0f}, draws with at least this {d['beat_draws_ge']} of {N_DRAWS})")


def headline_counts(T):
    """Per-coin counts of one table (coins with a headline fill)."""
    h = T[T["fills_headline"] > 0]
    f = lambda m: int(m.sum())
    return dict(coins_table=len(T), coins_h=len(h), up=f(h["usd_headline"] > 1e-9), down=f(h["usd_headline"] < -1e-9), eps_up=int(h["eps_up"].sum()), eps_down=int(h["eps_down"].sum()),
                at_coins=f(h["n0"] > 0), at_up=f(h["u0"] > 1e-9), at_down=f(h["u0"] < -1e-9), far_coins=f(h["n2"] > 0), far_up=f(h["u2"] > 1e-9), far_down=f(h["u2"] < -1e-9),
                beat=f(h["usd_headline"] > h["usd_base"] + 0.005), ref_up=f(h["usd_ref"] > 1e-9), ref_down=f(h["usd_ref"] < -1e-9))


def reconcile(F, outd, W):
    """The base setting of this run against the stored 8 533 fills of the frozen variant (levers shard s2)."""
    fz = np.load(f"{outd}/frozen.npz")
    B = pd.DataFrame(fz["Bf"], columns=list(fz["bcols"]))
    B["coin"] = B["coin"].astype(int)
    m = F[F["setting"] == 0][["coin", "sd", "rung", "t_in", "net", "t_out"]].copy()
    m["coin"] = m["coin"].astype(int)
    key = ["coin", "sd", "rung", "t_in"]
    x = m.merge(B[key + ["net", "t_out"]], on=key, how="outer", suffixes=("_mine", "_stored"), indicator=True)
    both = x[x["_merge"] == "both"]
    rows = [dict(item="stored base fills of the frozen variant", fills=len(B), usd=float((B["net"] * POS / 1e4).sum())),
            dict(item="this run, base setting", fills=len(m), usd=float((m["net"] * POS / 1e4).sum())),
            dict(item="matched on (coin, side, rung, entry time)", fills=len(both), usd=float((both["net_mine"] * POS / 1e4).sum())),
            dict(item="only in this run", fills=int((x["_merge"] == "left_only").sum()), usd=float((x.loc[x["_merge"] == "left_only", "net_mine"] * POS / 1e4).sum())),
            dict(item="only in the stored set", fills=int((x["_merge"] == "right_only").sum()), usd=float((x.loc[x["_merge"] == "right_only", "net_stored"] * POS / 1e4).sum())),
            dict(item="max |net bps difference| over the matched", fills=len(both), usd=float((both["net_mine"] - both["net_stored"]).abs().max()) if len(both) else np.nan),
            dict(item="max |exit time difference| ms over the matched", fills=len(both), usd=float((both["t_out_mine"] - both["t_out_stored"]).abs().max()) if len(both) else np.nan),
            dict(item="windows run / not run (status != 0)", fills=int((W["status"] == 0).sum()), usd=float((W["status"] != 0).sum()))]
    return pd.DataFrame(rows)




def settings_table(S_meta, per_set_all, heads):
    """One row per setting: counts only (coins with fills / up / down, fills, episodes up / down, at a wick / far)."""
    rows = []
    for st in S_meta:
        s = st["id"]
        p = per_set_all[per_set_all["setting"] == s]
        r = dict(id=s, family=st["fam"], exit=("base" if st["exit"] < 0 else wo.EXITS[st["exit"]][0]), setting=st["name"], coins_with_fills=len(p), coins_up=int((p["usd"] > 1e-9).sum()), coins_down=int((p["usd"] < -1e-9).sum()),
                 fills=int(p["fills"].sum()), episodes=int(p["episodes"].sum()), eps_up=int(p["eps_up"].sum()), eps_down=int(p["eps_down"].sum()), worst_episode_min=float(p["worst_episode"].min()) if len(p) else np.nan)
        for c, nm in ((0, "at"), (2, "far")):
            n, u = ("n_at", "usd_at") if c == 0 else ("n_far", "usd_far")
            q = p[p[n] > 0]
            r[f"fills_{nm}"] = int(p[n].sum())
            r[f"coins_{nm}"] = len(q)
            r[f"coins_{nm}_up"] = int((q[u] > 1e-9).sum())
            r[f"coins_{nm}_down"] = int((q[u] < -1e-9).sum())
        r["headline"] = s in heads
        rows.append(r)
    return pd.DataFrame(rows)


def how_classes(F, hid):
    """Per coin, the fills of setting hid by how the position ended: reached the centre (how 0 / 1), closed by the rule (how 2 time-out / 6 fade), the end of the tape (how 3): n and $."""
    g = F[F["setting"] == hid]
    out = {}
    for nm, hows in (("reach", (0, 1)), ("rule", (2, 6)), ("end", (3,))):
        x = g[g["how"].isin(hows)].groupby("sym")["usd"].agg(["size", "sum"])
        out[nm] = x
    return out


def master_table(F, Ts, v1, hids, keys):
    """The per-coin table of the report: base and v1 beside every exit rule's headline row. Ts[e] = coin_table of exit e."""
    T0 = Ts[0]
    M = T0[["coin", "episodes_any", "episodes_base", "fills_base", "usd_base"]].copy()
    if v1 is not None:
        M = M.merge(v1[["coin", "fills_headline", "usd_headline"]].rename(columns={"fills_headline": "v1_fills", "usd_headline": "v1_usd"}), on="coin", how="left")
    else:
        M["v1_fills"], M["v1_usd"] = np.nan, np.nan
    for e, key in enumerate(keys):
        T = Ts[e]
        x = T[["coin", "episodes_headline", "fills_headline", "usd_headline", "eps_up", "eps_down", "worst_episode", "worst_fill", "null_p5", "null_p50", "null_p95", "null_share_ge"]].rename(
            columns={c: f"{key}_{c}" for c in ("episodes_headline", "fills_headline", "usd_headline", "eps_up", "eps_down", "worst_episode", "worst_fill", "null_p5", "null_p50", "null_p95", "null_share_ge")})
        M = M.merge(x, on="coin", how="left")
        hc = how_classes(F, hids[e])
        for nm in ("reach", "rule", "end"):
            y = hc[nm].rename(columns={"size": f"{key}_n_{nm}", "sum": f"{key}_usd_{nm}"})
            M = M.merge(y, left_on="coin", right_index=True, how="left")
            M[f"{key}_n_{nm}"] = M[f"{key}_n_{nm}"].fillna(0).astype(int)
            M[f"{key}_usd_{nm}"] = M[f"{key}_usd_{nm}"].fillna(0.0)
    return M


def exit_counts(M, keys, dets, nulls):
    """The headline counts per exit rule (coins with a fill of the headline row): up / down, beat the stored base, beat v1, the null of the same exit rule, whether the beat-base count is above the null p95."""
    rows = []
    for e, key in enumerate(keys):
        h = M[M[f"{key}_fills_headline"] > 0]
        n = nulls[e].get("coins with a headline fill") or {}
        v1 = h[h["v1_fills"] > 0]
        rows.append(dict(exit=key, coins_with_fills=len(h), up=int((h[f"{key}_usd_headline"] > 1e-9).sum()), down=int((h[f"{key}_usd_headline"] < -1e-9).sum()),
                         beat_base=int((h[f"{key}_usd_headline"] > h["usd_base"] + 0.005).sum()), beat_v1=int((v1[f"{key}_usd_headline"] > v1["v1_usd"] + 0.005).sum()), coins_with_v1=len(v1),
                         up_null_p5=n.get("up_null", (np.nan,) * 3)[0], up_null_p50=n.get("up_null", (np.nan,) * 3)[1], up_null_p95=n.get("up_null", (np.nan,) * 3)[2], up_draws_ge=n.get("up_draws_ge", np.nan),
                         beat_null_p5=n.get("beat_null", (np.nan,) * 3)[0], beat_null_p50=n.get("beat_null", (np.nan,) * 3)[1], beat_null_p95=n.get("beat_null", (np.nan,) * 3)[2], beat_draws_ge=n.get("beat_draws_ge", np.nan),
                         coins_rule=int((h[f"{key}_n_rule"] > 0).sum()), coins_end=int((h[f"{key}_n_end"] > 0).sum()), coins_end_down=int((h[f"{key}_usd_end"] < -1e-9).sum()),
                         coins_rule_down=int((h[f"{key}_usd_rule"] < -1e-9).sum())))
    C = pd.DataFrame(rows)
    C["beat_above_p95"] = C["beat_base"] > C["beat_null_p95"]
    return C


def window_coverage(Wr):
    """The reasoned time-out per window (headline setting, windows that ran): fills in the history, fills that reached the centre, the time-out set / none (no data: < 5 reached; curve not reached)."""
    w = Wr[Wr["status"] == 0]
    out = []
    for key, col in (("b75", "to75_ms"), ("b90", "to90_ms")):
        v = w[col]
        none = v.isna()
        nodata = none & (w["ne_head"] < wo.MINKNOWN)
        out.append(dict(rule=key, windows=len(w), set=int((~none).sum()), no_data=int(nodata.sum()), curve_not_reached=int((none & ~nodata).sum()),
                        p10_s=float(np.nanpercentile(v / 1000.0, 10)) if (~none).any() else np.nan, p50_s=float(np.nanpercentile(v / 1000.0, 50)) if (~none).any() else np.nan,
                        p90_s=float(np.nanpercentile(v / 1000.0, 90)) if (~none).any() else np.nan))
    return pd.DataFrame(out)


def coin_coverage(Wr, sym_of):
    """Per coin: windows that ran, windows with a b90 time-out set, the median b90 time-out in seconds."""
    w = Wr[Wr["status"] == 0].copy()
    w["sym"] = w["coin"].astype(int).map(sym_of)
    g = w.groupby("sym")
    return pd.DataFrame(dict(windows=g.size(), b75_set=g["to75_ms"].count(), b90_set=g["to90_ms"].count(), b90_median_s=g["to90_ms"].median() / 1000.0)).reset_index().rename(columns={"sym": "coin"})


def exit_effects(F, M, keys, hids):
    """Per exit rule (headline row): how the fills ended (reached the centre / closed by the rule / end of the tape: n and $, pooled and only a description), the holding time quantiles, and the per-coin comparison with rule a
    (coins where the rule's $ is above / below / equal to rule a's, among the coins with a fill under a or the rule)."""
    rows = []
    for e, key in enumerate(keys):
        g = F[F["setting"] == hids[e]]
        hold = (g["t_out"] - g["t_in"]) / 1000.0
        r = dict(exit=key, fills=len(g))
        for nm, hows in (("reach", (0, 1)), ("rule", (2, 6)), ("end", (3,))):
            m = g["how"].isin(hows)
            r[f"{nm}_n"], r[f"{nm}_usd"] = int(m.sum()), float(g.loc[m, "usd"].sum())
        r.update(hold_p50_s=float(hold.quantile(0.5)), hold_p90_s=float(hold.quantile(0.9)), hold_p99_s=float(hold.quantile(0.99)), hold_max_s=float(hold.max()),
                 n_over_600s=int((hold > 600).sum()), usd_over_600s=float(g.loc[hold > 600, "usd"].sum()))
        ua = M["a_usd_headline"].fillna(0.0)
        fa = M["a_fills_headline"].fillna(0)
        ue = M[f"{key}_usd_headline"].fillna(0.0)
        fe = M[f"{key}_fills_headline"].fillna(0)
        any_ = (fa > 0) | (fe > 0)
        d = (ue - ua)[any_]
        r.update(coins=int(any_.sum()), coins_above_a=int((d > 0.005).sum()), coins_below_a=int((d < -0.005).sum()), coins_equal_a=int((d.abs() <= 0.005).sum()))
        rows.append(r)
    return pd.DataFrame(rows)


def effects_md(E):
    t = E.copy()
    t["reached the centre: n, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["reach_n"], t["reach_usd"])]
    t["closed by the rule: n, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["rule_n"], t["rule_usd"])]
    t["end of the tape: n, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["end_n"], t["end_usd"])]
    t["holding time p50 / p90 / p99 / max, s"] = [f"{a:.1f} / {b:.0f} / {c:.0f} / {d:.0f}" for a, b, c, d in zip(t["hold_p50_s"], t["hold_p90_s"], t["hold_p99_s"], t["hold_max_s"])]
    t["held over 600 s: n, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["n_over_600s"], t["usd_over_600s"])]
    t["coins above / below / equal to rule a"] = [f"{a} / {b} / {c} of {d}" for a, b, c, d in zip(t["coins_above_a"], t["coins_below_a"], t["coins_equal_a"], t["coins"])]
    return md_table(t[["exit", "fills", "reached the centre: n, $", "closed by the rule: n, $", "end of the tape: n, $", "holding time p50 / p90 / p99 / max, s", "held over 600 s: n, $", "coins above / below / equal to rule a"]])


def prep(F, EV, TX, sym_of, W24):
    F = lva.add_episode(F, sym_of, EV, W24)
    F = F[F["ep"] != ""].copy()
    F["k"] = F["ep"].str.split("|").str[1].astype(int)
    d = np.full(len(F), np.nan)
    for s_, ix in F.groupby("sym").indices.items():
        a = TX.get(s_)
        if a is None or not len(a):
            continue
        ti = F["t_in"].to_numpy()[ix]
        j = np.searchsorted(a, ti)
        d[ix] = np.minimum(np.abs(ti - a[np.clip(j - 1, 0, len(a) - 1)]), np.abs(a[np.clip(j, 0, len(a) - 1)] - ti)) / 1000.0
    F["d_wick_s"] = d
    F["wc"] = wick_class(F["d_wick_s"])
    return F


def tables_for(F, S_meta, keys, hids, rids, live_ids, seed, v1):
    """For one period: the coin table of every exit rule (own null stream), the master table, the counts."""
    L = long_table(F)
    S = len(S_meta)
    Ts, dets, nulls, per_set = [], [], [], None
    for e in range(len(keys)):
        rng = np.random.default_rng(seed + e)
        T, det, ps = coin_table(F, S, hids[e], rids[e], live_ids[e], rng, None, L)
        Ts.append(T)
        dets.append(det)
        nulls.append(null_counts(det))
        if per_set is None:
            per_set = ps
    M = master_table(F, Ts, v1, hids, keys)
    return M, exit_counts(M, keys, dets, nulls), nulls, per_set


def main(argv):
    attrs_path, events_path, watch_path, outd, kb = argv[:5]
    v1dir = argv[5] if len(argv) > 5 else None
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=list(wo.FCOLS))
    Wr = pd.DataFrame(z["W"], columns=list(wo.WCOLS2))
    S_meta = wo.SETTINGS
    assert [s["name"] for s in S_meta] == list(z["settings"]), "the settings of the run differ from the module"
    keys = list(wo.EXIT_KEYS)
    hids = [wo.headline_id(e) for e in range(len(keys))]
    rids = [wo.sid(e, 0) for e in range(len(keys))]
    live_ids = [wo.block_ids(e, "live") for e in range(len(keys))]
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    F = prep(F, EV, TX, sym_of, wo.W24_MS)
    rec = reconcile(F, outd, Wr)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    v1a = v1b = None
    if v1dir and os.path.exists(f"{v1dir}/per-coin.csv"):
        v1a = pd.read_csv(f"{v1dir}/per-coin.csv")
        v1b = pd.read_csv(f"{v1dir}/per-coin-last-2-months.csv")
    Ma, Ca, Na, per_set = tables_for(F, S_meta, keys, hids, rids, live_ids, SEED, v1a)
    Fm = F[F["t_in"] >= M2_START].copy()
    Mb, Cb, Nb, per_set2 = tables_for(Fm, S_meta, keys, hids, rids, live_ids, SEED + 100, v1b)
    cov = coin_coverage(Wr, sym_of)
    Ma = Ma.merge(cov, on="coin", how="left")
    Mb = Mb.merge(cov, on="coin", how="left")
    Ma.to_csv(f"{kb}/per-coin.csv", index=False)
    Mb.to_csv(f"{kb}/per-coin-last-2-months.csv", index=False)
    Ca.assign(period="all").to_csv(f"{kb}/counts-all.csv", index=False)
    Cb.assign(period="last 2 months").to_csv(f"{kb}/counts-last-2-months.csv", index=False)
    per_set.assign(setting_name=per_set["setting"].map(lambda i: S_meta[i]["name"])).to_csv(f"{kb}/per-coin-by-setting.csv.gz", index=False)
    per_set2.assign(setting_name=per_set2["setting"].map(lambda i: S_meta[i]["name"])).to_csv(f"{kb}/per-coin-by-setting-last-2-months.csv.gz", index=False)
    ST = settings_table(S_meta, per_set, set(hids))
    ST.to_csv(f"{kb}/settings.csv", index=False)
    wc = window_coverage(Wr)
    wc.to_csv(f"{kb}/timeout-coverage.csv", index=False)
    Ea, Eb = exit_effects(F, Ma, keys, hids), exit_effects(Fm, Mb, keys, hids)
    Ea.assign(period="all").to_csv(f"{kb}/exit-effects-all.csv", index=False)
    Eb.assign(period="last 2 months").to_csv(f"{kb}/exit-effects-last-2-months.csv", index=False)
    F.drop(columns=["ep_start"], errors="ignore").assign(setting_name=F["setting"].map(lambda i: S_meta[i]["name"])).to_csv(f"{kb}/fills.csv.gz", index=False)
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False)
    write_report(kb, S_meta, keys, hids, Ma, Mb, Ca, Cb, ST, rec, wc, Wr, Ea, Eb)
    print("agg done", flush=True)


def _fd(n, u):
    return f"{int(n)}, {u:.0f}"


def per_coin_md(M, keys, first_n=0):
    """Per coin: fills and $ of the stored base, v1 and every exit rule's headline row."""
    rows = []
    for _, r in M.iterrows():
        d = {"coin": r["coin"], "episodes (any / base)": f"{int(r['episodes_any'])} / {int(r['episodes_base'])}", "base: fills, $": _fd(r["fills_base"], r["usd_base"]),
             "v1 (600 s): fills, $": ("" if not (r["v1_fills"] == r["v1_fills"]) else _fd(r["v1_fills"], r["v1_usd"]))}
        for key in keys:
            f = r[f"{key}_fills_headline"]
            d[f"{key}: fills, $"] = "" if not (f == f) or f == 0 else _fd(f, r[f"{key}_usd_headline"])
        rows.append(d)
    return md_table(pd.DataFrame(rows))


def closure_md(M, keys):
    """Per coin: for every exit rule the fills closed by the rule (n, $) and by the end of the tape (n, $); the fills that reached the centre are the rest."""
    rows = []
    for _, r in M.iterrows():
        d = {"coin": r["coin"]}
        for key in keys:
            f = r[f"{key}_fills_headline"]
            if not (f == f) or f == 0:
                d[f"{key}: reached / rule / tape end"] = ""
                continue
            d[f"{key}: reached / rule / tape end"] = f"{int(r[f'{key}_n_reach'])}, {r[f'{key}_usd_reach']:.0f} / {int(r[f'{key}_n_rule'])}, {r[f'{key}_usd_rule']:.0f} / {int(r[f'{key}_n_end'])}, {r[f'{key}_usd_end']:.0f}"
        rows.append(d)
    return md_table(pd.DataFrame(rows))


def counts_md(C, tag):
    t = C.copy()
    t["beat base"] = [f"{a} of {b}" for a, b in zip(t["beat_base"], t["coins_with_fills"])]
    t["null beat p5 / p50 / p95 (draws >= obs)"] = [f"{a:.0f} / {b:.0f} / {c:.0f} ({int(d)})" for a, b, c, d in zip(t["beat_null_p5"], t["beat_null_p50"], t["beat_null_p95"], t["beat_draws_ge"])]
    t["up / down"] = [f"{a} / {b}" for a, b in zip(t["up"], t["down"])]
    t["null up p5 / p50 / p95 (draws >= obs)"] = [f"{a:.0f} / {b:.0f} / {c:.0f} ({int(d)})" for a, b, c, d in zip(t["up_null_p5"], t["up_null_p50"], t["up_null_p95"], t["up_draws_ge"])]
    t["beat v1"] = [f"{a} of {b}" for a, b in zip(t["beat_v1"], t["coins_with_v1"])]
    t["above null p95"] = np.where(t["beat_above_p95"], "yes", "no")
    t["coins closed by the rule (down) / by the tape end (down)"] = [f"{a} ({b}) / {c} ({d})" for a, b, c, d in zip(t["coins_rule"], t["coins_rule_down"], t["coins_end"], t["coins_end_down"])]
    t = t[["exit", "coins_with_fills", "up / down", "null up p5 / p50 / p95 (draws >= obs)", "beat base", "null beat p5 / p50 / p95 (draws >= obs)", "above null p95", "beat v1", "coins closed by the rule (down) / by the tape end (down)"]]
    return md_table(t.rename(columns={"coins_with_fills": "coins with a fill"}))


def write_report(kb, S_meta, keys, hids, Ma, Mb, Ca, Cb, ST, rec, wc, Wr, Ea, Eb):
    L = ["# TK-1125 the wick-only ladder v2: live target, a reasoned time-out, PER COIN (executor, 17.12.2026)\n",
         "Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. One coin at a time; the headline is a COUNT OF COINS, no total and no average. Selector, windows, frozen variant, 500 $ a position, fees 1.4 / 3.5 bps, latency 4 ms "
         "as v1. Owner: «короче. нужно четкое обоснование для таймаута. он не может просто так быть» · «рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем».\n",
         "Every exit below rests at the LIVE Kalman centre of the second (re-pegged each second, arrives 4 ms after the decision, maker) and has NO 600-s clock. Headline row of every rule = ladder A (40 / 55 / 80 sigma), 1-s range >= 1.5 sigma "
         "(the v1 headline row, fixed before the run). The reasons:\n"]
    for e, (key, kind, q, why) in enumerate(wo.EXITS):
        L.append(f"- **{key}**: {why}.")
    L.append("\nCounts of coins per exit rule, 12.12.2025 - 13.11.2026 (the null = a random live row of the SAME exit rule per episode, 1 000 draws; `above null p95` = the beat-base count is above the null p95):\n")
    L.append(counts_md(Ca, "all"))
    L.append("\nCounts of coins, the last two months 14.09 - 13.11.2026 (fills with an entry in the period):\n")
    L.append(counts_md(Cb, "m2"))
    L.append("\n## How the positions of the headline row ended, and the coins against rule a (a description of the mix, not a headline)\n")
    L.append("All fills, 12.12.2025 - 13.11.2026:\n")
    L.append(effects_md(Ea))
    L.append("\nLast two months:\n")
    L.append(effects_md(Eb))
    L.append("\n## Coverage of the coin's own time-out (b75 / b90), windows that ran\n")
    L.append(md_table(wc, {"p10_s": "{:.1f}", "p50_s": "{:.1f}", "p90_s": "{:.1f}"}))
    L.append("\n`no_data` = fewer than 5 earlier fills of the coin reached the centre (no time-out); `curve_not_reached` = 5 or more did, but the Kaplan-Meier curve of the coin does not fall to 1 - q (the quantile is not measured, no time-out).\n")
    L.append("## Per coin, all fills (base = the stored 5-rung base; v1 = the 600-s headline of v1; the others = v2 headline rows)\n")
    L.append(per_coin_md(Ma, keys))
    L.append("\n## Per coin, how the positions of each rule ended: reached the centre (n, $) / closed by the rule (n, $) / closed at the end of the tape (n, $)\n")
    L.append(closure_md(Ma, keys))
    L.append("\n## Per coin, the last two months\n")
    L.append(per_coin_md(Mb, keys))
    L.append("\n## Reconcile (this run's base setting against the stored fills)\n")
    L.append(md_table(rec, {"usd": "{:.4f}"}))
    L.append(f"\nWindows by status (0 ok, 1 gap, 2 short, 4 no ladder): {Wr['status'].value_counts().sort_index().to_dict()}.\n")
    with open(f"{kb}/wick-only-report.md", "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")
