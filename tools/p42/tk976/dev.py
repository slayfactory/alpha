#!/usr/bin/env python3
"""TK-976 development splits (after the prereg read; descriptive, every split listed): main cells × interval / liquidity / sign /
persistence / half-year / bucket, and the payer-side path after the stamp (no fill model: last-print path, gross and − 10 bps).

  python3 dev.py <table.npz> <events_dir> <out.md>
"""
import datetime as dt
import glob
import json
import sys
import os

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stamp as S  # noqa: E402

POS = 1500.0
FT, FM = 3.5, 1.4          # Bybit VIP 3 (headline, owner 10.12)
CELLS = [("-60s", 0, "X16", 0), ("-2s", 2, "X16", 0), ("-60s", 0, "S60", 5), ("-2s", 2, "M60", 3)]


def ym(day):
    d = dt.date(1970, 1, 1) + dt.timedelta(days=int(day))
    return f"{d.year}-{d.month:02d}"


def main(tp, evd, outp):
    syms, s, t, r, k, iv, liq = S.load_table(tp)
    pr = S.prev_rate(s, r)
    # persistence: consecutive prior stamps of the coin with |r| ≥ 50 bps
    run = np.zeros(len(r), int)
    for i in range(1, len(r)):
        run[i] = run[i - 1] + 1 if (s[i] == s[i - 1] and abs(r[i - 1]) >= 50e4) else 0
    R, MV, KD, EP, LG, XT = [], [], [], [], [], []
    for f in sorted(glob.glob(f"{evd}/*.npz")):
        z = np.load(f)
        ok = z["ok"]
        R.append(z["row"][ok]); MV.append(z["mv"][ok]); KD.append(z["kind"][ok]); EP.append(z["ep"][ok]); LG.append(z["leg"][ok]); XT.append(z["xt"][ok])
    row = np.concatenate(R); mv = np.concatenate(MV).astype(float); kd = np.concatenate(KD); ep = np.concatenate(EP).astype(float)
    lg = np.concatenate(LG); xt = np.concatenate(XT)
    v = pr[row] / 1e4
    sel0 = np.abs(v) >= 50
    d = np.where(v < 0, 1, -1)
    si = np.where(d == 1, 0, 1)
    day = (t[row] // S.D).astype(int)
    mon = np.array([ym(x) for x in day])
    coin = syms[s[row]]
    liquid = np.array([liq.get(str(c), {}).get(prev_m(m), 0) >= 20e6 for c, m in zip(coin, mon)])
    splits = {
        "interval": np.array([f"{int(x)}h" for x in iv[row]]),
        "liquid": np.where(liquid, "liquid ≥ 20 M$/day", "not liquid"),
        "sign": np.where(v < 0, "rate < 0 (long receives)", "rate > 0 (short receives)"),
        "persistence": np.array(["1st extreme" if x == 0 else ("2–5" if x <= 5 else "6+") for x in run[row]]),
        "half": np.where(mon < "2026-06", "12.2025–05.2026", "06–12.2026"),
        "bucket": np.array(["50-100" if abs(x) < 100 else ("100-200" if abs(x) < 200 else "ge200") for x in v]),
    }
    L = ["PREV |prev| ≥ 50 bps, Bybit VIP 3 (taker 3,5 / maker 1,4). Per split value: n · mean net bps · WR · Σ $ (1 500 $) · pay · move. "
         "Descriptive (found on these data), " + str(len(splits)) + " splits × " + str(len(CELLS)) + " cells."]
    for en, ei, xn, xi in CELLS:
        m = mv[np.arange(len(row)), 0, si, ei, xi]
        kind = kd[np.arange(len(row)), 0, si, ei, xi]
        held = xt[np.arange(len(row)), 0, si, ei, xi] > 0
        pe = ep[np.arange(len(row)), 0, si, ei]
        mk = k[row].astype(float)
        pay = -d * r[row] / 1e4 * np.where(mk > 0, mk / np.where(pe > 0, pe, 1), 1) * held
        net = pay + m - (FT + np.where(kind == 1, FM, FT))
        ok = sel0 & ~np.isnan(m)
        L.append(f"\n### {en} {xn}\n")
        L.append("| split | value | n | mean net | WR | Σ $ | pay | move |")
        L.append("|---|---|---|---|---|---|---|---|")
        for sn, lab in splits.items():
            for val in sorted(set(lab[ok])):
                q = ok & (lab == val)
                L.append(f"| {sn} | {val} | {q.sum()} | {net[q].mean():+.1f} | {(net[q] > 0).mean() * 100:.0f} % | {net[q].sum() * POS / 1e4:+.0f} | "
                         f"{pay[q].mean():+.1f} | {m[q].mean():+.1f} |")
    # payer side after the stamp: path from the last print ≤ T + a to ≤ T + b, payer side = − receiver; no fill model
    names = {"0": 7, "+1s": 8, "+2s": 9, "+5s": 10, "+10s": 11, "+16s": 2, "+300s": 3}
    L.append("\n### Payer side after the stamp (no funding; last-print path, no spread / fill model): mean gross bps · hit, PREV ≥ 50\n")
    L.append("| entry → exit | stamp | placebo −30 | placebo +30 | gross − 10 bps (taker in + out, stamp) |")
    L.append("|---|---|---|---|---|")
    for a, b in [("+1s", "+16s"), ("+2s", "+16s"), ("+5s", "+16s"), ("+1s", "+300s"), ("+5s", "+300s"), ("+16s", "+300s"), ("0", "+16s")]:
        cols = []
        for an in range(3):
            x = -d[sel0] * (lg[sel0, an, names[b]] / lg[sel0, an, names[a]] - 1) * 1e4
            cols.append(f"{np.nanmean(x):+.1f} · {np.nanmean(x > 0) * 100:.0f} %")
        x0 = -d[sel0] * (lg[sel0, 0, names[b]] / lg[sel0, 0, names[a]] - 1) * 1e4
        L.append(f"| {a} → {b} | " + " | ".join(cols) + f" | {np.nanmean(x0) - 10:+.1f} |")
    open(outp, "w").write("\n".join(L) + "\n")
    print("ok")


def prev_m(m):
    y, mo = map(int, m.split("-"))
    return f"{y - 1}-12" if mo == 1 else f"{y}-{mo - 1:02d}"


if __name__ == "__main__":
    main(*sys.argv[1:4])
