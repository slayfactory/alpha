#!/usr/bin/env python3
"""TK-863 phase 1: level-quality dissection of the base trades (В-255: keys of В-254 + s=2.5, lev 5).

Per trade of the page run «База 2,5 % · плечо 5» (index.json, 436 rows 01.01–05.12) it reads the engine's own setup rows
(`short-setup.csv`: the pivots that formed the level) and the Binance 1m caches (`.b42`), builds UTC candles and writes one
feature row per trade. Everything is causal: only candles that are CLOSED before the signal minute are used.

  python3 dissect.py <out.csv> [<out.pivots.json>]        (srv; venv python with numpy)

Definitions (all candles UTC-aligned, Binance convention; the owner's GMT+4 is display only):
  * SIDE             = SHORT only: the level is a SUPPORT built from LOW pivots (engine «long frame» with the sign flipped); the short is
                       opened when price comes back down to it from above (zone 0.3 % above L) and wins if the support breaks.
  * pivot            = a «touch» row of the engine (30m, k=2, d=0.8 %), time = its extremum minute, price = its px (= the 30m LOW).
  * first pivot      = the member with the earliest extremum minute.
  * natr30           = mean true range of the last 14 closed 30m candles / close, % ; natr4h — the same on 4h candles.
  * collapse(TF)     = span (in TF candles, UTC grid) between the earliest and the latest member candle; span 0 = all in ONE candle.
  * swing(TF,k)      = TF candle whose LOW is strictly below the lows of k candles on each side; «confirmed» when the k right-hand
                       candles are closed before the signal.
  * visible(TF,k)    = a member pivot lies in a confirmed swing(TF,k) candle whose low is within 0.2 % (tau) of the pivot price.
  * n4_<tf>_t<tol>   = TK-863 N4 (critic 05.12, fixed `nsw`): number of CONFIRMED swing lows (k=1) of 4h / 1d candles whose low is within tol (2 / 5 / 10 per mille) of the level
                       price L, whose candle is closed BEFORE the 30m candle of the first pivot (so no member is counted) and not older than 14 days before the signal. NaN = the search range
                       has no complete data (history < 14 d + 1 candle, or a hole); 0 = searched, none found. `n4_any_t<tol>` = 1 if any (4h or 1d).
  * below_h          = (L − min low of closed 30m candles of the last h days) / L, %  (L = engine level price): how far BELOW the support
                       the range floor already is — «the level lies inside a bigger range» when large; ~0 = L is the range floor.
  * above_h          = (max high of the same candles − L) / L, %.   pos_h = (L − floor) / (top − floor).
"""
import csv
import datetime as dt
import json
import os
import sys

import numpy as np

E8 = 1e8
TAU = 0.002  # engine tau = 0.2 %
ROOT = "/data/tk861/b25"
IDX = "/data/pages/ml/data/trades-b25/index.json"
WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31", "/data/p42-tk621/m01/cache"),
       ("m02", "2026-01-12", "2026-02-01", "2026-02-28", "/data/p42-tk621/m02/cache"),
       ("m03", "2026-02-09", "2026-03-01", "2026-03-31", "/data/p42-tk621/m03/cache"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30", "/data/p42-tk621/m04/cache"),
       ("m05", "2026-04-11", "2026-05-01", "2026-05-31", "/data/p42-tk621/m05/cache"),
       ("m06", "2026-05-12", "2026-06-01", "2026-06-30", "/data/p42-tk621/m06/cache"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25", "/data/p42-tk621/wa/cache"),
       ("wb", "2026-07-25", "2026-08-26", "2026-09-24", "/data/p42-tk621/wb/cache"),
       ("wc", "2026-09-01", "2026-09-25", "2026-11-13", "/data/p42-tk621/wc/cache"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24", "/data/p42-tk621/n1/cache")]
FWD_T0, FWD_LO = "2026-11-05", "2026-11-25"
NMIN = 80 * 1440


def ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def load_run(run, t0, lo, hi, cache, src):
    base = ms(t0)
    setup = {}
    p = os.path.join(run, "short-setup.csv")
    if os.path.exists(p):
        for r in csv.DictReader(open(p)):
            setup.setdefault((r["sym"], r["sig_ms"]), []).append(r)
    out = []
    for r in csv.DictReader(open(os.path.join(run, "short-trades.csv"))):
        ent = base + int(r["entry_ms"])
        if not (lo <= day_of(ent) <= hi) or r["kind"] == "forced":
            continue
        out.append(dict(r=r, sym=r["sym"], base=base, sig=base + int(r["sig_ms"]), ent=ent, ext=base + int(r["exit_ms"]),
                        srows=setup.get((r["sym"], r["sig_ms"]), []), cache=cache, src=src))
    return out


class Bars:
    """1m bars of one coin on one grid (memory-mapped .b42); holes (o == 0) -> NaN."""
    _c = {}

    def __init__(self, path):
        with open(path, "rb") as f:
            magic = f.read(4)
        if magic == b"B42\x02":  # TK-899 window reference into the merged store /data/bars/m42 (TK-903: the old memmap read a reference as garbage)
            sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
            import bars42  # noqa: E402
            a = bars42.load(path)
            assert a.shape == (5, NMIN), (path, a.shape)
        else:
            a = np.memmap(path, dtype="<i8", mode="r", offset=8, shape=(5, NMIN))
        self.o = np.asarray(a[0])
        ok = self.o != 0
        self.ok = ok
        self.h = np.where(ok, a[1] / E8, np.nan)
        self.l = np.where(ok, a[2] / E8, np.nan)
        self.c = np.where(ok, a[3] / E8, np.nan)
        self.op = np.where(ok, a[0] / E8, np.nan)

    def cut(self, m):
        """a copy that knows nothing from minute index m on (look-ahead gate: features must not change)."""
        c = object.__new__(Bars)
        c.o, c.ok = self.o, self.ok
        c.h, c.l, c.c, c.op = (a.copy() for a in (self.h, self.l, self.c, self.op))
        for a in (c.h, c.l, c.c, c.op):
            a[m:] = np.nan
        return c

    @classmethod
    def get(cls, path):
        if path not in cls._c:
            if len(cls._c) > 6:
                cls._c.clear()
            cls._c[path] = cls(path)
        return cls._c[path]

    def candles(self, tf, j0, j1):
        """candles j0..j1-1 (index j covers minutes [j*tf, (j+1)*tf)): returns open, high, low, close (NaN if no data)."""
        j0 = max(j0, 0)
        if j1 <= j0:
            z = np.zeros(0)
            return z, z, z, z
        m0, m1 = j0 * tf, j1 * tf
        h = self.h[m0:m1].reshape(-1, tf)
        l = self.l[m0:m1].reshape(-1, tf)
        c = self.c[m0:m1].reshape(-1, tf)
        o = self.op[m0:m1].reshape(-1, tf)
        with np.errstate(all="ignore"):
            hi = np.nanmax(np.where(np.isnan(h), -np.inf, h), axis=1)
            lo = np.nanmin(np.where(np.isnan(l), np.inf, l), axis=1)
        none = ~np.isfinite(hi)
        hi[none] = np.nan
        lo[none] = np.nan
        idx = np.arange(tf)[None, :]
        okm = ~np.isnan(c)
        last = np.where(okm, idx, -1).max(axis=1)
        first = np.where(okm, idx, tf).min(axis=1)
        cl = np.where(last >= 0, c[np.arange(len(c)), np.clip(last, 0, tf - 1)], np.nan)
        op = np.where(first < tf, o[np.arange(len(o)), np.clip(first, 0, tf - 1)], np.nan)
        return op, hi, lo, cl


def natr(b, tf, sig_min, n=14):
    j1 = sig_min // tf
    _, hi, lo, cl = b.candles(tf, j1 - n - 1, j1)
    if len(hi) < n + 1:
        return np.nan
    tr = np.maximum(hi[1:] - lo[1:], np.maximum(np.abs(hi[1:] - cl[:-1]), np.abs(lo[1:] - cl[:-1])))
    return float(np.nanmean(tr / cl[1:]) * 100)


def swings(hi, k):
    """strict swing-high flags of the array hi (NaN neighbours -> not a swing); edges (no k neighbours) -> False."""
    n = len(hi)
    f = np.zeros(n, bool)
    for j in range(k, n - k):
        w = np.r_[hi[j - k:j], hi[j + 1:j + k + 1]]
        if np.isfinite(hi[j]) and np.all(np.isfinite(w)) and hi[j] > w.max():
            f[j] = True
    return f


N4_TOL = (("t2", 0.002), ("t5", 0.005), ("t10", 0.010))


def n4_features(b, L, p1_min, sig_min):
    """TK-863 N4: a true higher-timeframe level at L that existed before the first pivot (see the module docstring). Causal: only candles closed before the signal minute."""
    out = {}
    p1_bar0 = p1_min // 30 * 30
    anyv = {t: 0 for t, _ in N4_TOL}
    na = False
    for tfn, tf in (("4h", 240), ("1d", 1440)):
        jmax = min(p1_bar0 // tf - 1, sig_min // tf - 2)  # candle fully before P1's 30m bar, its right neighbour closed before the signal
        jmin = -((-(sig_min - 14 * 1440)) // tf)  # ceil: candle starts not earlier than 14 d before the signal
        cnt = {t: 0 for t, _ in N4_TOL}
        bad = jmin - 1 < 0
        if not bad and jmax >= jmin:
            _, _, lo, _ = b.candles(tf, jmin - 1, jmax + 2)
            if len(lo) != jmax - jmin + 3 or not np.all(np.isfinite(lo)):
                bad = True
            else:
                for j in range(1, len(lo) - 1):
                    if lo[j] < lo[j - 1] and lo[j] < lo[j + 1]:
                        for t, tol in N4_TOL:
                            if abs(lo[j] - L) / L <= tol:
                                cnt[t] += 1
        for t, _ in N4_TOL:
            out[f"n4_{tfn}_{t}"] = np.nan if bad else cnt[t]
            anyv[t] += 0 if bad else cnt[t]
        na = na or bad
    for t, _ in N4_TOL:
        out[f"n4_any_{t}"] = np.nan if na else int(anyv[t] > 0)
    return out


def feat(x, tape, cut=False):
    r = x["r"]
    base, T0 = x["base"], x["base"]
    sig_min = int(r["sig_ms"]) // 60000
    b = Bars.get(f"{x['cache']}/{x['sym']}.b42")
    if cut:
        b = b.cut(sig_min)
    srows = x["srows"]
    lvl_row = next((s for s in srows if s["role"] == "level"), None)
    L = int(lvl_row["px_e8"]) / E8 if lvl_row else np.nan
    mem = []
    for s in srows:
        if s["role"] != "touch":
            continue
        kv = dict(p.split("=") for p in s["reason"].split(";") if "=" in p)
        mem.append((int(kv["extremum_ms"]) // 60000, int(s["px_e8"]) / E8, int(kv["confirm_ms"]) // 60000))
    mem.sort()
    age = next((dict(p.split("=") for p in s["reason"].split(";") if "=" in p) for s in srows if s["role"] == "age"), {})
    out = dict(sym=x["sym"], src=x["src"], sig_ms=x["sig"], ent_ms=x["ent"], ext_ms=x["ext"], kind=r["kind"], L=L, n_mem=len(mem),
               eng_oldest_age_min=age.get("oldest_age_min", ""), eng_max_gap_min=age.get("max_gap_min", ""), eng_members=age.get("members", ""))
    if not mem or not np.isfinite(L):
        out["bad"] = "no members"
        return out
    # gate: the pivot price equals the 30m high of its bar (grid alignment)
    g = 0
    for e, p, _ in mem:
        _, _, lo30, _ = b.candles(30, e // 30, e // 30 + 1)
        g += int(len(lo30) == 1 and abs(lo30[0] - p) <= 1e-9 * max(p, 1) + 1e-12)
    out["gate_piv"] = f"{g}/{len(mem)}"
    ts = [m[0] for m in mem]
    ps = [m[1] for m in mem]
    t1, p1 = ts[0], ps[0]
    out["age_first_min"] = sig_min - t1
    out["age_last_min"] = sig_min - ts[-1]
    out["span_min"] = ts[-1] - t1
    out["gap1_min"] = ts[1] - ts[0] if len(ts) > 1 else np.nan  # first pivot -> the nearest next pivot (minutes)
    out["max_gap_min"] = max(np.diff(ts)) if len(ts) > 1 else np.nan
    oth = ps[1:]
    out["first_vs_L_pct"] = (p1 - L) / L * 100
    out["first_vs_rest_pct"] = (p1 - np.mean(oth)) / np.mean(oth) * 100 if oth else np.nan
    n30 = natr(b, 30, sig_min)
    n4 = natr(b, 240, sig_min)
    out["natr30"] = n30
    out["natr4h"] = n4
    out["first_vs_rest_natr30"] = abs(out["first_vs_rest_pct"]) / n30 if n30 and np.isfinite(n30) and oth else np.nan
    out["first_vs_L_natr30"] = abs(out["first_vs_L_pct"]) / n30 if n30 and np.isfinite(n30) else np.nan
    # the bounce between the first and the second pivot: how far price went away from L (above) and how often it came back
    if len(ts) > 1:
        a, c = ts[0], ts[1]
        seg_l, seg_h = b.l[a:c + 1], b.h[a:c + 1]
        out["bounce_peak_pct"] = (np.nanmax(seg_h) - L) / L * 100
        out["bounce_peak_natr30"] = out["bounce_peak_pct"] / n30 if n30 else np.nan
        out["undercut_pct"] = max(0.0, (L - np.nanmin(seg_l)) / L * 100)
        _, _, lo30, _ = b.candles(30, a // 30 + 3, c // 30 - 2)
        out["touches_between"] = int(np.sum(lo30 <= L * 1.003)) if len(lo30) else 0  # 30m candles back within 0.3 % of L between the two pivots
        out["bars_between"] = int(len(lo30))
    # HTF collapse / visibility
    for tfn, tf in (("1h", 60), ("4h", 240), ("1d", 1440)):
        idxs = [t // tf for t in ts]
        out[f"span_{tfn}"] = max(idxs) - min(idxs)
        out[f"ncand_{tfn}"] = len(set(idxs))
        jlast = sig_min // tf  # first not-closed candle
        jlo = max(min(idxs) - 4, jlast - 14 * 1440 // tf - 6, 0)
        _, hi, lo, _ = b.candles(tf, jlo, jlast)
        for k in (1, 2):
            sw = swings(-lo, k)

            def vis(t, p, k=k, sw=sw):
                j = t // tf - jlo
                if not (0 <= j < len(sw)) or j + k >= len(sw):
                    return np.nan  # undefined: the k right-hand candles are not closed before the signal (critic defect 3: NA, not 0)
                return int(sw[j] and abs(lo[j] - p) / p <= TAU)
            vv = [vis(t, p) for t, p in zip(ts, ps)]
            out[f"vis1_{tfn}_k{k}"] = vv[0]  # the first pivot is a confirmed TF swing low (NaN = undefined)
            out[f"visany_{tfn}_k{k}"] = np.nan if all(np.isnan(v) for v in vv) else int(any(v == 1 for v in vv))
            # one swing: all members within ±k candles of ONE confirmed swing near L
            one = 0
            for j in np.where(sw)[0]:
                jj = j + jlo
                if abs(lo[j] - L) / L <= TAU and all(jj - k <= i <= jj + k for i in idxs):
                    one = 1
                    break
            out[f"oneswing_{tfn}_k{k}"] = one
    out.update(n4_features(b, L, t1, sig_min))
    # ranges: is L inside a bigger range?  (closed 30m candles of the last h days)
    j1 = sig_min // 30
    for h in (1, 3, 7, 14):
        j0 = j1 - h * 48
        if j0 < 0:
            out[f"below_{h}d_pct"] = np.nan
            continue
        _, hi, lo, _ = b.candles(30, j0, j1)
        top, bot = np.nanmax(hi), np.nanmin(lo)
        out[f"below_{h}d_pct"] = (L - bot) / L * 100
        out[f"below_{h}d_natr4h"] = (L - bot) / L * 100 / n4 if n4 and np.isfinite(n4) else np.nan
        out[f"above_{h}d_pct"] = (top - L) / L * 100
        out[f"pos_{h}d"] = (L - bot) / (top - bot) if top > bot else np.nan
        out[f"width_{h}d_pct"] = (top - bot) / L * 100
        out[f"width_{h}d_natr4h"] = (top - bot) / L * 100 / n4 if n4 and np.isfinite(n4) else np.nan
        _, _, _, cl = b.candles(30, j0 - 1, j1)
        out[f"ret_{h}d_pct"] = (cl[-1] / cl[0] - 1) * 100 if len(cl) > 1 and cl[0] > 0 and np.isfinite(cl[0]) and np.isfinite(cl[-1]) else np.nan  # drift into the level over h days
    # 14d of history actually available
    out["hist_days"] = round(sig_min / 1440, 1)
    out["first_t1_utc"] = dt.datetime.fromtimestamp((base + t1 * 60000) / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M")
    out["_piv"] = [[base + t * 60000, p] for t, p, _ in mem]
    out["_T0"] = base
    return out


def main(out_csv, out_json=None):
    idx = json.load(open(IDX))
    c = {k: n for n, k in enumerate(idx["cols"])}
    page = {(t[c["sym"]], t[c["entry_ms"]]): t for t in idx["trades"]}
    items = []
    for w, t0, lo, hi, cache in WIN:
        items += load_run(f"{ROOT}/hist/{w}/b25", t0, lo, hi, cache, w)
    fwd = sorted(os.listdir(f"{ROOT}/fwd"))
    wdir = [d for d in fwd if d.startswith("w-")][-1]
    D = wdir[2:]
    nxt = day_of(ms(D) + 86400000)
    cache_fwd = f"/data/p42-tk803/{wdir}/n2/cache"
    items += load_run(f"{ROOT}/fwd/{wdir}/b25", FWD_T0, FWD_LO, D, cache_fwd, "fwd")
    if os.path.exists(f"{ROOT}/live/short-trades.csv"):
        items += load_run(f"{ROOT}/live", FWD_T0, nxt, "2099-12-31", "/data/tk855/bot/cache", "live")
    rows, piv, miss = [], {}, 0
    for x in items:
        key = (x["sym"], x["ent"])
        pg = page.get(key)
        if pg is None:
            miss += 1
            continue
        f = feat(x, pg)
        g2 = feat(x, pg, cut=True)  # look-ahead gate: the same features from bars truncated at the signal minute
        bad = [k for k, v in f.items() if k in g2 and not (v == g2[k] or (isinstance(v, float) and np.isnan(v) and isinstance(g2[k], float) and np.isnan(g2[k])))]
        f["gate_causal"] = "ok" if not bad and set(f) == set(g2) else "DIFF:" + ",".join(bad[:5])
        f["i"] = pg[c["i"]]
        f["pnl5"] = pg[c["pnl"]] * 5  # engine $ at the 500 $ nominal × 5 = lev 5 (2 500 $ position)
        f["mfe5"] = pg[c["mfe"]] * 5
        f["mae5"] = pg[c["mae"]] * 5
        f["lots"] = pg[c["lots"]]
        f["live"] = pg[c["live"]]
        f["entry_px"] = pg[c["entry_px"]]
        if "_piv" in f:
            piv[f["i"]] = dict(sym=f["sym"], L=f["L"], piv=f.pop("_piv"), T0=f.pop("_T0"), sig=f["sig_ms"], ent=f["ent_ms"], ext=f["ext_ms"], kind=f["kind"])
        rows.append(f)
    sys.stderr.write(f"items {len(items)}, matched {len(rows)}, not on page {miss}, page rows {len(idx['trades'])}\n")
    keys = []
    for f in rows:
        for k in f:
            if k not in keys:
                keys.append(k)
    with open(out_csv, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=keys)
        w.writeheader()
        w.writerows(rows)
    if out_json:
        json.dump(piv, open(out_json, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:])
