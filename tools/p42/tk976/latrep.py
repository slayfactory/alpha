#!/usr/bin/env python3
"""TK-976 development report: stop level × fill latency for the receiver held across the stamp (PRED |rate| ≥ 50 bps), entries −10 s / −2 s,
time exit 60 s; trigger-time distribution; the fine price path in the first second. Payment only if the stop triggers after T.

  python3 latrep.py <table.npz> <pred.npz> <lat_dir> <out.md>
"""
import datetime as dt
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stamp as S  # noqa: E402
import report as RP  # noqa: E402

FEES = {"vip3": 7.0, "vip0": 10.0, "vip3_refund": 6.3}     # taker in + taker out; headline Bybit VIP 3 (owner 10.12)
LATN = ["0 ms", "50 ms", "250 ms", "worst ≤ 250 ms"]


def main(tp, predp, ld, outp):
    syms, s, t, r, k, iv, _ = S.load_table(tp)
    pred = np.nan_to_num(np.load(predp)["pred"])
    R, O, X, F, E = [], [], [], [], []
    for f in sorted(glob.glob(f"{ld}/*.npz")):
        z = np.load(f)
        ok = z["ok"]
        R.append(z["row"][ok]); O.append(z["out"][ok]); X.append(z["xt"][ok]); F.append(z["fine"][ok]); E.append(z["ep"][ok])
    row = np.concatenate(R); out = np.concatenate(O).astype(float); xt = np.concatenate(X); fine = np.concatenate(F); ep = np.concatenate(E).astype(float)
    v = pred[row] / 1e4
    d = np.where(v < 0, 1, -1)
    day = (t[row] // S.D).astype(int)
    mon = np.array([RP.ym(x) for x in day])
    coin = syms[s[row]]
    d0, d1 = S.aday(S.TICK0), S.aday(S.TICK1)
    months_all = sorted({RP.ym(x) for x in range(d0, d1 + 1)})
    rng = np.random.default_rng(976)
    L = ["Development rows (after the first read; stop level and latency NOT preregistered except stop 100 / latency 0). Receiver by PRED (A2), "
         "time exit taker at T + 60 s. Fee headline = Bybit VIP 3 taker 3,5 + 3,5 (owner 10.12); side rows Binance VIP 0 5 + 5, VIP 3 − 10 % refund 3,15 + 3,15. «stops» = stop exits (any sign), «small» = other losers.\n",
         "| bucket | entry | stop | latency | fee | n | WR | mean net | day-CI | months + | month mean / sd % | max days to high | worst | max L row | stops n · $ | stop exits < 0 n · $ | small n · $ | Σ $ (1 500 $) | p=1 Σ $ |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for bn, lo, hi in [("50-100", 50, 100), ("100-200", 100, 200), ("ge200", 200, 1e9), ("ge100", 100, 1e9), ("ge50", 50, 1e9)]:
        sel = (np.abs(v) >= lo) & (np.abs(v) < hi)
        for ei, en in enumerate(["-10s", "-2s"]):
            for sj, sv in enumerate(S.LAT_STOPS):
                for li, ln in enumerate(LATN):
                    for fn, fee in FEES.items():
                        if fn != "vip3" and not (sv == 100 and li in (0, 2)):
                            continue
                        mv = out[:, ei, sj, li]
                        q = np.nonzero(sel & ~np.isnan(mv))[0]
                        q = q[np.lexsort((coin[q], t[row][q]))]
                        trig = xt[q, ei, sj]
                        stopped = trig > -10**9
                        held = ~stopped | (trig >= 0)
                        pay = -d[q] * r[row][q] / 1e4 * np.where(k[row][q] > 0, k[row][q] / np.where(ep[q, ei] > 0, ep[q, ei], 1), 1) * held
                        net = pay + mv[q] - fee
                        tr = {"day": day[q], "mon": mon[q], "T": t[row][q], "coin": coin[q], "net": net, "kind": np.where(stopped, 2, 0), "sig": v[q]}
                        m = RP.metrics(tr, d0, d1, months_all, rng, True)
                        if m["n"] == 0:
                            continue
                        usd = net * 1500 / 1e4
                        neg_stop = stopped & (net < 0)
                        L.append(f"| {bn} | {en} | {sv:.0f} | {ln} | {fn} | {m['n']} | {m['wr'] * 100:.0f} % | {m['mean_bps']:+.1f} | [{m['ci_lo']:+.1f}; {m['ci_hi']:+.1f}] | "
                                 f"{m['months_pos']} / {m['months']} | {m['month_mean_pct']:+.2f} / {m['month_sd_pct']:.2f} | {m['max_days_new_high']} | {m['worst_bps']:+.0f} | "
                                 f"{m['max_losses_row']} | {m['stops_n']} · {m['stops_usd']:+.0f} | {neg_stop.sum()} · {usd[neg_stop].sum():+.0f} | {m['small_n']} · {m['small_usd']:+.0f} | "
                                 f"{m['sum_usd']:+.0f} | {m['p1_sum_usd']:+.0f} |")
    # trigger timing and fine path
    L.append("\n### Stop-100 trigger time after T (ms) and the receiver price path in the first second (vs entry, bps), entry −2 s\n")
    L.append("| bucket | n | triggered | before T | p10 | p50 | p90 | +100 ms | +250 ms | +500 ms | +1 s |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for bn, lo, hi in [("50-100", 50, 100), ("100-200", 100, 200), ("ge200", 200, 1e9)]:
        sel = (np.abs(v) >= lo) & (np.abs(v) < hi)
        tr_ = xt[sel, 1, 1]
        trg = tr_[tr_ > -10**9]
        aft = trg[trg >= 0]
        fq = fine[sel, 1]
        L.append(f"| {bn} | {sel.sum()} | {len(trg)} | {(trg < 0).sum()} | {np.percentile(aft, 10):.0f} | {np.percentile(aft, 50):.0f} | {np.percentile(aft, 90):.0f} | "
                 + " | ".join(f"{np.nanmean(fq[:, j]):+.1f}" for j in range(4)) + " |")
    # months of the main development row
    for bn, lo, hi in [("ge100", 100, 1e9)]:
        sel = (np.abs(v) >= lo) & (np.abs(v) < hi)
        for li in (0, 2):
            mv = out[:, 1, 1, li]
            q = np.nonzero(sel & ~np.isnan(mv))[0]
            trig = xt[q, 1, 1]
            held = (trig == -10**9) | (trig >= 0)
            pay = -d[q] * r[row][q] / 1e4 * np.where(k[row][q] > 0, k[row][q] / np.where(ep[q, 1] > 0, ep[q, 1], 1), 1) * held
            net = pay + mv[q] - 7
            L.append(f"\nMonths {bn} −2 s stop 100 {LATN[li]} Bybit VIP 3 (n · Σ % notional · WR): " + " · ".join(
                f"{mo[2:]} {(mon[q] == mo).sum()} {net[mon[q] == mo].sum() / 100:+.2f} {np.mean(net[mon[q] == mo] > 0) * 100 if (mon[q] == mo).any() else 0:.0f} %" for mo in months_all))
            # coins / stamps a month
            L.append(f"Stamps a month {bn}: {len(q) / len(months_all):.0f}; distinct coins a month: {np.mean([len(set(coin[q][mon[q] == mo])) for mo in months_all]):.0f}")
    open(outp, "w").write("\n".join(L) + "\n")
    print("ok", len(L))


if __name__ == "__main__":
    main(*sys.argv[1:5])
