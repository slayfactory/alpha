#!/usr/bin/env python3
"""TK-879 step 1 (static, post-hoc): the owner's yardstick for skip filters on the 436 base rows + exact lot-2 share (w2) risk table.

  python3 static1.py <features.csv of TK-874> <out dir>        (srv venv python: numpy, pandas, scipy)

Base: В-254 + s = 2.5 (В-255), lev 5, p = 3, 436 trades, +763,1 $, 35 stops (`kb/task/TK-874/data/features.csv`, engine rows of `/data/tk861/b25` + forward).
Yardstick per skip filter (owner 05.12): trades cut n / %, stops cut n / % of all 35 + hypergeometric P, $ per removed non-stop trade vs the base non-stop mean,
excess over random removal (delta + n x mean), day-block CI of delta per half, and the cell numbers n, sum, Sharpe, dd, wins, losses, stops, A1 / A2 / F.
Halves: A1 = 01.01-30.06, A2 = 01.07-24.11, F = 25.11+ (column `period`). Session = signal hour GMT+4. Everything is found on these data (post-hoc).
"""
import json
import math
import os
import sys

import numpy as np
import pandas as pd
from scipy.stats import hypergeom

GMT4, HOUR, DAY = 4 * 3_600_000, 3_600_000, 86_400_000
NBOOT, NPERM = 2000, 5000
rng = np.random.default_rng(879)
MARGIN = 500.0
TRIALS = {"session": 0, "ra": 0, "r05": 0, "w2": 0}


def day_idx(ms):
    return (np.asarray(ms) + GMT4) // DAY


def block_ci(dv, nb=NBOOT):
    n = len(dv)
    if n < 3:
        return float("nan"), float("nan")
    b = max(1, math.ceil(n ** (1 / 3)))
    nblk = math.ceil(n / b)
    cs = np.concatenate([[0.0], np.cumsum(dv)])
    starts = rng.integers(0, n - b + 1, size=(nb, nblk))
    sums = (cs[starts + b] - cs[starts]).sum(axis=1)
    return float(np.percentile(sums, 2.5)), float(np.percentile(sums, 97.5))


def metrics(x):
    """Sharpe (daily, sqrt 365), max drawdown $, longest days between new highs (TK-874 / TK-663 method)."""
    x = np.asarray(x, float)
    sd = x.std(ddof=1) if len(x) > 1 else 0.0
    sh = float(x.mean() / sd * math.sqrt(365)) if sd > 0 else 0.0
    cum = np.cumsum(x)
    eq = np.concatenate([[0.0], cum])
    dd = float(np.max(np.maximum.accumulate(eq) - eq))
    peak, since, longest = -1e18, 0, 0
    for v in cum:
        if v > peak:
            peak, since = v, 0
        else:
            since += 1
        longest = max(longest, since)
    return sh, dd, longest


def daily(m, col="usd"):
    d = m.groupby("xday")[col].sum()
    return d.reindex(range(int(m.xday.min()), int(m.xday.max()) + 1), fill_value=0.0).to_numpy()


def load(path):
    m = pd.read_csv(path)
    m["cls"] = np.where(m["kind3"] == "stop", "stop", np.where(m["usd"] > 0, "win", "loss"))
    m["day"] = day_idx(m["entry_ms"])
    m["xday"] = day_idx(m["exit_ms"])
    m["hr4"] = ((m["sig"] + GMT4) // HOUR) % 24
    assert len(m) == 436 and abs(m.usd.sum() - 763.1) < 0.2, (len(m), m.usd.sum())
    return m


def round_rho(px_e8, natr_e8):
    """TK-666 `round_feat` (tools/p42/archive/tk666_feat.py): distance of the level price to the nearest 2-significant-digit round number, in engine-NATR units (natr_e8 of the candidate)."""
    p = abs(int(px_e8))
    n = int(natr_e8)
    digits = len(str(p))
    if p <= 0 or digits < 2 or n <= 0:
        return float("nan")
    step = 10 ** (digits - 2)
    k = (p + step // 2) // step
    return abs(p - k * step) * 1e8 / (n * p)


T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}


def load_sigsx(m, root="/data/tk867/cells/dump"):
    """level price and engine NATR of every traded candidate from the signals-only dumps (same 1 334 candidates as the ftab)."""
    rows = []
    for w, d0 in T0.items():
        p = f"{root}/{w}/c0/short-sigsx.csv"
        if not os.path.exists(p):
            continue
        t0 = int(pd.Timestamp(d0, tz="UTC").timestamp() * 1000)
        x = pd.read_csv(p, usecols=["sym", "level", "sig_ms", "level_px_e8", "natr_e8"])
        x["sig"] = x["sig_ms"] + t0
        rows.append(x[["sym", "sig", "level_px_e8", "natr_e8"]])
    x = pd.concat(rows, ignore_index=True).drop_duplicates(["sym", "sig"], keep="first")
    j = m.merge(x, on=["sym", "sig"], how="left")
    assert len(j) == len(m) and j.level_px_e8.notna().all(), int(j.level_px_e8.isna().sum())
    return j


class Base:
    def __init__(self, m):
        self.m = m
        self.N = len(m)
        self.K = int((m.cls == "stop").sum())
        self.mean_all = float(m.usd.mean())
        ns = m[m.cls != "stop"]
        self.mean_ns = float(ns.usd.mean())
        self.half = {p: m[m.period == p] for p in ("A1", "A2", "F")}
        self.sh, self.dd, self.hi = metrics(daily(m))

    def yard(self, name, mask, ci=True, perm=True):
        m = self.m
        s = m[mask]
        k = int((s.cls == "stop").sum())
        n = len(s)
        r = {"name": name, "n": n, "pct": 100.0 * n / self.N, "stops": k, "stops_pct": 100.0 * k / self.K}
        r["P"] = float(hypergeom.sf(k - 1, self.N, self.K, n)) if n else float("nan")
        r["enrich"] = (k / n) / (self.K / self.N) if n else float("nan")
        sn = s[s.cls != "stop"]
        r["ns_n"] = len(sn)
        r["ns_mean"] = float(sn.usd.mean()) if len(sn) else float("nan")
        if len(sn) > 1:
            pool = m[m.cls != "stop"].usd.to_numpy()
            null = np.array([rng.choice(pool, len(sn), replace=False).mean() for _ in range(NPERM)])
            r["ns_p"] = float((null <= r["ns_mean"]).mean())
        else:
            r["ns_p"] = float("nan")
        r["delta"] = float(-s.usd.sum())
        r["excess"] = r["delta"] + n * self.mean_all
        for p, h in self.half.items():
            hs = s[s.period == p]
            kh = int((hs.cls == "stop").sum())
            nh = len(hs)
            Kh, Nh = int((h.cls == "stop").sum()), len(h)
            r[f"n_{p}"], r[f"stops_{p}"] = nh, kh
            r[f"d_{p}"] = float(-hs.usd.sum())
            r[f"P_{p}"] = float(hypergeom.sf(kh - 1, Nh, Kh, nh)) if nh and Kh else float("nan")
            r[f"enrich_{p}"] = (kh / nh) / (Kh / Nh) if nh and Kh else float("nan")
            r[f"exc_{p}"] = r[f"d_{p}"] + nh * float(h.usd.mean())
            if p != "F" and nh and ci:
                dd0 = int(h.day.min())
                dv = np.zeros(int(h.day.max() - h.day.min() + 1))
                np.add.at(dv, (hs.day - dd0).astype(int).to_numpy(), -hs.usd.to_numpy())
                r[f"ci_{p}"] = block_ci(dv)
            else:
                r[f"ci_{p}"] = (float("nan"), float("nan"))
        keep = m[~mask]
        r["sum"] = float(keep.usd.sum())
        r["sh"], r["dd"], r["hi"] = metrics(daily(keep))
        for c in ("win", "loss", "stop"):
            x = keep[keep.cls == c]
            r[f"{c}_n"], r[f"{c}_avg"], r[f"{c}_sum"] = len(x), (float(x.usd.mean()) if len(x) else float("nan")), float(x.usd.sum())
        for p in ("A1", "A2", "F"):
            r[f"sum_{p}"] = float(keep[keep.period == p].usd.sum())
        r["both"] = bool(r["d_A1"] > 0 and r["d_A2"] > 0)
        r["enrich_both"] = bool(r["enrich_A1"] >= 1.5 and r["enrich_A2"] >= 1.5)
        return r


def fmt_yard(rows, base):
    out = []
    out.append("| filter | cut n (%%) | stops cut n (%% of %d) · P · enrich | non-stop $/trade (base %+.2f) · perm p | excess vs random $ | Δ A1 [CI] | Δ A2 [CI] | Δ F | stops A1 / A2 cut · enrich A1 / A2 |" % (base.K, base.mean_ns))
    out.append("|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        out.append("| %s | %d (%.1f %%) | %d (%.0f %%) · %.3f · %.2f× | %+.2f (n %d) · %.3f | %+.0f (A1 %+.0f / A2 %+.0f) | %+.1f [%+.0f; %+.0f] | %+.1f [%+.0f; %+.0f] | %+.1f | %d / %d · %.2f× / %.2f× |" % (
            r["name"], r["n"], r["pct"], r["stops"], r["stops_pct"], r["P"], r["enrich"], r["ns_mean"], r["ns_n"], r["ns_p"], r["excess"], r["exc_A1"], r["exc_A2"],
            r["d_A1"], *r["ci_A1"], r["d_A2"], *r["ci_A2"], r["d_F"], r["stops_A1"], r["stops_A2"], r["enrich_A1"], r["enrich_A2"]))
    out.append("")
    out.append("| filter | cell n | Σ $ | Sharpe | dd $ (base %.1f) | re-high d (base %d) | wins n·avg | losses n·avg | stops n·Σ | A1 / A2 / F Σ $ |" % (base.dd, base.hi))
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        out.append("| %s | %d | %+.1f | %.2f | %.1f | %d | %d · %+.2f | %d · %+.2f | %d · %+.1f | %+.1f / %+.1f / %+.1f |" % (
            r["name"], base.N - r["n"], r["sum"], r["sh"], r["dd"], r["hi"], r["win_n"], r["win_avg"], r["loss_n"], r["loss_avg"], r["stop_n"], r["stop_sum"], r["sum_A1"], r["sum_A2"], r["sum_F"]))
    return "\n".join(out)


# ---------------------------------------------------------------- w2 (exact by linearity: lot nets scale with the lot's share) ----------------------------------------------------------------
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25", "fwd": "2026-11-05"}


def load_lots(m, root):
    rows = []
    for w, d0 in T0.items():
        base = f"{root}/fwd/c0" if w == "fwd" else f"{root}/hist/{w}/c0"
        lp, tp = f"{base}/short-lots.csv", f"{base}/short-trades.csv"
        if not (os.path.exists(lp) and os.path.exists(tp)):
            continue
        t0 = int(pd.Timestamp(d0, tz="UTC").timestamp() * 1000)
        lots = pd.read_csv(lp)
        tr = pd.read_csv(tp)
        lots["sig"] = lots["sig_ms"] + t0
        tr["sig"] = tr["sig_ms"] + t0
        a = tr[["sym", "level", "sig", "net", "kind", "entry_ms", "exit_ms"]].merge(lots[["sym", "level", "sig", "lot2", "kind1", "kind2", "net1", "net2"]], on=["sym", "level", "sig"], how="left")
        a["w"] = w
        rows.append(a)
    a = pd.concat(rows, ignore_index=True)
    a["has_lots"] = a["net1"].notna()
    # trades without a lots row are single-lot trades (lot 2 never filled): net1 = net, net2 = 0
    a["lot2"] = a["lot2"].fillna(0)
    a["net1"] = np.where(a["has_lots"], a["net1"], a["net"])
    a["net2"] = np.where(a["has_lots"], a["net2"], 0.0)
    return a


def w2_table(m, lots):
    j = m.merge(lots[["sym", "sig", "net", "lot2", "net1", "net2", "kind1", "kind2", "w"]], on=["sym", "sig"], how="left")
    j["gap"] = (j["usd"] - 5.0 * j["net"]).abs()
    ndup = int(j.duplicated(["i"], keep=False).sum())
    j = j.sort_values(["i", "gap"]).drop_duplicates("i", keep="first").sort_values("i").reset_index(drop=True)
    miss = int(j["net"].isna().sum())
    ok = j[j["net"].notna()].copy()
    gate = float((ok["usd"] - 5.0 * (ok["net1"] + ok["net2"])).abs().max())
    res = {"matched": len(ok), "missing": miss, "dup_rows_resolved": ndup, "gate_max_abs_diff_usd": gate, "missing_rows": j[j["net"].isna()][["sym", "period", "usd"]].to_dict("records")}
    rows = []
    for w2 in (50, 40, 30):
        w = w2 / 100.0
        usd = 5.0 * (ok["net1"] * (1 - w) / 0.5 + ok["net2"] * w / 0.5)
        o = ok.assign(u=usd)
        r = {"w2": w2, "n": len(o), "sum": float(o.u.sum())}
        for p in ("A1", "A2", "F"):
            r[f"sum_{p}"] = float(o[o.period == p].u.sum())
        mm = o.assign(usd=o.u)
        r["sh"], r["dd"], r["hi"] = metrics(daily(mm))
        st = o[o.cls == "stop"]
        two = st[st.lot2 == 1]
        one = st[st.lot2 == 0]
        r["stops"] = len(st)
        r["stop_sum"] = float(st.u.sum())
        r["stop_mean"] = float(st.u.mean())
        r["stop_mean_pct"] = 100 * r["stop_mean"] / MARGIN
        r["stop_worst"] = float(st.u.min())
        r["stop_worst_pct"] = 100 * r["stop_worst"] / MARGIN
        r["stop2_n"], r["stop2_mean"], r["stop2_worst"] = len(two), float(two.u.mean()) if len(two) else float("nan"), float(two.u.min()) if len(two) else float("nan")
        r["stop1_n"], r["stop1_mean"], r["stop1_worst"] = len(one), float(one.u.mean()) if len(one) else float("nan"), float(one.u.min()) if len(one) else float("nan")
        r["worst_trade"] = float(o.u.min())
        r["worst_trade_pct"] = 100 * r["worst_trade"] / MARGIN
        r["dd_pct"] = 100 * r["dd"] / MARGIN
        win = o[(o.cls == "win")]
        loss = o[(o.cls == "loss")]
        r["win_n"], r["win_avg"] = len(win), float(win.u.mean())
        r["loss_n"], r["loss_avg"] = len(loss), float(loss.u.mean())
        r["rr_stop"] = r["win_avg"] / abs(r["stop_mean"])
        r["rr_loss"] = r["win_avg"] / abs(float(o[o.u < 0].u.mean()))
        r["lot1_share_pct"] = 100 - w2
        r["exposure_lev_lot1_only"] = 5.0 * (1 - w)
        r["exposure_lev_full"] = 5.0
        r["liq_dist_lot1_only_pct"] = 100.0 / r["exposure_lev_lot1_only"]
        r["liq_dist_full_pct"] = 100.0 / r["exposure_lev_full"]
        rows.append(r)
    res["rows"] = rows
    res["lot1only_n"] = int((ok.lot2 == 0).sum())
    res["lot1_stop_share"] = float(((ok.cls == "stop") & (ok.lot2 == 0)).sum())
    return res, ok


def main():
    feat, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    m = load(feat)
    B = Base(m)
    md = []
    md.append(f"# TK-879 step 1 — static yardstick (post-hoc, found on these data)\n\nBase: {B.N} trades, Σ {m.usd.sum():+.1f} $, stops {B.K} · {m[m.cls == 'stop'].usd.sum():+.1f} $, mean {B.mean_all:+.2f} $/trade, non-stop mean {B.mean_ns:+.2f}; Sharpe {B.sh:.2f}, dd {B.dd:.1f} $, re-high {B.hi} d. Halves: " + ", ".join(f"{p} n {len(h)} Σ {h.usd.sum():+.1f} stops {int((h.cls == 'stop').sum())}" for p, h in B.half.items()) + "\n")
    rows = {}
    # (a) session
    ses = [("S1 sig 00–04 GMT+4", m.hr4.between(0, 3)), ("S2 sig 23–03", m.hr4.isin([23, 0, 1, 2])), ("S3 sig 01–05", m.hr4.isin([1, 2, 3, 4]))]
    rows["session"] = [B.yard(n, k) for n, k in ses]
    TRIALS["session"] += len(ses)
    # hour profile (descriptive, 6 buckets)
    prof = []
    for h0 in range(0, 24, 4):
        k = m.hr4.between(h0, h0 + 3)
        s = m[k]
        prof.append("| %02d–%02d | %d (%.0f %%) | %d (%.0f %%) | %+.2f | %+.1f |" % (h0, h0 + 4, len(s), 100 * len(s) / B.N, (s.cls == "stop").sum(), 100 * (s.cls == "stop").sum() / B.K, s[s.cls != "stop"].usd.mean(), s.usd.sum()))
    # (b) ra
    rows["ra"] = [B.yard(f"ra={a} (ret15 ≤ −{a} %)", m.ret15 <= -a) for a in (4, 3, 5)]
    TRIALS["ra"] += 3
    # (c) round number
    m = load_sigsx(m)
    B = Base(m)
    m["rho"] = [round_rho(px, n) for px, n in zip(m.level_px_e8, m.natr_e8)]
    mant_px = m.level_px_e8 / 1e8
    rows["r05"] = [B.yard(f"R{str(d).replace('.', '')} (ρ ≤ {d} NATR)", m.rho <= d) for d in (0.5, 0.25, 1.0)]
    TRIALS["r05"] += 3
    mant = []
    mt = mant_px / 10 ** np.floor(np.log10(mant_px))
    for lo, hi in ((1, 2), (2, 4), (4, 7), (7, 10)):
        k = (mt >= lo) & (mt < hi)
        s = m[k]
        mant.append("| %g–%g | %d | %d | %.0f %% (ρ≤0.5 share) |" % (lo, hi, len(s), (s.cls == "stop").sum(), 100 * (s.rho <= 0.5).mean()))
    for key, title in (("session", "(a) session skip (entry window by signal hour, GMT+4)"), ("ra", "(b) approach filter ra (price return over 15 min before the signal ≤ −X %)"), ("r05", "(c) round-number level (TK-666 R05: skip level within ρ NATR of a 2-digit round number)")):
        md.append(f"## {title}\n\n" + fmt_yard(rows[key], B) + "\n")
    md.append("Hour profile (signal hour GMT+4): | bucket | trades | stops (% of 35) | non-stop $/trade | Σ $ |\n|---|---|---|---|---|\n" + "\n".join(prof) + "\n")
    md.append("Mantissa of the level price (the TK-666 «price scale» confound): | mantissa | trades | stops | share with ρ ≤ 0.5 |\n|---|---|---|---|\n" + "\n".join(mant) + "\n")
    # (d) w2
    lots = load_lots(m, "/data/tk874/batch")
    res, ok = w2_table(m, lots)
    TRIALS["w2"] += 2
    md.append(f"## (d) lot-2 share w2 (exact: lot nets scale with the lot's share; gate max |Δ$| vs engine rows {res['gate_max_abs_diff_usd']:.4f}; matched {res['matched']} of {B.N}, missing {res['missing']})\n")
    md.append("| w2 % | Σ $ | A1 / A2 / F Σ $ | Δ vs 50 A1 / A2 / F | Sharpe | dd $ (% margin) | re-high d | stops n · Σ | loss per stop mean $ (% margin) | worst stop $ (% margin) | stops 2 lots n · mean / worst | stops lot 1 only n · mean / worst | worst trade % margin | wins n·avg | losses n·avg | R:R win/stop · win/loss | lot-1-only exposure lev · liq. dist. % | full exposure lev · liq. dist. % |")
    md.append("|" + "---|" * 18)
    b50 = res["rows"][0]
    for r in res["rows"]:
        md.append("| %d | %+.1f | %+.1f / %+.1f / %+.1f | %+.1f / %+.1f / %+.1f | %.2f | %.1f (%.1f) | %d | %d · %+.1f | %+.2f (%.1f) | %+.1f (%.1f) | %d · %+.1f / %+.1f | %d · %+.1f / %+.1f | %.1f | %d · %+.2f | %d · %+.2f | %.2f · %.2f | %.1f · %.1f | %.1f · %.1f |" % (
            r["w2"], r["sum"], r["sum_A1"], r["sum_A2"], r["sum_F"], r["sum_A1"] - b50["sum_A1"], r["sum_A2"] - b50["sum_A2"], r["sum_F"] - b50["sum_F"], r["sh"], r["dd"], r["dd_pct"], r["hi"], r["stops"], r["stop_sum"],
            r["stop_mean"], r["stop_mean_pct"], r["stop_worst"], r["stop_worst_pct"], r["stop2_n"], r["stop2_mean"], r["stop2_worst"], r["stop1_n"], r["stop1_mean"], r["stop1_worst"], r["worst_trade_pct"], r["win_n"], r["win_avg"],
            r["loss_n"], r["loss_avg"], r["rr_stop"], r["rr_loss"], r["exposure_lev_lot1_only"], r["liq_dist_lot1_only_pct"], r["exposure_lev_full"], r["liq_dist_full_pct"]))
    md.append(f"\nSingle-lot trades (lot 2 never filled): {res['lot1only_n']} of {res['matched']}; missing rows (live, not in the engine batch): {res['missing_rows']}.\n")
    md.append("Trial counter (this step, post-hoc): " + ", ".join(f"{k} {v}" for k, v in TRIALS.items()) + f" = {sum(TRIALS.values())}.\n")
    open(f"{out}/static1.md", "w", encoding="utf-8").write("\n".join(md))
    json.dump({"rows": rows, "w2": res, "base": {"N": B.N, "K": B.K, "mean_all": B.mean_all, "mean_ns": B.mean_ns, "sh": B.sh, "dd": B.dd, "hi": B.hi}}, open(f"{out}/static1.json", "w"), indent=1, default=str)
    m[["i", "sym", "sig", "hr4", "ret15", "rho", "usd", "cls", "period"]].to_csv(f"{out}/static1_flags.csv", index=False)
    print("\n".join(md))


if __name__ == "__main__":
    main()
