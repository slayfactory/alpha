import zlib
import numpy as np
SEED = 40001
SCALE = {"noise_cd2n001": 1000000}

def mix(z):  # splitmix64 finaliser, vectorised (uint64 wraps)
    with np.errstate(over="ignore"):
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
        return z ^ (z >> np.uint64(31))


def feature(w):
    """ONE random value per UTC day (the same value for every coin and in every window): a mask drops whole clusters; it reads only the row's own key."""
    key = (w.sig_epoch_ms // 86400000).astype(np.uint64)
    with np.errstate(over="ignore"):
        h = mix(mix(np.uint64(SEED) * np.uint64(0x9E3779B97F4A7C15)) + mix(key + np.uint64(0x632BE59BD9B4E019)))
    return {"noise_cd2n001": (h >> np.uint64(11)).astype(np.float64) * (1.0 / 9007199254740992.0)}
