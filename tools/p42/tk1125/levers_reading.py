"""TK-1125 levers: the tables of the turbo-critic's L4 FIX list (items 1 - 8) over the fills of `levers_agg.main`: every lever read on the FROZEN variant column (the base's choice of the variant of each window kept) beside the re-chosen one,
the split by the distance to a catalogue wick, the exit-time lines, the clock rules per coin, the same-fill sums, the coin's p50 / p90. Counts and sums only; no per-fill average is a result.
Fills = the data frames of `levers_agg.run_fills` + `add_episode` (columns w, sd, rung, t_in, t_out, how, usd, coin, sym, ep)."""
import numpy as np
import pandas as pd

WICK_S, FAR_S = 2.0, 600.0                      # a fill within 2 s of a catalogue wick extreme = AT the wick; farther than 10 min = FAR
SINCE_BINS = (("<= 1 h", 0.0, 3600.0), ("1-6 h", 3600.0, 21600.0), ("6-24 h", 21600.0, 86400.0), ("> 24 h", 86400.0, 1e18))


def wick_arrays(evs):
    """{sym: sorted tx_ms (the extreme of every catalogue wick of the coin) and its side}."""
    out = {}
    for s, g in evs.groupby("sym"):
        g = g.sort_values("tx_ms")
        out[s] = (g["tx_ms"].to_numpy(float), g["side"].to_numpy())
    return out


def add_wick(fl, TX):
    """The columns wd (seconds to the NEAREST catalogue wick extreme of the coin, either side; NaN = the coin has no wick) and since (seconds since the last wick extreme before the fill; NaN = none) on a copy."""
    fl = fl.copy()
    wd = np.full(len(fl), np.nan)
    since = np.full(len(fl), np.nan)
    if len(fl):
        sy = fl["sym"].to_numpy()
        tin = fl["t_in"].to_numpy(float)
        for s in np.unique(sy):
            tx = TX.get(s)
            if tx is None or not len(tx[0]):
                continue
            ix = np.nonzero(sy == s)[0]
            t = tin[ix]
            j = np.searchsorted(tx[0], t)
            jl, jr = np.clip(j - 1, 0, len(tx[0]) - 1), np.clip(j, 0, len(tx[0]) - 1)
            wd[ix] = np.minimum(np.abs(t - tx[0][jl]), np.abs(t - tx[0][jr])) / 1000.0
            since[ix] = np.where(j > 0, (t - tx[0][jl]) / 1000.0, np.nan)
    fl["wd"] = wd
    fl["since"] = since
    fl["dur"] = (fl["t_out"] - fl["t_in"]) / 1000.0 if len(fl) else np.zeros(0)
    return fl


def split_stats(fl):
    """Fills / $ at a wick (<= 2 s), in between, far (> 10 min) and without a wick; the held part (the exit later than 10 s after the fill) and the exits within 10 s; the held part per episode (episodes up / down)."""
    if not len(fl):
        return dict(wick_n=0, wick_usd=0.0, mid_n=0, mid_usd=0.0, far_n=0, far_usd=0.0, le10_n=0, le10_usd=0.0, gt10_n=0, gt10_usd=0.0, held_eps_up=0, held_eps_down=0)
    wd = fl["wd"].to_numpy()
    u = fl["usd"].to_numpy()
    w = wd <= WICK_S
    f = wd > FAR_S
    m = ~w & ~f & np.isfinite(wd)
    le = fl["dur"].to_numpy() <= 10.0
    he = fl[~le].groupby("ep")["usd"].sum()
    return dict(wick_n=int(w.sum()), wick_usd=float(u[w].sum()), mid_n=int(m.sum()), mid_usd=float(u[m].sum()), far_n=int(f.sum()), far_usd=float(u[f].sum()),
                le10_n=int(le.sum()), le10_usd=float(u[le].sum()), gt10_n=int((~le).sum()), gt10_usd=float(u[~le].sum()), held_eps_up=int((he > 0).sum()), held_eps_down=int((he < 0).sum()))


def placebo(ch):
    """The changed episodes of a row split by whether the NUMBER of fills is the same as the base's: [n, $] same count, [n, $] other (the fill set changed). A row whose money sits in the 'other' part moved fills, not only their exits."""
    if ch is None or not len(ch):
        return dict(same_n=0, same_usd=0.0, other_n=0, other_usd=0.0)
    s = (ch["base_fills"] == ch["lever_fills"]).to_numpy()
    d = ch["delta"].to_numpy()
    return dict(same_n=int(s.sum()), same_usd=float(d[s].sum()), other_n=int((~s).sum()), other_usd=float(d[~s].sum()))


def hold_table(base):
    """Item 4: the exits within 10 s of the fill and the held part of the base: slow maker wins, time-outs above / below zero, per episode up / down, per coin."""
    d = base["dur"]
    to = base["how"].isin([2])
    u = base["usd"]
    fast = (~to) & (d <= 10)
    slow = (~to) & (d > 10)
    rows = [("exit within 10 s of the fill (not a time-out)", fast), ("maker / arming exit after 10 s (slow return)", slow), ("time-out above zero", to & (u > 0)), ("time-out below zero (the tails)", to & (u <= 0))]
    t = pd.DataFrame([dict(part=n, fills=int(m.sum()), usd=float(u[m].sum()), episodes=int(base[m]["ep"].nunique()), coins=int(base[m]["sym"].nunique())) for n, m in rows])
    ep = pd.DataFrame(dict(fast=u.where(fast, 0.0), hold=u.where(~fast, 0.0), ep=base["ep"], sym=base["sym"])).groupby("ep").agg(fast=("fast", "sum"), hold=("hold", "sum"))
    cn = pd.DataFrame(dict(fast=u.where(fast, 0.0), hold=u.where(~fast, 0.0), sym=base["sym"])).groupby("sym").agg(fast=("fast", "sum"), hold=("hold", "sum"))
    tot = dict(fast_usd=float(u[fast].sum()), hold_usd=float(u[~fast].sum()), hold_eps_up=int((ep["hold"] > 0).sum()), hold_eps_down=int((ep["hold"] < 0).sum()), hold_eps_up_usd=float(ep["hold"][ep["hold"] > 0].sum()),
               hold_eps_down_usd=float(ep["hold"][ep["hold"] < 0].sum()), fast_eps_up=int((ep["fast"] > 0).sum()), fast_eps_down=int((ep["fast"] < 0).sum()), hold_coins_up=int((cn["hold"] > 0).sum()), hold_coins_down=int((cn["hold"] < 0).sum()),
               fast_coins_up=int((cn["fast"] > 0).sum()), fast_coins_down=int((cn["fast"] < 0).sum()), timeouts_above_zero_n=int((to & (u > 0)).sum()))
    return t, tot


def wick_table(fl):
    """Item 3: the fills by the distance to the nearest catalogue wick extreme and by the time since the coin's last wick: fills, $, time-outs below zero $, coins up / down, episodes up / down."""
    def one(name, m):
        s = fl[m]
        pc = s.groupby("sym")["usd"].sum()
        pe = s.groupby("ep")["usd"].sum()
        tails = float(s["usd"][(s["how"] == 2) & (s["usd"] < 0)].sum())
        return dict(part=name, fills=len(s), usd=float(s["usd"].sum()), timeouts_below_zero_usd=tails, losing_fills=int((s["usd"] < 0).sum()), coins=int(len(pc)), coins_up=int((pc > 0).sum()), coins_down=int((pc < 0).sum()),
                    episodes=int(len(pe)), episodes_up=int((pe > 0).sum()), episodes_down=int((pe < 0).sum()))
    wd, sc = fl["wd"], fl["since"]
    a = [one("within 2 s of a wick extreme", wd <= 2), one("2-60 s", (wd > 2) & (wd <= 60)), one("1-10 min", (wd > 60) & (wd <= 600)), one("farther than 10 min", wd > 600), one("no catalogue wick of the coin", wd.isna())]
    b = [one(f"since the last wick {n}", (sc > lo) & (sc <= hi) if lo > 0 else (sc <= hi)) for n, lo, hi in SINCE_BINS]
    mo = fl.groupby(pd.to_datetime(fl["t_in"] + 4 * 3600_000, unit="ms").dt.strftime("%Y-%m"))["usd"].sum()
    return pd.DataFrame(a), pd.DataFrame(b), mo


def clock_table(base, rules):
    """Item 8: per rule against the base: coins better / worse (and their $), episodes better / worse, the rule's change on the base-up episodes and on the base-down episodes, and per coin with >= 4 changed episodes
    (earlier half of its changed episodes against the later half, in time order): better in both halves / worse in both / total. rules = [(name, changes frame of the rule)]."""
    be = base.groupby("ep")["usd"].sum()
    rows = []
    for name, ch in rules:
        if ch is None or not len(ch):
            continue
        ch = ch.copy()
        ch["coin"] = ch["ep"].str.split("|").str[0]
        ch["k"] = ch["ep"].str.split("|").str[1].astype(int)
        cd = ch.groupby("coin")["delta"].sum()
        bu = ch["ep"].map(be).fillna(0.0) > 0
        both_up = both_dn = tot = 0
        for _, g in ch.sort_values("k").groupby("coin"):
            if len(g) < 4:
                continue
            h = len(g) // 2
            a, b = g["delta"].iloc[:h].sum(), g["delta"].iloc[h:].sum()
            tot += 1
            both_up += int(a > 0 and b > 0)
            both_dn += int(a <= 0 and b <= 0)
        rows.append(dict(rule=name, coins_better=int((cd > 0).sum()), coins_better_usd=float(cd[cd > 0].sum()), coins_worse=int((cd < 0).sum()), coins_worse_usd=float(cd[cd < 0].sum()), episodes_better=int((ch["delta"] > 0).sum()),
                         episodes_worse=int((ch["delta"] < 0).sum()), on_base_up_episodes_usd=float(ch["delta"][bu].sum()), on_base_down_episodes_usd=float(ch["delta"][~bu].sum()), coins_ge4_changed=tot, kept_better_in_both_halves=both_up, kept_worse_in_both_halves=both_dn))
    return pd.DataFrame(rows)


def same_fill_table(base, rules, compare):
    """Item 7: per rule the same fill (window, side, rung, entry time) matched: the change on the same fills, the base fills with no counterpart (their $ is lost), the fills that exist only under the rule. rules = [(name, fills)];
    identity: rule total - base total = same-fill change - base-only $ + rule-only $."""
    rows = []
    for name, fl in rules:
        m = compare(base, fl)
        bo, lo, bt = m[m["_merge"] == "both"], m[m["_merge"] == "left_only"], m[m["_merge"] == "right_only"]
        rows.append(dict(rule=name, same_fills=len(bo), same_fills_change_usd=float(bo["delta"].sum()), base_only_fills=len(lo), base_only_usd=float(lo["usd_b"].sum()), rule_only_fills=len(bt), rule_only_usd=float(bt["usd_l"].sum()),
                         check=float(fl["usd"].sum() - base["usd"].sum() - (bo["delta"].sum() - lo["usd_b"].sum() + bt["usd_l"].sum()))))
    return pd.DataFrame(rows)


def coin_clock_lines(W):
    """Item 6: the coin's own p50 / p90 time to half back of the armed windows (ms; the floor is 1 s, 600 s = no rule): windows, p50 at the 1-s floor, p90 median and quartiles (windows with a rule only)."""
    A = W[(W["fam"] == 1) & (W["status"] == 0)]
    r50, r90 = A["tc50"].to_numpy(), A["tc90"].to_numpy()
    have = (r90 < 600_000) | (r50 < 600_000)
    q = np.nanquantile(r90[r90 < 600_000], [0.25, 0.5, 0.75]) / 1000.0 if (r90 < 600_000).any() else [np.nan] * 3
    q5 = np.nanquantile(r50[r50 < 600_000], [0.25, 0.5, 0.75]) / 1000.0 if (r50 < 600_000).any() else [np.nan] * 3
    return dict(windows=len(A), windows_with_a_rule=int(have.sum()), p50_at_floor=int((r50 <= 1000.0).sum()), p50_q=q5.tolist() if hasattr(q5, "tolist") else list(q5), p90_q=q.tolist() if hasattr(q, "tolist") else list(q),
                p90_at_600=int((r90 >= 600_000).sum()), p50_at_600=int((r50 >= 600_000).sum()))


# ---------------------------------------------------------------------------------------------- per coin (owner 17.12: «в рамках одной монеты смотрим стратегию», no totals over coins as the headline)
FAMILIES = (
    ("exit clock (close at once if not back within T)", ("exit at 1 s if not back", "exit at 3 s if not back", "exit at 10 s if not back", "exit at 30 s if not back", "exit at the coin's own p50 return time", "exit at the coin's own p90 return time")),
    ("exit clock with the side standing aside after a break exit", ("base (600-s time-out) + the side stands aside after a break exit", "exit at 1 s if not back + the side stands aside after a break exit", "exit at 3 s if not back + the side stands aside after a break exit",
                                                                     "exit at 10 s if not back + the side stands aside after a break exit", "exit at 30 s if not back + the side stands aside after a break exit",
                                                                     "exit at the coin's own p50 return time + the side stands aside after a break exit", "exit at the coin's own p90 return time + the side stands aside after a break exit")),
    ("exit target and hold", ("exit to the centre", "exit half way", "exit fixed 50 bps", "exit fixed 100 bps", "exit fixed 200 bps", "time-out 30 s", "time-out 120 s", "exit target on the live centre")),
    ("stops", ("hard stop 4 sigma", "hard stop 8 sigma", "hard stop 16 sigma", "price stop 1 x", "price stop 2 x", "side stop at 1.25", "side stop at 1.5 x the depth of the deepest rung (from", "side stop at 1.5 x the deepest rung")),
    ("ladder depth", ("ladder x0.75", "ladder x1.25", "ladder x1.5", "deepest 3 rungs only", "shallowest 3 rungs only")),
    ("Kalman gain / sigma window, ladder in its own sigma", ("Kalman gain 0.02 / sigma window 600 s, ladder", "Kalman gain 0.02 / sigma window 1800 s, ladder", "Kalman gain 0.02 / sigma window 3600 s, ladder", "Kalman gain 0.05 / sigma window 600 s, ladder",
                                                          "Kalman gain 0.05 / sigma window 3600 s, ladder", "Kalman gain 0.1 / sigma window 600 s, ladder", "Kalman gain 0.1 / sigma window 1800 s, ladder", "Kalman gain 0.1 / sigma window 3600 s, ladder")),
    ("arming gate (burst side, moving)", ("arm only the burst side", "arm only while", "burst side only")),
    ("re-arm of a rung", ("re-arm cool-down", "exit at 10 s if not back + the rung", "exit at 30 s if not back + the rung", "no re-arm of a rung", "one fill per side and window")),
    ("return reaction", ("reaction: turn 10 %", "reaction: turn 50 %", "reaction: volume repeat", "reaction: tape decay")),
    ("cancel-and-exit", ("cancel-and-exit 50 ms", "cancel-and-exit 200 ms", "cancel-and-exit 1000 ms")),
)
MIN_EPISODES = 5                                 # coins with at least this many episodes with a fill are listed first
MIN_EARLIER = 2                                  # episodes of the coin that must be earlier before a setting is chosen for it


def family_rules(frozen, names, prefixes):
    """The (name, fills) of the frozen rows whose name starts with one of the prefixes, in the order of the prefixes."""
    out, seen = [], set()
    for pre in prefixes:
        exact = [li for li in sorted(frozen) if li and names[li] == pre]
        for li in (exact or [li for li in sorted(frozen) if li and names[li].startswith(pre)]):
            if li not in seen:
                seen.add(li)
                out.append((names[li], frozen[li]))
    return out


def _by_coin(fl):
    """{sym: (episode number k, exit time t_out in ms, usd)} of a fills frame (fills with no episode left out)."""
    out = {}
    if not len(fl):
        return out
    fl = fl[fl["ep"] != ""]
    k = fl["ep"].str.split("|").str[1].astype(int).to_numpy()
    to, us = fl["t_out"].to_numpy(float), fl["usd"].to_numpy(float)
    for sym, ix in fl.groupby("sym").indices.items():
        out[sym] = (k[ix], to[ix], us[ix])
    return out


def per_coin_family(base, rules, starts=None):
    """One row per coin for one family of settings of a lever. The unit is the coin's episode with a fill (base or any setting), in time order. The setting for an episode is chosen from the coin's EARLIER episodes only (the largest sum
    of $ over them, the base if no setting beats it; no choice before MIN_EARLIER earlier episodes), then its $ in that episode is read: `usd_chosen_later` against `usd_base_later` on the same episodes. Also every setting's $ over all of the coin's episodes.
    Look-ahead guard (verifier RETURN 17.12.2026): with `starts` ({episode id: start of the episode in ms = the moment its setting is chosen}) a fill of an earlier episode enters the fit of a setting only if its OWN close (t_out) is before that start;
    `starts=None` = the first, unguarded count (every fill of an earlier episode). The unguarded choice is kept beside it (`usd_chosen_later_unguarded`, `choice_changed_by_guard`, `fills_removed`).
    Returns (the frame, the per-episode $ of every setting, detail); detail = {coin: (the later episodes x settings $, the index of the chosen setting per later episode, the settings)} for the shuffle null, and `df.attrs['guard']` = the removal counts."""
    allf = {"base": base}
    for n, fl in rules:
        allf[n] = fl
    ser = {n: fl.groupby(["sym", "ep"])["usd"].sum() for n, fl in allf.items()}
    P = pd.DataFrame(ser).fillna(0.0)
    fills_b = base.groupby("sym").size()
    settings = list(P.columns)
    arr = {n: _by_coin(allf[n]) for n in settings}
    empty = (np.zeros(0, int), np.zeros(0), np.zeros(0))
    rows, detail = [], {}
    gd = dict(decisions=0, decisions_with_a_removed_fill=0, removed_fill_decision_pairs=0, removed_base_fill_decision_pairs=0, choice_changed=0, removed_distinct=set(), removed_distinct_base=set(), no_close_time=0)
    for sym, g in P.groupby(level=0):
        g = g.copy()
        g["k"] = [int(e.split("|")[1]) for e in g.index.get_level_values(1)]
        g = g.sort_values("k")
        eps = list(g.index.get_level_values(1))
        ks = g["k"].to_numpy()
        n = len(g)
        cnt = {s: 0 for s in settings}
        ub = uc = uu = 0.0
        up = dn = ev = changed = 0
        last = "base"
        fr = set()
        ch_idx, Pm = [], []
        for j in range(MIN_EARLIER, n):
            prev_u = g.iloc[:j][settings].sum()
            prev = prev_u
            if starts is not None:
                dec = starts[eps[j]]
                rem = {}
                for s in settings:
                    kk, to, us = arr[s].get(sym, empty)
                    m = (kk < ks[j]) & ~(to < dec)             # an earlier fill not closed before the decision (a NaN close time counts as not closed)
                    if m.any():
                        rem[s] = float(us[m].sum())
                        gd["removed_fill_decision_pairs"] += int(m.sum())
                        if s == "base":
                            gd["removed_base_fill_decision_pairs"] += int(m.sum())
                        gd["no_close_time"] += int(np.isnan(to[m]).sum())
                        for i in np.nonzero(m)[0]:
                            gd["removed_distinct"].add((s, sym, int(kk[i]), float(to[i]), float(us[i])))
                            if s == "base":
                                gd["removed_distinct_base"].add((sym, int(kk[i]), float(to[i]), float(us[i])))
                            fr.add((s, int(kk[i]), float(to[i]), float(us[i])))
                gd["decisions"] += 1
                if rem:
                    gd["decisions_with_a_removed_fill"] += 1
                    prev = prev_u - pd.Series(rem).reindex(settings).fillna(0.0)
            best_u = prev_u.drop("base").idxmax() if len(settings) > 1 else "base"
            if not prev_u[best_u] > prev_u["base"]:
                best_u = "base"
            best = prev.drop("base").idxmax() if len(settings) > 1 else "base"
            if not prev[best] > prev["base"]:
                best = "base"
            if best != best_u:
                changed += 1
                gd["choice_changed"] += 1
            u, b = float(g.iloc[j][best]), float(g.iloc[j]["base"])
            ub += b
            uc += u
            uu += float(g.iloc[j][best_u])
            up += int(u > b)
            dn += int(u < b)
            ev += 1
            cnt[best] += 1
            last = best
            ch_idx.append(settings.index(best))
            Pm.append(g.iloc[j][settings].to_numpy(float))
        tot = g[settings].sum()
        bs = tot.drop("base").idxmax() if len(settings) > 1 else "base"
        rows.append(dict(coin=sym, episodes=n, fills_base=int(fills_b.get(sym, 0)), usd_base_all=float(tot["base"]), later_episodes=ev, usd_base_later=ub, usd_chosen_later=uc, later_up=up, later_down=dn,
                         chosen_for_the_last_episode=last, times_not_base=int(sum(v for k, v in cnt.items() if k != "base")), best_setting_over_all_episodes=bs, usd_best_setting_over_all=float(tot[bs]),
                         usd_chosen_later_unguarded=uu, choice_changed_by_guard=changed, fills_removed=len(fr)))
        if ev:
            detail[sym] = (np.array(Pm), np.array(ch_idx, int), n)
    df = pd.DataFrame(rows)
    df["listed_first"] = df["episodes"] >= MIN_EPISODES
    df = df.sort_values(["listed_first", "episodes", "coin"], ascending=[False, False, True]).drop(columns="listed_first").reset_index(drop=True)
    df.attrs["guard"] = dict(decisions=gd["decisions"], decisions_with_a_removed_fill=gd["decisions_with_a_removed_fill"], removed_fill_decision_pairs=gd["removed_fill_decision_pairs"], removed_base_fill_decision_pairs=gd["removed_base_fill_decision_pairs"],
                             distinct_setting_fills_removed=len(gd["removed_distinct"]), distinct_base_fills_removed=len(gd["removed_distinct_base"]), choice_changed=gd["choice_changed"], no_close_time=gd["no_close_time"])
    return df, P, detail


def per_coin_summary(df):
    """The only cross-coin line: coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: N of M (M = coins with a later episode), equal, worse; and for the coins with >= MIN_EPISODES."""
    d = df[df["later_episodes"] > 0]
    big = d[d["episodes"] >= MIN_EPISODES]
    f = lambda x: (int((x["usd_chosen_later"] > x["usd_base_later"] + 0.005).sum()), int(((x["usd_chosen_later"] - x["usd_base_later"]).abs() <= 0.005).sum()), int((x["usd_chosen_later"] < x["usd_base_later"] - 0.005).sum()), len(x))
    return f(d), f(big)


def per_coin_null(detail, draws=1000, seed=1125, min_episodes=MIN_EPISODES):
    """The blind check of the count «coins where the chosen setting beat the coin's base on its later episodes»: the setting chosen for each later episode of a coin SHUFFLED across the coin's later episodes (the same settings, the same episodes, the link
    between the choice and its episode broken), `draws` draws; the beat rule is the one of `per_coin_summary` (chosen $ above the base's $ by more than 0.005). Returns {'all': (observed, p5, p50, p95, draws with at least the observed, coins), 'ge5': (...)}."""
    rng = np.random.default_rng(seed)
    coins = list(detail)
    out = {}
    for tag, sel in (("all", coins), (f"ge{min_episodes}", [c for c in coins if detail[c][2] >= min_episodes])):
        obs = sum(int(detail[c][0][np.arange(len(detail[c][1])), detail[c][1]].sum() > detail[c][0][:, 0].sum() + 0.005) for c in sel)
        nd = np.zeros(draws, int)
        for d in range(draws):
            k = 0
            for c in sel:
                Pm, ch, _ = detail[c]
                perm = ch[rng.permutation(len(ch))]
                k += int(Pm[np.arange(len(ch)), perm].sum() > Pm[:, 0].sum() + 0.005)
            nd[d] = k
        out[tag] = (obs, float(np.percentile(nd, 5)), float(np.percentile(nd, 50)), float(np.percentile(nd, 95)), int((nd >= obs).sum()), len(sel))
    return out
