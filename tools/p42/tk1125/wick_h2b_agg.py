"""TK-1125 H2b (H2 with the per-coin switch on the buy guard): the tables of the `agg` stage (rows and switch: `wick_h2b.py`). ONE ROW PER COIN, by side (buy = long fills, sell = short fills), for the last month (entries from 14.10.2026 00:00 UTC)
and the last two months (from 14.09.2026 00:00 UTC): base vs v2 vs H2 vs H2b. The base, v2 and H2 rows are the STORED fills of the H2 run (`h2-sell-first/fills.csv.gz`); this run re-runs v2 and H2 only as the reconcile (equal to the stored fills) and adds the H2b row.
No pooled sum, no average anywhere: counts of coins only. A 'stack' = fills of one side of one coin whose entries follow each other within 600 s (one break / burst); its $ is the worst the coin had.
Usage: python wick_h2b.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir> <H2 kb dir with fills.csv.gz>"""
import datetime as dt
import os

import numpy as np
import pandas as pd

import levers as lv
import wick_h2 as wh
import wick_h2_agg as ha
import wick_h2b as hb
import wick_only as wo

TOL = ha.TOL
ROWS = (("base", wh.ID_BASE), ("v2", wh.ID_V2), ("h2", wh.ID_H2), ("h2b", hb.ID_H2B))
LABEL = {"base": "base", "v2": "v2", "h2": "H2", "h2b": "H2b"}
KEY = ["coin", "sd", "rung", "t_in"]


def compare(name, a, b):
    a = a[KEY + ["net", "t_out"]]
    b = b[KEY + ["net", "t_out"]]
    x = a.merge(b, on=KEY, how="outer", suffixes=("_a", "_b"), indicator=True)
    both = x[x["_merge"] == "both"]
    return dict(item=name, fills_a=len(a), fills_b=len(b), matched=len(both), only_a=int((x["_merge"] == "left_only").sum()), only_b=int((x["_merge"] == "right_only").sum()),
                max_abs_net_bps=float((both["net_a"] - both["net_b"]).abs().max()) if len(both) else np.nan, max_abs_exit_ms=float((both["t_out_a"] - both["t_out_b"]).abs().max()) if len(both) else np.nan)


def reconcile(Fn, S):
    """The v2 and H2 rows of this run against the stored ones (must be the same fills) + what the switch did against v2 / H2 (counts of fills)."""
    n = lambda i: Fn[Fn["setting"] == i]
    s = lambda i: S[S["setting"] == i]
    rows = [compare("v2 (this run) vs stored v2", n(wh.ID_V2), s(wh.ID_V2)), compare("H2 (this run) vs stored H2", n(wh.ID_H2), s(wh.ID_H2)),
            compare("H2b sells vs v2 sells (the sell side is untouched)", n(hb.ID_H2B)[n(hb.ID_H2B)["sd"] == -1], s(wh.ID_V2)[s(wh.ID_V2)["sd"] == -1]),
            compare("H2b buys vs v2 buys (only_a = fills H2b has and v2 has not; only_b = v2 buys the switch removed)", n(hb.ID_H2B)[n(hb.ID_H2B)["sd"] == 1], s(wh.ID_V2)[s(wh.ID_V2)["sd"] == 1]),
            compare("H2b buys vs H2 buys (only_a = H2b buys H2 has not; only_b = H2 buys H2b has not)", n(hb.ID_H2B)[n(hb.ID_H2B)["sd"] == 1], s(wh.ID_H2)[s(wh.ID_H2)["sd"] == 1])]
    return pd.DataFrame(rows)


def long_table(F):
    rows = []
    names = dict((sid, nm) for nm, sid in ROWS)
    for (sym, sid, sd), f in F[F["setting"].isin(names)].groupby(["sym", "setting", "sd"]):
        ws, wn = ha.worst_stack(f)
        rows.append(dict(coin=sym, row=names[sid], side=ha.SIDE[sd], fills=len(f), usd=float(f["usd"].sum()), worst_fill=float(f["usd"].min()), worst_stack=ws, worst_stack_fills=wn))
    return pd.DataFrame(rows)


def wide_table(L):
    coins = sorted(L["coin"].unique())
    T = pd.DataFrame({"coin": coins})
    for nm, _ in ROWS:
        for sd in ("buy", "sell"):
            s = L[(L["row"] == nm) & (L["side"] == sd)].set_index("coin")
            T[f"{nm}_{sd}_n"] = T["coin"].map(s["fills"]).fillna(0).astype(int)
            T[f"{nm}_{sd}_usd"] = T["coin"].map(s["usd"]).fillna(0.0)
        T[f"{nm}_usd"] = T[f"{nm}_buy_usd"] + T[f"{nm}_sell_usd"]
        T[f"{nm}_n"] = T[f"{nm}_buy_n"] + T[f"{nm}_sell_n"]
        ws = L[L["row"] == nm].groupby("coin")["worst_stack"].min()
        T[f"{nm}_worst_stack"] = T["coin"].map(ws).fillna(0.0)
    return T


def cmp_counts(T, a, b):
    d = T[a] - T[b]
    return int((d > TOL).sum()), int((d < -TOL).sum()), int((d.abs() <= TOL).sum())


def count_of_coins(T):
    rows = []
    for name, a, b in (("H2b total vs v2 total", "h2b_usd", "v2_usd"), ("H2b total vs H2 total", "h2b_usd", "h2_usd"), ("H2 total vs v2 total", "h2_usd", "v2_usd"), ("H2b total vs base total", "h2b_usd", "base_usd"),
                       ("H2b buys vs v2 buys", "h2b_buy_usd", "v2_buy_usd"), ("H2b buys vs H2 buys", "h2b_buy_usd", "h2_buy_usd"), ("H2 buys vs v2 buys", "h2_buy_usd", "v2_buy_usd"),
                       ("H2b worst stack vs v2 worst stack (higher = better)", "h2b_worst_stack", "v2_worst_stack"), ("H2b worst stack vs H2 worst stack (higher = better)", "h2b_worst_stack", "h2_worst_stack"),
                       ("H2b buys vs H2b sells (buys above sells)", "h2b_buy_usd", "h2b_sell_usd")):
        up, dn, tie = cmp_counts(T, a, b)
        rows.append(dict(comparison=name, coins=len(T), a_above=up, a_below=dn, tie=tie))
    return pd.DataFrame(rows)


def thesis_counts(T, tag):
    """The thesis in counts of coins: of the coins whose v2 buys earned, how many H2 / H2b buys earned less; of the coins whose v2 buys lost, how many H2 / H2b buys lost less."""
    d = dict(period=tag, coins=len(T), coins_v2_buy_above_zero=int((T["v2_buy_usd"] > TOL).sum()), coins_v2_buy_below_zero=int((T["v2_buy_usd"] < -TOL).sum()))
    for nm in ("h2", "h2b"):
        d[f"{nm}_buy_less_of_v2_above_zero"] = int(((T["v2_buy_usd"] > TOL) & (T[f"{nm}_buy_usd"] < T["v2_buy_usd"] - TOL)).sum())
        d[f"{nm}_buy_better_of_v2_below_zero"] = int(((T["v2_buy_usd"] < -TOL) & (T[f"{nm}_buy_usd"] > T["v2_buy_usd"] + TOL)).sum())
        d[f"{nm}_buy_fills_fewer_than_v2"] = int((T[f"{nm}_buy_n"] < T["v2_buy_n"]).sum())
        d[f"{nm}_buy_fills_more_than_v2"] = int((T[f"{nm}_buy_n"] > T["v2_buy_n"]).sum())
    return pd.DataFrame([d])


def cell(n, usd):
    return f"{int(n)} / {ha.f0(usd)}"


def per_coin_md(T):
    """Every coin, one row: fills / $ by side for the four rows (sorted by the coin name)."""
    rows = []
    for _, r in T.sort_values("coin").iterrows():
        d = dict(coin=r["coin"].replace("USDT", ""))
        for nm, _i in ROWS:
            d[f"{LABEL[nm]} buy"] = cell(r[f"{nm}_buy_n"], r[f"{nm}_buy_usd"])
            d[f"{LABEL[nm]} sell"] = cell(r[f"{nm}_sell_n"], r[f"{nm}_sell_usd"])
        rows.append(d)
    return pd.DataFrame(rows)


def critic_view(T):
    rows = []
    for c in ha.CRITIC13:
        r = T[T["coin"] == c + "USDT"]
        if not len(r):
            rows.append(dict(coin=c, **{LABEL[nm]: "no fills" for nm, _ in ROWS}))
            continue
        r = r.iloc[0]
        d = dict(coin=c)
        for nm, _i in ROWS:
            d[LABEL[nm]] = f"buy {r[f'{nm}_buy_n']} / {ha.f0(r[f'{nm}_buy_usd'])} · sell {r[f'{nm}_sell_n']} / {ha.f0(r[f'{nm}_sell_usd'])} · Σ {ha.f0(r[f'{nm}_usd'])} · worst stack {ha.f0(r[f'{nm}_worst_stack'])}"
        rows.append(d)
    return pd.DataFrame(rows)


def main(argv):
    attrs_path, events_path, watch_path, outd, kb, h2kb = argv[:6]
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    assert [s["name"] for s in hb.SETTINGS] == list(z["settings"]), "the settings of the run differ from the module"
    Wr = pd.DataFrame(z["W"], columns=list(hb.WCOLS))
    Fn, dropped = ha.prep_F(z, df, sym_of)
    print(f"fills {len(Fn)} (without an episode, dropped: {dropped})", flush=True)
    S = pd.read_csv(f"{h2kb}/fills.csv.gz", float_precision="round_trip")
    rec = reconcile(Fn, S)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    new = Fn[Fn["setting"] == hb.ID_H2B].drop(columns=["ep_start"], errors="ignore").assign(setting_name=hb.SETTINGS[2]["name"])
    old = S[S["setting"].isin([wh.ID_BASE, wh.ID_V2, wh.ID_H2])]
    F = pd.concat([old, new[[c for c in old.columns if c in new.columns]]], ignore_index=True)
    F = F[old.columns.tolist()]
    uw = Wr.assign(sym=Wr["coin"].astype(int).map(sym_of)).groupby("sym")["uw_sec"].sum()
    md = ["# TK-1125 H2b: per-coin tables (generated by `wick_h2b_agg.py`; entries by UTC day; no pooled sums, no averages)", "",
          "Rows: base, v2, H2 = the stored fills of the H2 run (`h2-sell-first/fills.csv.gz`, reproduced by this run: see `reconcile.csv`); H2b = this run. Cells: fills / $ (500 $ a position, after fees).", ""]
    for tag, t0 in ha.PERIODS:
        Fp = F[F["t_in"] >= t0]
        L = long_table(Fp)
        T = wide_table(L)
        T["h2b_uw_gate_seconds"] = T["coin"].map(uw).fillna(0).astype(int)
        L.to_csv(f"{kb}/per-coin-by-side-{tag}.csv", index=False)
        T.to_csv(f"{kb}/per-coin-{tag}.csv", index=False)
        C = count_of_coins(T)
        C.assign(period=tag).to_csv(f"{kb}/counts-of-coins-{tag}.csv", index=False)
        T13 = T[T["coin"].isin([c + "USDT" for c in ha.CRITIC13])]
        C13 = count_of_coins(T13)
        C13.assign(period=tag).to_csv(f"{kb}/counts-of-coins-13-critic-{tag}.csv", index=False)
        TH = thesis_counts(T, tag)
        TH.to_csv(f"{kb}/thesis-counts-{tag}.csv", index=False)
        md += [f"## {tag} (entries from {dt.datetime.fromtimestamp(t0 / 1000, dt.timezone.utc):%d.%m.%Y} 00:00 UTC), {len(T)} coins with fills", "",
               "### The 13 coins the critic read (stack = one side, entries within 600 s)", "", ha.md_table(critic_view(T)), "",
               "### Every coin: fills / $ by side", "", ha.md_table(per_coin_md(T)), "",
               "### Counts of coins (all coins with fills)", "", ha.md_table(C), "", "### Counts of coins (the 13 the critic read)", "", ha.md_table(C13), "", "### The thesis, counts of coins", "", ha.md_table(TH), ""]
    F.to_csv(f"{kb}/fills.csv.gz", index=False)
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False)
    open(f"{kb}/tables.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("agg done", flush=True)
