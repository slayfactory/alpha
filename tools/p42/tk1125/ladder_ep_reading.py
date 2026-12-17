"""TK-1125 ladder_ep: the case tables behind the reading (from the stored aggregation of `ladder_ep_agg.py`, no tape).
usage: python ladder_ep_reading.py <rep dir> <attrs.npz> <events.npz> <watch.npz>"""
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
import coin_fit_agg as ag
import ladder_ep as le
import levers as lv
from coin_fit import AI


def main(rep, attrs, events, watch):
    E = pd.read_csv(f"{rep}/episodes.csv", index_col=0)
    Cn = pd.read_csv(f"{rep}/coins.csv", index_col=0)
    F = pd.read_csv(f"{rep}/fills.csv.gz")
    out = []
    # T1: the part AT a wick, by episode, against the base
    rows = []
    for k in le.KEYS[1:]:
        d = E[f"wickusd_{k}"] - E["wickusd_base"]
        e = E[f"usd_{k}"] - E["usd_base"]
        dc = Cn[f"wickusd_{k}"] - Cn["wickusd_base"]
        rows.append(dict(key=k, wick_fills=int(E[f"wickn_{k}"].sum()), wick_usd=float(E[f"wickusd_{k}"].sum()), wick_ep_better=int((d > 1e-9).sum()), wick_ep_better_usd=float(d[d > 1e-9].sum()), wick_ep_worse=int((d < -1e-9).sum()),
                         wick_ep_worse_usd=float(d[d < -1e-9].sum()), wick_coin_better=int((dc > 1e-9).sum()), wick_coin_worse=int((dc < -1e-9).sum()),
                         far_ep_better=int(((e - d) > 1e-9).sum()), far_ep_worse=int(((e - d) < -1e-9).sum()), rest_usd_vs_base=float((e - d).sum())))
    T1 = pd.DataFrame(rows)
    T1.to_csv(f"{rep}/reading-at-wick-vs-base.csv", index=False)
    out += ["## T1 the part at a wick (fills within 2 s of a catalogue wick extreme) against the base, by episode and coin; rest = every other fill\n", ag.md(T1, 0)]
    # T2: the rung of the fills
    R = F[F["key"].isin(["base", "a1", "a2", "c"])].groupby(["key", "rung"]).agg(fills=("usd", "size"), usd=("usd", "sum")).reset_index()
    R.to_csv(f"{rep}/reading-by-rung.csv", index=False)
    out += ["\n## T2 fills by rung number\n", ag.md(R.pivot(index="rung", columns="key", values=["fills", "usd"]).fillna(0).reset_index().round(0).astype(float).pipe(lambda d: d.set_axis([" ".join(map(str, c)).strip() for c in d.columns], axis=1)), 0)]
    # T3: the best and the worst episodes and coins of a1 against the base
    for k in ("a1", "c"):
        d = (E[f"usd_{k}"] - E["usd_base"]).sort_values()
        t = pd.DataFrame({"episode": list(d.index[:8]) + list(d.index[-8:]), "vs_base_usd": list(d.values[:8]) + list(d.values[-8:])})
        t["start"] = t["episode"].map(E["episode_start"])
        t["bursts"] = t["episode"].map(E["bursts"])
        t["base_usd"] = t["episode"].map(E["usd_base"])
        t[f"{k}_usd"] = t["episode"].map(E[f"usd_{k}"])
        t.to_csv(f"{rep}/reading-extreme-episodes-{k}.csv", index=False)
        out += [f"\n## T3 the 8 worst and the 8 best episodes of {k} against the base\n", ag.md(t, 0)]
        dc = (Cn[f"usd_{k}"] - Cn["usd_base"]).sort_values()
        tc = pd.DataFrame({"coin": list(dc.index[:6]) + list(dc.index[-6:]), "vs_base_usd": list(dc.values[:6]) + list(dc.values[-6:])})
        tc.to_csv(f"{rep}/reading-extreme-coins-{k}.csv", index=False)
        out += [f"\nThe 6 worst and the 6 best coins of {k}:\n", ag.md(tc, 0)]
    # T4: the shape of the refit ladder: the middle rung of the first two own wicks against the base ladder, per episode with >= 2 bursts
    M, asyms, df, rank, widx = lv.build_ctx(attrs, events, watch)
    A = pd.DataFrame(M, columns=list(AI))
    A["sym"] = A["coin"].astype(int).map({int(i): str(s) for i, s in enumerate(asyms)})
    df["tk"] = (df["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy()) for s, g in df.groupby("sym")}
    rows = []
    for s, g in A.groupby("sym"):
        if s not in EV:
            continue
        st, _ = le.chains(EV[s], le.W_EP)
        tkf = (np.floor(g["t_first"].to_numpy() / 60_000) + 1) * 60_000
        ep = np.searchsorted(st, tkf, side="right") - 1
        for e in np.unique(ep):
            m = (ep == e) & np.isfinite(g["depth_sig"].to_numpy())
            own = g[m]
            if len(own) < 2:
                continue
            kn = (g["t_last"].to_numpy() + cf.KNOWN <= st[e]) & np.isfinite(g["depth_sig"].to_numpy())
            if kn.sum() < 5:
                continue
            base = cf.ladder_of(g["depth_sig"].to_numpy()[kn])
            o2 = np.quantile(own["depth_sig"].to_numpy()[:2], cf.QS)
            rows.append((s, int(e), len(own), float(base[2]), float(o2[2])))
    T4 = pd.DataFrame(rows, columns=["coin", "ep", "own_bursts", "base_mid_rung_sigma", "own2_mid_rung_sigma"])
    T4["own_shallower"] = T4["own2_mid_rung_sigma"] < T4["base_mid_rung_sigma"]
    T4.to_csv(f"{rep}/reading-ladder-shape.csv", index=False)
    out += ["\n## T4 the middle rung of the ladder after two own wicks against the base middle rung (sigma), episodes with >= 2 own bursts and >= 5 earlier ones\n",
            f"episodes {len(T4)}; own ladder shallower than the base {int(T4['own_shallower'].sum())}, deeper {int((~T4['own_shallower']).sum())}"]
    open(f"{rep}/reading-tables.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main(*sys.argv[1:5])
