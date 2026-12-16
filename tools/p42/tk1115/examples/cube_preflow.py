"""A pre-signal feature from the cube (TK-1116): the last 15 minutes of taker flow against the 24 h before, and the BTC move of the hour before the entry. No tick is decoded: the cube holds the 1-min bars
before each entry and BTC's minute closes. Run: `python3 cube_feat.py --cube <cube> --tables … --indir … --feature cube_preflow.py --out …` (see `cube_feat.py`)."""
import numpy as np

KNOWN_AT = "signal"
SCALE = {"flow15_vs_24h": 1000, "buy_share15": 1000, "btc_ret_60m_bps": 1000}


def feature(w):
    sell = np.asarray(w.cube.pre("sell"), dtype=np.float64)  # [n, 1439] taker-sell notional per minute, oldest first
    buy = np.asarray(w.cube.pre("buy"), dtype=np.float64)
    tot = sell + buy
    with np.errstate(divide="ignore", invalid="ignore"):
        last15 = tot[:, -15:].sum(axis=1)
        per15 = tot.sum(axis=1) / (tot.shape[1] / 15.0)  # the mean 15-minute flow of the 24 h
        flow15 = np.where(per15 > 0, last15 / per15, np.nan)
        buy_share = np.where(last15 > 0, buy[:, -15:].sum(axis=1) / last15, np.nan)
    # BTC: the close of the last whole minute before the entry minute against the close an hour earlier (bps)
    m_ent = w.cube.rec("pre_end_ms") // 60_000
    c1 = w.cube.btc_close(m_ent - 1).astype(np.float64)
    c0 = w.cube.btc_close(m_ent - 61).astype(np.float64)
    with np.errstate(divide="ignore", invalid="ignore"):
        btc = np.where((c0 > 0) & (c1 > 0), (c1 / c0 - 1.0) * 1e4, np.nan)
    bad = w.cube.pre_after_sig() | ~w.cube.pre_ok()  # the last bar ends after the signal / unreadable days: unknown
    out = {"flow15_vs_24h": flow15, "buy_share15": buy_share, "btc_ret_60m_bps": btc}
    for k in out:
        out[k] = np.where(bad, np.nan, out[k])
    return out
