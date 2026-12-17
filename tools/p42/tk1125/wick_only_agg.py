"""TK-1125 wick-only ladder: the tables of the `agg` stage (see `wick_only.py` for the settings). One row per COIN; no total is a headline, no average is a result.
Per coin: the fills of the headline setting (the first live row, fixed before the run) at a wick (<= 2 s of a catalogue wick extreme) / near / far (> 10 min), the episodes up / down, the worst episode and fill, the base and the reference row beside it,
the null of a random setting of the same live grid per episode (1 000 draws, p5 / p50 / p95), and the chance that a new wick comes after an armed start (24 h / 72 h). The same table for the last two months (fills from 14.09.2026 to 13.11.2026).
Usage: python wick_only.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir>"""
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


def coin_table(F, S, hid, rid, live_ids, rng, chance):
    """The per-coin table of the headline setting from the fills frame F (columns sym, k, setting, usd, wc, ...). -> (table, per-coin null arrays, per-coin per-setting long frame)."""
    L = long_table(F)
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
        h = g.xs(hid, level=1) if hid in g.index.get_level_values(1) else g.iloc[0:0].droplevel(1) if False else None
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
        r.update(null_p5=float(np.percentile(tot, 5)), null_p50=float(np.percentile(tot, 50)), null_p95=float(np.percentile(tot, 95)), null_share_ge=float((tot >= u.sum() - 1e-9).mean()))
        rows.append(r)
        det[sym] = (tot, float(u.sum()), float(U[:, 0].sum()), bool(tr.any()))
        for s in range(S):
            m = NF[:, s] > 0
            if not m.any():
                continue
            gs = g[g.index.get_level_values(1) == s]
            per_set.append(dict(coin=sym, setting=s, episodes=int(m.sum()), fills=int(NF[:, s].sum()), usd=float(U[:, s].sum()), eps_up=int((U[:, s] > 1e-9).sum()), eps_down=int((U[:, s] < -1e-9).sum()),
                                worst_episode=float(U[m, s].min()), worst_fill=float(gs["worst_fill"].min()), n_at=int(gs["n0"].sum()), usd_at=float(gs["u0"].sum()), n_near=int(gs["n1"].sum()), usd_near=float(gs["u1"].sum()),
                                n_far=int(gs["n2"].sum()), usd_far=float(gs["u2"].sum())))
    T = pd.DataFrame(rows)
    T = T.merge(chance, on="coin", how="left")
    T["listed_first"] = T["episodes_headline"] >= MIN_EP
    T = T.sort_values(["listed_first", "episodes_headline", "coin"], ascending=[False, False, True]).drop(columns="listed_first").reset_index(drop=True)
    return T, det, pd.DataFrame(per_set)


def null_counts(det):
    """The counts over coins and their null: coins with a headline fill whose $ > 0 / that beat the base; the same under a random setting of the grid per episode (N_DRAWS draws, p5 / p50 / p95)."""
    cs = [c for c, (_, _, _, tr) in det.items()]
    cs_h = [c for c in cs if det[c][3]]
    out = {}
    for tag, sel in (("all coins in the table", cs), ("coins with a headline fill", cs_h)):
        if not sel:
            out[tag] = None
            continue
        up_obs = sum(int(det[c][1] > 1e-9) for c in sel)
        beat_obs = sum(int(det[c][1] > det[c][2] + 0.005) for c in sel)
        up = np.zeros(N_DRAWS, int)
        beat = np.zeros(N_DRAWS, int)
        for c in sel:
            tot = det[c][0]
            up += (tot > 1e-9)
            beat += (tot > det[c][2] + 0.005)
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


def show_table(T, label):
    t = T.copy()
    t["episodes (any / base / headline)"] = [f"{a} / {b} / {c}" for a, b, c in zip(t["episodes_any"], t["episodes_base"], t["episodes_headline"])]
    t["episodes up / down"] = [f"{a} / {b}" for a, b in zip(t["eps_up"], t["eps_down"])]
    t["at a wick: fills, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["n0"], t["u0"])]
    t["near: fills, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["n1"], t["u1"])]
    t["far: fills, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["n2"], t["u2"])]
    t["null p5 / p50 / p95"] = [f"{a:.0f} / {b:.0f} / {c:.0f}" for a, b, c in zip(t["null_p5"], t["null_p50"], t["null_p95"])]
    t["base fills, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["fills_base"], t["usd_base"])]
    t["reference fills, $"] = [f"{a}, {b:.0f}" for a, b in zip(t["fills_ref"], t["usd_ref"])]
    t = t[["coin", "episodes (any / base / headline)", "fills_headline", "usd_headline", "episodes up / down", "worst_episode", "worst_fill", "at a wick: fills, $", "near: fills, $", "far: fills, $", "base fills, $", "reference fills, $", "null p5 / p50 / p95", "null_share_ge"]]
    t = t.rename(columns={"fills_headline": "fills", "usd_headline": "$ headline", "worst_episode": "worst episode $", "worst_fill": "worst fill $", "null_share_ge": "null draws >= headline"})
    return md_table(t, {"$ headline": "{:.0f}", "worst episode $": "{:.0f}", "worst fill $": "{:.0f}", "null draws >= headline": "{:.2f}"})


def chance_table(T):
    t = T[["coin", "armed_starts", "obs24", "new24", "obs72", "new72", "list_starts", "list_obs24", "list_new24", "list_obs72", "list_new72"]].copy()
    t["new wick in 24 h"] = [f"{a} of {b}" for a, b in zip(t["new24"], t["obs24"])]
    t["new wick in 72 h"] = [f"{a} of {b}" for a, b in zip(t["new72"], t["obs72"])]
    t["on the list: 24 h"] = [f"{a} of {b}" for a, b in zip(t["list_new24"], t["list_obs24"])]
    t["on the list: 72 h"] = [f"{a} of {b}" for a, b in zip(t["list_new72"], t["list_obs72"])]
    return md_table(t[["coin", "armed_starts", "new wick in 24 h", "new wick in 72 h", "on the list: 24 h", "on the list: 72 h"]].rename(columns={"armed_starts": "armed starts"}))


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


def settings_table(F, S_meta, T_all, per_set_all, hid):
    """One row per setting: counts only (coins up / down, episodes up / down, at a wick / far)."""
    rows = []
    for st in S_meta:
        s = st["id"]
        p = per_set_all[per_set_all["setting"] == s]
        r = dict(id=s, family=st["fam"], setting=st["name"], coins_with_fills=len(p), coins_up=int((p["usd"] > 1e-9).sum()), coins_down=int((p["usd"] < -1e-9).sum()), fills=int(p["fills"].sum()), episodes=int(p["episodes"].sum()),
                 eps_up=int(p["eps_up"].sum()), eps_down=int(p["eps_down"].sum()), worst_episode_min=float(p["worst_episode"].min()) if len(p) else np.nan)
        for c, nm in ((0, "at"), (2, "far")):
            n, u = ("n_at", "usd_at") if c == 0 else ("n_far", "usd_far")
            q = p[p[n] > 0]
            r[f"fills_{nm}"] = int(p[n].sum())
            r[f"coins_{nm}"] = len(q)
            r[f"coins_{nm}_up"] = int((q[u] > 1e-9).sum())
            r[f"coins_{nm}_down"] = int((q[u] < -1e-9).sum())
        r["usd_all_coins"] = float(p["usd"].sum())
        r["usd_at"] = float(p["usd_at"].sum())
        r["usd_far"] = float(p["usd_far"].sum())
        r["headline"] = s == hid
        rows.append(r)
    return pd.DataFrame(rows)


def casebook(F, outd_kb, S_meta, hid, rid, starts, coins_listed):
    """Episode by episode (headline, reference, base) for every coin; the md of the coins with >= MIN_EP headline episodes."""
    L = long_table(F)
    rows = []
    for (sym, k), g in L.groupby(level=[0, 1]):
        g = g.droplevel([0, 1])
        r = dict(coin=sym, episode=k, start=lva.hms4(starts.get(f"{sym}|{k}", np.nan)) if f"{sym}|{k}" in starts else "")
        for nm, s in (("headline", hid), ("reference", rid), ("base", 0)):
            if s in g.index:
                x = g.loc[s]
                r.update({f"{nm}_fills": int(x["fills"]), f"{nm}_usd": float(x["usd"]), f"{nm}_worst_fill": float(x["worst_fill"])})
            else:
                r.update({f"{nm}_fills": 0, f"{nm}_usd": 0.0, f"{nm}_worst_fill": np.nan})
        if hid in g.index:
            x = g.loc[hid]
            r.update(h_at_n=int(x["n0"]), h_at_usd=float(x["u0"]), h_near_n=int(x["n1"]), h_near_usd=float(x["u1"]), h_far_n=int(x["n2"]), h_far_usd=float(x["u2"]))
        else:
            r.update(h_at_n=0, h_at_usd=0.0, h_near_n=0, h_near_usd=0.0, h_far_n=0, h_far_usd=0.0)
        rows.append(r)
    C = pd.DataFrame(rows).sort_values(["coin", "episode"]).reset_index(drop=True)
    C.to_csv(f"{outd_kb}/casebook.csv", index=False)
    md = ["# TK-1125 wick-only ladder: episode by episode (coins with >= %d headline episodes; every coin in `casebook.csv`)\n" % MIN_EP,
          "Headline = the live row of `settings.csv` marked headline; reference = the earlier-bursts row; base = the 5-rung ladder (stored fills). $ of 500 $ positions, fees in. at / near / far = fills of the headline by the distance to a catalogue wick extreme.\n"]
    for sym in coins_listed:
        g = C[C["coin"] == sym]
        t = g[["episode", "start", "headline_fills", "headline_usd", "h_at_n", "h_at_usd", "h_far_n", "h_far_usd", "headline_worst_fill", "reference_fills", "reference_usd", "base_fills", "base_usd"]]
        md.append(f"\n## {sym}: {len(g)} episodes with a fill under some setting, {int((g['headline_fills'] > 0).sum())} with a headline fill\n")
        md.append(md_table(t, {c: "{:.0f}" for c in t.columns if c.endswith("usd") or c.endswith("fill")}))
    with open(f"{outd_kb}/casebook.md", "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")
    return C


def main(argv):
    attrs_path, events_path, watch_path, outd, kb = argv[:5]
    os.makedirs(kb, exist_ok=True)
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=list(wo.FCOLS))
    Wr = pd.DataFrame(z["W"], columns=list(wo.WCOLS2))
    S_meta = wo.SETTINGS
    S = len(S_meta)
    assert [s["name"] for s in S_meta] == list(z["settings"]), "the settings of the run differ from the module"
    hid = wo.headline_id()
    rid = next(s["id"] for s in S_meta if s["fam"] == "ref")
    live_ids = [s["id"] for s in S_meta if s["fam"] == "live"]
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    F = lva.add_episode(F, sym_of, EV, wo.W24_MS)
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
    starts = {}
    for s_ in EV:
        st = chains_of(EV, s_)
        for k, t in enumerate(st):
            starts[f"{s_}|{k}"] = float(t)
    F["ep_start"] = F["ep"].map(starts)
    rec = reconcile(F, outd, Wr)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    rng = np.random.default_rng(SEED)
    coins_all = sorted(F["sym"].unique())
    chance = chance_rows(EV, rank, widx, coins_all)
    T, det, per_set = coin_table(F, S, hid, rid, live_ids, rng, chance)
    Fm = F[F["t_in"] >= M2_START].copy()
    chance2 = chance_rows(EV, rank, widx, sorted(Fm["sym"].unique()), since=M2_START)
    T2, det2, per_set2 = coin_table(Fm, S, hid, rid, live_ids, rng, chance2)
    T.to_csv(f"{kb}/per-coin.csv", index=False)
    T2.to_csv(f"{kb}/per-coin-last-2-months.csv", index=False)
    per_set.assign(setting_name=per_set["setting"].map(lambda i: S_meta[i]["name"])).to_csv(f"{kb}/per-coin-by-setting.csv.gz", index=False)
    per_set2.assign(setting_name=per_set2["setting"].map(lambda i: S_meta[i]["name"])).to_csv(f"{kb}/per-coin-by-setting-last-2-months.csv.gz", index=False)
    ST = settings_table(F, S_meta, T, per_set, hid)
    ST.to_csv(f"{kb}/settings.csv", index=False)
    chance.to_csv(f"{kb}/chance-per-coin.csv", index=False)
    F.drop(columns=["ep_start"]).assign(setting_name=F["setting"].map(lambda i: S_meta[i]["name"])).to_csv(f"{kb}/fills.csv.gz", index=False)
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False)
    coins_listed = T[T["episodes_headline"] >= MIN_EP]["coin"].tolist()
    casebook(F, kb, S_meta, hid, rid, starts, coins_listed)
    n1, n2 = null_counts(det), null_counts(det2)
    c1, c2 = headline_counts(T), headline_counts(T2)
    pd.DataFrame([dict(period="all", group=k, **(v or {})) for k, v in n1.items()] + [dict(period="last 2 months", group=k, **(v or {})) for k, v in n2.items()]).to_csv(f"{kb}/null.csv", index=False)
    write_report(kb, S_meta, hid, rid, T, T2, ST, rec, c1, c2, n1, n2, Wr, F)
    print("agg done", flush=True)


def write_report(kb, S_meta, hid, rid, T, T2, ST, rec, c1, c2, n1, n2, Wr, F):
    H = S_meta[hid]["name"]
    L = ["# TK-1125 the wick-only ladder: the result PER COIN (executor, 17.12.2026)\n",
         "Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. One coin at a time; a count of coins is the only cross-coin line, no total and no average is a headline. Selector as the levers base (top 20 by 3-h NATR, 24-h volume >= 1 M$, armed 24 h after a catalogue wick), "
         "the FROZEN variant of each armed window, 500 $ a position, maker 1.4 / taker 3.5 bps, latency 4 ms. Owner: «я сколько раз сказал не приводить средние числа и что мы в рамкых одной монеты смотрим стратегию?» · «надо хотя бы последний или предпоследний месяц» · "
         "«рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем».\n",
         f"The settings are LIVE rules: rungs at fixed multiples of the live MAD sigma below / above the live Kalman centre (re-pegged every second), armed while the range of the last 1 s / 10 s of prints is >= k x the live sigma (the same numbers for every coin), exits at the 600-s base, at the live centre, "
         f"at 75 % of the way to it. Nothing is chosen from the coin's earlier bursts or from money; one row (the reference) keeps the earlier-bursts idea. {len(S_meta)} settings in `settings.csv` (every one counted as a trial). "
         f"Headline setting (the first live row, fixed before the run): **{H}**.\n"]
    L.append("## The count over coins (the only cross-coin line)\n")
    L.append(f"- All fills, 12.12.2025 - 13.11.2026: coins with a headline fill {c1['coins_h']} of {c1['coins_table']} in the table; up {c1['up']}, down {c1['down']}; episodes up {c1['eps_up']}, down {c1['eps_down']}; beat their own base {c1['beat']}. "
             f"At a wick: {c1['at_coins']} coins, {c1['at_up']} up / {c1['at_down']} down; far from a wick: {c1['far_coins']} coins, {c1['far_up']} up / {c1['far_down']} down. Reference row (the earlier bursts): {c1['ref_up']} coins up / {c1['ref_down']} down.")
    L.append(f"- Null (a random setting of the {len([s for s in S_meta if s['fam'] == 'live'])} live rows per episode, {N_DRAWS} draws, p5 / p50 / p95): " + fmt_null(n1.get("coins with a headline fill")))
    L.append(f"- Last two months 14.09 - 13.11.2026: coins with a headline fill {c2['coins_h']} of {c2['coins_table']}; up {c2['up']}, down {c2['down']}; episodes up {c2['eps_up']}, down {c2['eps_down']}; beat their own base {c2['beat']}. "
             f"At a wick: {c2['at_coins']} coins, {c2['at_up']} up / {c2['at_down']} down; far: {c2['far_coins']} coins, {c2['far_up']} up / {c2['far_down']} down; reference {c2['ref_up']} up / {c2['ref_down']} down.")
    L.append(f"- Null, last two months: " + fmt_null(n2.get("coins with a headline fill")) + "\n")
    L.append("## Per coin, all fills (coins with >= %d headline episodes first)\n" % MIN_EP)
    L.append("Columns: episodes = the coin's armed episodes with a fill under any setting / under the base / under the headline; at a wick = fills within 2 s of a catalogue wick extreme (fills, $), near = 2 s - 10 min, far = farther than 10 min; "
             "null p5 / p50 / p95 = the coin's $ when each of its episodes gets a random setting of the live rows (the share of the draws at or above the headline is the last column); base / reference = the same coin's $ under the 5-rung base and the earlier-bursts row.\n")
    L.append(show_table(T[T["fills_headline"] > 0], "all"))
    L.append("\nCoins with no headline fill (a fill under the base or another setting only): " + (", ".join(T[T["fills_headline"] == 0]["coin"].tolist()) or "none") + ".\n")
    L.append("## Per coin, the last two months 14.09 - 13.11.2026 (fills with an entry in the period)\n")
    L.append(show_table(T2[T2["fills_headline"] > 0], "m2"))
    L.append("\nCoins of the last two months with no headline fill: " + (", ".join(T2[T2["fills_headline"] == 0]["coin"].tolist()) or "none") + ".\n")
    L.append("## Does the burst chance repeat? Per coin, after an armed start (the start of a chain of catalogue wicks, each known within 24 h of the previous)\n")
    L.append("`new wick in 24 h: a of n` = of the n armed starts whose 24 h are over by 13.11.2026, a were followed by another catalogue wick within 24 h of the start (72 h likewise); `on the list` = the starts at which the coin was on the top-20 list.\n")
    L.append(chance_table(T))
    L.append("\n## The settings (counts only; `settings.csv` has every column)\n")
    t = ST[["id", "family", "setting", "coins_with_fills", "coins_up", "coins_down", "eps_up", "eps_down", "coins_at", "coins_at_up", "coins_at_down", "coins_far", "coins_far_up", "coins_far_down"]]
    L.append(md_table(t))
    L.append("\n## Reconcile (this run's base setting against the stored fills)\n")
    L.append(md_table(rec, {"usd": "{:.4f}"}))
    st = Wr["status"].value_counts().sort_index().to_dict()
    L.append(f"\nWindows by status (0 ok, 1 gap, 2 short, 4 no ladder): {st}.\n")
    with open(f"{kb}/wick-only-report.md", "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")
