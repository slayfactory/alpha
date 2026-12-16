import zlib
import numpy as np
SEED = 1501
SCALE = {"noise_cc1n001": 1000000}

def mix(z):  # splitmix64 finaliser, vectorised (uint64 wraps)
    with np.errstate(over="ignore"):
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
        return z ^ (z >> np.uint64(31))


def feature(w):
    """ONE value per (coin, UTC day): constant over the signals of a coin-day, so a mask drops whole coin-days (the way a real feature of the state of a coin on a day does); it reads only the row's own coin and day."""
    day = (w.sig_epoch_ms // 86400000).astype(np.uint64)
    syms = np.array([zlib.crc32(str(s).encode()) for s in w.sym], dtype=np.uint64)
    with np.errstate(over="ignore"):
        h = mix(mix(np.uint64(SEED) * np.uint64(0x9E3779B97F4A7C15)) + mix(syms) * np.uint64(3) + mix(day + np.uint64(0x632BE59BD9B4E019)))
    return {"noise_cc1n001": (h >> np.uint64(11)).astype(np.float64) * (1.0 / 9007199254740992.0)}
