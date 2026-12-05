#!/usr/bin/env python3
"""TK-866 stage 2 (descriptive): per-trade / per-coin tables, then feature buckets (tertiles fixed before looking) with A1 / A2 / F splits.

Input: trades_link.csv (stage 1).  Rules fixed BEFORE reading the P&L tables:
- buckets = tertiles of the feature over the whole sample (cut points from the feature alone, not from P&L); NATR strata ≤ 3 % / > 3 % (engine NATR30 at the signal);
- A1 = entry GMT+4 date 01.01–30.06, A2 = 01.07–24.11, F = 25.11–05.12 (observation);
- passive / own-driven label = tertiles of the trade's R² (1m returns, 24 h) over all trades; a coin's label = tertile of its median R² 24 h;
- candidate = extreme tertile vs rest, Δ mean same sign in A1 and A2, same sign in both NATR strata, day-bootstrap CI of the whole-sample Δ excludes 0,
  and the sign survives removing the 3 worst trades of the bucket.
Every cell printed increments the trial counter.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import sys

import numpy as np
import pandas as pd
from scipy import stats

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk864"))
import tk864_btc_eth as T864  # noqa: E402

OUT = os.environ.get("TK866_OUT", "/data/tk866/out")
DAY = 86_400_000
TRIALS = {"cells": 0, "spearman": 0, "extreme_tests": 0, "coin_rows": 0}
T864.B = 2000

FEATS = [  # (key, column, meaning)
    ("F01", "r2_24h", "R² to BTC, 24 h, 1m returns (share of coin moves explained by BTC)"),
    ("F02", "r2_7d", "R² to BTC, 7 d, 1m returns"),
    ("F03", "beta_24h", "beta to BTC, 24 h"),
    ("F04", "beta_7d", "beta to BTC, 7 d"),
    ("F05", "asym_24h", "down-beta minus up-beta, 24 h (high = follows BTC down more than up)"),
    ("F06", "asym_7d", "down-beta minus up-beta, 7 d"),
    ("F07", "res_60", "residual coin − beta·BTC, last 60 closed min (pp) = own part of the 60-min approach"),
    ("F08", "res_240", "residual, last 240 min (pp)"),
    ("F09", "res_1440", "residual, last 1440 min (pp)"),
    ("F10", "dec_rho", "decoupling: ρ(24 h) − ρ(7 d that ended 24 h before)"),
    ("F11", "lead5", "Σ over lags 1..5 min of corr(coin_t, BTC_t−k), 24 h (BTC leads coin)"),
    ("F12", "res_15", "catch-up gap: residual over the last 15 min (pp)"),
    ("F13", "btc_part_60", "BTC-explained part of the 60-min approach (beta·BTC, %)"),
    ("F14", "own_share_60", "own share of the 60-min approach (res / coin move, |coin move| ≥ 0,3 %)"),
    ("F15", "rho5_24h", "ρ to BTC on 5-min returns, 24 h (thin-coin check)"),
]
FLAGS = [("G01", "lagger", "coin lags BTC: peak lag ≥ 1 min and corr(peak) − corr(0) ≥ 0,02 (24 h)"),
         ("G02", "catch_dn", "BTC fell ≥ 0,20 % in 15 min and the coin did not follow (res_15 ≥ +0,20 pp)"),
         ("G03", "catch_up", "BTC rose ≥ 0,20 % in 15 min and the coin did not follow (res_15 ≤ −0,20 pp)"),
         ("G04", "young", "coin has < 8 d of history in the data (new listing; 7 d windows undefined)")]


def gmt4(ms: int) -> str:
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%m-%d %H:%M:%S")


def f2(x, n=2):
    return "" if x is None or (isinstance(x, float) and not np.isfinite(x)) else f"{x:.{n}f}"


def period(ms: int) -> str:
    d = (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).date()
    if d <= dt.date(2026, 6, 30):
        return "A1"
    if d <= dt.date(2026, 11, 24):
        return "A2"
    return "F"


def sboot(df, mask):
    m = np.asarray(mask, bool)
    if m.sum() == 0 or m.sum() == len(df):
        return np.nan, np.nan, 0.0
    try:
        return T864.boot_diff(df, m)
    except Exception:  # noqa: BLE001
        return np.nan, np.nan, 0.0


def cell(df: pd.DataFrame, mask: np.ndarray, with_boot: bool = True) -> dict:
    mask = np.asarray(mask, bool)
    s = T864.sstats(df[mask])
    r = dict(n=s["n"], sum=s["sum"], mean=s["mean"], win=f"{s['win_n']}·{f2(s['win_avg'])}", loss=f"{s['loss_n']}·{f2(s['loss_avg'])}",
             stop=f"{s['stop_n']}·{f2(s['stop_sum'])}", sum_wo_best=s["sum_wo_best"])
    for p in ("A1", "A2", "F"):
        d = df[mask & (df.period == p).to_numpy()]
        r[f"{p}_n"], r[f"{p}_sum"] = len(d), float(d.usd.sum())
    if with_boot and 0 < mask.sum() < len(df):
        lo, hi, _ = sboot(df, mask)
        rest = df[~mask].usd.mean()
        r["d_mean"], r["d_lo"], r["d_hi"] = s["mean"] - rest, lo, hi
    else:
        r["d_mean"] = r["d_lo"] = r["d_hi"] = np.nan
    TRIALS["cells"] += 1
    return r


def md_table(df: pd.DataFrame, cols: list[str], heads: list[str]) -> str:
    out = ["| " + " | ".join(heads) + " |", "|" + "|".join("---" for _ in heads) + "|"]
    for _, r in df.iterrows():
        out.append("| " + " | ".join("" if (isinstance(r[c], float) and not np.isfinite(r[c])) else str(r[c]) for c in cols) + " |")
    return "\n".join(out)


def main():
    os.makedirs(OUT, exist_ok=True)
    d = pd.read_csv(f"{OUT}/trades_link.csv")
    for c in [c for c in d.columns if c.endswith("_x") and c[:-2] + "_y" in d.columns]:
        d[c[:-2]] = d[c]
        d = d.drop(columns=[c, c[:-2] + "_y"])
    d = d.rename(columns={"natr30": "natr_1m_page"})
    nt = pd.read_csv(os.environ.get("TK866_NATR", "/data/tk866/natr30-tk863.csv")).rename(columns={"ent_ms": "entry_ms"})
    d = d.merge(nt[["sym", "entry_ms", "natr30", "natr4h"]], on=["sym", "entry_ms"], how="left")
    assert d.natr30.notna().all() and len(d) == 436, "NATR30 (TK-863 definition: mean true range of the last 14 closed 30m candles / close, %) not matched"
    d["t4"] = [gmt4(int(m)) for m in d.entry_ms]
    d["period"] = [period(int(m)) for m in d.entry_ms]
    d["day"] = (d.entry_ms // DAY).astype(int)
    d["month"] = pd.to_datetime(d.entry_ms, unit="ms", utc=True).dt.strftime("%Y-%m")
    d["natr_hi"] = d.natr30 > 3
    d["young"] = (d.age_d < 8.0).astype(int)
    q1, q2 = np.nanpercentile(d.r2_24h, [100 / 3, 200 / 3])
    d["label"] = np.where(d.r2_24h.isna(), "no 24h history", np.where(d.r2_24h < q1, "own-driven", np.where(d.r2_24h >= q2, "passive", "mixed")))
    meta = dict(r2_24h_q33=q1, r2_24h_q67=q2, n=len(d), n_r2_24h=int(d.r2_24h.notna().sum()), n_r2_7d=int(d.r2_7d.notna().sum()),
                n_res_1440=int(d.res_1440.notna().sum()), n_dec=int(d.dec_rho.notna().sum()), n_lag=int((d.lagger >= 0).sum()),
                natr_hi=int(d.natr_hi.sum()), per={p: int((d.period == p).sum()) for p in ("A1", "A2", "F")},
                bsrc_60=d.bsrc_60.value_counts(dropna=False).to_dict())
    print(json.dumps(meta, ensure_ascii=False))

    # ------------------------------------------------------------ (a) per trade
    d = d.sort_values("entry_ms").reset_index(drop=True)
    d.drop(columns=["day", "natr_hi"]).to_csv(f"{OUT}/trades_table.csv", index=False)
    a = d.copy()
    a["n"] = range(1, len(a) + 1)
    for c, k in (("rho_24h", 2), ("beta_24h", 2), ("r2_24h", 3), ("rho_7d", 2), ("beta_7d", 2), ("r2_7d", 3), ("bup_7d", 2), ("bdn_7d", 2), ("res_60", 2), ("res_240", 2),
                 ("res_1440", 2), ("dec_rho", 2), ("lead5", 2), ("btc_part_60", 2), ("own_share_60", 2), ("natr30", 2), ("age_d", 1), ("usd", 2), ("rho_1m_in", 2), ("rho_5s_in", 2),
                 ("btc_tr", 3), ("coin_tr", 2), ("usd_btc_part", 1), ("usd_own_part", 1), ("res_15", 2), ("btc_15", 2)):
        a[c] = [f2(v, k) for v in a[c]]
    a["lag"] = [("" if not np.isfinite(v) else f"{int(v)}") + ("*" if g == 1 else "") for v, g in zip(d.lag_peak, d.lagger)]
    a["in1m"] = [f"{r}({n})" if r != "" else f"({n})" for r, n in zip(a.rho_1m_in, a.n_ret_1m_in)]
    a["in5s"] = [f"{r}({n})" if r != "" else "" for r, n in zip(a.rho_5s_in, a.n_ret_5s_in)]
    a["upd"] = [f"{u}/{v}" for u, v in zip(a.bup_7d, a.bdn_7d)]
    a["own60"] = a.res_60
    a["ulbl"] = a.label.map({"own-driven": "own", "passive": "pass", "mixed": "mix", "no 24h history": "—"})
    cols = ["n", "sym", "t4", "usd", "kind3", "rho_24h", "beta_24h", "r2_24h", "rho_7d", "beta_7d", "r2_7d", "upd", "res_60", "res_240", "res_1440", "dec_rho", "lag", "lead5",
            "btc_part_60", "own60", "own_share_60", "in1m", "in5s", "btc_tr", "usd_btc_part", "usd_own_part", "natr30", "age_d", "ulbl"]
    heads = ["#", "coin", "entry GMT+4", "$", "kind", "ρ24h", "β24h", "R²24h", "ρ7d", "β7d", "R²7d", "up/dn β 7d", "res60", "res240", "res1440", "Δρ dec", "lag", "lead5",
             "BTC part 60", "own 60", "own sh", "ρ in-trade 1m(n)", "ρ in-trade 5s(n)", "BTC % in trade", "$ BTC part", "$ own part", "NATR30", "age d", "label"]
    legend = (
        "# TK-866 (a) — per trade (436 rows, base «База 2,5 % · плечо 5», lev 5)\n\n"
        "Every pre-entry number uses only 1m bars closed before the entry minute. ρ, β, R²: coin 1m returns vs BTC (24 h = 1440 returns, 7 d = 10 080). up/dn β 7d: slope through the origin on minutes with BTC up / down. "
        "res60 / res240 / res1440: coin log-move − β·BTC move over that many minutes (pp), β from the 7 d (else 24 h) window ending where the residual window starts. "
        "Δρ dec = ρ(24 h) − ρ(7 d that ended 24 h before). lag: BTC-leads-coin lag of the 24 h cross-correlation peak, minutes (* = lagger: lag ≥ 1 and gain ≥ 0,02 over lag 0); lead5 = Σ corr at lags 1–5. "
        "BTC part 60 = β·BTC move, own 60 = res60, own sh = res60 / coin move (|coin move| ≥ 0,3 %), over the last 60 min before the signal. "
        "In-trade (descriptive, uses the future of the entry): ρ on 1m bars when the trade lasts ≥ 9 min, ρ on 5 s bars when ≥ 55 s (n = returns); BTC % in trade (tick price entry → exit); "
        "$ BTC part = −β·BTC·notional, $ own part = −(coin move − β·BTC)·notional (sum ≈ gross P&L; the rest is fees / path). Label = tertile of R²24h (own < "
        f"{q1:.3f} ≤ mixed < {q2:.3f} ≤ pass). Empty = not enough history (coin younger than the window). age d is capped at 8,04 d (length of the history window). kind: win / loss (non-stop) / stop. Full 100+ columns: `trades_table.csv`.\n\n")
    open(f"{OUT}/trades_table.md", "w", encoding="utf-8").write(legend + md_table(a, cols, heads) + "\n")

    # ------------------------------------------------------------ (b) per coin
    rows = []
    medr2 = d.groupby("sym").r2_24h.median()
    for sym, g in d.groupby("sym"):
        m = medr2.get(sym, np.nan)
        lab = "no 24h history" if not np.isfinite(m) else ("own-driven" if m < q1 else ("passive" if m >= q2 else "mixed"))
        cnt = g.label.value_counts()
        rng = lambda c, k=2: ("" if g[c].notna().sum() == 0 else (f"{g[c].min():.{k}f}…{g[c].max():.{k}f}" if g[c].notna().sum() > 1 else f"{g[c].dropna().iloc[0]:.{k}f}"))  # noqa: E731
        rows.append(dict(coin=sym, n=len(g), usd=g.usd.sum(), wins=int((g.kind3 == "win").sum()), losses=int((g.kind3 == "loss").sum()), stops=int((g.kind3 == "stop").sum()),
                         rho24=rng("rho_24h"), beta24=rng("beta_24h"), r224=rng("r2_24h", 3), rho7=rng("rho_7d"), beta7=rng("beta_7d"), r27=rng("r2_7d", 3),
                         med_r2_24h=m, lag=("" if g.lag_peak.notna().sum() == 0 else f"{int(g.lag_peak.median())}"), lead5=g.lead5.median(), age_min=g.age_d.min(),
                         trade_labels=f"{cnt.get('own-driven', 0)}/{cnt.get('mixed', 0)}/{cnt.get('passive', 0)}", label=lab, best=g.usd.max(), worst=g.usd.min(), natr=g.natr30.median()))
        TRIALS["coin_rows"] += 1
    C = pd.DataFrame(rows).sort_values("usd", ascending=False).reset_index(drop=True)
    C.to_csv(f"{OUT}/coins_table.csv", index=False)
    cc = C.copy()
    for c, k in (("usd", 2), ("med_r2_24h", 3), ("lead5", 2), ("age_min", 1), ("best", 1), ("worst", 1), ("natr", 2)):
        cc[c] = [f2(v, k) for v in cc[c]]
    cc["rank"] = range(1, len(cc) + 1)
    legend_b = (
        "# TK-866 (b) — per coin (every coin of the base, sorted by Σ $)\n\n"
        "Σ $ = lev 5. ρ / β / R² columns = min…max over the coin's signals (trades), 24 h and 7 d windows (empty = no signal with a full window). lag = median BTC-leads-coin lag (min) of the 24 h cross-correlation peak. "
        "Label rule: median R²24h of the coin's signals < "
        f"{q1:.3f} (33rd percentile of the trade-level R²24h, 1m returns) → own-driven; ≥ {q2:.3f} (67th) → passive (top third of THIS sample; in absolute terms BTC still explains only ≥ 1,1 % of the coin's 1m variance); else mixed. «own/mix/pass» = how the coin's trades split by the same trade-level rule. "
        "age min = youngest signal's history in days (new listings have short windows).\n\n")
    open(f"{OUT}/coins_table.md", "w", encoding="utf-8").write(legend_b + md_table(
        cc, ["rank", "coin", "n", "usd", "wins", "losses", "stops", "rho24", "beta24", "r224", "rho7", "beta7", "r27", "lag", "med_r2_24h", "trade_labels", "label", "age_min", "natr", "best", "worst"],
        ["#", "coin", "n", "Σ $", "wins", "losses", "stops", "ρ24h", "β24h", "R²24h", "ρ7d", "β7d", "R²7d", "lag min", "med R²24h", "own/mix/pass", "label", "age d", "NATR30 med", "best $", "worst $"]) + "\n")

    # ------------------------------------------------------------ (c) feature buckets
    cell_rows = []
    strata = [("all", np.ones(len(d), bool)), ("natr<=3", ~d.natr_hi.to_numpy()), ("natr>3", d.natr_hi.to_numpy())]
    cand_rows = []
    spear = []
    for key, col, desc in FEATS:
        x = d[col].to_numpy(float)
        ok = np.isfinite(x)
        c1, c2 = np.nanpercentile(x, [100 / 3, 200 / 3])
        b = np.where(~ok, -1, np.where(x <= c1, 0, np.where(x <= c2, 1, 2)))
        bn = {0: "T1 low", 1: "T2 mid", 2: "T3 high", -1: "na"}
        for sn, sm in strata:
            sub = d[sm].reset_index(drop=True)
            bsub = b[sm]
            for bk in (0, 1, 2, -1):
                mk = bsub == bk
                if mk.sum() == 0:
                    continue
                r = cell(sub, mk)
                lo_, hi_ = (np.nanmin(x[sm][mk]), np.nanmax(x[sm][mk])) if bk >= 0 else (np.nan, np.nan)
                cell_rows.append(dict(key=key, feature=col, stratum=sn, bucket=bn[bk], cut1=c1, cut2=c2, lo=lo_, hi=hi_, **r))
        # candidate test: extreme tertile vs rest
        for bk, nm in ((0, "T1 low"), (2, "T3 high")):
            TRIALS["extreme_tests"] += 1
            mk = b == bk
            restm = (b != bk) & ok   # rest among trades with the feature
            sub = d[ok].reset_index(drop=True)
            mk2 = (b[ok] == bk)
            lo, hi, _ = sboot(sub, mk2)
            dm = sub[mk2].usd.mean() - sub[~mk2].usd.mean()
            sg = {}
            for p in ("A1", "A2", "F"):
                sp = sub[sub.period == p]
                m3 = (b[ok][(sub.period == p).to_numpy()] == bk)
                sg[p] = (sp[m3].usd.mean() - sp[~m3].usd.mean()) if m3.sum() and (~m3).sum() else np.nan
            for sn, sm in strata[1:]:
                ss = d[ok & sm].reset_index(drop=True)
                m3 = (b[ok & sm] == bk)
                sg[sn] = (ss[m3].usd.mean() - ss[~m3].usd.mean()) if m3.sum() and (~m3).sum() else np.nan
            worst3 = sub[mk2].nsmallest(3, "usd").index
            m4 = mk2.copy()
            m4[worst3] = False
            dm_wo3 = sub[m4].usd.mean() - sub[~mk2].usd.mean() if m4.sum() else np.nan
            sgn = lambda v: np.sign(v) if np.isfinite(v) else 0  # noqa: E731
            cand = (sgn(sg["A1"]) == sgn(sg["A2"]) != 0) and (sgn(sg["natr<=3"]) == sgn(sg["natr>3"]) == sgn(dm) != 0) and (lo > 0 or hi < 0) and sgn(dm_wo3) == sgn(dm) and sgn(sg["A1"]) == sgn(dm)
            cand_rows.append(dict(key=key, feature=col, bucket=nm, n_bucket=int(mk2.sum()), cut=f"{c1:.4g} / {c2:.4g}", d_mean=dm, d_lo=lo, d_hi=hi, d_A1=sg["A1"], d_A2=sg["A2"], d_F=sg["F"],
                                  d_natr_le3=sg["natr<=3"], d_natr_gt3=sg["natr>3"], d_wo3_worst=dm_wo3, sum_bucket=sub[mk2].usd.sum(), candidate=bool(cand)))
        # Spearman feature vs $ by half
        for p in ("A1", "A2"):
            sp = d[(d.period == p) & ok]
            rr, pp = stats.spearmanr(sp[col], sp.usd)
            spear.append(dict(key=key, feature=col, period=p, n=len(sp), spearman=rr, p=pp))
            TRIALS["spearman"] += 1
    for key, col, desc in FLAGS:
        x = d[col].to_numpy()
        for sn, sm in strata:
            sub = d[sm].reset_index(drop=True)
            for v, nm in ((1, "flag=1"), (0, "flag=0")):
                mk = (x[sm] == v)
                if mk.sum() == 0:
                    continue
                cell_rows.append(dict(key=key, feature=col, stratum=sn, bucket=nm, cut1=np.nan, cut2=np.nan, lo=np.nan, hi=np.nan, **cell(sub, mk)))
        mk2 = (x == 1)
        if mk2.sum() >= 1:
            sub = d[x >= 0].reset_index(drop=True)
            m = (x[x >= 0] == 1)
            lo, hi, _ = sboot(sub, m)
            TRIALS["extreme_tests"] += 1
            sg = {}
            for p in ("A1", "A2", "F"):
                sp = sub[sub.period == p]
                m3 = (sp[col] == 1)
                sg[p] = (sp[m3].usd.mean() - sp[~m3].usd.mean()) if m3.sum() and (~m3).sum() else np.nan
            for sn, sm in strata[1:]:
                ss = d[(x >= 0) & sm].reset_index(drop=True)
                m3 = (ss[col] == 1)
                sg[sn] = (ss[m3].usd.mean() - ss[~m3].usd.mean()) if m3.sum() and (~m3).sum() else np.nan
            dm = sub[m].usd.mean() - sub[~m].usd.mean()
            cand_rows.append(dict(key=key, feature=col, bucket="flag=1", n_bucket=int(m.sum()), cut="flag", d_mean=dm, d_lo=lo, d_hi=hi, d_A1=sg["A1"], d_A2=sg["A2"], d_F=sg["F"],
                                  d_natr_le3=sg["natr<=3"], d_natr_gt3=sg["natr>3"], d_wo3_worst=np.nan, sum_bucket=sub[m].usd.sum(), candidate=False))
    # label buckets (R² tertile label) = F01 already; named label table by NATR
    for sn, sm in strata:
        sub = d[sm].reset_index(drop=True)
        for lb in ("own-driven", "mixed", "passive", "no 24h history"):
            mk = (sub.label == lb).to_numpy()
            if mk.sum():
                cell_rows.append(dict(key="LBL", feature="label(R2_24h tertile)", stratum=sn, bucket=lb, cut1=q1, cut2=q2, lo=np.nan, hi=np.nan, **cell(sub, mk)))
    CELL = pd.DataFrame(cell_rows)
    CAND = pd.DataFrame(cand_rows)
    SP = pd.DataFrame(spear)
    CELL.to_csv(f"{OUT}/feature_cells.csv", index=False)
    CAND.to_csv(f"{OUT}/feature_candidates.csv", index=False)
    SP.to_csv(f"{OUT}/feature_spearman.csv", index=False)
    d.drop(columns=["natr_hi", "day"]).to_csv(f"{OUT}/trades_table.csv", index=False)
    json.dump(dict(meta, trials=TRIALS), open(f"{OUT}/meta.json", "w"), indent=1, default=str)
    print("trials", TRIALS)
    print("candidates:", CAND[CAND.candidate][["key", "feature", "bucket", "n_bucket", "d_mean", "d_A1", "d_A2"]].to_string())


if __name__ == "__main__":
    main()
