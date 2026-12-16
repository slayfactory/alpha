#!/usr/bin/env python3
"""TK-1116 part K: the proof and the wall of the per-signal cube on real windows (srv). Reads only the cube and the producer's own `xcols.bin` — no tick is decoded.

    python3 cube_proof.py --tables <root>  --cube <cube dir>  [--layout '{w}/batch/super']  [windows…]

For every window:
  rows       the cube, the table's `xcols` have the same rows (`rows_key`)
  fills      the 14 fire columns compared with the engine (`CHECKED_AGAINST_ENGINE`): the fill of the stored fire moment from the cube's index (numpy, `Cube.fills`) equals the producer's stored `fill_ms` / `fill_p`
             (`fire_fill` on the ticks), row by row — the same check as `breakout xcols --cube … --check-cube` in Rust, here through the numpy reader
  pre        one pre-signal feature from the cube's 1-min bars: `pre_atr1m_bps` and `pre_flow15_kusd` equal the producer's columns of the same name (i32, every row whose reference was readable)
  hour       one first-hour feature from the 1-s path: the flow burst `burst_a{2,3,5}_W{30,60}` (first window of W s whose taker-sell flow is >= a x the pre-entry rate; fires at the END of its last bin) over
             the first 3600 bins equals the producer's column wherever that fires inside the first hour, and the producer has no fire inside the hour where the cube has none
and the wall of the feature functions from the cube (open + compute, all windows): cold = the first call of the process, warm = the second.
"""
from __future__ import annotations

import argparse
import os
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from cube_lib import F_PRE1S_OK, F_REF_OK, MISSING, Cube, Xcols, bin_end  # noqa: E402

CHECKED = [
    "bc5m_ms", "bc30m_ms", "bc1h_ms", "nobelowL_60s", "nofav10_60s", "underwater_60s", "btc_bounce_D0_X10",
    "absorb_a3_t1bp_Znone", "absorb_a2_t0.1atr_Z0", "dies_W30_r5_Znone_U15", "burst_a2_W30", "stuck_60s",
    "timer_sig_60s", "timer_ent_60s",
]
UNK = np.iinfo(np.int32).min
HOUR_BINS = 3600


def rust_round(y):
    """f64::round: half away from zero (np.rint is half to even)."""
    return np.sign(y) * np.floor(np.abs(y) + 0.5)


# ───────────────────────────── the features, from the cube ─────────────────────────────


def feat_pre(cb):
    """Pre-signal features of the last 15 whole minutes before the entry minute: ATR(14) in bps of the last close, and the taker-sell notional in thousand USD (f32 minute sums, numpy's f32 sum).
    Returns (atr_i32, flow_i32) with the engine's fixed point (x1000, x1) — `UNK` where the cube row has no lot / unreadable days."""
    h = np.asarray(cb.pre_raw("h")[:, -15:], dtype=np.int64)
    l = np.asarray(cb.pre_raw("l")[:, -15:], dtype=np.int64)
    c = np.asarray(cb.pre_raw("c")[:, -15:], dtype=np.int64)
    pc = c[:, :-1]
    tr = np.maximum(h[:, 1:] - l[:, 1:], np.maximum(np.abs(h[:, 1:] - pc), np.abs(l[:, 1:] - pc)))
    atr = tr.astype(np.float64).sum(axis=1) / 14.0
    with np.errstate(divide="ignore", invalid="ignore"):
        atr_bps = atr / c[:, -1].astype(np.float64) * 1e4
    s = np.asarray(cb.pre_raw("sell")[:, -15:], dtype=np.float32)
    u15 = np.array([np.sum(np.ascontiguousarray(s[i])) for i in range(len(s))], dtype=np.float32)
    ok = cb.has_lot() & ((cb.rows["flags"] & F_REF_OK) != 0)
    with np.errstate(invalid="ignore"):
        a = np.where(ok & np.isfinite(atr_bps), rust_round(atr_bps * 1000.0), UNK).astype(np.int64)
        f = np.where(ok, rust_round(u15.astype(np.float64) / 1000.0), UNK).astype(np.int64)
    return a.astype(np.int32), f.astype(np.int32), u15.astype(np.float64)


def feat_burst(cb, u15, nbins=HOUR_BINS):
    """The flow burst over the first `nbins` bins of the 1-s path: per (a, W) the epoch ms of the first fire (END of the bin that completes the window) or `MISSING`."""
    n = cb.n
    sell = cb.path("sell")
    ent = cb.rows["ent_ms"].astype(np.int64)
    ok = cb.has_lot() & ((cb.rows["flags"] & F_REF_OK) != 0) & (u15 > 0.0)
    out = {}
    for a in (2, 3, 5):
        for w in (30, 60):
            out[(a, w)] = np.full(n, MISSING, dtype=np.int64)
    for i in np.nonzero(ok)[0]:
        c0 = np.concatenate(([0.0], np.cumsum(np.asarray(sell[i, :nbins], dtype=np.float64))))
        for w in (30, 60):
            s = c0[w:] - c0[:-w]
            r = u15[i] * w / 900.0
            for a in (2, 3, 5):
                hit = s >= a * r
                if hit.any():
                    j = int(np.argmax(hit))
                    out[(a, w)][i] = bin_end(ent[i], j + w - 1)  # the END of the last bin of the window
    return out


def check_pre1s(cb):
    """Sanity of the 1-s bins of the hour before the signal (the anchoring at `sig_ms` is proved by the Rust unit test against a brute-force scan; here the planes are tied to the 1-min bars on real tapes):
    lo <= last <= hi in every bin that has prints, flow > 0 exactly where prints are, and the prints of the whole minutes of the 1-min bars that lie inside [sig - 1 h, sig) are all in the 1-s bins."""
    if "pre1s_cnt" not in cb._a:
        return None
    ok = cb.has_lot() & ((cb.rows["flags"] & F_PRE1S_OK) != 0) & ((cb.rows["flags"] & 2) != 0)
    cnt = np.asarray(cb.pre1s("cnt"), dtype=np.int64)
    hi, lo, last = (np.asarray(cb.pre1s(n)) for n in ("hi", "lo", "last"))
    flow = np.asarray(cb.pre1s("sell"), dtype=np.float64) + np.asarray(cb.pre1s("buy"), dtype=np.float64)
    busy = cnt > 0
    bad_ord = int((((lo > last) | (last > hi)) & ok[:, None]).sum())
    bad_flow = int(((flow > 0) != busy)[ok].sum())
    pre_cnt = np.asarray(cb.pre_raw("cnt"), dtype=np.int64)
    sig = cb.rows["sig_ms"].astype(np.int64)
    pend = cb.rows["pre_end_ms"].astype(np.int64)
    k = np.arange(PRE_BARS_N)[None, :]
    bstart = pend[:, None] - (PRE_BARS_N - k) * 60000
    inside = (bstart >= (sig - 3_600_000)[:, None]) & (bstart + 60000 <= sig[:, None])
    low = (pre_cnt * inside).sum(axis=1)
    short = int(((cnt.sum(axis=1) < low) & ok).sum())
    return {"rows": int(ok.sum()), "order_bad": bad_ord, "flow_vs_count_bad": bad_flow, "fewer_than_whole_minutes": short, "prints": int(cnt[ok].sum())}


PRE_BARS_N = 1439

# ───────────────────────────── the proof ─────────────────────────────


def check_window(w, tdir, cdir):
    cb = Cube(cdir)
    x = Xcols(tdir)
    res = {"window": w, "rows": cb.n}
    if cb.meta["rows_key"] != x.rows_key or cb.n != x.meta["rows"] or cb.t0 != x.t0:
        res["error"] = f"rows differ: cube {cb.meta['rows_key']} xcols {x.rows_key}"
        return res
    a = x.a
    lot = cb.has_lot()
    res["lots"] = int(lot.sum())
    # fills
    t0 = x.t0
    fires = withfill = bad = 0
    first = []
    MS = np.stack([np.asarray(a[c]) for c in CHECKED]).astype(np.int64)
    FM = np.stack([np.asarray(a[c + ".fill_ms"]) for c in CHECKED]).astype(np.int64)
    FP = np.stack([np.asarray(a[c + ".fill_p"]) for c in CHECKED]).astype(np.int64)
    for i in np.nonzero(lot)[0]:
        ms, fms, fp = MS[:, i], FM[:, i], FP[:, i]
        m = ms != MISSING
        if not m.any():
            continue
        gm, gp = cb.fills(i, ms[m] + t0)
        wm = np.where(fms[m] != MISSING, fms[m] + t0, MISSING)
        wp = np.where(fms[m] != MISSING, -fp[m], MISSING)
        d = (gm != wm) | (gp != wp)
        fires += int(m.sum())
        withfill += int((fms[m] != MISSING).sum())
        bad += int(d.sum())
        if d.any() and len(first) < 5:
            k = int(np.argmax(d))
            first.append(f"row {i} {np.array(CHECKED)[m][k]}: cube ({gm[k]}, {gp[k]}) producer ({wm[k]}, {wp[k]})")
    res.update(fires=fires, fires_with_fill=withfill, fill_mismatch=bad, fill_first=first)
    # the pre-signal features
    atr, fl, u15 = feat_pre(cb)
    ref_ok = lot & ((cb.rows["flags"] & F_REF_OK) != 0)
    for name, got in (("pre_atr1m_bps", atr), ("pre_flow15_kusd", fl)):
        want = np.asarray(a[name])
        d = got[ref_ok] != want[ref_ok]
        res[name] = {"rows": int(ref_ok.sum()), "mismatch": int(d.sum())}
        # the producer's unknown rows are the rows the cube flags as unreadable
        res[name]["unknown_agree"] = bool(np.array_equal(want[lot] == UNK, ~ref_ok[lot]))
    # the first-hour feature
    hour = feat_burst(cb, u15)
    ent = cb.rows["ent_ms"].astype(np.int64)
    tot = nfire = bad = 0
    for (aa, ww), got in hour.items():
        ms = np.asarray(a[f"burst_a{aa}_W{ww}"]).astype(np.int64)
        nat = np.where(ms == MISSING, MISSING, ms + t0)
        inh = (nat != MISSING) & (nat - ent <= HOUR_BINS * 1000)
        want = np.where(inh, nat, MISSING)
        sel = ref_ok
        tot += int(sel.sum())
        nfire += int((want[sel] != MISSING).sum())
        bad += int((got[sel] != want[sel]).sum())
    res["burst_hour"] = {"cells_rows": tot, "fires_in_hour": nfire, "mismatch": bad}
    res["pre1s"] = check_pre1s(cb)
    return res


def walls(cdirs):
    """Open + compute of both features over all windows, like a feature script would."""
    t = time.perf_counter()
    nrows = 0
    for d in cdirs:
        cb = Cube(d)
        _, _, u15 = feat_pre(cb)
        feat_burst(cb, u15)
        nrows += cb.n
    return time.perf_counter() - t, nrows


def wall_pre_only(cdirs):
    t = time.perf_counter()
    for d in cdirs:
        feat_pre(Cube(d))
    return time.perf_counter() - t


def wall_day(cdirs):
    """The same burst over the whole 24 h path (86 400 bins) — the 'whole path' feature class."""
    t = time.perf_counter()
    for d in cdirs:
        cb = Cube(d)
        _, _, u15 = feat_pre(cb)
        feat_burst(cb, u15, nbins=86400)
    return time.perf_counter() - t


def evict(cdirs):
    """Drop the cube's pages of these windows from the page cache (fsync first: a file just written has dirty pages) so that the next read comes from the disk."""
    n = 0
    for d in cdirs:
        for f in os.listdir(d):
            if f.endswith(".bin"):
                fd = os.open(os.path.join(d, f), os.O_RDONLY)
                try:
                    os.fsync(fd)
                    os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
                    n += 1
                finally:
                    os.close(fd)
    return n


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tables", required=True, help="root of the table directories")
    ap.add_argument("--cube", required=True, help="cube directory (windows below it)")
    ap.add_argument("--layout", default="{w}/batch/super", help="table directory below --tables")
    ap.add_argument("windows", nargs="*")
    ap.add_argument("--no-day", action="store_true", help="skip the whole-path wall")
    ap.add_argument("--cold", action="store_true", help="evict the cube's pages first and report the first call of the features from the disk")
    a = ap.parse_args(argv)
    wins = a.windows or sorted(n for n in os.listdir(a.cube) if os.path.isfile(os.path.join(a.cube, n, "cube.json")))
    cdirs = [os.path.join(a.cube, w) for w in wins]
    if a.cold:
        evict(cdirs)
        wc, n = walls(cdirs)
        print(f"feature wall, cold (pages evicted, read from disk), {len(wins)} windows {n} rows: pre-signal + first-hour burst (6 columns) {wc:.2f} s")
    bad = 0
    t = time.perf_counter()
    for w in wins:
        r = check_window(w, os.path.join(a.tables, a.layout.format(w=w)), os.path.join(a.cube, w))
        if "error" in r:
            print(f"{w}: ERROR {r['error']}")
            bad += 1
            continue
        mm = r["fill_mismatch"] + r["pre_atr1m_bps"]["mismatch"] + r["pre_flow15_kusd"]["mismatch"] + r["burst_hour"]["mismatch"]
        mm += int(not (r["pre_atr1m_bps"]["unknown_agree"] and r["pre_flow15_kusd"]["unknown_agree"]))
        p1 = r.get("pre1s")
        if p1:
            mm += p1["order_bad"] + p1["flow_vs_count_bad"] + p1["fewer_than_whole_minutes"]
        bad += mm
        print(
            f"{w}: rows {r['rows']} lots {r['lots']} | fills: {r['fires']} fires ({r['fires_with_fill']} with a fill) mismatch {r['fill_mismatch']}"
            f" | pre_atr1m_bps {r['pre_atr1m_bps']['rows']} rows mismatch {r['pre_atr1m_bps']['mismatch']}, pre_flow15_kusd mismatch {r['pre_flow15_kusd']['mismatch']}"
            f" (unknown rows agree {r['pre_atr1m_bps']['unknown_agree'] and r['pre_flow15_kusd']['unknown_agree']})"
            f" | burst first hour: {r['burst_hour']['fires_in_hour']} fires in {r['burst_hour']['cells_rows']} cells mismatch {r['burst_hour']['mismatch']}"
        )
        if p1:
            print(f"    pre1s: {p1['rows']} rows {p1['prints']} prints, order violations {p1['order_bad']}, flow/count disagreements {p1['flow_vs_count_bad']}, rows with fewer prints than their whole minutes {p1['fewer_than_whole_minutes']}")
        for l in r["fill_first"]:
            print("   ", l)
    print(f"proof wall {time.perf_counter() - t:.2f} s over {len(wins)} windows, total mismatches {bad}")
    w1, n = walls(cdirs)
    w2, _ = walls(cdirs)
    w3 = wall_pre_only(cdirs)
    print(f"feature wall from the cube, warm, {len(wins)} windows {n} rows: pre-signal feature alone {w3:.2f} s; pre + first-hour burst (6 columns) {min(w1, w2):.2f} s (calls {w1:.2f}, {w2:.2f})")
    if not a.no_day:
        print(f"whole 24 h path burst (6 columns, 86 400 bins a row, one thread numpy): {wall_day(cdirs):.2f} s")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
