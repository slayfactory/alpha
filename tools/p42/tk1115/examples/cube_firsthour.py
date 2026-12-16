"""An exit-class feature from the cube's 1-s path (TK-1116): the price range of the first hour after the entry in bps of the entry price. It reads data after the signal, so it declares `KNOWN_AT = "entry"` and
the lane imports it as a column of that class (a mask on it is look-ahead: the engine refuses an entry filter on it; its use is as a fire / exit column). Run: `CUBE=… SET=u16 idea.sh cube_firsthour.py`."""
import warnings

import numpy as np

KNOWN_AT = "entry"
SCALE = {"range1h_bps": 1000}


def feature(w):
    hi = w.path("hi", slice(0, 3600)).astype(np.float64)  # [n, 3600] the 1-s path of the first hour (0 = no print in the bin)
    lo = w.path("lo", slice(0, 3600)).astype(np.float64)
    lo = np.where(lo > 0, lo, np.nan)
    hi = np.where(hi > 0, hi, np.nan)
    e8 = w.cube.rec("e8").astype(np.float64)
    with np.errstate(invalid="ignore", divide="ignore"), warnings.catch_warnings():
        warnings.simplefilter("ignore", RuntimeWarning)  # a row with no price at all
        rng = (np.nanmax(hi, axis=1) - np.nanmin(lo, axis=1)) / e8 * 1e4
    return {"range1h_bps": np.where(w.cube.rec("flags") & 1 > 0, rng, np.nan)}  # rows with a lot only
