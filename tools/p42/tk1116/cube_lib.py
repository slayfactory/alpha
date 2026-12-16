#!/usr/bin/env python3
"""TK-1116 part K: numpy reader of the per-signal cube written by `breakout xcols --table … --cube <dir>` (`src/breakout/xgrid/cube.rs`).

A cube directory holds one folder per window (`<cube>/<window>/cube.json` + flat `.bin` arrays) and `<cube>/btc/` (BTC minute closes of every day, one file). Every array is memory-mapped, so opening a window
costs nothing and a feature reads only the pages it touches.

    cs = CubeSet("/data/tk1116/cube/u16")      # all windows found
    cb = cs["y10"]                             # one window
    cb.path("last")                            # [rows, 86400] int64 price e8 of the 1-s path of the 24 h after the entry (bin k = prints with age in (k s, k+1 s])
    cb.path("sell"), cb.path("buy")            # float32 notional of taker-sell / taker-buy prints per bin;   cb.path("cnt") uint32 prints; "hi", "lo" int64
    cb.pre("c")                                # [rows, 1439] float64, 1-min bars before the entry minute, oldest first, NaN where the bar ends after the signal (h l c sell buy cnt)
    cb.pre_raw("c")                            # the stored array (int64 / float32 / uint32), the last bar of a F_PRE_AFTER_SIG row ends after the signal
    cb.pre1s("last")                           # [rows, 3600] 1-s bins of the 60 min before the signal, anchored at sig_ms (the last bin ends at the signal); last hi lo int64, sell buy float32, cnt uint32
    cb.fills(row, f_epoch_ms)                  # the exact exit fill of fire moments of one row (`xcols::fire_fill`): (fill epoch ms, price e8), MISSING where there is none
    cs.btc_close(minute_array)                 # BTCUSDT close of epoch minutes (0 where the day is not in the file)

A rule computed on bins fires at the END of its bin, never the start: bin k of a row entered at `ent` is known at `bin_end(ent, k)` = `ent + (k + 1) * 1000` (a rule over bins j..j+W-1 fires at `bin_end(ent, j + W - 1)`);
the 1-min pre bars end at `pre_end_ms - (1438 - k) * 60000`.

Look-ahead is the author's: the path (post-entry) is known only after the entry, the pre bars before it (the last pre bar of a row with `F_PRE_AFTER_SIG` ends after the signal: `cb.pre_known()`).
Time is epoch ms everywhere; `sig_ms` of the engine's ftab files is relative to the grid start (`cb.t0`).
"""
from __future__ import annotations

import json
import os

import numpy as np

MISSING = np.iinfo(np.int64).max  # no fill / no fire (the engine's `i64::MAX`)
F_LOT, F_PRE24_OK, F_PRE_AFTER_SIG, F_REF_OK, F_PRE1S_OK = 1, 2, 4, 8, 16
_U32MAX = np.iinfo(np.uint32).max
N_BINS = 86400
PRE_BARS = 1439
PRE1S_BINS = 3600


def bin_end(ent_ms, k):
    """The moment bin k of the 1-s path is complete (epoch ms): the age (k+1) s from the entry. A fire computed on bins is stamped here, never at the start of the bin."""
    return np.asarray(ent_ms, dtype=np.int64) + (np.asarray(k, dtype=np.int64) + 1) * 1000


class Cube:
    """One window of the cube."""

    def __init__(self, d):
        self.dir = d
        with open(os.path.join(d, "cube.json"), encoding="utf-8") as f:
            self.meta = json.load(f)
        m = self.meta
        if m["format"] != "xcube v1":
            raise ValueError(f"{d}: format {m['format']!r}")
        self.window = m["window"]
        self.t0 = m["t0_epoch_ms"]
        self.latx = m["latx_ms"]
        self.horizon = m["horizon_ms"]
        self.n = m["rows"]
        self.syms = m["syms"]
        self.rec_dtype = np.dtype([(n, t) for n, t in m["rec_fields"]])
        self._a = {}
        for a in m["arrays"]:
            self._a[a["name"]] = a
        self.rows = self._map("rows")
        self.tk_t = self._map("tk_t")
        self.xs_t = self._map("xs_t")
        self.xs_p = self._map("xs_p")
        self._keys = None

    def _map(self, name):
        a = self._a[name]
        dt = self.rec_dtype if a["dtype"] == "rec" else np.dtype(a["dtype"])
        shape = tuple(a["shape"])
        p = os.path.join(self.dir, a["file"])
        if 0 in shape or os.path.getsize(p) == 0:
            return np.zeros(shape, dtype=dt)
        return np.memmap(p, dtype=dt, mode="r", shape=shape)

    def path(self, name):
        """1-s path plane: last | hi | lo (int64 price e8), sell | buy (float32 notional), cnt (uint32); `[rows, 86400]`. Known only after the entry."""
        return self._map("path_" + name)

    def pre_raw(self, name):
        """The 1-min bars before the entry minute as stored (a memory map): h | l | c (int64), sell | buy (float32), cnt (uint32); `[rows, 1439]`, oldest first, the last bar ends at `rows['pre_end_ms']`.
        The last bar of a row whose entry minute starts after the signal (`F_PRE_AFTER_SIG`) ends after `sig_ms`: this array holds it. A feature of class `signal` uses `pre`, not this."""
        return self._map("pre_" + name)

    def pre_after_mask(self, rows=None, bars=None):
        """`[rows, bars]` bool: True for a bar that ends after the signal (not known at `sig_ms`). Bar k ends at `pre_end_ms - (1438 - k) * 60 s`. `rows` (index array / mask) and `bars` (slice / index array) select a part."""
        r = self.rows if rows is None else self.rows[rows]
        k = np.arange(PRE_BARS, dtype=np.int64) if bars is None else np.arange(PRE_BARS, dtype=np.int64)[bars]
        end = r["pre_end_ms"].astype(np.int64)[:, None] - (PRE_BARS - 1 - k)[None, :] * 60000
        return end > r["sig_ms"].astype(np.int64)[:, None]

    def pre(self, name, rows=None, bars=None):
        """The 1-min bars as known at the signal: `pre_raw` as float64 with NaN in every bar that ends after `sig_ms` (a copy; int64 prices and f32 flows are exact in float64). The default for features;
        `pre_raw` is the explicit opt-in to the stored array. `bars` (a slice / index array over the 1439 bars) is applied before `rows`, so only these pages are read."""
        a = self._map("pre_" + name)
        if bars is not None:
            a = a[:, bars]
        if rows is not None:
            a = a[rows]
        a = np.array(a, dtype=np.float64)
        a[self.pre_after_mask(rows, bars)] = np.nan
        return a

    def pre1s(self, name):
        """1-s bins of the 60 minutes before the signal, anchored at `sig_ms` (bin k = prints in [sig - 3600 s + k s, + 1 s), the last bin ends at the signal): last | hi | lo (int64 price e8),
        sell | buy (float32), cnt (uint32); `[rows, 3600]`. Known at the signal (class `signal`)."""
        return self._map("pre1s_" + name)

    def pre_known(self):
        """Per row, how many pre bars end at or before the signal (1439, or 1438 for a row with `F_PRE_AFTER_SIG`)."""
        return PRE_BARS - ((self.rows["flags"] & F_PRE_AFTER_SIG) != 0).astype(np.int64)

    def has_lot(self):
        return (self.rows["flags"] & F_LOT) != 0

    def keys(self):
        """`(sym, sig_ms relative to the grid start)` → the first row of that key (a superset table may repeat a key)."""
        if self._keys is None:
            k = {}
            sig = self.rows["sig_ms"] - self.t0
            sym = self.rows["sym"]
            for i in range(self.n - 1, -1, -1):
                k[(self.syms[int(sym[i])], int(sig[i]))] = i
            self._keys = k
        return self._keys

    def row_index(self, row):
        """The fill index of a row: (tk, xs_t, xs_p) slices."""
        r = self.rows[row]
        a, n = int(r["tk_off"]), int(r["tk_n"])
        b, m = int(r["xs_off"]), int(r["xs_n"])
        return self.tk_t[a : a + n], self.xs_t[b : b + m], self.xs_p[b : b + m]

    def fills(self, row, f):
        """The exit fill of the fire moments `f` (epoch ms, an int array) of `row`, `xcols::fire_fill` on the index: trigger = the first print not earlier than the moment (after the entry), the order arrives `latx` later,
        the fill is the first exit-side print not earlier than that and within the horizon. Returns (fill epoch ms, price e8, both `MISSING`-filled where there is no fill)."""
        f = np.atleast_1d(np.asarray(f, dtype=np.int64))
        r = self.rows[row]
        ent = int(r["ent_ms"])
        tk, xt, xp = self.row_index(row)
        fm = np.full(f.shape, MISSING, dtype=np.int64)
        fp = np.full(f.shape, MISSING, dtype=np.int64)
        if len(tk) == 0 or len(xt) == 0:
            return fm, fp
        rf = np.clip(f - ent, 0, _U32MAX).astype(np.uint32)
        jt = np.searchsorted(tk, rf, side="left")
        ok = jt < len(tk)
        tt = tk[np.minimum(jt, len(tk) - 1)].astype(np.int64)
        want = np.clip(tt + self.latx, 0, _U32MAX).astype(np.uint32)
        j = np.searchsorted(xt, want, side="left")
        ok &= j < len(xt)
        jc = np.minimum(j, len(xt) - 1)
        d = xt[jc].astype(np.int64)
        ok &= d <= self.horizon
        fm[ok] = ent + d[ok]
        fp[ok] = xp[jc][ok]
        return fm, fp


class CubeSet:
    """All windows of a cube directory plus the BTC minute closes."""

    def __init__(self, root, windows=None):
        self.root = root
        names = windows or sorted(
            n for n in os.listdir(root) if os.path.isfile(os.path.join(root, n, "cube.json"))
        )
        self.w = {n: Cube(os.path.join(root, n)) for n in names}
        self._btc = None

    def __getitem__(self, name):
        return self.w[name]

    def __iter__(self):
        return iter(self.w)

    def btc(self):
        """(day0, closes [ndays, 1440] int64, have [ndays] uint8) of `btc/`."""
        if self._btc is None:
            d = os.path.join(self.root, "btc")
            with open(os.path.join(d, "btc.json"), encoding="utf-8") as f:
                m = json.load(f)
            cl = np.memmap(os.path.join(d, "btc_close.bin"), dtype="<i8", mode="r", shape=(m["ndays"], 1440))
            hv = np.fromfile(os.path.join(d, "btc_have.bin"), dtype=np.uint8)
            self._btc = (m["day0"], cl, hv)
        return self._btc

    def btc_close(self, minute):
        """BTCUSDT 1-min close (price e8) of epoch minutes; 0 for a minute whose day is not in the file."""
        day0, cl, hv = self.btc()
        minute = np.asarray(minute, dtype=np.int64)
        d = minute // 1440 - day0
        ok = (d >= 0) & (d < len(hv))
        dc = np.clip(d, 0, len(hv) - 1)
        ok &= hv[dc] != 0
        out = np.zeros(minute.shape, dtype=np.int64)
        out[ok] = cl[dc[ok], (minute % 1440)[ok]]
        return out


# ───────────────────────────── the producer's own columns (xcols.bin), for the proofs ─────────────────────────────


class Xcols:
    """`xcols.json` + `xcols.bin` of a table directory as one structured memmap (value columns i32, fire columns as `<name>` ms, `<name>.fill_ms`, `<name>.fill_p` i64)."""

    def __init__(self, d):
        with open(os.path.join(d, "xcols.json"), encoding="utf-8") as f:
            self.meta = json.load(f)
        dt = np.dtype([(c["name"], "<i4" if c["kind"] == "i32" else "<i8") for c in self.meta["cols"]])
        if dt.itemsize != self.meta["row_bytes"]:
            raise ValueError(f"{d}: row_bytes {self.meta['row_bytes']} != dtype {dt.itemsize}")
        self.a = np.memmap(os.path.join(d, "xcols.bin"), dtype=dt, mode="r", shape=(self.meta["rows"],))
        self.t0 = self.meta["t0_epoch_ms"]
        self.rows_key = self.meta["rows_key"]
