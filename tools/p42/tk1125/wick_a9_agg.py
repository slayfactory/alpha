#!/usr/bin/env python3
"""TK-1125 A9: per-coin tables of `wick_a9.py`: order messages, peaks, fills and $ for h6c as it is (step = 1 tick, cell 0) and for each coarser re-peg step. Per coin only: no pooled sum, no average.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «причем тут 9 месяцев если я говорил вообще про один?» · «помнишь что главное турбо скорость везде всегда?»
Result period: the month 14.10 .. 13.11.2026 only (entries and messages by UTC time). Cell 0 is reconciled fill by fill to `h6-fills.csv.gz` (month entries) before any table is read.
Messages: entry place / amend / cancel of the resting maker rungs, taker entries (reaction rows: virtual rungs, no resting order), exit place / amend (the live-centre limit re-pegged when its tick-rounded target moves) / forced close (cancel + taker). `blanket` = the critic's count,
every resting rung re-pegged every second (rung-seconds with a resting order); `critic20` = 20 x the gate-active seconds of the month windows. Peaks: the largest number of messages of one coin in one second / in any 10 s / in any 60 s (all its windows, absolute time).
Usage: python wick_a9_agg.py <run dir (run.npz)> <kb out dir> <h6 kb dir (h6-fills.csv.gz)> | python wick_a9_agg.py layer <run dir> <cell name> <v3 kb dir> <layer run dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk
from wick_h67_layer import how_of

PER = ("2026-10-14", "2026-11-13")
KEY = ["coin", "D", "rung", "sd", "t_in"]
KEYCOINS = ["AIN", "UAI", "AGT", "Q", "BULLA", "PTB"]
MSGC = ["place", "amend", "cancel", "taker", "xplace", "xamend", "xclose"]


def short(x):
    return x[:-4] if x.endswith("USDT") else x


def load(outd, tag=None):
    z = np.load(f"{outd}/{tag or os.environ.get('RUN_TAG', 'run')}.npz", allow_pickle=False)
    syms = [str(s) for s in z["syms"]]
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [short(syms[int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    F["cell"] = F["setting"].astype(int) - 160
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [short(syms[int(c)]) for c in W["coin"]]
    M = pd.DataFrame(z["M"], columns=[str(c) for c in z["mcols"]])
    M["sym"] = [short(syms[int(c)]) for c in M["coin"]]
    names = [str(n) for n in z["names"]]
    return F, W, M, names, z["steps"]


def reconcile(F, H, lo, hi):
    v0 = F[(F.cell == 0) & (F.t_in >= lo) & (F.t_in <= hi)]
    H = H[(H.t_in >= lo) & (H.t_in <= hi) & H.coin.isin(v0.coin.unique())]
    m = v0[KEY + ["net", "t_out"]].merge(H[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
    both = m[m["_merge"] == "both"]
    return dict(check="cell 1tick of this run vs h6-fills.csv.gz (month entries, the coins of the run), fill by fill", coins=int(v0.sym.nunique()), fills_run=len(v0), fills_stored=len(H), only_in_run=int((m["_merge"] == "left_only").sum()),
                only_in_stored=int((m["_merge"] == "right_only").sum()), max_abs_net_diff_bps=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"),
                max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_stored).abs().max()) if len(both) else float("nan"))


def peaks(x, counted=False):
    """x = the message rows of one coin and cell (columns t, the seven counts) -> (total, peak per second, peak per 10 s, peak per 60 s, seconds with a message). counted = without the cancels (place, amend, taker entry, exit place / amend, half of a forced close)."""
    if not len(x):
        return 0, 0, 0, 0, 0
    tot = (x.place + x.amend + x.taker + x.xplace + x.xamend + 0.5 * x.xclose).to_numpy(float) if counted else x[MSGC].to_numpy(float).sum(axis=1)
    sec = ((x["t"].to_numpy(float) - x["t"].min()) // 1000).astype(np.int64)
    a = np.zeros(int(sec.max()) + 1)
    np.add.at(a, sec, tot)
    cs = np.concatenate([[0.0], np.cumsum(a)])
    r10 = cs[10:] - cs[:-10] if len(a) >= 10 else np.array([a.sum()])
    r60 = cs[60:] - cs[:-60] if len(a) >= 60 else np.array([a.sum()])
    return int(a.sum()), int(a.max()), int(r10.max()), int(r60.max()), int((a > 0).sum())


def message_table(M, W, F, names, lo, hi):
    Mm = M.rename(columns={"place": "place", "amend": "amend", "cancel": "cancel", "taker": "taker", "xplace": "xplace", "xamend": "xamend", "xclose": "xclose"})
    Mm = Mm[(Mm.t >= lo) & (Mm.t <= hi)]
    Wm = W[(W.status == 0) & (W.D >= lo) & (W.D <= hi)]
    rows = []
    for (coin, cell), x in Mm.groupby(["sym", "cell"]):
        tot, p1, p10, p60, nsec = peaks(x)
        _, q1, q10, q60, _ = peaks(x, True)
        rows.append(dict(coin=coin, cell=int(cell), step=names[int(cell)], place=int(x.place.sum()), amend=int(x.amend.sum()), cancel=int(x.cancel.sum()), taker=int(x.taker.sum()), xplace=int(x.xplace.sum()), xamend=int(x.xamend.sum()), xclose=int(x.xclose.sum()),
                         msgs=tot, peak_1s=p1, peak_10s=p10, peak_60s=p60, peak_1s_nc=q1, peak_10s_nc=q10, peak_60s_nc=q60, msg_seconds=nsec, rung_seconds=int(x.rungsec.sum()), c_gate=int(x.c_gate.sum()), c_nan=int(x.c_nan.sum()), c_floor=int(x.c_floor.sum()), c_price=int(x.c_price.sum()), c_merge=int(x.c_merge.sum())))
    T = pd.DataFrame(rows)
    T["entry_msgs"] = T.place + T.amend + T.cancel
    act = Wm.groupby("sym").agg(active_s=("n_act", "sum"), windows=("D", "size")).reset_index().rename(columns={"sym": "coin"})
    T = T.merge(act, on="coin", how="left")
    T["critic20"] = 20 * T.active_s
    return T


def account_peaks(M, names, lo, hi):
    """The venue counts orders per ACCOUNT, all coins together (Binance futures default 300 per 10 s and 1 200 per minute): per cell the largest number of messages of ALL coins in one second / in any 10 s / in any 60 s, and the number of seconds at which
    the rolling 10 s sum is over 300 / the rolling 60 s sum over 1 200. Not a result column - a feasibility count of the same simulated orders. `all` = every message, `nc` = without the cancels (place, amend, taker entry, exit place / amend, half of a forced close)."""
    Mm = M[(M.t >= lo) & (M.t <= hi)]
    rows = []
    for cell, x in Mm.groupby("cell"):
        for kind in ("all", "nc"):
            w = (x.place + x.amend + x.taker + x.xplace + x.xamend + 0.5 * x.xclose) if kind == "nc" else (x.place + x.amend + x.cancel + x.taker + x.xplace + x.xamend + x.xclose)
            sec = ((x.t.to_numpy(float) - lo) // 1000).astype(np.int64)
            a = np.zeros(int(sec.max()) + 61)
            np.add.at(a, sec, w.to_numpy(float))
            cs = np.concatenate([[0.0], np.cumsum(a)])
            r10, r60 = cs[10:] - cs[:-10], cs[60:] - cs[:-60]
            rows.append(dict(step=names[int(cell)], counted=kind, peak_1s=int(a.max()), peak_10s=int(r10.max()), peak_60s=int(r60.max()), seconds_10s_over_300=int((r10 > 300).sum()), seconds_60s_over_1200=int((r60 > 1200).sum()), coins_with_messages=int(x.coin.nunique())))
    return pd.DataFrame(rows)


def fills_by_rung(F, names, lo, hi):
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    return G.groupby(["sym", "variant", "rung"]).agg(fills=("net", "size"), usd=("usd", "sum")).reset_index().rename(columns={"sym": "coin", "variant": "step"})


def build(F, M, W, names):
    lo, hi = ha.ms(PER[0]), ha.ms(PER[1], True)
    F["variant"] = F["cell"].map(dict(enumerate(names)))
    R = []
    for v in names:
        t = rk.risk_table(F[F.variant == v], lo, hi)
        if len(t):
            t = t.reset_index().rename(columns={"sym": "coin"})
            t.insert(1, "step", v)
            R.append(t)
    R = pd.concat(R, ignore_index=True)
    T = message_table(M, W, F, names, lo, hi)
    A = T.merge(R, on=["coin", "step"], how="outer")
    cnt = [c for c in A.columns if c in ("fills", "usd", "capital", "dd_usd", "max_loss_run", "place", "amend", "cancel", "taker", "xplace", "xamend", "xclose", "msgs", "peak_1s", "peak_10s", "peak_60s", "peak_1s_nc", "peak_10s_nc", "peak_60s_nc", "msg_seconds", "rung_seconds", "c_gate", "c_nan", "c_floor", "c_price", "c_merge", "entry_msgs")]
    A[cnt] = A[cnt].fillna(0)                                         # a coin with no fill in a cell, or no message in a cell, has zeros there
    base = A[A.step == names[0]].set_index("coin")
    A["msgs_x_vs_1tick"] = A.msgs / A.coin.map(base.msgs)
    A["net_pct_1tick_cap"] = A.usd / A.coin.map(base.capital) * 100
    A["usd_vs_1tick"] = A.usd - A.coin.map(base.usd)
    A["step"] = pd.Categorical(A.step, names, ordered=True)
    return A.sort_values(["coin", "step"]).reset_index(drop=True), lo, hi


def dup_groups(F, lo, hi):
    """Per coin and cell: groups of 2+ fills with the same coin, side, entry price and entry SECOND (the owner's «задвоены / затроены»): groups, fills in them, the largest group, and how many of those groups are the same millisecond (rungs collapsed on one price) against a re-fill of the same price later in that second."""
    G = F[(F.t_in >= lo) & (F.t_in <= hi)].copy()
    G["sec"] = (G.t_in // 1000).astype(np.int64)
    rows = []
    for (coin, step), x in G.groupby(["sym", "variant"], observed=True):
        gr = x.groupby(["sd", "p_in", "sec"]).agg(n=("net", "size"), nms=("t_in", "nunique"), usd=("usd", "sum"))
        d = gr[gr.n > 1]
        rows.append(dict(coin=coin, step=step, fills=len(x), groups=len(d), fills_in_groups=int(d.n.sum()), largest=int(d.n.max()) if len(d) else 0, groups_same_ms=int((d.nms == 1).sum()), groups_refill_in_second=int((d.nms > 1).sum()), usd_in_groups=float(d.usd.sum())))
    return pd.DataFrame(rows)


def same_fills(F, names, lo, hi):
    """Per coin and cell: the fills of the cell vs the 1tick cell, fill by fill (same fill = same coin, window, rung, side, t_in)."""
    G = F[(F.t_in >= lo) & (F.t_in <= hi)]
    b = G[G.cell == 0]
    rows = []
    for cell in range(1, len(names)):
        x = G[G.cell == cell]
        m = x[KEY + ["net", "t_out"]].merge(b[KEY + ["net", "t_out"]], on=KEY, how="outer", suffixes=("_s", "_b"), indicator=True)
        m["sym"] = [short(str(s)) for s in m["coin"].map(dict(zip(G.coin, G.sym)))]
        for coin, g in m.groupby("sym"):
            bo = g[g["_merge"] == "both"]
            rows.append(dict(coin=coin, step=names[cell], fills_step=int((g["_merge"] != "right_only").sum()), fills_1tick=int((g["_merge"] != "left_only").sum()), same=len(bo), only_step=int((g["_merge"] == "left_only").sum()), only_1tick=int((g["_merge"] == "right_only").sum()),
                             max_abs_dnet_bps=float((bo.net_s - bo.net_b).abs().max()) if len(bo) else float("nan")))
    return pd.DataFrame(rows)


def md_messages(A, names, coins=None):
    iv = lambda x: 0 if x != x else int(x)
    pc = lambda x: "–" if x != x else f"{x:+.1f}"
    out = ["| coin | step | fills | net $ | net % (own capital) | entry place / amend / cancel | taker entries | exit place / amend / close | all messages | x vs 1tick | rung-seconds resting (blanket) | critic20 | peak 1 s | peak 10 s | peak 60 s | peak 10 s / 60 s without cancels |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c, g in A.groupby("coin", sort=False):
        if coins is not None and c not in coins:
            continue
        for _, r in g.iterrows():
            out.append(f"| {c} | {r['step']} | {iv(r['fills'])} | {r['usd']:+.0f} | {pc(r['net_pct'])} | {iv(r['place'])} / {iv(r['amend'])} / {iv(r['cancel'])} | {iv(r['taker'])} | {iv(r['xplace'])} / {iv(r['xamend'])} / {iv(r['xclose'])} | {iv(r['msgs'])} | {r['msgs_x_vs_1tick']:.3f} | {iv(r['rung_seconds'])} | {iv(r['critic20'])} | {iv(r['peak_1s'])} | {iv(r['peak_10s'])} | {iv(r['peak_60s'])} | {iv(r['peak_10s_nc'])} / {iv(r['peak_60s_nc'])} |")
    return "\n".join(out) + "\n"


def layer(outd, name, v3kb, rund):
    """The run directory of the Trades-tab exporter for ONE cell (`name`, e.g. d0.2): fills.csv.gz (setting 4 as the headline of the other runs, `pos` = 500), windows.csv.gz, per-coin-last-2-months.csv (the file name the exporter reads; its content = the month 14.10-13.11, column a9_usd)."""
    F, W, M, names, steps = load(outd)
    full = [str(s) for s in np.load(f"{outd}/{os.environ.get('RUN_TAG', 'run')}.npz")["syms"]]       # the exporter reads the tick store by the FULL symbol (UAIUSDT)
    F["variant"] = F["cell"].map(dict(enumerate(names)))
    lo, hi = ha.ms(PER[0]), ha.ms(PER[1], True)
    H = F[(F.variant == name) & (F.t_in >= lo) & (F.t_in <= hi)].sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": how_of(H.sd.to_numpy(), H.p_in.to_numpy(), H.p_out.to_numpy(), H.net.to_numpy()), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": [full[int(c)] for c in H.coin], "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(f"{v3kb}/windows.csv.gz").to_csv(f"{rund}/windows.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("a9_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(name, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


def main(argv):
    outd, kbout, h6kb = argv[:3]
    os.makedirs(kbout, exist_ok=True)
    F, W, M, names, steps = load(outd)
    lo, hi = ha.ms(PER[0]), ha.ms(PER[1], True)
    H = pd.read_csv(f"{h6kb}/h6-fills.csv.gz", float_precision="round_trip")
    rec = reconcile(F, H, lo, hi)
    pd.DataFrame([rec]).to_csv(f"{kbout}/reconcile.csv", index=False)
    print(rec, flush=True)
    A, lo, hi = build(F, M, W, names)
    A.to_csv(f"{kbout}/messages-fills-by-coin-step-month.csv", index=False)
    ap = account_peaks(M, names, lo, hi)
    ap.to_csv(f"{kbout}/account-peaks-month.csv", index=False)
    print(ap.to_string(index=False), flush=True)
    fills_by_rung(F, names, lo, hi).to_csv(f"{kbout}/fills-by-rung-month.csv", index=False)
    dg = dup_groups(F, lo, hi)
    dg.to_csv(f"{kbout}/fills-duplicate-groups-month.csv", index=False)
    S = same_fills(F, names, lo, hi)
    S.to_csv(f"{kbout}/fills-vs-1tick-by-coin.csv", index=False)
    with open(f"{kbout}/tables-month.md", "w", encoding="utf-8") as fh:
        fh.write(md_messages(A, names))
    with open(f"{kbout}/key-coins-month.md", "w", encoding="utf-8") as fh:
        fh.write(md_messages(A, names, set(KEYCOINS)))
    G = F[(F.t_in >= lo) & (F.t_in <= hi)].drop(columns=["cell"]).sort_values(["variant", "coin", "t_in"])
    G.to_csv(f"{kbout}/fills.csv.gz", index=False)
    print("agg done: steps", names, "coins", A.coin.nunique(), "fills", len(G), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "layer":
        layer(*sys.argv[2:6])
    else:
        main(sys.argv[1:])
