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
        self.P_cur = self.members[-1][0]
        self.P_prev = self.members[-2][0] if len(self.members) >= 2 else None
        self.far = min(p for p, _, _ in self.members)
        self._tape_dir = tape_dir
        self._z = None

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
        elif role == "tick":
            d["tick"] = int(re.search(r"tick_e8=(\d+)", r["reason"]).group(1)) / 1e8
    for d in out.values():
        d["members"].sort(key=lambda m: m[1])
    return out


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


def zone_bounce(lo: np.ndarray, last: np.ndarray, i0: int, i1: int, L: float, g: float, zone: float = ZONE):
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
    if (lo[i0:f + 1] <= L * (1.0 - g)).any():
        return None
    return a, f


def scenarios(t: Trade, g_bps: float | None = None, g_natr: float | None = None, natr: float | None = None) -> dict:
    """K1 / K2 / K3 / ANY for one trade: {name: (arm_bar, fire_bar)}; bars of the open life [entry second, exit second); guard = g_bps, or g_natr x NATR(entry) in price share."""
    if g_natr is not None:
        g = g_natr * (natr if natr is not None else t.natr())
    else:
        g = (G_PRIMARY if g_bps is None else g_bps) / 1e4
    z = t.z
    lo, last = z["lo"].astype(float) / 1e8, z["last"].astype(float) / 1e8
    i0, i1 = t.ke, t.xe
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
