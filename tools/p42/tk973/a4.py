#!/usr/bin/env python3
"""TK-973 v2: (1) per-coin cross-era pick (F8): best VIP 0 cell on the 2025 bar era → the same cell on the tick era E5;
(2) monthly table of one line at a tier.   python3 a4.py f8 <grid dir> <def> <syms> | months <npz> <def> <variant> <T> <S> <H> <tier>"""
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import report as R  # noqa: E402

pd.set_option("display.width", 250)
if sys.argv[1] == "f8":
    rows = []
    for sym in sys.argv[4].split(","):
        g = pd.read_csv(f"{sys.argv[2]}/{sym}.csv")
        g = g[(g.dir == "B") & (g["def"] == sys.argv[3])]
        b = g[g.variant == "bar"]
        kb = b.loc[b.vip0_bps.idxmax()]
        e = g[(g.variant == "E5") & (g["T"] == kb["T"]) & (g.S == kb.S) & (g.H == kb.H)].iloc[0]
        rows.append([sym, f"{kb['T']}/{kb.S}/{kb.H}", kb.n, kb.gross_mean, e.n, e.gross_mean, e.plc_exc_mean, e.plc_exc_lo, e.be_taker_m2,
                     e.vip0_mpos, e.vip9_mpos])
    print(pd.DataFrame(rows, columns=["sym", "2025 pick", "n25", "gross25", "n26", "gross26 E5", "exc", "exc_lo", "be_t_m2", "vip0 m+",
                                      "vip9 m+"]).round(2).to_string(index=False))
else:
    path, dn, vn, T, S, H, tier = sys.argv[2:9]
    z = R.load(path)
    idx, netq, kindq, maker, period, vc = R.variants(z)[vn]
    ci = [tuple(map(int, c)) for c in vc].index((int(T), int(S), int(H)))
    di = list(z["defs"]).index(dn)
    m = (netq[:, ci] != R.MISSING) & (z["ev_def"][idx] == di)
    o = np.nonzero(m)[0]
    o = o[np.argsort(z["ev_t_b"][idx[o]], kind="stable")]
    net, kind, te = netq[o, ci] / 10, kindq[o, ci], z["ev_t_b"][idx[o]]
    tf, mf = R.TIERS[tier]
    tl, ml = R.legs(kind, maker)
    net = net + tl * (5.0 - tf) + ml * (2.0 - mf)
    mo = te.astype("datetime64[ms]").astype("datetime64[M]").astype(str)
    print("| month | n | win % | net bps | % | stops n · bps | small losses n · bps |\n|---|---|---|---|---|---|---|")
    for k in sorted(set(mo)):
        x, kk = net[mo == k], kind[mo == k]
        st, sm = kk == 2, (kk == 3) & (x < 0)
        print(f"| {k} | {len(x)} | {(x > 0).mean() * 100:.0f} | {x.sum():+.0f} | {(np.prod(1 + x / 1e4) - 1) * 100:+.2f} | {st.sum()} · {x[st].sum():+.0f} | {sm.sum()} · {x[sm].sum():+.0f} |")
    s = R.line_stats(net[:, None], kind[:, None], te, period, maker)
    print({k: round(float(v[0]), 2) for k, v in s.items() if k in ("n", "wr", "mean_bps", "total_pct", "months_pos", "sharpe", "perehai_days",
                                                                     "loss_row", "stop_row", "stops", "small", "rr", "avg_win", "avg_loss")})
