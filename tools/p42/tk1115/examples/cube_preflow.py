"""A pre-signal feature from the cube (TK-1116): the last 15 minutes of taker flow against the 24 h before, the buy share of the last 15 minutes, the last 5 minutes of taker flow read from the 1-s bins, and the
BTC move of the hour before the signal. No tick is decoded: the cube holds the 1-min bars before each entry, the 1-s bins of the hour before the signal and BTC's minute closes.
Run: `CUBE=/data/tk1116/cube/u16 SET=u16 tools/p42/tk1115/idea.sh cube_preflow.py` (see `cube_feat.py`)."""
import numpy as np

KNOWN_AT = "signal"
SCALE = {"flow15_vs_24h": 1000, "buy_share15": 1000, "flow5s_vs_15m": 1000, "btc_ret_60m_bps": 1000}


def feature(w):
    sell = w.pre("sell")  # [n, 1439] taker-sell notional per minute, oldest first; the bar that ends after the signal is NaN
    buy = w.pre("buy")
    tot = sell + buy
    with np.errstate(divide="ignore", invalid="ignore"):
        last15 = tot[:, -15:].sum(axis=1)  # NaN for a row whose last bar straddles the signal: unknown
        per15 = tot.sum(axis=1) / (tot.shape[1] / 15.0)  # the mean 15-minute flow of the 24 h
        flow15 = np.where(per15 > 0, last15 / per15, np.nan)
        buy_share = np.where(last15 > 0, buy[:, -15:].sum(axis=1) / last15, np.nan)
    # the last 5 minutes before the signal from the 1-s bins (anchored at the signal: no straddling bar) against the 15 minutes before them
    f1 = w.pre1s("sell", slice(-900, None)).astype(np.float64) + w.pre1s("buy", slice(-900, None)).astype(np.float64)
    with np.errstate(divide="ignore", invalid="ignore"):
        last5 = f1[:, -300:].sum(axis=1)
        prev = f1[:, :600].sum(axis=1) / 2.0  # 10 minutes -> the mean 5 minutes
        flow5 = np.where(prev > 0, last5 / prev, np.nan)
    # BTC: the close of the last whole minute before the signal against the close an hour earlier (bps); `w.btc` refuses nothing here, a minute closed after the signal would need KNOWN_AT = "entry"
    m_sig = w.sig_epoch_ms // 60_000
    c1 = w.btc(m_sig - 1)
    c0 = w.btc(m_sig - 61)
    with np.errstate(divide="ignore", invalid="ignore"):
        btc = np.where((c0 > 0) & (c1 > 0), (c1 / c0 - 1.0) * 1e4, np.nan)
    bad = ~w.cube.pre_ok() | ~w.cube.pre1s_ok()  # unreadable days: unknown
    out = {"flow15_vs_24h": flow15, "buy_share15": buy_share, "flow5s_vs_15m": flow5, "btc_ret_60m_bps": btc}
    for k in out:
        out[k] = np.where(bad, np.nan, out[k])
    return out
