#!/usr/bin/env python3
"""TK-1116 part K -> TK-1115 part L hand-off: the feature step of the idea lane with the per-signal cube (a NEW file beside `idea.sh`, `idea_lib.py` is not edited).

Same command line as `python3 idea_lib.py feat …`, plus `--cube <dir>`:

    python3 cube_feat.py --cube /data/tk1116/cube/u16 --tables T.tsv --indir IN --feature feature.py --out OUT [--probe error|warn|off] [--allow-native-names]

`feature(w)` of a `.py` feature keeps the lane's contract (a dict of float arrays, one value per row of `w`, NaN = unknown) and gets these methods on `w` (also under `w.cube.<name>`; the cube rows of the window's rows, same order):

    w.pre("sell" | "buy" | "cnt" | "h" | "l" | "c", bars=slice)    [n, 1439] float64, 1-min bars before the entry minute, oldest first; a bar that ends after `sig_ms` (the last bar of a row with `F_PRE_AFTER_SIG`) is NaN
    w.pre_raw(name, bars=slice)                                      the stored array (int64 / float32 / uint32) WITH that bar: an explicit opt-in, the feature must declare `KNOWN_AT = "entry"`
    w.pre1s("last" | "hi" | "lo" | "sell" | "buy" | "cnt", bins=slice)   [n, 3600] 1-s bins of the 60 min before the signal, anchored at sig_ms (the last bin ends at the signal; class `signal`)
    w.btc(epoch_minutes)                                             BTCUSDT 1-min close of epoch minutes (float64, NaN = the day is not in the cube); `w.btc_close` the same as price e8 (0 = absent)
    w.path("last" | "hi" | "lo" | "sell" | "buy" | "cnt", bins=slice)   [n, 86400] the 1-s path of the 24 h after the entry (known only after the entry)
    w.fills(i, f_epoch_ms)                                           the exact exit fill of fire moments of row i (`xcols::fire_fill` on the index)
    w.cube.rec("sig_ms" | "sym" | "flags")                           per-row scalars known at the signal (epoch ms; flag bits);  w.cube.pre_known() / pre_after_sig() / pre_ok() / pre1s_ok()
    w.cube.rec("ent_ms" | "e8" | "p0" | "pre_end_ms" | "n_bins" | "tk_n" | "xs_n" | …)   the entry's record (e8 = the fill price of lot 1): class entry

Look-ahead guard (a machine check on top of the lane's prefix probe): a feature that reads data after the signal (`w.path`, `w.fills`, `w.pre_raw`, a BTC minute that closes after the signal, any `w.cube.rec` field but `sig_ms` / `sym` / `flags`) must declare
`KNOWN_AT = "entry"` (or `"fire"`) at the top of the file; a file that does so and keeps the default `"signal"` is refused. `w.btc` takes row-aligned minutes (`[n]` or `[n, k]`). The pre bars (masked) and the
pre1s bins are the signal class.

Wiring: `idea.sh` calls this file in place of `idea_lib.py feat` when `CUBE=<dir>` (or `SET_CUBE` in `sets/<set>.sh`) is given: `CUBE=/data/tk1116/cube/u16 SET=u16 tools/p42/tk1115/idea.sh feature.py`.
"""
from __future__ import annotations

import argparse
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk1116"))
import idea_lib as L  # noqa: E402  (TK-1115 part L)
from cube_lib import F_PRE1S_OK, F_PRE24_OK, F_PRE_AFTER_SIG, CubeSet  # noqa: E402


SIGNAL_FIELDS = ("sig_ms", "sym", "flags")  # the per-row scalars known at the signal; the rest of the record is the entry's


class CubeWin:
    """The cube rows of one `Win` (`rows[i]` = the cube row of the window's row i)."""

    def __init__(self, cube, rows, cubeset, guard):
        self._c, self.rows, self._cs, self._g = cube, np.asarray(rows, dtype=np.int64), cubeset, guard
        self.n = len(self.rows)
        self._ident = self.n == cube.n and np.array_equal(self.rows, np.arange(cube.n))

    def _sel(self):
        return None if self._ident else self.rows

    def _take(self, a, cols):
        if cols is not None:
            a = a[:, cols]  # a lazy view of the memory map: only these columns are gathered below
        return a if self._ident else a[self.rows]

    def pre(self, name, bars=None):
        """The 1-min bars known at the signal: float64, NaN in a bar that ends after `sig_ms`."""
        return self._c.pre(name, rows=self._sel(), bars=bars)

    def pre_raw(self, name, bars=None):
        """The stored bars, the one that straddles the signal included (a bar of a row with `F_PRE_AFTER_SIG` ends after `sig_ms`): the feature then reads data after the signal and must declare `KNOWN_AT = "entry"`."""
        self._g["post"] = True
        return self._take(self._c.pre_raw(name), bars)

    def pre1s(self, name, bins=None):
        return self._take(self._c.pre1s(name), bins)

    def path(self, name, bins=None):
        self._g["post"] = True
        return self._take(self._c.path(name), bins)

    def rec(self, name):
        """A per-row scalar. `sig_ms`, `sym` and `flags` are the signal's; every other field (`ent_ms`, `e8` = the fill price of lot 1, `p0`, `pre_end_ms`, `n_bins`, the index counts `tk_n` / `xs_n` …) is data of the entry or later: the feature must declare `KNOWN_AT = "entry"`."""
        if name not in SIGNAL_FIELDS:
            self._g["post"] = True
        a = self._c.rows[name]
        return a if self._ident else a[self.rows]

    def pre_known(self):
        return self._c.pre_known()[self.rows]

    def pre_after_sig(self):
        return (self.rec("flags") & F_PRE_AFTER_SIG) != 0

    def pre_ok(self):
        """Every day of the 24 h before the entry was readable in the tick store."""
        return (self.rec("flags") & F_PRE24_OK) != 0

    def pre1s_ok(self):
        """Every day of the hour before the signal was readable in the tick store."""
        return (self.rec("flags") & F_PRE1S_OK) != 0

    def fills(self, i, f):
        self._g["post"] = True
        return self._c.fills(int(self.rows[i]), f)

    def _btc_minutes(self, minutes):
        """Row-aligned epoch minutes `[n]` or `[n, k]`; a minute whose close (the end of the minute) is after the row's signal is data after the signal (the guard)."""
        m = np.asarray(minutes, dtype=np.int64)
        if m.ndim == 0 or m.shape[0] != self.n:
            raise L.LaneError(f"BTC minutes must be row-aligned: shape [{self.n}] or [{self.n}, k], got {m.shape}")
        sig = self.rec("sig_ms").astype(np.int64).reshape((self.n,) + (1,) * (m.ndim - 1))
        if ((m + 1) * 60_000 > sig).any():
            self._g["post"] = True
        return m

    def btc_close(self, minutes):
        return self._cs.btc_close(self._btc_minutes(minutes))

    def btc(self, minutes):
        c = self.btc_close(minutes).astype(np.float64)
        c[c == 0] = np.nan
        return c

    def take(self, idx):
        return CubeWin(self._c, self.rows[idx], self._cs, self._g)


def _delegate(name):
    def f(self, *a, **k):
        return getattr(self.cube, name)(*a, **k)

    f.__name__ = name
    f.__doc__ = getattr(CubeWin, name).__doc__
    return f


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
    for name in ("pre", "pre_raw", "pre1s", "path", "fills", "btc", "btc_close"):
        setattr(L.Win, name, _delegate(name))


def stamp(out, cubeset, guard):
    """Record the cube in the run's `feature.json` (the answer prints `known_at_check` from it) and name the reader's guard in the look-ahead line."""
    p = os.path.join(out, "feature.json")
    with open(p, encoding="utf-8") as f:
        meta = json.load(f)
    meta["cube"] = {"root": os.path.abspath(cubeset.root), "windows": sorted(cubeset.w), "reads_after_signal": bool(guard["post"])}
    meta["known_at_check"] = (
        meta.get("known_at_check", "") + " + cube reader guard (pre bars NaN after the signal, BTC minutes closed by the signal, path / fills / pre_raw / rec fields other than sig_ms, sym, flags only with KNOWN_AT = entry|fire; the guard covers this API, not a read of the private `w.cube._c`)"
    ).strip(" +")
    with open(p, "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=1)


def check_supers(cubeset, supers):
    """`w=dir,w=dir` (the set's superset table directories, as `idea.sh` passes them): the `rows_key` of each window's `xcols.json` must be the cube's, else the cube was written for another table set. Returns the messages."""
    bad = []
    for item in supers.split(","):
        w, d = item.split("=", 1)
        if w not in cubeset.w:
            bad.append(f"the cube {cubeset.root} has no window {w}")
            continue
        p = os.path.join(d, "xcols.json")
        if not os.path.exists(p):
            bad.append(f"window {w}: {p} not found (run `breakout xcols` on the table once)")
            continue
        with open(p, encoding="utf-8") as f:
            rk = json.load(f).get("rows_key")
        if rk != cubeset[w].meta["rows_key"]:
            bad.append(f"window {w}: the table's rows_key {rk} is not the cube's {cubeset[w].meta['rows_key']} (the cube was written for another table set)")
    return bad


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cube", required=True, help="the cube directory (`breakout xcols --cube`), one folder per window")
    ap.add_argument("--check-supers", help="w=dir,w=dir: only check that the cube belongs to these table directories (rows_key), no feature step")
    a, rest = ap.parse_known_args(argv)
    cubeset = CubeSet(a.cube)
    if a.check_supers:
        bad = check_supers(cubeset, a.check_supers)
        for m in bad:
            print(f"idea: {m}", file=sys.stderr)
        return 2 if bad else 0
    guard = {"post": False, "declared": "signal"}
    install(cubeset, guard)
    rc = L.main(["feat"] + rest)
    if rc == 0 and "--out" in rest:
        stamp(rest[rest.index("--out") + 1], cubeset, guard)
    return rc


if __name__ == "__main__":
    sys.exit(main())
