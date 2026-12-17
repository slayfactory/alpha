"""TK-1125 levers: the aggregation of `levers.py` shards. The choice of the variant of a window = coin_fit_agg.choose on the money of the coin's earlier burst windows (history H) under the SAME lever;
the money of an armed window = its trades of the chosen variant. The unit of the reading is an ARMED EPISODE (a chain of catalogue wicks of one coin, each within W of the previous: the grid of the coin is armed from the first wick until the last one is W old).
Sums and counts only: no per-fill average is a result; every lever is shown by the list of episodes it changes.
Usage: python levers.py agg <attrs.npz> <events.npz> <watch.npz> <shards dir> <out dir> [<old coin-fit s2 dir>]"""
import datetime as dt
import glob
import json
import os
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
import coin_fit_agg as ag
import levers as lv
from coin_fit import AI, KNOWN, POS

CLSN = {0: "A", 1: "B", 2: "C"}
VN = ("resting, exit at the centre", "resting, exit half way", "virtual, exit at the centre", "virtual, exit half way")
HOW = {0: "maker at the target", 1: "taker at arming", 2: "time-out taker", 3: "end of tape", 4: "cancel-and-exit taker", 5: "hard stop taker"}


OVF = []                                        # windows that overflowed the row buffer only in an added run


def hms4(ms):
    return ag.hms4(ms)


def hm4(ms):
    return (dt.datetime(1970, 1, 1) + dt.timedelta(milliseconds=float(ms)) + dt.timedelta(hours=4)).strftime("%H:%M:%S")


def mon4(ms):
    return (dt.datetime(1970, 1, 1) + dt.timedelta(milliseconds=float(ms)) + dt.timedelta(hours=4)).strftime("%Y-%m")


def load(shard_dir):
    """shard_dir = one directory or several joined by commas: the first holds the windows (W, I) and the first runs, the next ones hold the runs added later over the SAME windows (same coin job, same order);
    their W rows are checked against the first (equal number, equal D) and only the two columns tc50 / tc90 are taken from them."""
    dirs = shard_dir.split(",")
    Ws, Ts, Is, off = [], [], [], 0
    for f in sorted(glob.glob(f"{dirs[0]}/shard*.npz")):
        s = np.load(f, allow_pickle=True)
        W, T, I = s["W"], s["T"].copy(), s["I"].copy()
        tcs = None
        for d in dirs[1:]:
            s2 = np.load(os.path.join(d, os.path.basename(f)), allow_pickle=True)
            W2 = s2["W"]
            assert len(W2) == len(W) and np.allclose(W2[:, 3], W[:, 3], equal_nan=True), f"the added run {d} has other windows than the first run ({os.path.basename(f)})"
            T = np.concatenate([T, s2["T"]]) if len(s2["T"]) else T
            if W2.shape[1] >= 22:
                tcs = W2[:, 20:22]
                OVF.append(int(((W2[:, 5] == 3) & (W[:, 5] != 3)).sum()))
        if W.shape[1] == 20:
            W = np.column_stack([W, tcs if tcs is not None else np.full((len(W), 2), np.nan)])
        if len(T):
            T[:, 0] += off
        if len(I):
            I[:, 0] += off
        off += len(W)
        Ws.append(W)
        Ts.append(T)
        Is.append(I)
    W = pd.DataFrame(np.concatenate(Ws), columns=list(lv.WCOLS))
    T = pd.DataFrame(np.concatenate(Ts), columns=list(lv.TCOLS))
    I = pd.DataFrame(np.concatenate(Is), columns=["w", "sel", "t0", "t1"])
    for c in ("coin", "fam", "id", "status", "nk"):
        W[c] = W[c].astype(int)
    for c in ("w", "run", "vid", "rung", "how"):
        T[c] = T[c].astype(int)
    I["w"] = I["w"].astype(int)
    I["sel"] = I["sel"].astype(int)
    return W, T, I


def side_off_filter(Tr):
    """The side stands aside after a break exit: in a window, for a variant and a side, every fill that starts after the first break exit (how 2 time-out, 4 cancel-and-exit, 5 stop) of that side is dropped.
    The rungs are independent machines (a fill has no state of the others), so this equals the simulation with the side switched off at that instant (the 4 ms between the decision and the exit order ignored)."""
    if not len(Tr):
        return Tr
    brk = Tr["how"].isin([2, 4, 5])
    tb = Tr.loc[brk].groupby(["w", "vid", "sd"])["t_out"].min().rename("tb")
    X = Tr.join(tb, on=["w", "vid", "sd"])
    keep = X["tb"].isna() | (X["t_in"] <= X["tb"])
    return Tr[keep.to_numpy()]


def h_money(W, T):
    """The money of the four variants of every history window under every kernel lever: {lever index: (n windows, 4)}."""
    out = {}
    for ri, (rf, si, li) in enumerate(lv.RUNS):
        if rf != "H":
            continue
        S = np.zeros((len(W), 4))
        Tr = T[T["run"] == ri]
        np.add.at(S, (Tr["w"].to_numpy(), Tr["vid"].to_numpy()), Tr["net"].to_numpy() * POS / 1e4)
        out[li] = S
    return out


def pools(W):
    H = W[(W["fam"] == 0) & (W["status"] == 0) & (W["nk"] >= 2)].sort_values("t_first")
    return {c: (g["t_last"].to_numpy(), g.index.to_numpy()) for c, g in H.groupby("coin")}


def choose_n(pool_tl, pool_idx, S, D):
    """As coin_fit_agg.choose over any number of columns (options): the best sum of the coin's last MEVAL earlier burst windows, -1 = stand aside when it is <= 0."""
    m = np.nonzero(pool_tl + KNOWN <= D)[0]
    m = m[-cf.MEVAL:]
    if len(m) < cf.MINEVAL:
        return None
    sc = S[pool_idx[m]].sum(axis=0)
    b = int(np.argmax(sc))
    return b if sc[b] > 0 else -1


def decide_n(W, S, pool):
    vf = pd.Series(np.nan, index=W.index)
    Tw = W[(W["fam"] == 1) & (W["status"] == 0)]
    for w, r in Tw.iterrows():
        pl = pool.get(int(r["coin"]))
        if pl is None:
            continue
        b = choose_n(pl[0], pl[1], S, r["D"])
        if b is not None:
            vf[w] = b
    return vf


def decide(W, S, pool):
    """vf per armed window (NaN = not decided: fewer than 3 evaluation windows; -1 = stand aside) and the scores."""
    vf = pd.Series(np.nan, index=W.index)
    sc = {}
    Tw = W[(W["fam"] == 1) & (W["status"] == 0)]
    for w, r in Tw.iterrows():
        pl = pool.get(int(r["coin"]))
        if pl is None:
            continue
        v, s, ne, best = ag.choose(pl[0], pl[1], S, r["D"])
        if v is None:
            continue
        vf[w] = v
        sc[w] = (s, ne, best)
    return vf, sc


def run_fills(T, ri, vf, W):
    Tr = T[T["run"] == ri].copy()
    Tr["vf"] = Tr["w"].map(vf)
    Tr = Tr[Tr["vid"] == Tr["vf"]].copy()
    Tr["usd"] = Tr["net"] * POS / 1e4
    Tr["coin"] = Tr["w"].map(W["coin"])
    return Tr


def chains(tk, Wms):
    """Armed episodes of one coin: chains of wicks, each known within W of the previous one -> (starts, ends) in ms (end = last wick + W)."""
    if not len(tk):
        return np.zeros(0), np.zeros(0)
    br = np.nonzero(np.diff(tk) > Wms)[0]
    st = np.concatenate([[0], br + 1])
    en = np.concatenate([br, [len(tk) - 1]])
    return tk[st].astype(np.float64), (tk[en] + Wms).astype(np.float64)


def add_episode(fl, sym_of, EV, Wms):
    """Adds the column ep (coin|episode number) to the fills."""
    fl = fl.copy()
    ep = np.full(len(fl), "", dtype=object)
    sy = fl["coin"].map(sym_of).to_numpy() if len(fl) else np.array([])
    for s in np.unique(sy):
        ix = np.nonzero(sy == s)[0]
        st, en = chains(EV.get(s, np.zeros(0, np.int64)), Wms)
        if not len(st):
            continue
        k = np.searchsorted(st, fl["t_in"].to_numpy()[ix], side="right") - 1
        for j, kk in zip(ix, k):
            if kk >= 0:
                ep[j] = f"{s}|{kk}"
    fl["ep"] = ep
    fl["sym"] = fl["coin"].map(sym_of)
    return fl


def share_lines(per, total):
    s = per.sort_values(ascending=False)
    top = s.head(3)
    return float(top.sum()), float(total - top.sum())


def conc(I, W, si, decided, fills):
    """(coins armed in all, armed coins per hour median / max over the hours with at least one, coins with a fill per hour median / max)."""
    Is = I[(I["sel"] == si) & I["w"].isin(decided)]
    if not len(Is):
        return (0, 0, 0, 0, 0)
    h0 = ((Is["t0"] - lv.T0_MS) // 3_600_000).astype(int).to_numpy()
    h1 = ((Is["t1"] - 1 - lv.T0_MS) // 3_600_000).astype(int).to_numpy()
    cs = Is["w"].map(W["coin"]).to_numpy()
    pairs = {(h, c) for a, b, c in zip(h0, h1, cs) for h in range(a, b + 1)}
    per = pd.Series(1, index=pd.MultiIndex.from_tuples(sorted(pairs))).groupby(level=0).sum()
    out = [int(len({c for _, c in pairs})), int(per.median()), int(per.max())]
    if len(fills):
        hp = {(int((t - lv.T0_MS) // 3_600_000), c) for t, c in zip(fills["t_in"], fills["coin"])}
        pf = pd.Series(1, index=pd.MultiIndex.from_tuples(sorted(hp))).groupby(level=0).sum()
        out += [int(pf.median()), int(pf.max())]
    else:
        out += [0, 0]
    return tuple(out)


_CH = {}


def chains_c(s, EV, Wms):
    key = (s, Wms)
    if key not in _CH:
        _CH[key] = chains(EV.get(s, np.zeros(0, np.int64)), Wms)
    return _CH[key]


def n_episodes_armed(I, W, si, decided, EV, Wms, sym_of):
    """Episodes (chains) with an armed second of the selector inside a decided window."""
    Is = I[(I["sel"] == si) & I["w"].isin(decided)]
    coin_of = W["coin"].to_dict()
    seen = set()
    for w, t0 in zip(Is["w"], Is["t0"]):
        s = sym_of[int(coin_of[w])]
        st, en = chains_c(s, EV, Wms)
        k = int(np.searchsorted(st, t0, side="right") - 1)
        if k >= 0:
            seen.add((s, k))
    return seen


def exits_of(fl):
    if not len(fl):
        return ""
    return ", ".join(f"{HOW[int(k)]} {int(n)}" for k, n in fl["how"].value_counts().sort_index().items())


def stat_row(name, eps_armed, fills, extra=None):
    per_coin = fills.groupby("sym")["usd"].sum()
    per_ep = fills.groupby("ep")["usd"].sum()
    tot = float(fills["usd"].sum())
    t3, rest = share_lines(per_coin, tot) if len(per_coin) else (0.0, 0.0)
    mo = fills.groupby(fills["t_in"].map(mon4))["usd"].sum() if len(fills) else pd.Series(dtype=float)
    r = dict(row=name, episodes_armed=len(eps_armed), episodes_with_fill=int(per_ep.shape[0]), episodes_up=int((per_ep > 0).sum()), episodes_down=int((per_ep < 0).sum()), fills=len(fills), usd=tot,
             coins=int(len(per_coin)), up=int((per_coin > 0).sum()), down=int((per_coin < 0).sum()), flat=int((per_coin == 0).sum()), best3_usd=t3, usd_without_best3=rest,
             best_month=(mo.idxmax() if len(mo) else ""), best_month_usd=float(mo.max()) if len(mo) else 0.0, months_up=int((mo > 0).sum()), months_down=int((mo < 0).sum()))
    if extra:
        r.update(extra)
    return r


TAIL_USD = -5.0                                 # a fill that loses more than 5 $ at 500 $ is a tail (the vessel split of item 1)
BUCKETS = ((0, 1), (1, 3), (3, 10), (10, 30), (30, 120), (120, 599.9), (599.9, 1e9))
BUCKET_NAMES = ("<= 1 s", "1-3 s", "3-10 s", "10-30 s", "30-120 s", "120-600 s", "600 s (the time-out)")
KEYF = ["w", "sd", "rung", "t_in"]


def fill_vessel(u):
    return np.where(u > 0, "win", np.where(u >= TAIL_USD, "small minus", "tail"))


def time_buckets(base, W):
    """The base fills of the main selector by the time from the fill to the exit (s), by vessel: counts and $ (sums, no averages)."""
    d = (base["t_out"] - base["t_in"]) / 1000.0
    b = np.full(len(base), len(BUCKETS) - 1)
    for k, (lo, hi) in enumerate(BUCKETS):
        b = np.where((d > lo) & (d <= hi) if k else (d <= hi), k, b)
    ves = fill_vessel(base["usd"].to_numpy())
    rows = []
    for k, nm in enumerate(BUCKET_NAMES):
        r = dict(fill_to_exit=nm)
        tot_n, tot_u = 0, 0.0
        for v in ("win", "small minus", "tail"):
            m = (b == k) & (ves == v)
            r[f"{v} n"] = int(m.sum())
            r[f"{v} usd"] = float(base["usd"].to_numpy()[m].sum())
            tot_n += int(m.sum())
            tot_u += float(base["usd"].to_numpy()[m].sum())
        r["all n"] = tot_n
        r["all usd"] = tot_u
        rows.append(r)
    return pd.DataFrame(rows)


def compare(base, fl):
    """The fills of a lever against the base fills (same window, side, rung and entry time = the same fill) -> the merged table with the vessel of each side."""
    cb = ["w", "sd", "rung", "t_in", "how", "usd", "t_out", "ep", "sym", "p_in", "p_out"]
    cl = ["w", "sd", "rung", "t_in", "how", "usd", "t_out", "ep", "p_out", "p_in"]
    m = base[cb].merge(fl[cl], on=KEYF, how="outer", suffixes=("_b", "_l"), indicator=True)
    m["ep"] = m["ep_b"].where(m["ep_b"].notna() & (m["ep_b"] != ""), m["ep_l"])
    m["vb"] = np.where(m["usd_b"].notna(), fill_vessel(m["usd_b"].fillna(0.0).to_numpy()), "")
    m["vl"] = np.where(m["usd_l"].notna(), fill_vessel(m["usd_l"].fillna(0.0).to_numpy()), "")
    m["delta"] = m["usd_l"].fillna(0.0) - m["usd_b"].fillna(0.0)
    return m


def cmp_row(name, m, tot0, tot):
    both = m[m["_merge"] == "both"]
    ob, ol = m[m["_merge"] == "left_only"], m[m["_merge"] == "right_only"]
    r = dict(lever=name)
    for v, key in (("tail", "tails"), ("win", "wins"), ("small minus", "small minuses")):
        b_all = m[m["vb"] == v]
        bb = both[both["vb"] == v]
        r[f"base {key} n"] = len(b_all)
        r[f"base {key} usd"] = float(b_all["usd_b"].sum())
        r[f"{key} same fill n"] = len(bb)
        r[f"{key} same fill usd base"] = float(bb["usd_b"].sum())
        r[f"{key} same fill usd lever"] = float(bb["usd_l"].sum())
        if v == "tail":
            r["tails cut to small or win n"] = int((bb["vl"] != "tail").sum())
            r["tails smaller n"] = int(((bb["vl"] == "tail") & (bb["usd_l"] > bb["usd_b"] + 0.005)).sum())
            r["tails unchanged n"] = int((bb["delta"].abs() <= 0.005).sum())
            r["tails worse n"] = int((bb["delta"] < -0.005).sum())
        if v == "win":
            r["wins kept n"] = int((bb["usd_l"] > 0).sum())
            r["wins cut short n"] = int(((bb["usd_l"] > 0) & (bb["delta"] < -0.005)).sum())
            r["wins lost n (lever <= 0)"] = int((bb["usd_l"] <= 0).sum())
            r["wins lost usd"] = float(bb.loc[bb["usd_l"] <= 0, "delta"].sum())
    r["base fills with no same fill under the lever n"] = len(ob)
    r["base fills with no same fill under the lever usd"] = float(ob["usd_b"].sum())
    r["lever fills with no same fill in the base n"] = len(ol)
    r["lever fills with no same fill in the base usd"] = float(ol["usd_l"].sum())
    r["check: delta total"] = tot - tot0
    r["check: delta of the parts"] = float(m["delta"].sum())
    return r


def vessel_row(fl):
    u = fl["usd"].to_numpy()
    w, tl = u > 0, u < TAIL_USD
    sm = ~w & ~tl
    return dict(wins_n=int(w.sum()), wins_usd=float(u[w].sum()), small_minus_n=int(sm.sum()), small_minus_usd=float(u[sm].sum()), tails_n=int(tl.sum()), tails_usd=float(u[tl].sum()))


ASSUMPTIONS = (
    ("1. the grid rests on both sides from before the burst (fills on ordinary noise)", ("arm only the burst side", "arm only while the coin moves", "burst side only and moving")),
    ("2. a rung re-arms after its position closed (re-entry into the same falling move)", ("no re-arm of a rung", "one fill per side and window", "first fill of an episode only")),
    ("3. 500 $ flat on every rung", ("size grows with depth",)),
    ("4. the exit target = the centre fixed at the entry", ("exit target on the live centre",)),
    ("5. the Kalman gain 0.05 / s and the 1 800-s sigma, the same for every coin", ("Kalman gain",)),
    ("6. the only return reaction of a virtual limit is a 25 % retrace", ("reaction: turn 10 %", "reaction: turn 50 %", "return reaction threshold fitted per coin")),
)


def assumptions_report(outd, base, results, names, groups, changes, LV):
    """One block per assumption: the rows (total, change, fills, coins, the vessels wins / small minus / tails with counts and $), and per burst (armed episode) where it gains and where it loses; counts and sums only."""
    vrows = []
    for li in sorted(results):
        r = vessel_row(results[li])
        r.update(lever=names[li], group=groups[li], usd=float(results[li]["usd"].sum()), fills=len(results[li]))
        vrows.append(r)
    VR = pd.DataFrame(vrows)[["lever", "group", "fills", "usd", "wins_n", "wins_usd", "small_minus_n", "small_minus_usd", "tails_n", "tails_usd"]]
    VR.to_csv(f"{outd}/vessels-per-lever.csv", index=False)
    md = ["# The assumptions of coin_fit tested one at a time (main selector: top 20, armed 24 h; the base = the 600-s hold)\n",
          "Owner: «есть еще дебильные допущения саботирующие намеренно страту? как вот этот тайм бейсд?». None of the six is his. Each row = that assumption changed ALONE against the base on the same armed windows; the fit history windows are re-run under the same setting. "
          "Vessels of a row = its fills by $ at its own sizes: win > 0, small minus 0 to -5, tail < -5. Sums and counts only; the per-burst lists are the armed episodes where the row changes the most.\n"]
    b = VR[VR["lever"] == "base"].iloc[0]
    for title, keys in ASSUMPTIONS:
        md.append(f"\n## {title}\n")
        sel = [li for li in sorted(results) if any(names[li].startswith(k) for k in keys)]
        t = [dict(row="base (the old setting)", usd=b["usd"], change=0.0, fills=int(b["fills"]), coins_up_down="", wins=f"{int(b['wins_n'])} / {b['wins_usd']:+,.0f}", small_minus=f"{int(b['small_minus_n'])} / {b['small_minus_usd']:+,.0f}", tails=f"{int(b['tails_n'])} / {b['tails_usd']:+,.0f}")]
        for li in sel:
            v = VR[VR["lever"] == names[li]].iloc[0]
            lr = LV[LV["lever"] == names[li]].iloc[0]
            t.append(dict(row=names[li], usd=v["usd"], change=v["usd"] - b["usd"], fills=int(v["fills"]), coins_up_down=f"{int(lr['coins_up'])} / {int(lr['coins_down'])}", wins=f"{int(v['wins_n'])} / {v['wins_usd']:+,.0f}", small_minus=f"{int(v['small_minus_n'])} / {v['small_minus_usd']:+,.0f}", tails=f"{int(v['tails_n'])} / {v['tails_usd']:+,.0f}"))
        md.append(ag.md(pd.DataFrame(t), 0))
        for li in sel:
            ch = changes.get(li)
            if ch is None or not len(ch):
                continue
            md.append(f"\n### {names[li]}: {len(ch)} episodes changed ({int((ch['delta'] > 0).sum())} up / {int((ch['delta'] < 0).sum())} down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))\n")
            for _, x in pd.concat([ch.sort_values('delta', ascending=False).head(6), ch.sort_values('delta').head(6)]).iterrows():
                md.append(f"- {x['ep']} | {x['first_fill']} | {x['base_usd']:+.0f} ({int(x['base_fills'])}) -> {x['lever_usd']:+.0f} ({int(x['lever_fills'])}) | base exits: {x['base_exits']} | row exits: {x['lever_exits']}")
    open(f"{outd}/assumptions.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    return VR


def exit_family(outd, base, results, names, groups, W, sym_of):
    """Per exit rule: which tails it cuts and which wins it loses, by fill (same window, side, rung, entry), by episode; counts and sums only."""
    os.makedirs(f"{outd}/exit-family", exist_ok=True)
    tot0 = float(base["usd"].sum())
    tb = time_buckets(base, W)
    tb.to_csv(f"{outd}/exit-family/fill-to-exit-time-base.csv", index=False)
    rows = []
    md = ["# Exit family: which tails each exit rule cuts and which wins it loses (main selector, base = the 600-s time-out, no stop = the old assumption)\n",
          "Owner: «что значит висели 600 секунд?))) зачем?)» - the 600-s hold without a stop was our assumption, never his. A fill = one limit order that was hit (window, side, rung, entry time); "
          "the same fill is matched between the base and the rule. Vessels: win = the fill nets > 0 $; small minus = 0 to -5 $; tail = loses more than 5 $ (500 $ a position, fees in). "
          "Sums and counts only. Seen data, nothing registered.\n",
          "\n## The base fills by the time from the fill to the exit (how long the wins take)\n", ag.md(tb, 0)]
    for li in sorted(results):
        if groups[li] not in ("exit", "stop", "exit2", "exit3", "cancel", "assume", "assume2", "kalman"):
            continue
        m = compare(base, results[li])
        tot = float(results[li]["usd"].sum())
        rows.append(cmp_row(names[li], m, tot0, tot))
        if groups[li] not in ("exit2", "exit3"):
            continue
        mc = m.copy()
        mc["pred"] = mc["w"].map(W["pred"]).map({0.0: "A", 1.0: "B", 2.0: "C"}).fillna("?")
        mc["coin_p90_s"] = mc["w"].map(W["tc90"]) / 1000.0
        mc["coin_p50_s"] = mc["w"].map(W["tc50"]) / 1000.0
        ch = mc[(mc["delta"].abs() > 0.005) | (mc["_merge"] != "both")].copy()
        tn = names[li].replace(" ", "_").replace("'", "").replace("%", "pct").replace("/", "-")
        out = pd.DataFrame(dict(coin=ch["sym"].fillna(ch["w"].map(W["sym"])), episode=ch["ep"], fill_time=ch["t_in"].map(hms4), side=np.where(ch["sd"] > 0, "buy", "sell"), rung=ch["rung"].astype(int) + 1,
                                expected_class=ch["pred"], coin_p50_s=ch["coin_p50_s"], coin_p90_s=ch["coin_p90_s"], same_fill=ch["_merge"].map({"both": "yes", "left_only": "base only", "right_only": "rule only"}),
                                base_exit=ch["how_b"].map(lambda k: HOW.get(int(k), "") if k == k else ""), base_exit_time=ch["t_out_b"].map(lambda x: hms4(x) if x == x else ""), base_usd=ch["usd_b"], base_vessel=ch["vb"],
                                rule_exit=ch["how_l"].map(lambda k: HOW.get(int(k), "") if k == k else ""), rule_exit_time=ch["t_out_l"].map(lambda x: hms4(x) if x == x else ""), rule_usd=ch["usd_l"], rule_vessel=ch["vl"], delta_usd=ch["delta"],
                                t_in_ms=ch["t_in"], price_in=ch["p_in_b"].fillna(ch["p_in_l"]), base_t_out_ms=ch["t_out_b"], base_price_out=ch["p_out_b"], rule_t_out_ms=ch["t_out_l"], rule_price_out=ch["p_out_l"], sd=ch["sd"],
                                window_ms=ch["w"].map(W["D"]), c0=ch["w"].map(W["c0"]), sg0=ch["w"].map(W["sg0"]), r0=ch["w"].map(W["r0"]), r1=ch["w"].map(W["r1"]), r2=ch["w"].map(W["r2"]), r3=ch["w"].map(W["r3"]), r4=ch["w"].map(W["r4"])))
        out.sort_values("delta_usd").to_csv(f"{outd}/exit-family/{li:02d}-{tn}-fills-changed.csv", index=False)
        bo = mc[mc["_merge"] == "both"]
        g = pd.DataFrame(dict(
            tails_cut_n=bo.groupby("ep").apply(lambda x: int(((x["vb"] == "tail") & (x["vl"] != "tail")).sum())),
            tails_cut_usd=bo.groupby("ep").apply(lambda x: float(x.loc[(x["vb"] == "tail") & (x["vl"] != "tail"), "delta"].sum())),
            tails_smaller_n=bo.groupby("ep").apply(lambda x: int(((x["vb"] == "tail") & (x["vl"] == "tail") & (x["delta"] > 0.005)).sum())),
            wins_lost_n=bo.groupby("ep").apply(lambda x: int(((x["vb"] == "win") & (x["usd_l"] <= 0)).sum())),
            wins_lost_usd=bo.groupby("ep").apply(lambda x: float(x.loc[(x["vb"] == "win") & (x["usd_l"] <= 0), "delta"].sum())),
            wins_cut_short_n=bo.groupby("ep").apply(lambda x: int(((x["vb"] == "win") & (x["usd_l"] > 0) & (x["delta"] < -0.005)).sum()))))
        tot_ep = mc.groupby("ep").agg(base_usd=("usd_b", "sum"), rule_usd=("usd_l", "sum"), base_fills=("usd_b", "count"), rule_fills=("usd_l", "count"), delta_usd=("delta", "sum"))
        g = tot_ep.join(g, how="left").fillna(0)
        g = g[(g["delta_usd"].abs() > 0.005)].copy()
        g["coin"] = g.index.str.split("|").str[0]
        g = g.sort_values("delta_usd")
        g.reset_index().rename(columns={"ep": "episode"}).to_csv(f"{outd}/exit-family/{li:02d}-{tn}-episodes.csv", index=False)
        ne = int((g["tails_cut_n"] > 0).sum())
        nw = int((g["wins_lost_n"] > 0).sum())
        md.append(f"\n## {names[li]}\n")
        r = rows[-1]
        md.append(f"- total {tot:+,.0f} $ against the base {tot0:+,.0f} $ (delta {tot - tot0:+,.0f} $); episodes changed {len(g)}, episodes with a tail cut {ne}, episodes with a win lost {nw}.")
        md.append(f"- tails of the base {r['base tails n']} ({r['base tails usd']:+,.0f} $): the same fill under the rule {r['tails same fill n']}, cut to a small minus or a win {r['tails cut to small or win n']}, still a tail but smaller {r['tails smaller n']}, unchanged {r['tails unchanged n']}, worse {r['tails worse n']}; their $ {r['tails same fill usd base']:+,.0f} -> {r['tails same fill usd lever']:+,.0f}.")
        md.append(f"- wins of the base {r['base wins n']} ({r['base wins usd']:+,.0f} $): the same fill {r['wins same fill n']}, kept {r['wins kept n']} (cut short {r['wins cut short n']}), lost (rule nets <= 0) {r['wins lost n (lever <= 0)']} ({r['wins lost usd']:+,.0f} $); their $ {r['wins same fill usd base']:+,.0f} -> {r['wins same fill usd lever']:+,.0f}.")
        md.append(f"- fills only in the base {r['base fills with no same fill under the lever n']} ({r['base fills with no same fill under the lever usd']:+,.0f} $), only under the rule {r['lever fills with no same fill in the base n']} ({r['lever fills with no same fill in the base usd']:+,.0f} $).")
        md.append("\nEpisodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $")
        for ep, x in g.head(10).iterrows():
            md.append(f"- {ep} | {x['base_usd']:+.0f} | {x['rule_usd']:+.0f} | {int(x['tails_cut_n'])} / {x['tails_cut_usd']:+.0f} | {int(x['wins_lost_n'])} / {x['wins_lost_usd']:+.0f}")
        md.append("\nEpisodes where the rule loses the most:")
        for ep, x in g.tail(10).iloc[::-1].iterrows():
            md.append(f"- {ep} | {x['base_usd']:+.0f} | {x['rule_usd']:+.0f} | {int(x['tails_cut_n'])} / {x['tails_cut_usd']:+.0f} | {int(x['wins_lost_n'])} / {x['wins_lost_usd']:+.0f}")
    CR = pd.DataFrame(rows)
    CR.to_csv(f"{outd}/exit-family/tails-and-wins-per-rule.csv", index=False)
    md.insert(4, "\n## Per rule: the tails and the wins of the base under each exit-type rule\n\n" + ag.md(CR, 0))
    open(f"{outd}/exit-family/exit-family.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    return tb, CR


def main(argv):
    attrs_path, events_path, watch_path, shard_dir, outd = argv[:5]
    old_s2 = argv[5] if len(argv) > 5 else ""
    os.makedirs(outd, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    A = pd.DataFrame(M, columns=list(AI))
    W, T, I = load(shard_dir)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    W["sym"] = W["coin"].map(sym_of)
    SH = h_money(W, T)
    pool = pools(W)
    notes = []
    # ---------------------------------------------------------------- reconciliation of the base history against the coin-fit run
    if old_s2:
        Wo, To, off = [], [], 0
        for f in sorted(glob.glob(f"{old_s2}/shard*.npz")):
            s = np.load(f, allow_pickle=True)
            w_, t_ = s["W"], s["T"].copy()
            if len(t_):
                t_[:, 0] += off
            off += len(w_)
            Wo.append(w_)
            To.append(t_)
        Wo = pd.DataFrame(np.concatenate(Wo), columns=list(cf.WCOLS))
        To = np.concatenate(To)
        So = np.zeros((len(Wo), 4))
        v = To[:, 1].astype(int)
        m = v < 4
        np.add.at(So, (To[m, 0].astype(int), v[m]), To[m, 9] * POS / 1e4)
        Hn = W[(W["fam"] == 0) & (W["status"] == 0)]
        key_ix = {(int(c), int(k)): i for i, c, k in zip(Hn.index, Hn["coin"], Hn["id"])}
        diffs, miss, ok_n = [], 0, 0
        for i, r in Wo[(Wo["kind"] == 0) & (Wo["status"] == 0)].iterrows():
            j = key_ix.get((int(r["coin"]), int(r["k"])))
            if j is None:
                miss += 1
                continue
            d = float(np.abs(SH[0][j] - So[i]).max())
            diffs.append(d)
            ok_n += d < 1e-6
        notes.append(f"reconciliation of the fit-history windows under the base setting against the coin-fit run: {len(diffs)} windows compared, {ok_n} equal to the cent (max |difference| {max(diffs) if diffs else float('nan'):.6f} $), {miss} windows of the old run missing here")
        print(notes[-1], flush=True)
    # ---------------------------------------------------------------- the decision per lever setting
    vf_by_li, sc_by_li = {}, {}
    for li in sorted(SH):
        vf_by_li[li], sc_by_li[li] = decide(W, SH[li], pool)
    Tw = W[(W["fam"] == 1) & (W["status"] == 0)]
    print(f"armed windows with a fit {len(Tw)}; decided under the base {int(vf_by_li[0].notna().sum())}; status counts {W[W['fam'] == 1]['status'].value_counts().to_dict()}", flush=True)
    armed_w = {si: set(I[I["sel"] == si]["w"]) for si in range(len(lv.SELECTORS))}
    # ---------------------------------------------------------------- the events and the watchlist
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    evs["h"] = ((evs["tk"] - lv.T0_MS) // 3_600_000).astype(int)
    evs["rk"] = [int(rank[h, widx[s]]) if (s in widx and 0 <= h < lv.NH) else 0 for h, s in zip(evs["h"], evs["sym"])]
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    fitted = {str(asyms[c]) for c in np.unique(M[:, AI["coin"]]).astype(int) if int((M[:, AI["coin"]] == c).sum()) >= cf.MINKNOWN + 1}
    lines = []
    for N in lv.LISTS:
        on = (rank >= 1) & (rank <= N)
        lines.append(dict(list=f"top {N}", distinct_coins=int(on.any(axis=0).sum()), on_at_once_min=int(on.sum(axis=1).min()), on_at_once_max=int(on.sum(axis=1).max()),
                          events_on_list=int(((evs["rk"] >= 1) & (evs["rk"] <= N)).sum()), events_on_list_fitted_coins=int(((evs["rk"] >= 1) & (evs["rk"] <= N) & evs["sym"].isin(fitted)).sum()),
                          coins_with_wick_while_on_list=int(evs[(evs["rk"] >= 1) & (evs["rk"] <= N)]["sym"].nunique())))
    elig = (rank >= 1).sum(axis=1)
    LST = pd.DataFrame(lines)
    LST.to_csv(f"{outd}/watchlist.csv", index=False)
    print(LST.to_string(), flush=True)
    # ---------------------------------------------------------------- the selector table (every selector under the base setting)
    rows, fills_by_sel = [], {}
    Ab = A[A["coin"].isin([c for c in np.unique(M[:, AI["coin"]]) if str(asyms[int(c)]) in fitted])]
    for si, sel in enumerate(lv.SELECTORS):
        ri = lv.RUNS.index(("T", si, 0))
        Wms = sel["w"] * 60_000
        Tr = run_fills(T, ri, vf_by_li[0], W)
        dec = {w for w in armed_w[si] if vf_by_li[0].get(w, np.nan) == vf_by_li[0].get(w, np.nan)}
        fl = add_episode(Tr[Tr["w"].isin(dec)], sym_of, EV, Wms)
        fills_by_sel[si] = fl
        Is = I[(I["sel"] == si) & I["w"].isin(dec)].copy()
        Is["coin"] = Is["w"].map(W["coin"])
        nb = nbf = 0
        for c, g in Ab.groupby("coin"):
            ii = Is[Is["coin"] == c]
            if not len(ii):
                continue
            a0, a1 = ii["t0"].to_numpy(), ii["t1"].to_numpy()
            ff = fl[fl["coin"] == c]
            for tf_, tl_ in zip(g["t_first"], g["t_last"]):
                if ((a0 <= tf_) & (a1 > tf_)).any():
                    nb += 1
                    if len(ff) and ((ff["t_in"] >= tf_ - 1000) & (ff["t_in"] <= tl_ + 600_000)).any():
                        nbf += 1
        cc = conc(I, W, si, dec, fl)
        eps = n_episodes_armed(I, W, si, dec, EV, Wms, sym_of)
        hrs = float(((Is["t1"] - Is["t0"]).sum()) / 3.6e6) if len(Is) else 0.0
        extra = dict(armed_coin_hours=hrs, bursts_in_armed_time=nb, bursts_with_fill=nbf, coins_armed=cc[0], armed_per_hour_median=cc[1], armed_per_hour_max=cc[2], fill_coins_per_hour_median=cc[3], fill_coins_per_hour_max=cc[4])
        rows.append(stat_row(sel["name"], eps, fl, extra))
    SELT = pd.DataFrame(rows)
    # the reading rule of the turbo-critic (F4), written before the run: holds = the episodes' money above zero with episodes up > down and >= 8 of 12 months up, at 24 h AND at 72 h; a lead = one of the two; otherwise the money was in the outcome-chosen window
    def holds(r):
        return bool(r["usd"] > 0 and r["episodes_up"] > r["episodes_down"] and r["months_up"] >= 8)
    h24 = holds(SELT[SELT["row"] == "top 20, armed 24 h"].iloc[0])
    h72 = holds(SELT[SELT["row"] == "top 20, armed 72 h"].iloc[0])
    label = "holds" if (h24 and h72) else ("a lead (one H only: " + ("24 h" if h24 else "72 h") + ")" if (h24 or h72) else "the money was in the outcome-chosen window (rule: neither H holds)")
    notes.append(f"reading rule of the turbo-critic F4 applied by code: top 20 armed 24 h holds = {h24}, armed 72 h holds = {h72} -> {label}")
    print(notes[-1], flush=True)
    SELT.to_csv(f"{outd}/selectors.csv", index=False)
    print(SELT[["row", "episodes_armed", "episodes_with_fill", "fills", "usd", "coins", "up", "down"]].to_string(), flush=True)
    # ---------------------------------------------------------------- the levers on the main selector
    si = lv.MAIN_SEL
    Wms = lv.SELECTORS[si]["w"] * 60_000
    dec0 = {w for w in armed_w[si] if vf_by_li[0].get(w, np.nan) == vf_by_li[0].get(w, np.nan)}
    base = fills_by_sel[si]
    eps_base = n_episodes_armed(I, W, si, dec0, EV, Wms, sym_of)
    base_ep = base.groupby("ep")["usd"].sum()
    base_coin = base.groupby("sym")["usd"].sum()
    tot0 = float(base["usd"].sum())
    results = {0: base}
    for li in range(1, len(lv.LEVERS)):
        ri = lv.RUNS.index(("T", si, li))
        Tr = run_fills(T, ri, vf_by_li[li], W)
        dec = {w for w in armed_w[si] if vf_by_li[li].get(w, np.nan) == vf_by_li[li].get(w, np.nan)}
        results[li] = add_episode(Tr[Tr["w"].isin(dec)], sym_of, EV, Wms)
    predW = W["pred"]

    def size(a, b):
        def f(fl):
            fl = fl.copy()
            pr = fl["w"].map(predW)
            fl["usd"] = fl["usd"] * np.where(pr == 0, a, np.where(pr == 1, b, 1.0))
            return fl
        return f

    def first_fill(fl):
        return fl.sort_values(["ep", "t_in", "rung"]).groupby("ep").head(1).copy()

    aggs = {"size A x2": size(2.0, 1.0), "size B x0.5": size(1.0, 0.5), "size B x0": size(1.0, 0.0), "first fill of an episode only": first_fill}
    names = {li: lv.LEVERS[li]["name"] for li in range(len(lv.LEVERS))}
    groups = {li: lv.LEVERS[li]["group"] for li in range(len(lv.LEVERS))}
    for k, fn in aggs.items():
        li = len(names)
        names[li] = k
        groups[li] = "size" if k.startswith("size") else "fills"
        results[li] = fn(base)
    # the exit rules + the side off after a break exit (the base and every rule of the exit family): the same fills, the later ones of the side after the first break exit dropped, history and armed windows alike
    so_levers = [0] + [li for li in range(lv.N_LEV_OLD, len(lv.LEVERS))]
    for li0 in so_levers:
        rh = lv.RUNS.index(("H", -1, li0))
        rt = lv.RUNS.index(("T", si, li0))
        Hf = side_off_filter(T[T["run"] == rh])
        S2 = np.zeros((len(W), 4))
        np.add.at(S2, (Hf["w"].to_numpy(), Hf["vid"].to_numpy()), Hf["net"].to_numpy() * POS / 1e4)
        vf2, _ = decide(W, S2, pool)
        Tf = side_off_filter(T[T["run"] == rt])
        Tr2 = run_fills(Tf, rt, vf2, W)
        dec2 = {w for w in armed_w[si] if vf2.get(w, np.nan) == vf2.get(w, np.nan)}
        li = len(names)
        names[li] = ("base (600-s time-out)" if li0 == 0 else lv.LEVERS[li0]["name"]) + " + the side stands aside after a break exit"
        groups[li] = "exit3"
        results[li] = add_episode(Tr2[Tr2["w"].isin(dec2)], sym_of, EV, Wms)
        print(f"side off after a break exit: {names[li]}: {len(results[li])} fills, {results[li]['usd'].sum():+.0f} $", flush=True)
    # ---- the assumptions of coin_fit (owner: «есть еще дебильные допущения саботирующие намеренно страту?»), one at a time against the base ----
    def rows_of(li0, kind):
        return T[T["run"] == lv.RUNS.index((kind, -1 if kind == "H" else si, li0))]

    def first_per(keys):
        def f(Tr):
            return Tr.sort_values("t_in", kind="stable").drop_duplicates(["w", "vid"] + keys, keep="first") if len(Tr) else Tr
        return f

    def scale_depth(power):
        def f(Tr):
            Tr = Tr.copy()
            Tr["net"] = Tr["net"] * 5.0 * (Tr["rung"] + 1) ** power / sum((k + 1) ** power for k in range(5))
            return Tr
        return f

    def derived(fn, name, group, li0=0):
        Hf = fn(rows_of(li0, "H"))
        S2 = np.zeros((len(W), 4))
        np.add.at(S2, (Hf["w"].to_numpy(), Hf["vid"].to_numpy()), Hf["net"].to_numpy() * POS / 1e4)
        vf2, _ = decide(W, S2, pool)
        Tf = fn(rows_of(li0, "T"))
        rt = lv.RUNS.index(("T", si, li0))
        Tr2 = run_fills(Tf, rt, vf2, W)
        dec2 = {w for w in armed_w[si] if vf2.get(w, np.nan) == vf2.get(w, np.nan)}
        li = len(names)
        names[li], groups[li] = name, group
        results[li] = add_episode(Tr2[Tr2["w"].isin(dec2)], sym_of, EV, Wms)
        print(f"derived {name}: {len(results[li])} fills, {results[li]['usd'].sum():+.0f} $", flush=True)

    derived(first_per(["sd", "rung"]), "no re-arm of a rung within the window (one fill per rung and window)", "assume2")
    derived(first_per(["sd"]), "one fill per side and window", "assume2")
    derived(scale_depth(1), "size grows with depth 1:2:3:4:5 (same notional for a full ladder)", "assume2")
    derived(scale_depth(2), "size grows with depth 1:4:9:16:25 (same notional for a full ladder)", "assume2")
    nm2li = {lv.LEVERS[k]["name"]: k for k in range(len(lv.LEVERS))}

    def fitted(opts, name):
        """The per-coin choice among options (li, vid) by the money of the coin's last 8 earlier burst windows (as the variant choice); the options' history money from their own history runs."""
        Sx = np.column_stack([SH[l][:, v] for l, v in opts])
        vfx = decide_n(W, Sx, pool)
        parts = []
        for o, (l, v) in enumerate(opts):
            ws = set(vfx[vfx == o].index)
            if not ws:
                continue
            Tr = rows_of(l, "T")
            Tr = Tr[(Tr["vid"] == v) & Tr["w"].isin(ws)].copy()
            Tr["usd"] = Tr["net"] * POS / 1e4
            Tr["coin"] = Tr["w"].map(W["coin"])
            parts.append(Tr)
        Tr = pd.concat(parts) if parts else rows_of(0, "T").iloc[:0].assign(usd=0.0, coin=0)
        dec = {w for w in armed_w[si] if vfx.get(w, np.nan) == vfx.get(w, np.nan)}
        li = len(names)
        names[li], groups[li] = name, "assume2"
        results[li] = add_episode(Tr[Tr["w"].isin(dec)], sym_of, EV, Wms)
        print(f"fitted {name}: {len(opts)} options, {len(results[li])} fills, {results[li]['usd'].sum():+.0f} $", flush=True)

    t10, t50 = nm2li["reaction: turn 10 %"], nm2li["reaction: turn 50 %"]
    fitted([(0, v) for v in range(4)] + [(t10, 2), (t10, 3), (t50, 2), (t50, 3)], "return reaction threshold fitted per coin (retrace 10 / 25 / 50 % for the virtual limits; 8 options)")
    kl = [0] + [k for k in range(len(lv.LEVERS)) if lv.LEVERS[k]["group"] == "kalman"]
    fitted([(l, v) for l in kl for v in range(4)], "Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options)")
    lrows, changes = [], {}
    mo_b = base.groupby(base["t_in"].map(mon4))["usd"].sum()
    for li in sorted(results):
        fl = results[li]
        per = fl.groupby("sym")["usd"].sum()
        ix = per.index.union(base_coin.index)
        delta_coin = per.reindex(ix).fillna(0.0) - base_coin.reindex(ix).fillna(0.0)
        tot = float(fl["usd"].sum())
        d = tot - tot0
        ep_l = fl.groupby("ep")["usd"].sum()
        ie = ep_l.index.union(base_ep.index)
        dep = ep_l.reindex(ie).fillna(0.0) - base_ep.reindex(ie).fillna(0.0)
        mo_l = fl.groupby(fl["t_in"].map(mon4))["usd"].sum()
        im = mo_l.index.union(mo_b.index)
        dmo = mo_l.reindex(im).fillna(0.0) - mo_b.reindex(im).fillna(0.0)
        sh3 = shm = np.nan
        note = ""
        if li and d != 0:
            sh3 = delta_coin.sort_values(ascending=(d < 0)).head(3).sum() / d
            shm = dmo.sort_values(ascending=(d < 0)).iloc[0] / d if len(dmo) else np.nan
            nchg = int((delta_coin.abs() > 1e-9).sum())
            if nchg <= 3 or sh3 >= 1.0:
                note = "carried by <= 3 coins"
        if li == 0:
            note = "the old assumption: 600-s time-out, no stop"
        lrows.append(dict(lever=names[li], group=groups[li], usd=tot, delta=d, fills=len(fl), episodes_changed=int((dep.abs() > 1e-9).sum()), episodes_up=int((dep > 1e-9).sum()), episodes_down=int((dep < -1e-9).sum()),
                          coins_up=int((delta_coin > 1e-9).sum()), coins_down=int((delta_coin < -1e-9).sum()), share_best3_coins=sh3, share_best_month=shm, note=note))
        if li:
            ch = pd.DataFrame(dict(ep=dep.index, base_usd=base_ep.reindex(dep.index).fillna(0.0).values, lever_usd=ep_l.reindex(dep.index).fillna(0.0).values, delta=dep.values))
            ch = ch[ch["delta"].abs() > 1e-9].copy()
            ch["coin"] = ch["ep"].str.split("|").str[0]
            st0 = {}
            for s_, g_ in base.groupby("ep"):
                st0[s_] = g_["t_in"].min()
            for s_, g_ in fl.groupby("ep"):
                st0.setdefault(s_, g_["t_in"].min())
            ch["first_fill"] = ch["ep"].map(st0).map(hms4)
            ch["base_fills"] = ch["ep"].map(base.groupby("ep").size()).fillna(0).astype(int)
            ch["lever_fills"] = ch["ep"].map(fl.groupby("ep").size()).fillna(0).astype(int)
            ch["base_exits"] = ch["ep"].map(base.groupby("ep").apply(exits_of)).fillna("")
            ch["lever_exits"] = ch["ep"].map(fl.groupby("ep").apply(exits_of)).fillna("")
            ch = ch.sort_values("delta")
            changes[li] = ch
            ch.to_csv(f"{outd}/lever-{li:02d}-" + names[li].replace(" ", "_").replace("%", "pct").replace("/", "-").replace(":", "-").replace("'", "") + "-episodes.csv", index=False)
    LV = pd.DataFrame(lrows)
    LV.to_csv(f"{outd}/levers.csv", index=False)
    VR = assumptions_report(outd, base, results, names, groups, changes, LV)
    print(VR.to_string(), flush=True)
    print(LV[["lever", "usd", "delta", "fills", "coins_up", "coins_down", "share_best3_coins", "note"]].to_string(), flush=True)
    TB, CR = exit_family(outd, base, results, names, groups, W, sym_of)
    print(TB.to_string(), flush=True)
    print(CR[[c for c in CR.columns if c in ('lever', 'base tails n', 'tails same fill n', 'tails cut to small or win n', 'tails smaller n', 'tails worse n', 'base wins n', 'wins same fill n', 'wins lost n (lever <= 0)', 'wins lost usd', 'check: delta total', 'check: delta of the parts')]].to_string(), flush=True)
    # ---------------------------------------------------------------- the casebook of the main selector
    casebook(outd, W, A, M, asyms, base, vf_by_li[0], sc_by_li[0], I, si, evs, EV, Wms, sym_of)
    # ---------------------------------------------------------------- the report
    rep = ["# TK-1125 levers on the per-coin fit (seen data 12.12.2025 - 13.11.2026, nothing registered)\n"]
    rep += [f"- {n}" for n in notes]
    rep.append("\n## Watchlist (rolling, from data before the hour)\n")
    rep.append(ag.md(LST, 0))
    rep.append(f"\nEligible coins per hour (a finite 3-h NATR and a trailing 24-h quote volume >= {lv.VOL_MIN:,.0f} $): min {int(elig.min())}, median {int(np.median(elig))}, max {int(elig.max())}.\n")
    rep.append("\n## Selectors (money of the chosen variant, $ at 500 $ a position, fees in)\n")
    rep.append(ag.md(SELT, 0))
    rep.append("\n## Levers on the main selector (each alone against the base)\n")
    rep.append(ag.md(LV, 2))
    rep.append("\nThe row `base` is the 600-s time-out with no stop: the old assumption, not the owner's. The rows of group exit2 are the owner's exit family (the 4 ms counted in the time-out exit); the rows of group exit3 are the same rules with the side standing aside after its first break exit in the window.\n")
    rep.append("\n## The base fills by the time from the fill to the exit\n")
    rep.append(ag.md(TB, 0))
    rep.append("\n## Tails and wins of the base under each exit-type rule (same fill matched)\n")
    rep.append(ag.md(CR, 0))
    open(f"{outd}/levers-report.md", "w", encoding="utf-8").write("\n".join(rep) + "\n")
    json.dump(dict(armed_windows_with_fit=int(len(Tw)), decided_base=int(vf_by_li[0].notna().sum()), main_episodes_armed=len(eps_base)), open(f"{outd}/meta.json", "w"))
    print("done", flush=True)


def casebook(outd, W, A, M, asyms, fills, vf, sc, I, si, evs, EV, Wms, sym_of):
    """Per coin, per armed episode in time order: the wicks (bursts) and the fills interleaved with what the fit had set in advance for the window of the fill; a line per episode and per coin. No averages."""
    md = ["# Casebook: top-20 watchlist, armed 24 h after a wick, the base setting\n",
          "Per coin, per armed episode (a chain of wicks, each within 24 h of the previous one), in time order. Times GMT+4. `set in advance` = what the fit knew at the start of the window of the fill (a window is at most 2 h): "
          "the Kalman centre, the MAD band (sigma) in bps, the limits in % from the centre (five rungs, both sides), the variant the coin's last 8 earlier burst windows chose, the class its earlier bursts expect. "
          "`wick` = a catalogue wick (depth from the centre, how fast half of it came back, the class of its burst). A wick is known at the close of its candle. $ at 500 $ a position, fees in. No averages.\n"]
    cases_rows, fill_rows = [], []
    decided_w = {w for w in W.index if W.loc[w, "fam"] == 1 and vf.get(w, np.nan) == vf.get(w, np.nan)}
    for sym, g in fills.groupby("sym"):
        pass
    coin_syms = sorted({sym_of[int(c)] for c in W.loc[sorted(decided_w), "coin"]}) if decided_w else []
    per_coin_rows = []
    for sym in coin_syms:
        cid = [k for k, v in sym_of.items() if v == sym][0]
        a = A[A["coin"] == cid]
        st, en = chains(EV.get(sym, np.zeros(0, np.int64)), Wms)
        fl_c = fills[fills["sym"] == sym]
        # armed hours per episode on the list from I
        Wc = W[(W["coin"] == cid) & (W["fam"] == 1)]
        Ic = I[(I["sel"] == si) & I["w"].isin(Wc.index) & I["w"].isin(decided_w)]
        if not len(Ic):
            continue
        ep_of_iv = np.searchsorted(st, Ic["t0"].to_numpy(), side="right") - 1
        ep_hours = pd.Series((Ic["t1"] - Ic["t0"]).to_numpy() / 3.6e6).groupby(ep_of_iv).sum()
        ep_first = pd.Series(Ic["t0"].to_numpy()).groupby(ep_of_iv).min()
        usd_c = fl_c["usd"].sum()
        md.append(f"\n## {sym}: {len(ep_hours)} armed episodes on the list, {fl_c['ep'].nunique()} with fills, {len(fl_c)} fills, ${usd_c:+,.0f}\n")
        n_ep_fill = 0
        for k in sorted(ep_hours.index):
            e_fl = fl_c[fl_c["ep"] == f"{sym}|{k}"].sort_values("t_in")
            evw = evs[(evs["sym"] == sym) & (evs["tk"] >= st[k] - 1) & (evs["tk"] <= en[k] - Wms + 1)].sort_values("tk")
            md.append(f"\n### {sym} episode from {hms4(st[k])} (the first wick known), on the list {ep_hours[k]:.1f} h, {len(evw)} wicks\n")
            items = []
            for _, e in evw.iterrows():
                b = a[(a["side"] == e["side"]) & (a["t_first"] <= e["tx_ms"] + 1) & (a["t_last"] >= e["tx_ms"] - 1)]
                bc = CLSN.get(int(b["cls"].iloc[0]), "?") if len(b) and b["cls"].iloc[0] == b["cls"].iloc[0] else "?"
                items.append((e["tx_ms"], f"wick {hms4(e['tx_ms'])} {'down' if e['side'] == 1 else 'up'} {e['depth_c']:.1f} % from the centre, half back {('%.1f s' % e['half_s']) if e['half_s'] == e['half_s'] else 'never in 600 s'}, class {bc}"))
            last_w = None
            for _, f_ in e_fl.iterrows():
                w = int(f_["w"])
                r = W.loc[w]
                if w != last_w:
                    v = vf.get(w, np.nan)
                    vtxt = VN[int(v)] if v == v and v >= 0 else "stand aside"
                    s_, ne, best = sc.get(w, (np.full(4, np.nan), 0, None))
                    pc, cnt = lv.predict_class(a["cls"].to_numpy(), a["t_last"].to_numpy(), r["D"])
                    ptxt = CLSN.get(int(pc), "unknown") if pc == pc else "unknown"
                    rungs = [r[f"r{i}"] * r["sg0"] / r["c0"] * 100 for i in range(5)]
                    items.append((f_["t_in"] - 1, f"set in advance (window from {hms4(r['D'])}): centre {r['c0']:.6g}, MAD band {r['sg0'] / r['c0'] * 1e4:.1f} bps, limits {' / '.join(f'{x:.1f}' for x in rungs)} % from the centre; fit {vtxt} "
                                                   f"(money of the 4 variants over the last {int(ne)} windows {', '.join(f'{x:.0f}' for x in s_)} $); expected class {ptxt} (earlier A {int(cnt[0])} / B {int(cnt[1])} / C {int(cnt[2])})"))
                    last_w = w
                pct = abs(f_["p_in"] - r["c0"]) / r["c0"] * 100
                items.append((f_["t_in"], f"FILL {hms4(f_['t_in'])} {'buy' if f_['sd'] > 0 else 'sell'} rung {int(f_['rung']) + 1} at {f_['p_in']:.6g} ({pct:.1f} % from the centre) -> {HOW[int(f_['how'])]} at {hms4(f_['t_out'])} price {f_['p_out']:.6g}: **{f_['usd']:+.2f} $**"))
                fill_rows.append(dict(coin=sym, episode_start=hms4(st[k]), fill_time=hms4(f_["t_in"]), side="buy" if f_["sd"] > 0 else "sell", rung=int(f_["rung"]) + 1, price_in=f_["p_in"], pct_from_centre=pct,
                                      exit_kind=HOW[int(f_["how"])], exit_time=hms4(f_["t_out"]), price_out=f_["p_out"], usd=f_["usd"], window_start=hms4(r["D"]),
                                      t_in_ms=f_["t_in"], t_out_ms=f_["t_out"], sd=f_["sd"], window_ms=r["D"], c0=r["c0"], sg0=r["sg0"], r0=r["r0"], r1=r["r1"], r2=r["r2"], r3=r["r3"], r4=r["r4"], tick=r["tick"]))
            for _, line in sorted(items, key=lambda x: x[0]):
                md.append(f"- {line}")
            n_f = len(e_fl)
            n_ep_fill += n_f > 0
            md.append(f"- episode: {n_f} fills, **{e_fl['usd'].sum():+.2f} $**" if n_f else "- episode: no fill")
            cases_rows.append(dict(coin=sym, episode_start=hms4(st[k]), hours_on_list=ep_hours[k], wicks=len(evw), fills=n_f, usd=e_fl["usd"].sum() if n_f else 0.0,
                                   tails=int((e_fl["how"] == 2).sum()) if n_f else 0))
        per_coin_rows.append(dict(coin=sym, episodes=len(ep_hours), episodes_with_fill=n_ep_fill, fills=len(fl_c), usd=usd_c))
    CE = pd.DataFrame(cases_rows)
    CE.to_csv(f"{outd}/casebook-episodes.csv", index=False)
    pd.DataFrame(fill_rows).to_csv(f"{outd}/casebook-fills.csv", index=False)
    PC = pd.DataFrame(per_coin_rows).sort_values("usd") if per_coin_rows else pd.DataFrame(columns=["coin", "episodes", "episodes_with_fill", "fills", "usd"])
    PC.to_csv(f"{outd}/casebook-per-coin.csv", index=False)
    md.append("\n## Per coin (sums)\n")
    md.append(ag.md(PC, 0))
    open(f"{outd}/casebook.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
