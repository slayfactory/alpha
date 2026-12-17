#!/usr/bin/env python3
"""TK-1125 levers: the pictures of representative armed episodes of the main selector (rule written before the pictures were drawn: the 3 episodes with the most $, the 3 with the least $, the 2 with the most fills;
the window of a picture = 6 min before the largest |$| fill of the episode to 12 min after, at most 8 min after the last exit shown). Price = the last print of every second, the Kalman centre and the ten rungs (centre -/+ depth x sigma, moving each second)
of the window the fill belonged to, the fills (triangle: buy up, sell down) and exits (cross) with their $.
usage: python levers_pics.py <rep dir> <out dir> [<exit rule tag>]   (srv: needs the tick store; with a tag: the exit-family pictures of that rule)"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import datetime as dt


def hm(ms):
    return (dt.datetime(1970, 1, 1) + dt.timedelta(milliseconds=float(ms)) + dt.timedelta(hours=4))


def pick(CE):
    CE = CE[CE["fills"] > 0].copy()
    best = CE.sort_values("usd", ascending=False).head(3)
    worst = CE.sort_values("usd").head(3)
    busy = CE.drop(best.index.union(worst.index)).sort_values("fills", ascending=False).head(2)
    out = [("best", r) for _, r in best.iterrows()] + [("worst", r) for _, r in worst.iterrows()] + [("busiest", r) for _, r in busy.iterrows()]
    return out


def draw(sym, fl, label, ep_start, outpath):
    big = fl.loc[fl["usd"].abs().idxmax()]
    t0 = big["t_in_ms"] - 6 * 60_000
    t1 = min(big["t_in_ms"] + 12 * 60_000, fl["t_out_ms"].max() + 8 * 60_000)
    t1 = max(t1, big["t_out_ms"] + 2 * 60_000)
    sub = fl[(fl["t_in_ms"] >= t0) & (fl["t_in_ms"] <= t1)]
    tape = lv.CoinTape2(sym)
    a, b = t0 - cf.WARM, t1 + 60_000
    t, pe8, nv, ok = tape.slice2(a, b, need_a=t0)
    p = pe8.astype(np.float64) / 1e8
    w0 = (int(a) // cf.STEP) * cf.STEP
    ns = (int(t1) - w0) // cf.STEP + 1
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    s_lo = (int(t0) - w0) // cf.STEP
    secs = np.arange(s_lo, ns)
    tt = w0 + secs * cf.STEP
    x = [hm(v) for v in tt]
    fig, ax = plt.subplots(figsize=(11, 5.2))
    ax.plot(x, y[secs], color="#1f3a5f", lw=1.0, label="last print each second")
    ax.plot(x, c[secs], color="#b07d00", lw=1.0, label="Kalman centre")
    r0 = big
    lad = np.array([r0[f"r{i}"] for i in range(5)])
    for k, d in enumerate(lad):
        ax.plot(x, c[secs] - d * sg[secs], color="#2a9d8f", lw=0.6, alpha=0.8, label="buy rungs" if k == 0 else None)
        ax.plot(x, c[secs] + d * sg[secs], color="#c1440e", lw=0.6, alpha=0.8, label="sell rungs" if k == 0 else None)
    for _, f_ in sub.iterrows():
        col = "#2a9d8f" if f_["sd"] > 0 else "#c1440e"
        ax.scatter([hm(f_["t_in_ms"])], [f_["price_in"]], marker="^" if f_["sd"] > 0 else "v", color=col, s=60, zorder=5)
        ax.scatter([hm(f_["t_out_ms"])], [f_["price_out"]], marker="x", color="black", s=45, zorder=5)
        ax.annotate(f"{f_['usd']:+.1f} $ ({f_['exit_kind']})", (hm(f_["t_out_ms"]), f_["price_out"]), fontsize=7, xytext=(4, 6), textcoords="offset points")
    lo, hi = np.nanmin(y[secs]), np.nanmax(y[secs])
    pad = (hi - lo) * 0.25 + 1e-12
    ax.set_ylim(lo - pad, hi + pad)
    ax.set_title(f"{sym}, episode from {ep_start} ({label}), window of the largest fill {hm(big['t_in_ms']).strftime('%d.%m.%Y %H:%M')} GMT+4; sigma {r0['sg0'] / r0['c0'] * 1e4:.1f} bps; {len(sub)} fills in view, {sub['usd'].sum():+.1f} $", fontsize=9)
    ax.set_xlabel("time GMT+4")
    ax.set_ylabel("price")
    ax.legend(fontsize=7, loc="upper left")
    fig.tight_layout()
    fig.savefig(outpath, dpi=110)
    plt.close(fig)
    return dict(sym=sym, label=label, episode_start=ep_start, largest_fill=hm(big["t_in_ms"]).strftime("%d.%m.%Y %H:%M:%S"), fills_in_view=len(sub), usd_in_view=float(sub["usd"].sum()), file=os.path.basename(outpath))


def draw_exit(sym, fl, label, ep, rule, outpath):
    """One fill pair picture: the base exit (black cross) and the exit of the rule (blue diamond) of the changed fills of one episode, around the fill with the largest |delta|."""
    big = fl.loc[fl["delta_usd"].abs().idxmax()]
    t0 = big["t_in_ms"] - 4 * 60_000
    t1 = max(big["t_in_ms"] + 6 * 60_000, min(fl["base_t_out_ms"].max(), big["t_in_ms"] + 12 * 60_000))
    sub = fl[(fl["t_in_ms"] >= t0) & (fl["t_in_ms"] <= t1)]
    tape = lv.CoinTape2(sym)
    a, b = t0 - cf.WARM, t1 + 60_000
    t, pe8, nv, ok = tape.slice2(a, b, need_a=t0)
    p = pe8.astype(np.float64) / 1e8
    w0 = (int(a) // cf.STEP) * cf.STEP
    ns = (int(t1) - w0) // cf.STEP + 1
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    secs = np.arange((int(t0) - w0) // cf.STEP, ns)
    x = [hm(w0 + v * cf.STEP) for v in secs]
    fig, ax = plt.subplots(figsize=(11, 5.2))
    ax.plot(x, y[secs], color="#1f3a5f", lw=1.0, label="last print each second")
    ax.plot(x, c[secs], color="#b07d00", lw=1.0, label="Kalman centre")
    for k in range(5):
        d = big[f"r{k}"]
        ax.plot(x, c[secs] - d * sg[secs], color="#2a9d8f", lw=0.5, alpha=0.7, label="buy rungs" if k == 0 else None)
        ax.plot(x, c[secs] + d * sg[secs], color="#c1440e", lw=0.5, alpha=0.7, label="sell rungs" if k == 0 else None)
    for _, f_ in sub.iterrows():
        col = "#2a9d8f" if f_["sd"] > 0 else "#c1440e"
        ax.scatter([hm(f_["t_in_ms"])], [f_["price_in"]], marker="^" if f_["sd"] > 0 else "v", color=col, s=60, zorder=5)
        if f_["base_t_out_ms"] == f_["base_t_out_ms"]:
            ax.scatter([hm(f_["base_t_out_ms"])], [f_["base_price_out"]], marker="x", color="black", s=45, zorder=5)
            ax.annotate(f"base {f_['base_usd']:+.1f} $", (hm(f_["base_t_out_ms"]), f_["base_price_out"]), fontsize=7, xytext=(4, 6), textcoords="offset points")
        if f_["rule_t_out_ms"] == f_["rule_t_out_ms"]:
            ax.scatter([hm(f_["rule_t_out_ms"])], [f_["rule_price_out"]], marker="D", color="#2563eb", s=35, zorder=6)
            ax.annotate(f"rule {f_['rule_usd']:+.1f} $", (hm(f_["rule_t_out_ms"]), f_["rule_price_out"]), fontsize=7, color="#2563eb", xytext=(4, -10), textcoords="offset points")
    lo, hi = np.nanmin(y[secs]), np.nanmax(y[secs])
    pad = (hi - lo) * 0.25 + 1e-12
    ax.set_ylim(lo - pad, hi + pad)
    ax.set_title(f"{sym} {ep.split('|')[0]} episode {label}: {rule}; fill {hm(big['t_in_ms']).strftime('%d.%m.%Y %H:%M:%S')} GMT+4; sigma {big['sg0'] / big['c0'] * 1e4:.1f} bps; delta in view {sub['delta_usd'].sum():+.1f} $", fontsize=9)
    ax.set_xlabel("time GMT+4")
    ax.legend(fontsize=7, loc="upper left")
    fig.tight_layout()
    fig.savefig(outpath, dpi=110)
    plt.close(fig)
    return dict(sym=sym, label=label, rule=rule, fill=hm(big["t_in_ms"]).strftime("%d.%m.%Y %H:%M:%S"), delta_in_view=float(sub["delta_usd"].sum()), file=os.path.basename(outpath))


def exit_main(rep, outd, tag):
    """tag = a part of the rule's file name in <rep>/exit-family: the 2 episodes where the rule cuts the most, the 2 where it loses the most."""
    import glob
    os.makedirs(outd, exist_ok=True)
    fch = sorted(glob.glob(f"{rep}/exit-family/*{tag}*-fills-changed.csv"))[0]
    fep = fch.replace("-fills-changed.csv", "-episodes.csv")
    ch, ep = pd.read_csv(fch), pd.read_csv(fep)
    rule = os.path.basename(fch).split("-fills-changed")[0][3:].replace("_", " ")
    cut = ep[ep["tails_cut_n"] > 0].sort_values("delta_usd", ascending=False).head(2)
    lost = ep[ep["wins_lost_n"] > 0].sort_values("delta_usd").head(2)
    rows = []
    for label, E in (("tail cut", cut), ("win lost", lost)):
        for _, e in E.iterrows():
            fl = ch[ch["episode"] == e["episode"]]
            if not len(fl):
                continue
            sym = e["episode"].split("|")[0]
            rows.append(draw_exit(sym, fl, label, e["episode"], rule, f"{outd}/exit-{tag}-{len(rows) + 1:02d}-{sym}-{label.replace(' ', '-')}.png"))
            print(rows[-1], flush=True)
    pd.DataFrame(rows).to_csv(f"{outd}/pictures-exit-{tag}.csv", index=False)


def main(rep, outd):
    os.makedirs(outd, exist_ok=True)
    CE = pd.read_csv(f"{rep}/casebook-episodes.csv")
    FL = pd.read_csv(f"{rep}/casebook-fills.csv")
    rows = []
    for k, (label, r) in enumerate(pick(CE)):
        fl = FL[(FL["coin"] == r["coin"]) & (FL["episode_start"] == r["episode_start"])]
        if not len(fl):
            continue
        rows.append(draw(r["coin"], fl, label, r["episode_start"], f"{outd}/case-{k + 1:02d}-{r['coin']}-{label}.png"))
        print(rows[-1], flush=True)
    pd.DataFrame(rows).to_csv(f"{outd}/pictures.csv", index=False)


if __name__ == "__main__":
    if len(sys.argv) > 3:
        exit_main(sys.argv[1], sys.argv[2], sys.argv[3])
    else:
        main(sys.argv[1], sys.argv[2])
