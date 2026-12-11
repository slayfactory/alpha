"""TK-991: loader of the 616 stored trades (K0N + e / K5N + e of TK-985 stage 1b) + their level setup + the 1-s tape; scenario detectors (pure numpy, planted-tested).

Inputs (srv): the ev_tape output dir (`meta.jsonl` + `<id>.npz`, `ev_tape.py <p3 run> <dir>`), the p3 run root (`<w>/<cell>/short-setup.csv`), the TK-985 code dir (`ev_tape.WINDOWS`, `ev_cf`, `ev_twin`),
env `TK985_CODE` (default /data/tk985/code-s1b-a3). Prices are e8 integers in the stores; here floats. Time = absolute ms; bar k covers [(b0 + k) * 1000, (b0 + k + 1) * 1000).
"""
from __future__ import annotations

import csv
import json
import os
import re
import sys

import numpy as np

TK985 = os.environ.get("TK985_CODE", "/data/tk985/code-s1b-a3")
if TK985 not in sys.path:
    sys.path.insert(0, TK985)

CELL = {"both": "x_e25_cn", "K0N": "x_e25_cn", "K5N": "k5n_e25"}
ZONE = 0.001                                 # «zone of the cascade, within 0,1 %» (owner)
G_PRIMARY = 5.0                              # bps: the engine's pierce-tolerance cap (levels.rs `pierce_tol`: 1 tick if <= 0,05 % of the price)


class Trade:
    """one stored trade + its setup + its tape (lazy)."""

    def __init__(self, meta: dict, setup: dict, tape_dir: str):
        self.m = meta
        self.id, self.line, self.cl, self.w, self.sym = meta["id"], meta["line"], meta["cl"], meta["w"], meta["sym"]
        self.sig, self.ent, self.ext, self.kind, self.mo, self.period = meta["sig"], meta["ent"], meta["ext"], meta["kind"], meta["mo"], meta["period"]
        self.pnl = float(meta["pnl"])
        self.ent_px = float(meta["ent_px"])
        self.b0, self.n = int(meta["b0"]), int(meta["n"])
        self.L = float(setup["L"])                                   # near pivot = the level price (short side: the highest of the lows)
        self.members = setup["members"]                              # [(price, extremum_abs_ms, confirm_abs_ms)] sorted by extremum time
        self.tick = float(setup["tick"])
        self.E = float(setup.get("E", self.L * 1.0025))                 # the entry zone far edge = L x (1 + dmax 25 bps) (`zone_entry`)
        self.e_bps = (self.ent_px / 1e8 / self.L - 1.0) * 1e4
        self.grp = "above" if self.e_bps > ZONE * 1e4 else ("inside" if self.e_bps >= 0 else "below")
        self.P_cur = self.members[-1][0]
        self.P_prev = self.members[-2][0] if len(self.members) >= 2 else None
        self.far = min(p for p, _, _ in self.members)
        self._tape_dir = tape_dir
        self._z = None
        self._px = None

    @property
    def px(self) -> dict:
        if self._px is None:
            self._px = {k: self.z[k].astype(np.float64) / 1e8 for k in ("hi", "lo", "first", "last")}
        return self._px

    @property
    def z(self):
        if self._z is None:
            z = np.load(f"{self._tape_dir}/{self.id}.npz")
            self._z = {k: z[k] for k in ("hi", "lo", "first", "last", "cnt", "xp", "xt")}
        return self._z

    @property
    def ke(self) -> int:
        return int(self.ent // 1000 - self.b0)

    @property
    def i0(self) -> int:
        """first bar a detector may read: the bar AFTER the entry second (a low inside the entry second can precede the fill); with the tick fix (`apply_tickfix`) the entry bar itself, holding only the prints strictly after the fill."""
        return self.ke if getattr(self, "tickfix", False) else self.ke + 1

    @property
    def xe(self) -> int:
        return int(self.ext // 1000 - self.b0)

    def natr(self) -> float:
        """mean true range of the 30 one-minute blocks (60 s from b0 = 30 min before the signal second) / price; the tape starts exactly 30 min before the signal."""
        z = self.z
        hi, lo, last = z["hi"].astype(float), z["lo"].astype(float), z["last"].astype(float)
        trs, prev = [], None
        for k in range(30):
            a, b = 60 * k, 60 * k + 60
            h, l_, c = hi[a:b].max(), lo[a:b].min(), last[b - 1]
            trs.append(max(h - l_, abs(h - prev), abs(l_ - prev)) if prev is not None else h - l_)
            prev = c
        return float(np.mean(trs) / last[1799])


def read_setups(root: str, w: str, cell: str, b_ms: int) -> dict:
    """(sym, level, sig_abs) -> dict(L, members, tick); the active-version members = `touch` rows (price, extremum_ms, confirm_ms), window-relative ms + b_ms."""
    out: dict = {}
    for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-setup.csv", encoding="utf-8")):
        k = (r["sym"], int(r["level"]), b_ms + int(r["sig_ms"]))
        d = out.setdefault(k, dict(members=[]))
        role = r["role"]
        if role == "zone_near":
            d["L"] = int(r["px_e8"]) / 1e8
        elif role == "touch" and "member of the active version" in r["reason"]:
            ex = int(re.search(r"extremum_ms=(\d+)", r["reason"]).group(1))
            cf = int(re.search(r"confirm_ms=(\d+)", r["reason"]).group(1))
            d["members"].append((int(r["px_e8"]) / 1e8, b_ms + ex, b_ms + cf))
        elif role == "zone_entry":
            d["E"] = int(r["px_e8"]) / 1e8
        elif role == "tick":
            d["tick"] = int(re.search(r"tick_e8=(\d+)", r["reason"]).group(1)) / 1e8
    for d in out.values():
        d["members"].sort(key=lambda m: m[1])
    return out


def apply_tickfix(trades: list, fix: dict) -> int:
    """round 2 item 1: replace the entry bar of each trade by the prints STRICTLY AFTER the fill inside the entry second (`entry_sec.py` json); no prints after the fill = a neutral bar at the last print at or before the fill."""
    n = 0
    for t in trades:
        f = fix.get(t.id)
        if f is None:
            continue
        a, b = f.get("after"), f.get("before")
        neutral = b[3] if b else t.ent_px / 1e8
        lo, hi, fi, la = (a[0], a[1], a[2], a[3]) if a else (neutral, neutral, neutral, neutral)
        px, ke = t.px, t.ke
        px["lo"][ke], px["hi"][ke], px["first"][ke], px["last"][ke] = lo, hi, fi, la
        t.tickfix = True
        n += 1
    return n


def load_trades(root: str, tape_dir: str) -> list[Trade]:
    import ev_tape as T
    metas = [json.loads(ln) for ln in open(f"{tape_dir}/meta.jsonl", encoding="utf-8")]
    metas = [m for m in metas if m.get("n", 0) > 0 and not m.get("iso")]
    cache: dict = {}
    out = []
    for m in metas:
        cell = CELL[m["line"]]
        key = (m["w"], cell)
        if key not in cache:
            cache[key] = read_setups(root, m["w"], cell, T.ms_of(T.WINDOWS[m["w"]][0]))
        s = cache[key].get((m["sym"], int(m["level"]), int(m["sig"])))
        if s is None or not s["members"] or "L" not in s:
            raise SystemExit(f"no setup for {m['id']} {m['w']} {cell}")
        out.append(Trade(m, s, tape_dir))
    if os.environ.get("TK991_TICKFIX"):
        apply_tickfix(out, json.load(open(os.environ["TK991_TICKFIX"], encoding="utf-8")))
    return out


# ───────────────────────────── scenario detectors (pure, tested with planted bars) ─────────────────────────────

def stab_return(lo: np.ndarray, last: np.ndarray, i0: int, i1: int, line: float, g: float):
    """kinds 1 / 2: a pierce of `line` (1-s low <= line x (1 - g)) and a later (or same-bar) 1-s close >= line x (1 + g); bars i0 .. i1 - 1.
    returns (arm_bar, fire_bar) of the FIRST arm that reaches a fire (the first arm always does if any fire exists, since the fire only needs close >= line x (1 + g) at or after the arm), else None."""
    if i1 <= i0:
        return None
    arm_hit = np.flatnonzero(lo[i0:i1] <= line * (1.0 - g))
    if len(arm_hit) == 0:
        return None
    a = i0 + int(arm_hit[0])
    fire_hit = np.flatnonzero(last[a:i1] >= line * (1.0 + g))
    if len(fire_hit) == 0:
        return None
    return a, a + int(fire_hit[0])


def zone_bounce(lo: np.ndarray, last: np.ndarray, i0: int, i1: int, L: float, g: float, zone: float = ZONE, p0: int | None = None):
    """kind 3: the price enters the zone [L, L x (1 + zone)] (1-s low <= edge x (1 - g), edge = L x (1 + zone)) WITHOUT a pierce of L (no low <= L x (1 - g) from i0 to the fire bar included)
    and a 1-s close >= edge x (1 + g) follows (or the same bar). returns (arm_bar, fire_bar) or None."""
    if i1 <= i0:
        return None
    edge = L * (1.0 + zone)
    arm_hit = np.flatnonzero(lo[i0:i1] <= edge * (1.0 - g))
    if len(arm_hit) == 0:
        return None
    a = i0 + int(arm_hit[0])
    fire_hit = np.flatnonzero(last[a:i1] >= edge * (1.0 + g))
    if len(fire_hit) == 0:
        return None
    f = a + int(fire_hit[0])
    if (lo[(i0 if p0 is None else p0):f + 1] <= L * (1.0 - g)).any():
        return None
    return a, f


def scenarios(t: Trade, g_bps: float | None = None, g_natr: float | None = None, natr: float | None = None) -> dict:
    """K1 / K2 / K3 / ANY for one trade: {name: (arm_bar, fire_bar)}; bars of the open life [entry second, exit second); guard = g_bps, or g_natr x NATR(entry) in price share."""
    if g_natr is not None:
        g = g_natr * (natr if natr is not None else t.natr())
    else:
        g = (G_PRIMARY if g_bps is None else g_bps) / 1e4
    lo, last = t.px["lo"], t.px["last"]
    i0, i1 = t.i0, t.xe
    out = {}
    if t.P_prev is not None:
        r = stab_return(lo, last, i0, i1, t.P_prev, g)
        if r:
            out["K1"] = r
    r = stab_return(lo, last, i0, i1, t.P_cur, g)
    if r:
        out["K2"] = r
    r = zone_bounce(lo, last, i0, i1, t.L, g)
    if r:
        out["K3"] = r
    if out:
        out["ANY"] = min(out.values(), key=lambda x: x[1])
    return out


# ───────────────────────────── first-passage MODEL of a short position (the re-entry result, and the base on the original entries) ─────────────────────────────

FEE_TAKER, FEE_MAKER, SLIP = 3.15, 1.26, 1.0          # bps (TK-960 fees column: taker 3,15 / maker 1,26; engine slip 1 bp on market fills)
STOP_PCT = 0.025                                         # the engine hard stop `s_pm` 2500 = fill x 1,025
RF = 0.002                                               # the engine return exit `rt_f_pm` 200 = L x (1 + 20 bps) of the cell x_e25_cn / k5n_e25
BIG = 1 << 60


def _first(mask) -> int:
    w = np.flatnonzero(mask)
    return int(w[0]) if len(w) else BIG


def first_passage(hi, lo, first, last, k: int, f_raw: float, L: float, g: float, natr: float, slip_in: float = SLIP, horizon: int = 3600, armed: bool = False) -> dict:
    """a short opened in bar k at f_raw (fill = f_raw x (1 - slip_in bp)); path from bar k + 1 on, adverse first on a tie: stop = fill x 1,025 (+ 1 bp) · return exit = a close >= L x (1 + RF) once the price has
    stabbed L x (1 - g) (armed) · take = low <= fill x (1 - natr) (maker) · time = the close of the last bar of the window. Fees taker in, maker on the take, taker otherwise. class: stop / win (net > 0) / small."""
    n = len(lo)
    tend = min(n, k + 1 + horizon)
    F = f_raw * (1.0 - slip_in / 1e4)
    Lg = L * (1.0 - g)
    if tend <= k + 1:
        return dict(cut=True, outcome="none", cls="none", r_bps=0.0, r_pct=0.0, hold=0, fill=F)
    h, l_, c = hi[k + 1:tend], lo[k + 1:tend], last[k + 1:tend]
    arm_i = -1 if armed else _first(l_ <= Lg)
    i_stop, i_take = _first(h >= F * (1.0 + STOP_PCT)), _first(l_ <= F * (1.0 - natr))
    cm = c >= L * (1.0 + RF)
    if arm_i == BIG:
        i_ret = BIG
    else:
        i_ret = _first(cm & (np.arange(len(c)) >= max(arm_i, 0)))
    i = min(i_stop, i_ret, i_take)
    if i == BIG:
        out, X, fee, idx = "time", float(last[tend - 1]) * (1.0 + SLIP / 1e4), FEE_TAKER, tend - 1 - k
    elif i == i_stop:
        out, X, fee, idx = "stop", F * (1.0 + STOP_PCT) * (1.0 + SLIP / 1e4), FEE_TAKER, i + 1
    elif i == i_ret:
        out, X, fee, idx = "return", float(c[i]) * (1.0 + SLIP / 1e4), FEE_TAKER, i + 1
    else:
        out, X, fee, idx = "take", F * (1.0 - natr), FEE_MAKER, i + 1
    r_bps = (F - X) / F * 1e4 - FEE_TAKER - fee
    cls = "stop" if out == "stop" else ("win" if r_bps > 0 else "small")
    return dict(cut=bool(out == "time" and k + 1 + horizon > n), outcome=out, cls=cls, r_bps=r_bps, r_pct=r_bps / 100.0, hold=int(idx), fill=F)


def reentry_break(hi, lo, first, last, j: int, L: float, g: float, natr: float, horizon: int = 3600) -> dict:
    """«другой вход» (second confirmed break, TK-990): after a decision at the END of bar j the first fresh cross below Lg = L x (1 - g) (low <= Lg, previous close > Lg) in bars j + 1 .. j + horizon;
    fill at Lg (gap: the first price of the bar), then `first_passage` (armed: the fill is the stab)."""
    n = len(lo)
    end = min(n, j + 1 + horizon)
    Lg = L * (1.0 - g)
    if end <= j + 1:
        return dict(filled=False, cut=True)
    cross = np.flatnonzero((lo[j + 1:end] <= Lg) & (last[j:end - 1] > Lg))
    if len(cross) == 0:
        return dict(filled=False, cut=bool(j + 1 + horizon > n))
    k = j + 1 + int(cross[0])
    f_raw = Lg if first[k] > Lg else float(first[k])
    r = first_passage(hi, lo, first, last, k, f_raw, L, g, natr, armed=True, horizon=horizon)
    return dict(r, filled=True, k=k, delay=k - j, f_raw=f_raw)


def reentry_engine(hi, lo, first, last, j: int, i0: int, L: float, E: float, g: float, natr: float, horizon: int = 3600) -> dict:
    """the engine's OWN entry rule on the SAME level (zn / В-235): after a decision at the end of bar j a fresh approach to the entry line E = L x (1 + dmax) from above (previous close > E, low <= E) within
    `horizon`, only while the level is alive (no low <= L x (1 - g) from the entry bar i0 to the fill bar included); fill at E (gap: the first price), then `first_passage` (armed after a stab)."""
    n = len(lo)
    end = min(n, j + 1 + horizon)
    Lg = L * (1.0 - g)
    if end <= j + 1:
        return dict(filled=False, cut=True)
    cross = np.flatnonzero((lo[j + 1:end] <= E) & (last[j:end - 1] > E))
    if len(cross) == 0:
        return dict(filled=False, cut=bool(j + 1 + horizon > n))
    k = j + 1 + int(cross[0])
    if (lo[i0:k + 1] <= Lg).any():
        return dict(filled=False, dead=True, cut=False)
    f_raw = E if first[k] > E else float(first[k])
    r = first_passage(hi, lo, first, last, k, f_raw, L, g, natr, armed=False, horizon=horizon)
    return dict(r, filled=True, k=k, delay=k - j, f_raw=f_raw)
