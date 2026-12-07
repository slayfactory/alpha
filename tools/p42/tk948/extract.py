#!/usr/bin/env python3
"""TK-948 step 1 (srv, read-only): one row per base trade (K0 = c0, K5N = c5n; 2025 y01…y12, 2026 m01…n1 + fwd) with the mechanics of the trade —
exit path from the order log, both lots, and the tick path (MFE / MAE) from the engine tick stores. No engine run.

  /data/tk592/venv/bin/python -I extract.py <runs root> <tk906 trades.csv> <out.csv> [procs=6]

Runs: <root>/y25/<w>/<cell>, <root>/y26/<w>/<cell> (TK-928 batch, --keep-orders; c0 / c5n byte-equal to the TK-936 gate). Owned entry days as tk906/causes.py.
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L. Short: favourable = price down.
Ticks: 2025 /data/tk904/w/ticks, 2026 /data/p42-tk599/tick-store (`.tk` v2, src/breakout/store.rs: header 96 B, block A zstd = first px i64, GCD u64,
varints zigzag(Δpx / GCD), (Δoff << 1 | bm)). Prices ×1e8, off = ms from 00:00 UTC of the file day.
"""
import collections
import csv
import datetime as dt
import multiprocessing as mp
import os
import struct
import sys

import numpy as np
import zstandard

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402  (tk906/causes.py copied beside: W25, W26, ms, day_of)

DAY = 86_400_000
BASES = (("K0", "c0"), ("K5N", "c5n"))
TS = {"2025": "/data/tk904/w/ticks", "2026": "/data/p42-tk599/tick-store"}
POST = 3_600_000  # after-exit look: 60 min
_DZ = zstandard.ZstdDecompressor()


def read_tk(path):
    """→ (off ms from the file day int64, px e8 int64, bm bool = buyer is the maker, i.e. a seller-aggressor) or None."""
    try:
        b = open(path, "rb").read()
    except OSError:
        return None
    if b[:4] != b"TK42":
        return None
    n = struct.unpack_from("<I", b, 28)[0]
    raw_a, comp_a = struct.unpack_from("<II", b, 64)
    a = _DZ.decompress(b[96:96 + comp_a], max_output_size=raw_a)
    first, g = struct.unpack_from("<qQ", a, 0)
    v = np.frombuffer(a, np.uint8, offset=16)
    term = v < 0x80
    ends = np.flatnonzero(term)
    starts = np.concatenate([[0], ends[:-1] + 1])
    pos = np.arange(len(v)) - np.repeat(starts, ends - starts + 1)
    val = (v & 0x7F).astype(np.uint64) << (7 * pos).astype(np.uint64)
    vals = np.add.reduceat(val, starts)
    assert len(vals) == 2 * n, path
    z, w = vals[0::2], vals[1::2]
    d = (z >> np.uint64(1)).astype(np.int64) ^ -((z & np.uint64(1)).astype(np.int64))
    px = first + np.cumsum(d) * int(g)  # the first delta is 0 by construction (prev = first)
    off = np.cumsum((w >> np.uint64(1)).astype(np.int64))
    return off, px, (w & np.uint64(1)).astype(bool)


class Ticks:
    def __init__(self, root):
        self.root, self.c = root, {}

    def span(self, sym, a, b):
        """ticks of sym with a ≤ t ≤ b (absolute ms) → (t, px)."""
        return self.span3(sym, a, b)[:2]

    def span3(self, sym, a, b):
        """ticks of sym with a ≤ t ≤ b (absolute ms) → (t, px, bm)."""
        ts, ps, bs = [], [], []
        d0 = a // DAY
        for d in range(d0, b // DAY + 1):
            k = (sym, d)
            if k not in self.c:
                if len(self.c) > 6:
                    self.c.pop(next(iter(self.c)))
                day = dt.datetime.fromtimestamp(d * 86400, dt.timezone.utc).date().isoformat()
                r = read_tk(f"{self.root}/{sym}/{sym}-{day}.tk")
                self.c[k] = None if r is None else (r[0] + d * DAY, r[1], r[2])
            r = self.c[k]
            if r is None:
                continue
            t, p, bm = r
            i, j = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "right")
            ts.append(t[i:j])
            ps.append(p[i:j])
            bs.append(bm[i:j])
        if not ts:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0, bool)
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(bs)


def orders(d):
    """(sym, level, sig_ms) → per lot: events list (role, event, ms, px, note)."""
    o = collections.defaultdict(lambda: collections.defaultdict(list))
    for r in csv.DictReader(open(f"{d}/short-orders.csv")):
        if r["role"].startswith("take") and r["event"] != "fill":
            continue
        o[(r["sym"], r["level"], r["sig_ms"])][r["lot"]].append((r["role"], r["event"], int(r["ms"]), int(r["px_e8"] or 0), r["note"]))
    return o


def lot_path(ev):
    """order-log milestones of one lot (ms relative to the window T0)."""
    m = dict(touch=None, tk1=None, tk1px=None, ntk=0, trail=None, rtlvl=None, exit=None, xpx=None, xrole=None, stop=None, e2=None, e2px=None, e2why="")
    for role, e, ms, px, note in ev:
        if role == "rt" and e == "place" and note == "touched" and m["touch"] is None:
            m["touch"] = ms
        elif role == "take1" and e == "fill":
            m["tk1"] = ms
        if role.startswith("take") and e == "fill":
            m["ntk"] += 1
        if role == "stop" and e == "place":
            m["stop"] = px
        if role == "stop" and e == "reprice" and note == "trail" and m["trail"] is None:
            m["trail"] = ms
        if role == "rt" and e == "reprice" and m["rtlvl"] is None:
            m["rtlvl"] = ms
        if role in ("rt", "stop") and e == "fill":
            m["exit"], m["xpx"], m["xrole"] = ms, px, role
        if role == "e2" and e == "fill":
            m["e2"], m["e2px"] = ms, px
        if role == "e2" and e == "cancel":
            m["e2why"] = note.split(":")[0]
    return m


def tk1_px(d):
    """(sym, level, sig_ms) → take1 price of lot 0 (placed)."""
    out = {}
    for r in csv.DictReader(open(f"{d}/short-orders.csv")):
        if r["role"] == "take1" and r["event"] == "place" and r["lot"] == "0":
            out.setdefault((r["sym"], r["level"], r["sig_ms"]), int(r["px_e8"]))
    return out


def window(task):
    root, year, w, t0, lo, hi = task
    base = causes.ms(t0)
    sub = "y25" if year == "2025" else "y26"
    tk = Ticks(TS[year])
    rows = []
    for b, cell in BASES:
        d = f"{root}/{sub}/{w}/{cell}"
        lvl = {(r["sym"], r["sig_ms"]): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/short-setup.csv")) if r["role"] == "level"}
        lots = {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{d}/short-lots.csv"))}
        od = orders(d)
        t1 = tk1_px(d)
        for r in csv.DictReader(open(f"{d}/short-trades.csv")):
            ent = base + int(r["entry_ms"])
            day = causes.day_of(ent)
            if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                continue
            k = (r["sym"], r["level"], r["sig_ms"])
            ext = base + int(r["exit_ms"])
            lp = lvl[(r["sym"], r["sig_ms"])]
            ep = int(r["entry_px_e8"])
            lt = lots.get(k, {})
            L0 = lot_path(od[k]["0"])
            L1 = lot_path(od[k].get("1", []))
            e2 = L1["e2"] if L1["e2"] is not None else L0["e2"]
            e2px = L1["e2px"] if L1["e2px"] is not None else L0["e2px"]
            rel = lambda x: "" if x is None else round((base + x - ent) / 1000, 3)  # noqa: E731
            # tick path
            t, p = tk.span(r["sym"], ent, ext + POST)
            inn = t <= ext
            ti, pi = t[inn], p[inn]
            tp, pp = t[~inn], p[~inn]
            xpx = L0["xpx"] or ep
            row = dict(year=year, base=b, w=w, sym=r["sym"], level=r["level"], sig_abs=base + int(r["sig_ms"]), ent=ent, ext=ext, day=day, kind=r["kind"],
                       takes=int(r["takes"]), pnl=float(r["net"]) * 5, gross=float(r["gross"]) * 5, fees=float(r["fees"]) * 5, funding=float(r["funding"]) * 5,
                       lot2=lt.get("lot2", ""), kind1=lt.get("kind1", ""), kind2=lt.get("kind2", ""),
                       net1=float(lt["net1"]) * 5 if lt.get("net1") else "", net2=float(lt["net2"]) * 5 if lt.get("net2") else "",
                       lvl_px=lp, ent_px=ep, dist_bps=1e4 * (ep / lp - 1), e2_s=rel(e2), e2_bps=1e4 * (e2px / lp - 1) if e2px else "", e2why=L1["e2why"] or L0["e2why"],
                       tk1_bps=1e4 * (1 - t1[k] / ep) if k in t1 else "", stop_bps=1e4 * (L0["stop"] / ep - 1) if L0["stop"] else "",
                       touch_s=rel(L0["touch"]), tk1_s=rel(L0["tk1"]), ntk0=L0["ntk"], ntk1=L1["ntk"], trail_s=rel(L0["trail"]), rtlvl_s=rel(L0["rtlvl"]),
                       xrole=L0["xrole"] or "", xpx=xpx, x_bps_lvl=1e4 * (xpx / lp - 1), hold_s=(ext - ent) / 1000, nt=len(ti))
            if len(ti):
                i_lo, i_hi = int(np.argmin(pi)), int(np.argmax(pi))
                row.update(mfe_bps=1e4 * (1 - pi[i_lo] / ep), mae_bps=1e4 * (pi[i_hi] / ep - 1), t_mfe_s=(ti[i_lo] - ent) / 1000, t_mae_s=(ti[i_hi] - ent) / 1000,
                           beyond_bps=1e4 * (1 - pi[i_lo] / lp))
                if L0["touch"] is not None:
                    pre = ti <= base + L0["touch"]
                    row["mae_pre_touch_bps"] = 1e4 * (pi[pre].max() / ep - 1) if pre.any() else 0.0
            if len(pp):
                row.update(post_min_bps=1e4 * (1 - pp.min() / xpx), post_max_bps=1e4 * (pp.max() / xpx - 1),
                           post_lvl_bps=1e4 * (1 - pp.min() / lp), post_tk1=int(k in t1 and pp.min() < t1[k]),
                           post_stop=int(L0["stop"] is not None and pp.max() >= L0["stop"]))
            rows.append(row)
    return rows


COLS = ["year", "base", "w", "sym", "level", "sig_abs", "ent", "ext", "day", "kind", "takes", "pnl", "gross", "fees", "funding", "lot2", "kind1", "kind2", "net1", "net2",
        "lvl_px", "ent_px", "dist_bps", "e2_s", "e2_bps", "e2why", "tk1_bps", "stop_bps", "touch_s", "tk1_s", "ntk0", "ntk1", "trail_s", "rtlvl_s", "xrole", "xpx", "x_bps_lvl",
        "hold_s", "nt", "mfe_bps", "mae_bps", "t_mfe_s", "t_mae_s", "beyond_bps", "mae_pre_touch_bps", "post_min_bps", "post_max_bps", "post_lvl_bps", "post_tk1", "post_stop",
        "age_d", "hour4", "natr30", "l685_n", "h3", "m3", "btc24"]


def main():
    root, p906, out = sys.argv[1:4]
    procs = int(sys.argv[4]) if len(sys.argv) > 4 else 6
    tasks = [(root, "2025", *w) for w in causes.W25] + [(root, "2026", *w) for w in causes.W26]
    with mp.Pool(procs) as pool:
        rows = [x for rs in pool.map(window, tasks) for x in rs]
    cm = {"c0": "K0", "c5n": "K5N"}
    j = {(cm[r["cell"]], r["sym"], int(r["ent"])): r for r in csv.DictReader(open(p906)) if r["cell"] in cm}
    miss = 0
    for r in rows:
        x = j.get((r["base"], r["sym"], r["ent"]))
        if x is None:
            miss += 1
            continue
        for c in ("age_d", "hour4", "natr30", "l685_n", "h3", "m3", "btc24"):
            r[c] = x[c]
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, COLS)
        wr.writeheader()
        wr.writerows(rows)
    s = collections.defaultdict(lambda: [0, 0.0, 0, 0.0, 0])
    for r in rows:
        a = s[(r["base"], r["year"])]
        a[0] += 1
        a[1] += r["pnl"]
        if r["kind"] != "stop" and r["pnl"] <= 0:
            a[2] += 1
            a[3] += r["pnl"]
        a[4] += r["nt"] == 0
    for k, a in sorted(s.items()):
        print(f"{k}: trades {a[0]}, Σ {a[1]:+.2f}, small {a[2]} · {a[3]:+.2f}, no ticks {a[4]}")
    print(f"tk906 join miss {miss}")


if __name__ == "__main__":
    main()
