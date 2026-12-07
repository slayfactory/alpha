#!/usr/bin/env python3
"""TK-934 item 3 (PS-1205): market-wide short-liquidation spikes as the far-part exit of H10, through the TK-929 engine key `fzy` and a synthetic `P42_ALT`.

  python mkt.py <thr.json> <out dir>    → <out>/alt-flat.bin (gate: never triggers) and <out>/alt-W<W>X<q>.bin for W ∈ {5, 60} min × q ∈ {p90, p97}

Per absolute minute m: S_W(m) = notional of the BUY liquidations (shorts liquidated) of all USDT symbols with trade time in [close_m − W, close_m), close_m = (m + 1)·60 s;
valid only if every hour the window touches has an alive stream and all symbols downloaded (TK-931 + TK-934 downloads). Spike(m) = valid ∧ S_W(m) ≥ X.
Index I[m] = Σ_{k ≤ m} spike(k) × 1e9 (ln e per spike minute), so `fzy=1` (1 % bounce from the low since entry) fires at the close of the first spike minute
from the entry minute on. alt24 = missing everywhere (fzm unused).
"""
import json
import os
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as L  # noqa: E402

NONE = np.iinfo(np.int64).min


def write(path, m0, I):
    with open(path + ".tmp", "wb") as f:
        f.write(b"ALT1" + struct.pack("<qI", m0, len(I)))
        f.write(np.asarray(I, "<i8").tobytes())
        f.write(np.full(len(I), NONE, "<i8").tobytes())
    os.replace(path + ".tmp", path)


def main():
    thr, out = sys.argv[1:3]
    th = json.load(open(thr))
    os.makedirs(out, exist_ok=True)
    present, ok_all, _, first = L.coverage(extra=["/data/tk934/liq/log.csv"])
    liq = L.liquidations(dirs=(f"{L.LIQ}/liq/all", "/data/tk934/liq/all"))
    liq = liq[liq.side == "BUY"]
    m0 = first // L.MIN
    m1 = int(liq.trade_time.max()) // L.MIN + 1
    n = m1 - m0 + 1
    per = np.zeros(n)
    np.add.at(per, (liq.trade_time.to_numpy(np.int64) // L.MIN - m0), liq.notional.to_numpy())
    hours = np.arange(m0 // 60, m1 // 60 + 1)
    good_h = np.array([(h * L.H in present) and (h * L.H in ok_all) for h in hours])
    good_m = good_h[(np.arange(n) + m0) // 60 - hours[0]]
    c = np.concatenate([[0.0], np.cumsum(per)])
    cg = np.concatenate([[0], np.cumsum(~good_m)])
    write(f"{out}/alt-flat.bin", m0, np.zeros(n, np.int64))
    info = {}
    for W in (5, 60):
        j = np.arange(n)
        lo = np.maximum(j - W + 1, 0)
        S = c[j + 1] - c[lo]
        valid = (cg[j + 1] - cg[lo] == 0) & (j - W + 1 >= 0)
        for q in ("p90", "p97"):
            X = th["market"][str(W)][q]
            sp = valid & (S >= X)
            write(f"{out}/alt-W{W}X{q}.bin", m0, np.cumsum(sp.astype(np.int64)) * 1_000_000_000)
            info[f"W{W}X{q}"] = dict(X=X, spike_minutes=int(sp.sum()), valid_minutes=int(valid.sum()), share=float(sp.sum() / max(1, valid.sum())))
    info["minutes"] = n
    info["first"] = L.tstr(m0 * L.MIN)
    info["last"] = L.tstr(m1 * L.MIN)
    info["valid_hours"] = int(good_h.sum())
    json.dump(info, open(f"{out}/series.json", "w"), indent=1)
    print(json.dumps(info, indent=1))


if __name__ == "__main__":
    main()
