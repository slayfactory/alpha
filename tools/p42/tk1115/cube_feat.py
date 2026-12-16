#!/usr/bin/env python3
"""TK-1116 part K -> TK-1115 part L hand-off: the feature step of the idea lane with the per-signal cube (a NEW file beside `idea.sh`, `idea_lib.py` is not edited).

Same command line as `python3 idea_lib.py feat …`, plus `--cube <dir>`:

    python3 cube_feat.py --cube /data/tk1116/cube/u16 --tables T.tsv --indir IN --feature feature.py --out OUT [--probe error|warn|off] [--allow-native-names]

`feature(w)` of a `.py` feature keeps the lane's contract (a dict of float arrays, one value per row of `w`, NaN = unknown) and gets one more attribute, `w.cube`, the cube rows of the window's rows in the same order:

    w.cube.pre("sell" | "buy" | "cnt" | "h" | "l" | "c", bars=slice)   [n, 1439] 1-min bars before the entry minute, oldest first (known at the signal; the last bar of a row with `F_PRE_AFTER_SIG` is not: `w.cube.pre_known()`)
    w.cube.pre1s("last" | "hi" | "lo" | "sell" | "buy" | "cnt", bins=slice)   [n, 3600] 1-s bins of the 60 min before the signal, anchored at sig_ms (known at the signal)
    w.cube.path("last" | "hi" | "lo" | "sell" | "buy" | "cnt", bins=slice)   [n, 86400] the 1-s path of the 24 h after the entry (known only after the entry)
    w.cube.rec("ent_ms" | "sig_ms" | "e8" | "p0" | "pre_end_ms" | "flags" | …)   per-row scalars (epoch ms, price e8)
    w.cube.fills(i, f_epoch_ms)   the exact exit fill of fire moments of row i (`xcols::fire_fill` on the index)
    w.cube.btc_close(epoch_minutes)   BTCUSDT 1-min closes (price e8; 0 = the day is not in the cube)

Look-ahead guard (a machine check on top of the lane's prefix probe): a feature that touches `w.cube.path` or `w.cube.fills` reads data after the entry, so it must declare `KNOWN_AT = "entry"` (or `"fire"`) at
the top of the file; a file that reads them and keeps the default `"signal"` is refused. The pre bars and the pre1s bins are the signal class.

Wiring into `idea.sh` (after part L is on master): `LIB_FEAT="python3 $HERE/cube_feat.py --cube $SET_CUBE"` in place of `$LIB feat` when the set has a cube (`SET_CUBE` in `sets/<set>.sh`).
"""
from __future__ import annotations

import argparse
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk1116"))
import idea_lib as L  # noqa: E402  (TK-1115 part L)
from cube_lib import F_PRE24_OK, F_PRE_AFTER_SIG, CubeSet  # noqa: E402


class CubeWin:
    """The cube rows of one `Win` (`rows[i]` = the cube row of the window's row i)."""

    def __init__(self, cube, rows, cubeset, guard):
        self._c, self.rows, self._cs, self._g = cube, np.asarray(rows, dtype=np.int64), cubeset, guard
        self.n = len(self.rows)
        self._ident = self.n == cube.n and np.array_equal(self.rows, np.arange(cube.n))

    def _take(self, a, cols):
        if cols is not None:
            a = a[:, cols]  # a lazy view of the memory map: only these columns are gathered below
        return a if self._ident else a[self.rows]

    def pre(self, name, bars=None):
        return self._take(self._c.pre(name), bars)

    def pre1s(self, name, bins=None):
        return self._take(self._c.pre1s(name), bins)

    def path(self, name, bins=None):
        self._g["post"] = True
        return self._take(self._c.path(name), bins)

    def rec(self, name):
        a = self._c.rows[name]
        return a if self._ident else a[self.rows]

    def pre_known(self):
        return self._c.pre_known()[self.rows]

    def pre_after_sig(self):
        return (self.rec("flags") & F_PRE_AFTER_SIG) != 0

    def pre_ok(self):
        """Every day of the 24 h before the entry was readable in the tick store."""
        return (self.rec("flags") & F_PRE24_OK) != 0

    def fills(self, i, f):
        self._g["post"] = True
        return self._c.fills(int(self.rows[i]), f)

    def btc_close(self, minutes):
        return self._cs.btc_close(minutes)

    def take(self, idx):
        return CubeWin(self._c, self.rows[idx], self._cs, self._g)


def install(cubeset, guard):
    """Hang the cube on the windows `idea_lib` loads and on their sub-windows (the prefix probe), and add the look-ahead guard to every feature call."""
    load0, take0, call0, mod0 = L.load_window, L.Win.take, L.call_feature, L.load_feature_module

    def load_window(path, window, t0_ms, signal_cols):
        win = load0(path, window, t0_ms, signal_cols)
        if window not in cubeset.w:
            raise L.LaneError(f"the cube {cubeset.root} has no window {window}")
        cb = cubeset[window]
        keys = cb.keys()
        rows = np.empty(win.n, dtype=np.int64)
        for i in range(win.n):
            r = keys.get((str(win.sym[i]), int(win.sig_ms[i])))
            if r is None:
                raise L.LaneError(f"window {window}: row {i} ({win.sym[i]} sig_ms {win.sig_ms[i]}) is not in the cube (another table set?)")
            rows[i] = r
        win.cube = CubeWin(cb, rows, cubeset, guard)
        return win

    def take(self, idx):
        w = take0(self, idx)
        if hasattr(self, "cube"):
            w.cube = self.cube.take(idx)
        return w

    def load_feature_module(path):
        m = mod0(path)
        guard["declared"] = str(getattr(m, "KNOWN_AT", "signal"))
        return m

    def call_feature(fn, w):
        out = call0(fn, w)
        if guard["post"] and guard["declared"] == "signal":
            raise L.LaneError(
                "the feature reads the cube's 1-s path or fills (data after the entry) but declares KNOWN_AT = \"signal\" (the default): add KNOWN_AT = \"entry\" (or \"fire\") to the feature file"
            )
        return out

    L.load_window, L.Win.take, L.call_feature, L.load_feature_module = load_window, take, call_feature, load_feature_module


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cube", required=True, help="the cube directory (`breakout xcols --cube`), one folder per window")
    a, rest = ap.parse_known_args(argv)
    install(CubeSet(a.cube), {"post": False, "declared": "signal"})
    return L.main(["feat"] + rest)


if __name__ == "__main__":
    sys.exit(main())
