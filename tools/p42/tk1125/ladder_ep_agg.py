"""TK-1125 the ladder inside an armed episode: the aggregation of `ladder_ep.py` shards. Case by case: per coin, per episode, per burst, the vessel split; sums and counts, no average and no pooled mean is a result.
Vessels (the levers' split): win = a fill that closed above zero; small minus = a loss of at most 5 $ (1 % of the 500-$ position); tail = a loss of more than 5 $.
Usage: python ladder_ep.py agg <attrs.npz> <events.npz> <watch.npz> <shards dir> <out dir> [<levers casebook-fills.csv of the base>]"""
import glob
import os
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
import coin_fit_agg as ag
import ladder_ep as le
import levers as lv
from coin_fit import AI, POS

TAIL_USD = -5.0
HOW = {0: "maker at the target", 1: "taker at arming", 2: "time-out taker", 3: "end of tape", 4: "cancel-and-exit taker", 5: "hard stop taker"}
K = le.KEYS
WCLS = ("at a wick (within 2 s of its extreme)", "2 - 60 s from a wick", "1 - 10 min from a wick", "far from a wick (> 10 min)")      # the turbo-critic's split of the levers base (272 fills / 222 / 538 / 7 501)


def load(shard_dir):
    Ws, Ts, Is, off = [], [], [], 0
    for f in sorted(glob.glob(f"{shard_dir}/shard*.npz")):
        s = np.load(f, allow_pickle=True)
        W, T, I = s["W"], s["T"].copy(), s["I"].copy()
        if len(T):
            T[:, 0] += off
        if len(I):
            I[:, 0] += off
        off += len(W)
        Ws.append(W)
        Ts.append(T)
        Is.append(I)
    W = pd.DataFrame(np.concatenate(Ws), columns=list(le.WCOLS))
    T = pd.DataFrame(np.concatenate(Ts), columns=list(le.TCOLS))
    I = pd.DataFrame(np.concatenate(Is), columns=["w", "t0", "t1"])
    for c in ("w", "set", "vid", "rung", "how"):
        T[c] = T[c].astype(int)
    I["w"] = I["w"].astype(int)
    W["coin"] = W["coin"].astype(int)
    return W, T, I


def vessel(u):
    return np.where(u > 0, "win", np.where(u >= TAIL_USD, "small minus", "tail"))


def vessel_cols(g):
    """n and $ of the three vessels of a group of fills."""
    r = {}
    for vs, nm in (("win", "win"), ("small minus", "small"), ("tail", "tail")):
        x = g[g["vessel"] == vs]
        r[f"{nm}_n"] = len(x)
        r[f"{nm}_usd"] = float(x["usd"].sum())
    return r


def main(argv):
    attrs_path, events_path, watch_path, shd, outd = argv[:5]
    ref_path = argv[5] if len(argv) > 5 else ""
    os.makedirs(outd, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    W, T, I = load(shd)
    W["sym"] = W["coin"].map(sym_of)
    notes = []
    # ---------------------------------------------------------------- the episodes (chains of events, W = 24 h) and the bursts of every coin
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    CH = {s: le.chains(tk, le.W_EP) for s, tk in EV.items()}
    A = pd.DataFrame(M, columns=list(AI))
    A["sym"] = A["coin"].astype(int).map(sym_of)
    A["tkf"] = (np.floor(A["t_first"] / 60_000) + 1) * 60_000
    A["ep"] = -1
    for s, g in A.groupby("sym"):
        st, _ = CH.get(s, (np.zeros(0), None))
        if len(st):
            A.loc[g.index, "ep"] = np.searchsorted(st, g["tkf"].to_numpy(), side="right") - 1
    A["epk"] = A["sym"] + "|" + A["ep"].astype(str)
    nev = {s: int(len(tk)) for s, tk in EV.items()}
    # ---------------------------------------------------------------- the fills of every setting
    T["key"] = T["set"].map(lambda i: K[i])
    T["sym"] = T["w"].map(W["sym"])
    T["usd"] = T["net"] * POS / 1e4
    T["vessel"] = vessel(T["usd"].to_numpy())
    T["rung"] = T["rung"] + 1
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.float64)) for s, g in evs.groupby("sym")}
    T["wd"] = np.nan                                                          # the distance of the entry to the nearest catalogue wick extreme of the coin (ms)
    for s, g in T.groupby("sym"):
        tx = TX.get(s, np.zeros(0))
        if len(tx):
            x = g["t_in"].to_numpy()
            i = np.searchsorted(tx, x)
            lo = np.abs(x - tx[np.clip(i - 1, 0, len(tx) - 1)])
            hi = np.abs(tx[np.clip(i, 0, len(tx) - 1)] - x)
            T.loc[g.index, "wd"] = np.minimum(lo, hi)
    T["wcls"] = np.select([T["wd"] <= 2000, T["wd"] <= 60_000, T["wd"] <= 600_000], WCLS[:3], WCLS[3])
    T["ep"] = ""
    for s, g in T.groupby("sym"):
        st, _ = CH.get(s, (np.zeros(0), None))
        if not len(st):
            continue
        k = np.searchsorted(st, g["t_in"].to_numpy(), side="right") - 1
        T.loc[g.index, "ep"] = np.where(k >= 0, s + "|" + k.astype(str), "")
    # the number of the episode's own wicks (bursts with a known depth) that the strategy had seen at the entry: the fills of a1 before the second wick equal the base
    T["own_n"] = 0
    for (s, ek), g in T[T["ep"] != ""].groupby(["sym", "ep"]):
        a = A[(A["epk"] == ek) & A["depth_sig"].notna()]
        if len(a):
            T.loc[g.index, "own_n"] = (a["t_ext"].to_numpy()[None, :] < g["t_in"].to_numpy()[:, None]).sum(axis=1)
    # ---------------------------------------------------------------- reconciliation of the base setting against the levers casebook
    base = T[T["key"] == "base"]
    if ref_path:
        R = pd.read_csv(ref_path)
        R["k"] = R["coin"] + "|" + R["t_in_ms"].round().astype(np.int64).astype(str) + "|" + R["sd"].astype(int).astype(str) + "|" + R["rung"].astype(int).astype(str)
        b = base.assign(k=base["sym"] + "|" + base["t_in"].round().astype(np.int64).astype(str) + "|" + base["sd"].astype(int).astype(str) + "|" + base["rung"].astype(str))
        j = R.merge(b[["k", "usd", "t_out"]], on="k", how="outer", suffixes=("_ref", "_new"), indicator=True)
        both = j[j["_merge"] == "both"]
        notes.append(f"reconciliation of the base setting against the levers casebook (top 20, armed 24 h): {len(R)} reference fills, {len(base)} fills here, {len(both)} matched, "
                     f"{int((j['_merge'] == 'left_only').sum())} only in the reference, {int((j['_merge'] == 'right_only').sum())} only here; max |difference of $| {float((both['usd_ref'] - both['usd_new']).abs().max()):.6f}; "
                     f"total reference {R['usd'].sum():,.2f} $, here {base['usd'].sum():,.2f} $")
    print(notes[-1] if notes else "no reference", flush=True)
    # ---------------------------------------------------------------- armed episodes and bursts in the armed time
    I["sym"] = I["w"].map(W["sym"])
    arm_eps = set()
    for s, g in I.groupby("sym"):
        st, _ = CH.get(s, (np.zeros(0), None))
        if len(st):
            for k in np.unique(np.searchsorted(st, g["t0"].to_numpy(), side="right") - 1):
                if k >= 0:
                    arm_eps.add(f"{s}|{int(k)}")
    fitted = {c for c in np.unique(M[:, AI["coin"]]).astype(int) if int((M[:, AI["coin"]] == c).sum()) >= cf.MINKNOWN + 1}
    Ab = A[A["coin"].astype(int).isin(fitted)].copy()
    Ab["in_armed"] = False
    for s, g in Ab.groupby("sym"):
        ii = I[I["sym"] == s]
        if len(ii):
            a0, a1 = ii["t0"].to_numpy(), ii["t1"].to_numpy()
            Ab.loc[g.index, "in_armed"] = [bool(((a0 <= tf) & (a1 > tf)).any()) for tf in g["t_first"]]
    Bb = Ab[Ab["in_armed"]].copy()
    # the ordinal of a burst inside its episode, over ALL bursts of the episode (not only those in the armed time), by the time of the first event
    A["ordinal"] = A.sort_values("t_first").groupby("epk").cumcount() + 1
    Bb["ordinal"] = Bb.index.map(A["ordinal"])
    notes.append(f"armed episodes of the main selector {len(arm_eps)}; bursts in the armed time {len(Bb)}")
    print(notes[-1], flush=True)
    # per setting and burst: a fill in [t_first - 1 s, t_last + 600 s] and the money of the fills of that span
    for k in K:
        fk = T[T["key"] == k]
        has, usd = [], []
        for _, r in Bb.iterrows():
            ff = fk[(fk["sym"] == r["sym"]) & (fk["t_in"] >= r["t_first"] - 1000) & (fk["t_in"] <= r["t_last"] + 600_000)]
            has.append(len(ff) > 0)
            usd.append(float(ff["usd"].sum()))
        Bb[f"fill_{k}"] = has
        Bb[f"usd_{k}"] = usd
    # ---------------------------------------------------------------- the summary of every setting
    ep_usd = T.groupby(["key", "ep"])["usd"].sum().unstack(0).reindex(sorted(arm_eps | set(T["ep"]) - {""})).fillna(0.0)
    co_usd = T.groupby(["key", "sym"])["usd"].sum().unstack(0).fillna(0.0)
    rows = []
    for si, cfg in enumerate(le.SETTINGS):
        k = cfg["key"]
        fk = T[T["key"] == k]
        r = dict(key=k, name=cfg["name"], rungs_a_side=cfg["R"] if cfg["kind"] != "wicks" else "2-20", resting_usd_a_coin=2 * (cfg["R"] if cfg["kind"] != "wicks" else 20) * POS,
                 fills=len(fk), usd=float(fk["usd"].sum()))
        r.update(vessel_cols(fk))
        wk = fk[fk["wcls"] == WCLS[0]]
        r.update(wick_fills=len(wk), wick_usd=float(wk["usd"].sum()), wick_losing=int((wk["usd"] < 0).sum()), wick_tail_n=int((wk["vessel"] == "tail").sum()), wick_coins=int(wk["sym"].nunique()), wick_episodes=int(wk["ep"].nunique()),
                 far_fills=int((fk["wcls"] == WCLS[3]).sum()), far_usd=float(fk.loc[fk["wcls"] == WCLS[3], "usd"].sum()), far_tail_usd=float(fk.loc[(fk["wcls"] == WCLS[3]) & (fk["vessel"] == "tail"), "usd"].sum()))
        r["time_out_n"] = int((fk["how"] == 2).sum())
        r["time_out_usd"] = float(fk.loc[fk["how"] == 2, "usd"].sum())
        e = ep_usd[k] if k in ep_usd else pd.Series(dtype=float)
        e0 = ep_usd["base"]
        d = e - e0
        r.update(episodes_with_fill=int((fk.groupby("ep")["usd"].size() > 0).sum()), episodes_up=int((e > 0).sum()), episodes_down=int((e < 0).sum()),
                 ep_better_n=int((d > 1e-9).sum()), ep_better_usd=float(d[d > 1e-9].sum()), ep_worse_n=int((d < -1e-9).sum()), ep_worse_usd=float(d[d < -1e-9].sum()), ep_equal_n=int((d.abs() <= 1e-9).sum()))
        c = co_usd[k] if k in co_usd else pd.Series(dtype=float)
        dc = c - co_usd["base"]
        r.update(coins=int(fk["sym"].nunique()), coins_up=int((c > 0).sum()), coins_down=int((c < 0).sum()),
                 coin_better_n=int((dc > 1e-9).sum()), coin_better_usd=float(dc[dc > 1e-9].sum()), coin_worse_n=int((dc < -1e-9).sum()), coin_worse_usd=float(dc[dc < -1e-9].sum()))
        cm = pd.Series({s: le.committed_at_once(g["t_in"].to_numpy(), g["t_out"].to_numpy()) for s, g in fk.groupby("sym")})
        r.update(committed_max_coin=float(cm.max()) if len(cm) else 0.0, committed_max_coin_sym=str(cm.idxmax()) if len(cm) else "", coins_committed_over_5k=int((cm > 5000).sum()), coins_committed_over_10k=int((cm > 10000).sum()))
        r.update(bursts_in_armed_time=len(Bb), bursts_with_fill=int(Bb[f"fill_{k}"].sum()), usd_in_burst_spans=float(Bb[f"usd_{k}"].sum()))
        rows.append(r)
    S = pd.DataFrame(rows)
    S.to_csv(f"{outd}/settings.csv", index=False)
    # ---------------------------------------------------------------- by the distance of the fill to a catalogue wick, per setting (the owner's object = the fills AT a wick)
    wr = []
    for k in K:
        fk = T[T["key"] == k]
        for lab in WCLS:
            g = fk[fk["wcls"] == lab]
            ep_u = g.groupby("ep")["usd"].sum()
            co_u = g.groupby("sym")["usd"].sum()
            d = dict(key=k, fill_is=lab, fills=len(g), usd=float(g["usd"].sum()), losing_fills=int((g["usd"] < 0).sum()), coins=len(co_u), coins_up=int((co_u > 0).sum()), coins_down=int((co_u < 0).sum()),
                     episodes=len(ep_u), episodes_up=int((ep_u > 0).sum()), episodes_down=int((ep_u < 0).sum()))
            d.update(vessel_cols(g))
            wr.append(d)
    WD = pd.DataFrame(wr)
    WD.to_csv(f"{outd}/by-wick-distance.csv", index=False)
    # ---------------------------------------------------------------- the same by the number of the episode's own wicks seen at the entry
    rr = []
    for k in K:
        fk = T[T["key"] == k]
        for lab, m in (("0-1 own wicks", fk["own_n"] <= 1), ("2 own wicks", fk["own_n"] == 2), ("3+ own wicks", fk["own_n"] >= 3)):
            g = fk[m]
            d = dict(key=k, entry_after=lab, fills=len(g), usd=float(g["usd"].sum()), episodes=int(g["ep"].nunique()))
            d.update(vessel_cols(g))
            rr.append(d)
    O = pd.DataFrame(rr)
    O.to_csv(f"{outd}/by-own-wicks.csv", index=False)
    # ---------------------------------------------------------------- the bursts: caught or not, by the ordinal of the burst in its episode
    cc = []
    for k in K:
        for lab, m in (("1st burst of the episode", Bb["ordinal"] == 1), ("2nd", Bb["ordinal"] == 2), ("3rd and later", Bb["ordinal"] >= 3)):
            g = Bb[m]
            cc.append(dict(key=k, burst=lab, bursts_in_armed_time=len(g), with_fill=int(g[f"fill_{k}"].sum()), usd_in_burst_spans=float(g[f"usd_{k}"].sum())))
    C = pd.DataFrame(cc)
    C.to_csv(f"{outd}/bursts-caught.csv", index=False)
    Bb[["sym", "t_first", "t_last", "t_ext", "side", "depth_sig", "cls", "epk", "ordinal"] + [f"{p}_{k}" for k in K for p in ("fill", "usd")]].to_csv(f"{outd}/bursts.csv", index=False)
    # ---------------------------------------------------------------- per episode and per coin, every setting
    E = pd.DataFrame(index=ep_usd.index)
    E["sym"] = [x.split("|")[0] for x in E.index]
    E["episode_start"] = [ag.hms4(CH[s][0][int(x.split("|")[1])]) for s, x in zip(E["sym"], E.index)]
    E["events"] = [int(((EV[s] >= CH[s][0][int(x.split("|")[1])]) & (EV[s] <= CH[s][1][int(x.split("|")[1])] - le.W_EP)).sum()) for s, x in zip(E["sym"], E.index)]
    E["bursts"] = A.groupby("epk").size().reindex(E.index).fillna(0).astype(int)
    E["armed"] = [x in arm_eps for x in E.index]
    for k in K:
        E[f"usd_{k}"] = ep_usd[k]
        E[f"n_{k}"] = T[T["key"] == k].groupby("ep").size().reindex(E.index).fillna(0).astype(int)
        E[f"tails_{k}"] = T[(T["key"] == k) & (T["vessel"] == "tail")].groupby("ep").size().reindex(E.index).fillna(0).astype(int)
        E[f"wickn_{k}"] = T[(T["key"] == k) & (T["wcls"] == WCLS[0])].groupby("ep").size().reindex(E.index).fillna(0).astype(int)
        E[f"wickusd_{k}"] = T[(T["key"] == k) & (T["wcls"] == WCLS[0])].groupby("ep")["usd"].sum().reindex(E.index).fillna(0.0)
    E.index.name = "episode"
    E.to_csv(f"{outd}/episodes.csv")
    Cn = pd.DataFrame(index=co_usd.index)
    for k in K:
        fk = T[T["key"] == k]
        Cn[f"usd_{k}"] = co_usd[k]
        Cn[f"n_{k}"] = fk.groupby("sym").size().reindex(Cn.index).fillna(0).astype(int)
        Cn[f"win_{k}"] = fk[fk["vessel"] == "win"].groupby("sym")["usd"].sum().reindex(Cn.index).fillna(0.0)
        Cn[f"small_{k}"] = fk[fk["vessel"] == "small minus"].groupby("sym")["usd"].sum().reindex(Cn.index).fillna(0.0)
        Cn[f"tail_{k}"] = fk[fk["vessel"] == "tail"].groupby("sym")["usd"].sum().reindex(Cn.index).fillna(0.0)
        Cn[f"wickn_{k}"] = fk[fk["wcls"] == WCLS[0]].groupby("sym").size().reindex(Cn.index).fillna(0).astype(int)
        Cn[f"wickusd_{k}"] = fk[fk["wcls"] == WCLS[0]].groupby("sym")["usd"].sum().reindex(Cn.index).fillna(0.0)
        Cn[f"committed_{k}"] = pd.Series({s: le.committed_at_once(g["t_in"].to_numpy(), g["t_out"].to_numpy()) for s, g in fk.groupby("sym")}).reindex(Cn.index).fillna(0.0)
    Cn.index.name = "coin"
    Cn.to_csv(f"{outd}/coins.csv")
    # exits and months by setting
    X = T.groupby(["key", "how"]).agg(fills=("usd", "size"), usd=("usd", "sum")).reset_index()
    X["how"] = X["how"].map(HOW)
    X.to_csv(f"{outd}/exits.csv", index=False)
    T["month"] = [ag.hms4(x)[3:10] for x in T["t_in"]]
    Mo = T.groupby(["key", "month"])["usd"].sum().unstack(0).fillna(0.0)
    Mo.to_csv(f"{outd}/months.csv")
    T[["key", "sym", "ep", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "usd", "vessel", "own_n", "wd", "wcls"]].to_csv(f"{outd}/fills.csv.gz", index=False, compression="gzip")
    # ---------------------------------------------------------------- the equality check: an episode with no refit has the same fills as the base under a1 (and a1c)
    chk = []
    for k in ("a1", "a1c", "a2", "a3"):
        n_same = n_diff = n_same_single = n_diff_single = 0
        for ek, g in T[T["key"].isin(["base", k])].groupby("ep"):
            a = g[g["key"] == "base"][["sd", "rung", "t_in", "usd"]].round(6).sort_values(["sd", "rung", "t_in"]).to_numpy()
            b = g[g["key"] == k][["sd", "rung", "t_in", "usd"]].round(6).sort_values(["sd", "rung", "t_in"]).to_numpy()
            same = a.shape == b.shape and np.array_equal(a, b)
            single = int(E.at[ek, "bursts"]) <= 1 if ek in E.index else False
            n_same += same
            n_diff += not same
            n_same_single += same and single
            n_diff_single += (not same) and single
        chk.append(dict(setting=k, episodes_with_fills=n_same + n_diff, identical_to_base=n_same, different=n_diff, of_them_one_burst_identical=n_same_single, of_them_one_burst_different=n_diff_single))
    CK = pd.DataFrame(chk)
    CK.to_csv(f"{outd}/check-identical.csv", index=False)
    # ---------------------------------------------------------------- the report
    L = [f"# TK-1125 the ladder inside an armed episode (seen data 12.12.2025 - 13.11.2026, nothing registered; the levers base, the variant of each window as the base chose it)\n"]
    L += ["- " + n for n in notes]
    L += ["", "## Settings (money in $ of 500-$ positions, fees in; vessels: win / small minus (loss <= 5 $) / tail (loss > 5 $); vs base = the episode's money minus the base's money, counted by episode)\n"]
    show = S[["key", "rungs_a_side", "fills", "usd", "win_n", "win_usd", "small_n", "small_usd", "tail_n", "tail_usd", "time_out_n"]]
    L.append(ag.md(show, 0))
    L += ["", "Against the base, by episode and by coin:\n"]
    L.append(ag.md(S[["key", "episodes_with_fill", "ep_better_n", "ep_better_usd", "ep_worse_n", "ep_worse_usd", "ep_equal_n", "coins", "coin_better_n", "coin_better_usd", "coin_worse_n", "coin_worse_usd"]], 0))
    L += ["", "Capital: the most $ in open positions at once on one coin, the resting orders of a ladder, bursts caught:\n"]
    L.append(ag.md(S[["key", "resting_usd_a_coin", "committed_max_coin", "committed_max_coin_sym", "coins_committed_over_5k", "coins_committed_over_10k", "bursts_in_armed_time", "bursts_with_fill", "usd_in_burst_spans"]], 0))
    L += ["", "Split by the distance of the fill to the nearest catalogue wick extreme of the coin (the turbo-critic's split of the levers base; the fills AT a wick are the owner's object):\n", ag.md(S[["key", "wick_fills", "wick_usd", "wick_losing", "wick_tail_n", "wick_coins", "wick_episodes", "far_fills", "far_usd", "far_tail_usd"]], 0)]
    L += ["", ag.md(WD, 0)]
    L += ["", "By the number of the episode's own wicks the strategy had seen at the entry:\n", ag.md(O, 0)]
    L += ["", "Bursts caught by the ordinal of the burst in its episode (a fill in [first event - 1 s, last event + 600 s]):\n", ag.md(C, 0)]
    L += ["", "Episodes with no refit (one burst) vs the base, fills identical:\n", ag.md(CK, 0)]
    open(f"{outd}/ladder-ep-report.md", "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(sys.argv[1:])
