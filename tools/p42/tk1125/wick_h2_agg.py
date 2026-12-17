"""TK-1125 H2 (sell first, buy behind a phase guard): the tables of the `agg` stage (rows and guard: `wick_h2.py`). ONE ROW PER COIN, by side (buy = long fills, sell = short fills), for the last month (entries
from 14.10.2026 00:00 UTC) and the last two months (from 14.09.2026 00:00 UTC): the stored base vs v2 (the v2 headline) vs H2 (and the sell-only row and the slow guard). No pooled sum, no average anywhere:
counts of coins only. A 'stack' = fills of one side of one coin whose entries follow each other within 600 s (one break / burst); its $ is the worst the coin had.
Usage: python wick_h2.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir> [<v2 kb dir>]"""
import datetime as dt
import os

import numpy as np
import pandas as pd

import coin_fit as cf
import levers as lv
import wick_h2 as wh
import wick_only as wo
import wick_only_agg as wa
from coin_fit import POS, DAY_MS

TOL = 0.005
STACK_GAP_MS = 600_000
S_ALL = wh.SETTINGS
ROWS = (("base", wh.ID_BASE), ("v2", wh.ID_V2), ("sellonly", wh.ID_SELL), ("h2", wh.ID_H2), ("h2slow", wh.ID_H2S))
PERIODS = (("last-month", float((dt.date(2026, 10, 14) - cf.EPOCH).days * DAY_MS)), ("last-2-months", float((dt.date(2026, 9, 14) - cf.EPOCH).days * DAY_MS)))
CRITIC13 = ("AIN", "ARIA", "Q", "AGT", "PTB", "BULLA", "EPIC", "UAI", "ICNT", "IRYS", "TRUTH", "ESPORTS", "BR")
SIDE = {1.0: "buy", -1.0: "sell"}


def prep_F(z, df, sym_of):
    F = pd.DataFrame(z["F"], columns=list(wo.FCOLS))
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    n0 = len(F)
    F = wa.prep(F, EV, TX, sym_of, wo.W24_MS)
    return F, n0 - len(F)


def reconcile_v2(F, v2dir):
    """Row 1 (v2 headline) against the stored v2 fills of the same setting name; row 2 (sell-only) sells against row 1 sells (must be the same fills: the sides are independent in the kernel)."""
    z = pd.read_csv(f"{v2dir}/fills.csv.gz", usecols=["coin", "sd", "rung", "t_in", "net", "t_out", "setting_name"])
    key = ["coin", "sd", "rung", "t_in"]
    out = []
    pairs = (("v2 headline vs stored v2 fills", F[F["setting"] == wh.ID_V2], z[z["setting_name"] == wo.SETTINGS[S_ALL[wh.ID_V2]["v2_id"]]["name"]]),
             ("sell-only sells vs v2 headline sells", F[(F["setting"] == wh.ID_SELL)], F[(F["setting"] == wh.ID_V2) & (F["sd"] == -1)]))
    for name, a, b in pairs:
        a = a[["coin", "sd", "rung", "t_in", "net", "t_out"]]
        b = b[["coin", "sd", "rung", "t_in", "net", "t_out"]]
        x = a.merge(b, on=key, how="outer", suffixes=("_a", "_b"), indicator=True)
        both = x[x["_merge"] == "both"]
        out.append(dict(item=name, fills_a=len(a), fills_b=len(b), matched=len(both), only_a=int((x["_merge"] == "left_only").sum()), only_b=int((x["_merge"] == "right_only").sum()),
                        max_abs_net_bps=float((both["net_a"] - both["net_b"]).abs().max()) if len(both) else np.nan, max_abs_exit_ms=float((both["t_out_a"] - both["t_out_b"]).abs().max()) if len(both) else np.nan))
    return pd.DataFrame(out)


def worst_stack(f):
    """The worst (lowest $) stack of one coin / side / row: entries within STACK_GAP_MS of each other. 0 when there is no fill."""
    if not len(f):
        return 0.0, 0
    f = f.sort_values("t_in")
    t = f["t_in"].to_numpy()
    u = f["usd"].to_numpy()
    grp = np.concatenate([[0], np.cumsum(np.diff(t) > STACK_GAP_MS)])
    s = pd.Series(u).groupby(grp).agg(["sum", "size"])
    i = int(s["sum"].idxmin())
    return float(s.loc[i, "sum"]), int(s.loc[i, "size"])


def long_table(F):
    """coin, row, side: fills, usd, worst fill, worst stack ($, fills) for one period."""
    rows = []
    names = dict((sid, nm) for nm, sid in ROWS)
    for (sym, sid, sd), f in F[F["setting"].isin(names)].groupby(["sym", "setting", "sd"]):
        ws, wn = worst_stack(f)
        rows.append(dict(coin=sym, row=names[sid], side=SIDE[sd], fills=len(f), usd=float(f["usd"].sum()), worst_fill=float(f["usd"].min()), worst_stack=ws, worst_stack_fills=wn))
    return pd.DataFrame(rows)


def wide_table(L):
    """One row per coin: n / $ by side for every row."""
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


def count_of_coins(T):
    """Counts of coins (no sums): H2 against v2 and base on the same coins, by side."""
    def cmp(a, b):
        d = a - b
        return int((d > TOL).sum()), int((d < -TOL).sum()), int((d.abs() <= TOL).sum())
    rows = []
    for name, a, b in (("H2 total vs v2 total", "h2_usd", "v2_usd"), ("H2 total vs base total", "h2_usd", "base_usd"), ("H2 buys vs v2 buys", "h2_buy_usd", "v2_buy_usd"), ("H2 sells vs v2 sells", "h2_sell_usd", "v2_sell_usd"),
                       ("H2 worst stack vs v2 worst stack (higher = better)", "h2_worst_stack", "v2_worst_stack"), ("H2-slow total vs v2 total", "h2slow_usd", "v2_usd"), ("sell-only total vs v2 total", "sellonly_usd", "v2_usd"),
                       ("v2 total vs base total", "v2_usd", "base_usd"), ("v2 buys vs v2 sells (buys above sells)", "v2_buy_usd", "v2_sell_usd"), ("H2 buys vs H2 sells (buys above sells)", "h2_buy_usd", "h2_sell_usd")):
        up, dn, tie = cmp(T[a], T[b])
        rows.append(dict(comparison=name, coins=len(T), a_above=up, a_below=dn, tie=tie))
    return pd.DataFrame(rows)


def md_table(df, fmt=None):
    fmt = fmt or {}
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "|".join("---" for _ in cols) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join((fmt[c](r[c]) if c in fmt else str(r[c])) for c in cols) + " |")
    return "\n".join(out)


def f0(x):
    return f"{x:,.0f}".replace(",", " ")


def critic_view(T):
    """The coins the critic read (13), one row each: n / $ by side for base, v2, H2."""
    rows = []
    for c in CRITIC13:
        r = T[T["coin"] == c + "USDT"]
        if not len(r):
            rows.append(dict(coin=c, base="no fills", v2="no fills", H2="no fills", H2_slow="no fills"))
            continue
        r = r.iloc[0]
        d = dict(coin=c)
        for nm, lab in (("base", "base"), ("v2", "v2"), ("h2", "H2"), ("h2slow", "H2_slow")):
            d[lab] = f"buy {r[f'{nm}_buy_n']} / {f0(r[f'{nm}_buy_usd'])} · sell {r[f'{nm}_sell_n']} / {f0(r[f'{nm}_sell_usd'])} · Σ {f0(r[f'{nm}_usd'])} · worst stack {f0(r[f'{nm}_worst_stack'])}"
        rows.append(d)
    return pd.DataFrame(rows)


def main(argv):
    attrs_path, events_path, watch_path, outd, kb = argv[:5]
    v2dir = argv[5] if len(argv) > 5 else None
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    assert [s["name"] for s in S_ALL] == list(z["settings"]), "the settings of the run differ from the module"
    Wr = pd.DataFrame(z["W"], columns=list(wh.WCOLS))
    F, dropped = prep_F(z, df, sym_of)
    print(f"fills {len(F)} (without an episode, dropped: {dropped})", flush=True)
    rec = wa.reconcile(F, outd, Wr)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    if v2dir and os.path.exists(f"{v2dir}/fills.csv.gz"):
        rec2 = reconcile_v2(F, v2dir)
        rec2.to_csv(f"{kb}/reconcile-v2.csv", index=False)
        print(rec2.to_string(), flush=True)
    md = ["# TK-1125 H2: per-coin tables (generated by `wick_h2_agg.py`; entries by UTC day; no pooled sums, no averages)", ""]
    for tag, t0 in PERIODS:
        Fp = F[F["t_in"] >= t0]
        L = long_table(Fp)
        T = wide_table(L)
        L.to_csv(f"{kb}/per-coin-by-side-{tag}.csv", index=False)
        T.to_csv(f"{kb}/per-coin-{tag}.csv", index=False)
        C = count_of_coins(T)
        C.assign(period=tag).to_csv(f"{kb}/counts-of-coins-{tag}.csv", index=False)
        T13 = T[T["coin"].isin([c + "USDT" for c in CRITIC13])]
        C13 = count_of_coins(T13)
        C13.assign(period=tag).to_csv(f"{kb}/counts-of-coins-13-critic-{tag}.csv", index=False)
        cut = dict(coins=len(T), guard_removed_buy_fills=int((T["h2_buy_n"] < T["v2_buy_n"]).sum()), guard_added_buy_fills=int((T["h2_buy_n"] > T["v2_buy_n"]).sum()), guard_same_buy_fills=int((T["h2_buy_n"] == T["v2_buy_n"]).sum()),
                   coins_v2_buy_below_zero=int((T["v2_buy_usd"] < -TOL).sum()), of_them_h2_buy_better=int(((T["v2_buy_usd"] < -TOL) & (T["h2_buy_usd"] > T["v2_buy_usd"] + TOL)).sum()),
                   coins_v2_buy_above_zero=int((T["v2_buy_usd"] > TOL).sum()), of_them_h2_buy_worse=int(((T["v2_buy_usd"] > TOL) & (T["h2_buy_usd"] < T["v2_buy_usd"] - TOL)).sum()))
        pd.DataFrame([cut]).assign(period=tag).to_csv(f"{kb}/guard-effect-by-coin-{tag}.csv", index=False)
        md += [f"## {tag} (entries from {dt.datetime.fromtimestamp(t0 / 1000, dt.timezone.utc):%d.%m.%Y} 00:00 UTC), {len(T)} coins with fills", "", "### The 13 coins the critic read: buys / sells, fills / $ (stack = one side, entries within 600 s)", "", md_table(critic_view(T)), "",
               "### Counts of coins (all coins with fills)", "", md_table(C), "", "### Counts of coins (the 13 the critic read)", "", md_table(C13), "", "### What the guard did, counts of coins", "", md_table(pd.DataFrame([cut])), ""]
    F.drop(columns=["ep_start"], errors="ignore").assign(setting_name=F["setting"].map(lambda i: S_ALL[i]["name"])).to_csv(f"{kb}/fills.csv.gz", index=False)
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False)
    open(f"{kb}/tables.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    print("agg done", flush=True)
