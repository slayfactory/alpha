"""TK-1125 P0 / P3 shared pieces (numpy only; stored csv + the npz of `wick_p3.py`): loading the three bases, the capital of a coin, episodes, the drawdown bounds, the per-coin row on ONE capital.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Bases (cells of the P3 run): E1 = W10 / own p15 floor / no gate (the ungated reference), R2 = W60 / floor 2 % / share >= 0.33 on 5 / 30 s, R0G = W10 / own p15 floor / share >= 0.33 on 10 / 60 s (R0's gate cell)."""
import csv
import gzip
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import wick_e1_metrics as em                                   # the only place a per-coin row is made (coin_metrics)

POS = 500.0
MS0 = em.MS0
MS1 = em.MS1
DAY = 86_400_000
HALF = MS0 + int(15.5 * DAY)                                   # 29.10 12:00 UTC: the critic's split of the month (record 1.4)
UAI = "UAIUSDT"
CELLS = {"E1": 0, "R2": 1, "R0G": 2}
NAMES = {"E1": "E1 base (ungated, W10 / p15 / no gate)", "R2": "R2 base (W60 / floor 2 % / share >= 0.33 on 5 / 30 s)", "R0G": "R0 gate cell (W10 / p15 / share >= 0.33 on 10 / 60 s)"}


def rd(R, p):
    op = gzip.open if p.endswith(".gz") else open
    with op(os.path.join(R, p), "rt", encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def read_run(npz, cfgs):
    """One npz of `wick_p3.py` -> {cfg index: (fills dict, mtm {coin: row dict}, per-fill lowest mark dict)} for the cfg indices asked. A fill with an entry outside 14.10 - 14.11 UTC is dropped (the stored runs count entries of the month)."""
    z = np.load(npz, allow_pickle=False)
    syms = [str(s) for s in z["syms"]]
    fc = [str(c) for c in z["fcols"]]
    F = z["F"]
    col = {c: F[:, i] for i, c in enumerate(fc)}
    mc = [str(c) for c in z["mcols"]]
    fmc = [str(c) for c in z["fmcols"]]
    out = {}
    for k in cfgs:
        m = (col["cfg"] == k) & (col["t_in"] >= MS0) & (col["t_in"] < MS1)
        fills = dict(coin=np.array([syms[int(c)] for c in col["coin"][m]]), sd=col["sd"][m], rung=col["rung"][m], t_in=col["t_in"][m], t_out=col["t_out"][m], how=col["how"][m], net_bps=col["net"][m], mfe_bps=col["mfe"][m],
                     mae_bps=col["mae"][m], n_outside=int(((col["cfg"] == k) & ~((col["t_in"] >= MS0) & (col["t_in"] < MS1))).sum()))
        mtm = {syms[int(r[mc.index("coin")])]: dict(zip(mc, r)) for r in z["M"] if int(r[mc.index("cfg")]) == k}
        FM = z["FM"][z["FM"][:, 0] == k]
        fmin = dict(coin=np.array([syms[int(c)] for c in FM[:, 1]]), t_in=FM[:, 2], sd=FM[:, 3], rung=FM[:, 4], mtm_min_bps=FM[:, 5])
        out[k] = (fills, mtm, fmin)
    return out


def load_run(R, npz_r2, npz_r3):
    """-> (fills {base: dict of arrays}, mtm {base: {coin: dict}}, fmin {base: dict}, capital one {coin: $}, own capital {base: {coin: $}}, E1 base trades {coin: n}, coins of the E1 base, E1 control of the R3 engine).
    E1 and R2 are cells 0 / 1 of the R2-engine run (`wick_r2.grid_job`), R0G is cell 1 of the R3-engine run (`wick_r3.coin_job`, the gate inside the engine), cell 0 of that run = the E1 control."""
    a = read_run(npz_r2, (0, 1))
    b = read_run(npz_r3, (0, 1))
    fills = {"E1": a[0][0], "R2": a[1][0], "R0G": b[1][0]}
    mtm = {"E1": a[0][1], "R2": a[1][1], "R0G": b[1][1]}
    fmin = {"E1": a[0][2], "R2": a[1][2], "R0G": b[1][2]}
    ctrl = b[0]
    base = {r["coin"]: r for r in rd(R, "e1-exit-grid/base-per-coin.csv")}
    cap_e1 = {c: float(r["capital"]) for c, r in base.items()}
    trades_e1 = {c: int(float(r["trades"])) for c, r in base.items()}
    own = {bb: {c: em.max_concurrent(f["t_in"][f["coin"] == c], f["t_out"][f["coin"] == c]) * POS for c in np.unique(f["coin"])} for bb, f in fills.items()}
    cap = dict(cap_e1)
    for bb in own:
        for c, v in own[bb].items():
            if c not in cap_e1:
                cap[c] = max(cap.get(c, 0.0), v)                # a coin outside the E1 base carries the largest capital over the three bases (R0's rule); marked * in the tables
    return fills, mtm, fmin, cap, own, trades_e1, set(cap_e1), ctrl


def sub(f, m):
    """The fills of f where mask m holds (scalars such as n_outside are left out)."""
    return {k: v[m] for k, v in f.items() if isinstance(v, np.ndarray)}


def usd_of(f):
    return f["net_bps"] / 1e4 * POS


def by_coin(f):
    d = {}
    for c in np.unique(f["coin"]):
        d[c] = np.where(f["coin"] == c)[0]
    return d


def dd_real(t_out, usd):
    o = np.argsort(t_out, kind="stable")
    cum = np.concatenate([[0.0], np.cumsum(usd[o])])
    return float((np.maximum.accumulate(cum) - cum).max())


def episodes_idx(t_in, t_out):
    """Episodes of one coin's fills: a fill opens a new one when no earlier fill of the coin is still open -> list of index arrays."""
    o = np.argsort(t_in, kind="stable")
    eps, end = [], -1.0
    for i in o:
        if t_in[i] >= end:
            eps.append([i])
            end = t_out[i]
        else:
            eps[-1].append(i)
            end = max(end, t_out[i])
    return eps


def dd_float_bounds(t_in, t_out, usd, mae_usd, sd):
    """The floating drawdown bounds of the critic's record 1.3 (no mark path, only the worst adverse excursion of every fill): lower = the single worst fill of the episode below the realised equity,
    upper = the sum of the worst excursions of the same-side fills of an episode (all at one print). -> (lower, upper) in $."""
    peak = eq = up = lo = 0.0
    eps = episodes_idx(t_in, t_out)
    evs = [(t_out[i], 1, i, None) for i in range(len(t_in))] + [(t_in[e[0]], 0, None, e) for e in eps]
    evs.sort(key=lambda x: (x[0], x[1]))
    for _, k, i, e in evs:
        if k == 1:
            eq += usd[i]
            peak = max(peak, eq)
        else:
            sides = {}
            for j in e:
                sides[sd[j]] = sides.get(sd[j], 0.0) + mae_usd[j]
            up = max(up, peak - (eq + min(sides.values())))
            lo = max(lo, peak - (eq + min(mae_usd[j] for j in e)))
    return lo, up


def coin_row_one(f, idx, cap_one):
    """The standard per-coin row of the coins' fills idx on ONE capital (net / gross / drawdown rescaled by own / one capital; the rest does not depend on the capital) + own capital + $ last."""
    r = em.coin_metrics(f["t_in"][idx], f["t_out"][idx], f["net_bps"][idx], f["mfe_bps"][idx], f["mae_bps"][idx])
    own = r["capital"]
    k = own / cap_one
    out = dict(trades=r["trades"], net_pct=r["net_pct"] * k, gp_pct=r["gross_profit_pct"] * k, gl_pct=r["gross_loss_pct"] * k, dd_pct=r["max_dd_pct"] * k, dd_own_pct=r["max_dd_pct"], sharpe=r["sharpe"],
               best_pct=r["best_pct"], worst_pct=r["worst_pct"], max_losses=r["max_losses_row"], win_pct=r["win_pct"], mfe_med=r["mfe_med_pct"], mfe_min=r["mfe_min_pct"], mae_med=r["mae_med_pct"], mae_worst=r["mae_worst_pct"],
               cap_one=cap_one, cap_own=own, net_usd=r["net_usd"])
    return out


def md_table(heads, rows, fmts=None):
    fmts = fmts or {}
    def cell(h, v):
        if isinstance(v, str):
            return v
        if v is None or (isinstance(v, float) and v != v):
            return ""
        fm = fmts.get(h)
        if fm:
            return fm.format(v)
        if isinstance(v, (int, np.integer)):
            return str(int(v))
        return f"{v:.1f}"
    out = ["| " + " | ".join(heads) + " |", "|" + "|".join("---" for _ in heads) + "|"]
    for r in rows:
        out.append("| " + " | ".join(cell(h, v) for h, v in zip(heads, r)) + " |")
    return "\n".join(out)


def write_csv(path, heads, rows):
    with open(path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(heads)
        for r in rows:
            w.writerow(["" if (isinstance(v, float) and v != v) else (f"{v:.6g}" if isinstance(v, (float, np.floating)) else v) for v in r])
