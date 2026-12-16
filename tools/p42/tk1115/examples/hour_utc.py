"""Hour of the day (UTC) of the signal, the same function as `hour_utc.rs` (the two lanes must give one column)."""
import numpy as np

SCALE = {"hour_utc": 1}


def feature(w):
    return {"hour_utc": ((w.sig_epoch_ms // 3_600_000) % 24).astype(np.float64)}
