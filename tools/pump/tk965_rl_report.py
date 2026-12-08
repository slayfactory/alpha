#!/usr/bin/env python3
"""TK-965 RL report (PS-1258 §7-§8, PS-1251 §8 / §8a, amendments 9 / 9a / 10 / 11a) from the `alpha pump rl2` outputs.

Usage (srv, one core, nice 19; the report reads sessions.csv / stream_fills.csv / stream_hourly.csv / usage.csv per arm):
    nice -n 19 python3 tk965_rl_report.py <out_dir> [--v2 <out_dir2>] [--w0 2026-11-28T22:00] [--w1 2026-12-03T08:00]
        [--out <out_dir>/report.md] [--nb 10000] [--thirds t1,t2] [--p99-adverse-bps X]
Arms looked up under <out_dir>/<arm>/: rl_<seed>, pl_<seed> (seeds 965..969), hold, long, short, mom, mr, gm, gm_pl, rnd_<k>.
The v2 set (amendment 10, second RL arm) falls back to <out_dir> for the state-free rules (hold / long / short / mom / mr).
The verdict rule is applied mechanically; condition (7) needs the hand audit (top-50 trades are listed), the critic reads
the result before any word «works» / «does not work».

A run still going (`alpha pump rl2` appends and flushes the immortal stream's fills, the hourly rows, rounds.csv, calib.csv, usage.csv and a
running snapshot live_stats.csv at every update round) is read with `--partial`: clock covered, per RL arm the stream so far, the running
snapshot and the calibration; no session means and none of the verdict conditions (a session finishes at W end).

Conventions (stated in the report as well):
 * trade = flat -> flat (or a flip) of the immortal stream, P&L = Σ fill P&L (fees included); funding is booked per session, not per
   fill, so it is a separate line; a flipping fill goes to the trade it closes;
 * hourly P&L = change of the stream's marked equity per hour from stream_hourly.csv (hours without a decision point carry the
   last value), the last point = the stream's total; Sharpe = mean / sd of that series (not annualised);
 * bootstrap: central interval, «90 %» = [5 %, 95 %], «95 %» = [2.5 %, 97.5 %]; the lower endpoint is the bound (the one-sided
   percentile is printed next to it).
"""
from __future__ import annotations

import argparse
import csv
import math
import os
import sys
import warnings
from datetime import datetime, timezone

import numpy as np

H = 3_600_000_000_000
NAN = float("nan")
KINDS = ["market", "limit", "stop", "take", "liquidation", "death", "end", "funding"]
SEEDS = [965, 966, 967, 968, 969]
RULES = ["hold", "long", "short", "mom", "mr", "gm", "gm_pl"]
STATE_FREE = ["hold", "long", "short", "mom", "mr"]
THIRDS = ["rise", "top", "rebound"]
MIN_BLOCKS = 8  # engineering guard (assigned, not measured): fewer blocks than this make a block bootstrap meaningless; FIGHT W has 106 / 27
PROTO_W0, PROTO_W1 = "2026-11-28T22:00", "2026-12-03T08:00"
PROTO_THIRDS = ("2026-11-30T13:20", "2026-12-02T00:40")

# ── grids mirrored from src/pump/policy.rs (the test compares them with the Rust source) ──
BOUND_USD = 5000.0
EXPO_GRID = [-1.0, -0.75, -0.5, -0.375, -0.25, -0.1875, -0.125, -0.0625, -0.03125, -0.015625, 0.0, 0.015625,
             0.03125, 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5, 0.75, 1.0]
DELTA_GRID = [0.02, 0.05, 0.1, 0.2, 0.35, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0]
DIST_GRID = [0.1, 0.2, 0.35, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0]
LEV_GRID = [1, 2, 3, 5, 10, 20]
DIMS = [21, 13, 6, 26, 26]
EXEC_KEEP = 12
DIM_NAMES = ["exposure", "execution", "leverage", "stop", "take"]


# ───────────────────────────── helpers ─────────────────────────────

def iso_ns(s: str) -> int:
    return int(datetime.strptime(s, "%Y-%m-%dT%H:%M").replace(tzinfo=timezone.utc).timestamp()) * 10**9


def fmt_t(ns: float, sec: bool = False) -> str:
    d = datetime.fromtimestamp(ns / 1e9, tz=timezone.utc)
    return d.strftime("%d.%m %H:%M:%S" if sec else "%d.%m %H:%M")


def fm(x: float, d: int | None = None) -> str:
    """Money / number with a sign; adaptive decimals."""
    if x is None or not np.isfinite(x):
        return "n/a"
    if d is None:
        d = 0 if abs(x) >= 1000 else 2
    return f"{x:+,.{d}f}"


def fn(x: float, d: int = 2) -> str:
    return "n/a" if x is None or not np.isfinite(x) else f"{x:,.{d}f}"


def fp(x: float, d: int = 1) -> str:
    return "n/a" if x is None or not np.isfinite(x) else f"{x:.{d}f} %"


def nusd(n: float, s: float) -> str:
    nn = f"{n:.0f}" if abs(n - round(n)) < 1e-9 else f"{n:.1f}"
    return f"{nn} · {fm(s)}"


def tf(b: bool | None) -> str:
    return "n/a" if b is None else ("TRUE" if b else "FALSE")


def table(headers, rows) -> list[str]:
    out = ["| " + " | ".join(str(h) for h in headers) + " |", "|" + "|".join("---" for _ in headers) + "|"]
    for r in rows:
        out.append("| " + " | ".join(str(c) for c in r) + " |")
    out.append("")
    return out


def sgn(x: float) -> str:
    return "n/a" if not np.isfinite(x) else ("+" if x > 0 else ("-" if x < 0 else "0"))


def nmean(v) -> float:
    v = [x for x in v if x is not None and np.isfinite(x)]
    return float(np.mean(v)) if v else NAN


def streak(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def boot_means(values: np.ndarray, groups: np.ndarray, nb: int, seed: int) -> np.ndarray:
    """Block bootstrap of the mean: resample whole blocks (groups) with replacement; mean = Σ sums / Σ counts."""
    g = np.unique(groups, return_inverse=True)[1]
    ng = int(g.max()) + 1
    s = np.bincount(g, weights=values, minlength=ng)
    c = np.bincount(g, minlength=ng).astype(float)
    idx = np.random.default_rng(seed).integers(0, ng, size=(nb, ng))
    return s[idx].sum(1) / c[idx].sum(1)


def lower_bounds(means: np.ndarray, conf: float) -> tuple[float, float]:
    """(lower endpoint of the central `conf` interval, one-sided `conf` lower percentile)."""
    return float(np.percentile(means, 100 * (1 - conf) / 2)), float(np.percentile(means, 100 * (1 - conf)))


def pct_cell(v: np.ndarray, qs=(10, 30, 50, 70, 90)) -> str:
    return "/".join(fn(np.percentile(v, q), 2) for q in qs) if len(v) else "n/a"


# ───────────────────────────── reading ─────────────────────────────

def read_cols(path: str, names: list[str] | None = None) -> dict[str, np.ndarray]:
    with open(path, encoding="utf-8") as f:
        header = f.readline().strip().split(",")
    names = names or header
    idx = [header.index(n) for n in names if n in header]
    got = [n for n in names if n in header]
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")  # «input contained no data» on a header-only file
        a = np.loadtxt(path, delimiter=",", skiprows=1, usecols=idx, ndmin=2, dtype=np.float64)
    if a.size == 0:
        return {n: np.zeros(0) for n in got}
    return {n: a[:, i] for i, n in enumerate(got)}


class Sess:
    """sessions.csv of one arm: one row per start point (decision point)."""

    def __init__(self, path: str, usd_only: bool = False):
        c = read_cols(path, ["usd"] if usd_only else None)
        self.usd = c["usd"]
        if usd_only:
            return
        self.d = c["d"].astype(np.int64)
        self.t = c["t_ns"].astype(np.int64)
        fd = c["first_death_ns"]
        self.fd = np.where(fd > 9e18, -1, fd).astype(np.int64)
        for k in ("deaths", "fills", "trips", "liqs", "maxdd", "min_x", "usd_mkt", "usd_out", "lev_raised", "lev_capped"):
            setattr(self, k, c.get(k, np.zeros(len(self.usd))))
        self.kpnl = {k: c.get(f"pnl_{k}", np.zeros(len(self.usd))) for k in KINDS}

    def __len__(self):
        return len(self.usd)


def read_fills(path: str) -> dict:
    F = {k: [] for k in ("t", "d", "kind", "usd", "px", "pnl", "fee", "pos", "life")}
    extra: dict[str, list] = {}
    with open(path, encoding="utf-8", newline="") as f:
        rd = csv.DictReader(f)
        for r in rd:
            F["t"].append(int(r["t_ns"]))
            F["d"].append(int(r["d"]))
            F["kind"].append(r["kind"])
            F["usd"].append(float(r["usd"]))
            F["px"].append(float(r["px_e8"]))
            F["pnl"].append(float(r["pnl"]))
            F["fee"].append(float(r["fee"]))
            F["pos"].append(float(r["pos_usd"]))
            F["life"].append(int(r["life"]))
            for k in ("lev", "liq_dist_bps"):
                if k in r:
                    extra.setdefault(k, []).append(float(r[k]))
    out = {k: np.array(v, dtype=object if k == "kind" else (np.int64 if k in ("t", "d", "life") else float))
           for k, v in F.items()}
    for k, v in extra.items():
        out[k] = np.array(v, dtype=float)
    return out


def read_hourly(path: str):
    c = read_cols(path)
    return c["hour"].astype(np.int64), c["realised"], c["marked"]


def read_usage(path: str, n_hours_hint: int = 0):
    """usage.csv (hour, dim, option, count) -> counts[hour][dim][option] as a dense array (hours × dims × 26)."""
    c = read_cols(path)
    if len(c["hour"]) == 0:
        return np.zeros((0, 5, 26))
    nh = int(c["hour"].max()) + 1
    u = np.zeros((max(nh, n_hours_hint), 5, 26))
    np.add.at(u, (c["hour"].astype(int), c["dim"].astype(int), c["option"].astype(int)), c["count"])
    return u


# ───────────────────────────── trades ─────────────────────────────

def build_trades(F: dict) -> tuple[list[dict], np.ndarray]:
    """Fills of the stream -> trades (flat -> flat or flip). Also the trade index of every fill."""
    n = len(F["t"])
    trades: list[dict] = []
    fill_trade = np.full(n, -1, dtype=np.int64)
    cur: dict | None = None

    def start(i: int, side: int, pnl: float):
        return {"t0": int(F["t"][i]), "side": side, "pnl": pnl, "maxpos": abs(F["pos"][i]), "px0": F["px"][i],
                "nf": 1, "kinds": [F["kind"][i]], "px1": F["px"][i], "t1": int(F["t"][i]), "life": int(F["life"][i]),
                "lev": float(F["lev"][i]) if "lev" in F else NAN,
                "liq": float(F["liq_dist_bps"][i]) if "liq_dist_bps" in F else NAN, "usd_in": abs(F["usd"][i])}

    for i in range(n):
        pos, kind, pnl = F["pos"][i], F["kind"][i], F["pnl"][i]
        flat = abs(pos) < 0.005
        if cur is None:
            side = 1 if (pos > 0 or (flat and F["usd"][i] > 0)) else -1
            cur = start(i, side, pnl)
            fill_trade[i] = len(trades)
            if flat:
                trades.append(cur)
                cur = None
            continue
        cur["pnl"] += pnl
        cur["nf"] += 1
        cur["kinds"].append(kind)
        cur["px1"] = F["px"][i]
        cur["t1"] = int(F["t"][i])
        cur["maxpos"] = max(cur["maxpos"], abs(pos))
        fill_trade[i] = len(trades)
        if flat:
            trades.append(cur)
            cur = None
        elif (pos > 0) != (cur["side"] > 0):  # flip: this fill closes the trade, the remainder opens the next one
            trades.append(cur)
            cur = start(i, 1 if pos > 0 else -1, 0.0)
            cur["kinds"] = [kind]
    if cur is not None:
        cur["kinds"].append("open")
        trades.append(cur)
    for tr in trades:
        tr["exit"] = tr["kinds"][-1]
        tr["cls"] = classify(tr)
    return trades, fill_trade


def classify(tr: dict) -> str:
    if tr["pnl"] > 0:
        return "win"
    if tr["exit"] in ("liquidation", "death"):
        return "forced"
    return "stop" if tr["exit"] == "stop" else "small"


def trade_metrics(trades: list[dict]) -> dict:
    n = len(trades)
    cls = [t["cls"] for t in trades]
    pn = np.array([t["pnl"] for t in trades]) if n else np.zeros(0)
    m = {"n": n, "pnl": float(pn.sum())}

    def part(c):
        sel = pn[[x == c for x in cls]] if n else np.zeros(0)
        return len(sel), float(sel.sum())

    for c in ("win", "stop", "forced", "small"):
        m[c + "_n"], m[c + "_s"] = part(c)
    m["wr"] = 100.0 * m["win_n"] / n if n else NAN
    lose_n = m["stop_n"] + m["forced_n"] + m["small_n"]
    lose_s = m["stop_s"] + m["forced_s"] + m["small_s"]
    m["lose_n"], m["lose_s"] = lose_n, lose_s
    m["avg_win"] = m["win_s"] / m["win_n"] if m["win_n"] else NAN
    m["avg_loss"] = lose_s / lose_n if lose_n else NAN
    m["rr"] = m["avg_win"] / abs(m["avg_loss"]) if lose_n and m["win_n"] and m["avg_loss"] != 0 else NAN
    m["max_stops"] = streak(c == "stop" for c in cls)
    m["max_minus"] = streak(c != "win" for c in cls)
    return m


def curve_metrics(e: np.ndarray) -> dict:
    """Hourly equity curve e[0..K] -> Sharpe (hourly, not annualised), Σ, max drawdown, перехай (max hours to a new high)."""
    p = np.diff(e)
    sd = p.std(ddof=1) if len(p) > 1 else 0.0
    run, last, best = e[0], 0, 0
    for k in range(1, len(e)):
        if e[k] > run + 1e-9:
            best = max(best, k - last)
            run, last = e[k], k
    best = max(best, len(e) - 1 - last)
    peak = np.maximum.accumulate(e)
    return {"sharpe": float(p.mean() / sd) if sd > 0 else NAN, "sum": float(e[-1] - e[0]),
            "maxdd": float((peak - e).max()), "perehai": best, "hours": len(p)}


# ───────────────────────────── arms ─────────────────────────────

class Arm:
    def __init__(self, name: str, path: str, via: str = ""):
        self.name, self.path, self.via = name, path, via
        self._c: dict = {}

    def _get(self, key, fn_):
        if key not in self._c:
            self._c[key] = fn_()
        return self._c[key]

    @property
    def sess(self) -> Sess:
        return self._get("sess", lambda: Sess(os.path.join(self.path, "sessions.csv")))

    @property
    def fills(self) -> dict | None:
        p = os.path.join(self.path, "stream_fills.csv")
        return self._get("fills", lambda: read_fills(p) if os.path.isfile(p) else None)

    @property
    def trades(self) -> tuple[list[dict], np.ndarray]:
        return self._get("trades", lambda: build_trades(self.fills) if self.fills is not None else ([], np.zeros(0, np.int64)))

    @property
    def usage(self) -> np.ndarray | None:
        p = os.path.join(self.path, "usage.csv")
        return self._get("usage", lambda: read_usage(p) if os.path.isfile(p) else None)

    def curve(self) -> np.ndarray | None:
        """Hourly marked equity of the stream e[0..K] (the last point = the stream's total)."""
        def mk():
            p = os.path.join(self.path, "stream_hourly.csv")
            if not os.path.isfile(p) or len(self.sess) == 0:
                return None
            h, _, m = read_hourly(p)
            if len(h) == 0:
                return None
            K = int(h.max()) + 1
            idx = np.searchsorted(h, np.arange(K), side="right") - 1
            e = np.empty(K + 1)
            e[:K] = np.where(idx >= 0, m[np.clip(idx, 0, None)], 0.0)
            e[K] = float(self.sess.usd[0])
            return e
        return self._get("curve", mk)


class ArmSet:
    def __init__(self, root: str, fallback: str | None = None, label: str = ""):
        self.root, self.label = root, label
        self.notes: list[str] = []
        self.rl: dict[int, Arm] = {}
        self.pl: dict[int, Arm] = {}
        self.rules: dict[str, Arm] = {}
        self.rnd: list[str] = []
        for nm in sorted(os.listdir(root)) if os.path.isdir(root) else []:
            p = os.path.join(root, nm)
            if not os.path.isfile(os.path.join(p, "sessions.csv")):
                continue
            if nm.startswith("rl_") and nm[3:].isdigit():
                self.rl[int(nm[3:])] = Arm(nm, p)
            elif nm.startswith("pl_") and nm[3:].isdigit():
                self.pl[int(nm[3:])] = Arm(nm, p)
            elif nm in RULES:
                self.rules[nm] = Arm(nm, p)
            elif nm.startswith("rnd_") and nm[4:].isdigit():
                self.rnd.append(p)
        self.rnd.sort(key=lambda x: int(os.path.basename(x)[4:]))
        if fallback:
            for nm in STATE_FREE:
                p = os.path.join(fallback, nm)
                if nm not in self.rules and os.path.isfile(os.path.join(p, "sessions.csv")):
                    self.rules[nm] = Arm(nm, p, via=fallback)
                    self.notes.append(f"rule `{nm}` taken from {fallback} (state-free: identical in both sets)")
        for nm in RULES:
            if nm not in self.rules:
                self.notes.append(f"rule `{nm}`: no output (conditions that need it are n/a)")
        if not self.rnd:
            self.notes.append("no rnd_* arms: the RND comparison is n/a")

    def seeds(self) -> list[int]:
        return sorted(self.rl)

    def rl_arms(self):
        return [self.rl[s] for s in self.seeds()]

    def pl_arms(self):
        return [self.pl[s] for s in self.seeds() if s in self.pl]

    def rnd_means(self) -> np.ndarray:
        return np.array([float(Sess(os.path.join(p, "sessions.csv"), usd_only=True).usd.mean()) for p in self.rnd])


class Ctx:
    def __init__(self, w0: str, w1: str, thirds: tuple[int, int] | None, nb: int, px_scale: float, pct_base: float,
                 p99_adverse_bps: float | None):
        self.w0, self.w1 = iso_ns(w0), iso_ns(w1)
        self.w0s, self.w1s = w0, w1
        self.nb, self.px_scale, self.pct_base, self.p99 = nb, px_scale, pct_base, p99_adverse_bps
        if thirds:
            self.bounds, self.third_src = thirds, "given"
        elif (w0, w1) == (PROTO_W0, PROTO_W1):
            self.bounds, self.third_src = (iso_ns(PROTO_THIRDS[0]), iso_ns(PROTO_THIRDS[1])), "protocol (rise / top / rebound times)"
        else:
            span = self.w1 - self.w0
            self.bounds, self.third_src = (self.w0 + span // 3, self.w0 + 2 * span // 3), "equal thirds of the given W"
        self.n12 = max(1, math.ceil((self.w1 - self.w0) / (12 * H)))

    def third_of(self, t: np.ndarray) -> np.ndarray:
        return np.searchsorted(np.array(self.bounds, dtype=np.int64), t, side="right")

    def bucket12(self, t: np.ndarray) -> np.ndarray:
        return np.clip((t - self.w0) // (12 * H), 0, self.n12 - 1)

    def third_label(self, i: int) -> str:
        b = [self.w0, *self.bounds, self.w1]
        return f"{THIRDS[i]} {fmt_t(b[i])}–{fmt_t(b[i + 1])}"


def stack_seed_mean(arrs: list[np.ndarray]) -> np.ndarray:
    k = max(len(a) for a in arrs)
    return np.mean([np.pad(a, (0, k - len(a)), mode="edge") for a in arrs], axis=0)


def exposure_hours(F: dict) -> float:
    if F is None or len(F["t"]) < 2:
        return 0.0
    t, pos = F["t"], F["pos"]
    held = np.abs(pos[:-1]) >= 0.005
    return float(((t[1:] - t[:-1])[held]).sum() / H)


# ───────────────────────────── analysis ─────────────────────────────

def analyse(S: ArmSet, X: Ctx, trades_dir: str | None) -> tuple[list[str], dict]:
    L: list[str] = []
    V: dict = {}
    seeds = S.seeds()
    if not seeds:
        return [f"## {S.label}", "", f"No rl_<seed> arms under `{S.root}`.", ""], {"outcome": "no data"}
    first = S.rl[seeds[0]].sess
    t = first.t
    n = len(first)
    for a in [*S.rl_arms(), *S.pl_arms(), *S.rules.values()]:
        if len(a.sess) != n or not np.array_equal(a.sess.t, t):
            raise SystemExit(f"arm {a.name}: start points differ from {S.rl[seeds[0]].name} (paired comparison needs the same d)")
    if t.min() < X.w0 or t.max() > X.w1:
        raise SystemExit(f"start points {fmt_t(t.min())}..{fmt_t(t.max())} are outside W {X.w0s}..{X.w1s}: pass --w0 / --w1")
    third_t = X.third_of(t)
    buck_t = X.bucket12(t)
    U_rl = np.mean([a.sess.usd for a in S.rl_arms()], axis=0)
    pl_arms = S.pl_arms()
    U_pl = np.mean([a.sess.usd for a in pl_arms], axis=0) if pl_arms else None
    rules = S.rules
    hold = rules.get("hold")
    t_first = int(t[0])

    L += [f"## {S.label}", "", f"Directory `{S.root}`. RL seeds {seeds}; placebo seeds {sorted(S.pl)}; rules {sorted(rules)}; "
          f"RND seeds {len(S.rnd)}; start points {n} (first {fmt_t(t[0], True)}, last {fmt_t(t[-1], True)}).", ""]
    for nt in S.notes:
        L.append(f"- note: {nt}")
    L.append("")

    # ── stream data per arm ──
    def stream_info(a: Arm) -> dict | None:
        F, e = a.fills, a.curve()
        if F is None or e is None:
            return None
        tr, ft = a.trades
        S0 = a.sess
        m = trade_metrics(tr)
        funding = float(S0.kpnl["funding"][0])
        tt = np.array([q["t0"] for q in tr], dtype=np.int64)
        return {"arm": a, "F": F, "tr": tr, "ft": ft, "e": e, "m": m, "t0": tt, "third": X.third_of(tt), "buck": X.bucket12(tt),
                "side": np.array([q["side"] for q in tr], dtype=np.int64), "total": float(S0.usd[0]), "funding": funding,
                "chain": float(S0.usd[0]) - (sum(x["pnl"] for x in tr) + funding), "cm": curve_metrics(e),
                "expo_h": exposure_hours(F), "maxdd": float(S0.maxdd[0]), "deaths": int(S0.deaths[0]), "trips": int(S0.trips[0])}

    SI: dict[str, dict | None] = {}
    for sd in seeds:
        SI[f"rl_{sd}"] = stream_info(S.rl[sd])
    for sd in sorted(S.pl):
        SI[f"pl_{sd}"] = stream_info(S.pl[sd])
    for nm, a in rules.items():
        SI[nm] = stream_info(a)
    rl_si = [SI[f"rl_{s}"] for s in seeds if SI.get(f"rl_{s}")]
    pl_si = [SI[f"pl_{s}"] for s in sorted(S.pl) if SI.get(f"pl_{s}")]

    # trade lists on disk
    if trades_dir:
        os.makedirs(trades_dir, exist_ok=True)
        for nm, si in SI.items():
            if si:
                write_trades_csv(os.path.join(trades_dir, f"trades_{S.label.split()[0]}_{nm}.csv"), si["tr"], X)

    # ═════════ 1. HOLD first ═════════
    L += ["### 1. HOLD first (PS-1251 §8a: a target, not a verdict gate)", ""]
    if hold is None:
        L += ["HOLD arm missing.", ""]
    else:
        hu = hold.sess.usd
        hpos = hu > 0
        L += [f"HOLD = one $1,500 unit long from the start point, same death rule. Mean session {fm(hu.mean())} $, positive "
              f"{fp(100 * (hu > 0).mean())}, start points with HOLD $ > 0: {int(hpos.sum())} of {n}. «Captured» = Σ model $ / Σ HOLD $ over the "
              "start points of the group; per-run share = model $ / HOLD $ over start points with HOLD $ > 0 (deciles p10/30/50/70/90); "
              "beats-HOLD = share of start points with model $ > HOLD $; n/a = Σ HOLD $ ≤ 0 in the group (the ratio is undefined).", ""]
        rows = []

        def ratio(a, b):
            return a / b if b > 1e-9 else NAN

        def hold_row(label, U):
            cap = [ratio(U[m].sum(), hu[m].sum()) for m in (third_t == i for i in range(3))]
            allc = ratio(U.sum(), hu.sum())
            sh = U[hpos] / hu[hpos]
            rows.append([label, fm(U.mean()), fm(U.mean() - hu.mean()), fn(allc, 3), *(fn(c, 3) for c in cap),
                         fp(100 * (U > hu).mean()), pct_cell(sh), int(hpos.sum())])

        hold_row("HOLD", hu)
        hold_row("RL (mean of seeds)", U_rl)
        for sd in seeds:
            hold_row(f"RL seed {sd}", S.rl[sd].sess.usd)
        if U_pl is not None:
            hold_row("PLACEBO (mean of seeds)", U_pl)
        for nm in ("long", "short", "mom", "mr", "gm", "gm_pl"):
            if nm in rules:
                hold_row(nm.upper().replace("_PL", " placebo"), rules[nm].sess.usd)
        L += table(["model", "mean session $", "− HOLD mean $", "captured (all)", *[f"captured {THIRDS[i]}" for i in range(3)], "beats HOLD",
                    "per-run share", "n (HOLD>0)"], rows)
        # HOLD by third
        rows = []
        cols = [("HOLD", hu), ("RL", U_rl)] + ([("PLACEBO", U_pl)] if U_pl is not None else []) +                [(nm.upper().replace("_PL", " placebo"), rules[nm].sess.usd) for nm in ("long", "short", "mom", "mr", "gm") if nm in rules]
        for i in range(3):
            m = third_t == i
            rows.append([X.third_label(i), int(m.sum()), fp(100 * (hu[m] > 0).mean()) if m.any() else "n/a",
                         *[fm(U[m].mean()) if m.any() else "n/a" for _, U in cols]])
        L += ["Mean session $ by time third of the START point (HOLD positive = share of HOLD sessions > 0):", ""]
        L += table(["third", "n", "HOLD positive", *[f"{nm} mean $" for nm, _ in cols]], rows)
        # stream vs HOLD
        rows = []
        hs = SI.get("hold")
        for nm, label in [*[(f"rl_{s}", f"RL seed {s}") for s in seeds], *[(f"pl_{s}", f"PLACEBO seed {s}") for s in sorted(S.pl)],
                          *[(k, k.upper()) for k in RULES if k in rules]]:
            si = SI.get(nm)
            if not si:
                continue
            rows.append([label, fm(si["total"]), fn(100 * si["total"] / hs["total"], 1) + " %" if hs and hs["total"] > 1e-9 else "n/a",
                         fn(si["expo_h"], 1), fm(si["total"] / si["expo_h"]) if si["expo_h"] > 0 else "n/a",
                         fn(si["maxdd"], 2), fp(100 * si["maxdd"] / X.pct_base), si["deaths"] + 1])
        L += ["Immortal stream (session from the first start point) vs HOLD: $ per exposure-hour = stream $ / hours with a position; "
              f"max drawdown of the stream's marked equity ($ and % of the ${X.pct_base:.0f} margin); «% of HOLD» n/a when the HOLD stream is ≤ 0:", ""]
        L += table(["arm", "stream $", "% of HOLD", "exposure h", "$ per exposure-h", "max DD $", "max DD %", "lives"], rows)

    # ═════════ 2. Sessions per arm ═════════
    L += ["### 2. Sessions per arm (every decision point is a start point; lives continue after a death)", ""]
    L += [f"Mean session $ with % of the ${X.pct_base:.0f} margin; positive = share of sessions with $ > 0; lives = 1 + deaths; "
          "time to first death = mean over sessions that had a death (n in brackets), «censored» = mean to first death or W end over all "
          f"sessions; $ per hour alive = Σ session $ / Σ hours from the start point to W end ({X.w1s}); 0-trade = sessions without a fill.", ""]

    def sess_row(label, s: Sess):
        died = s.fd >= 0
        ttd = ((s.fd[died] - s.t[died]) / H).mean() if died.any() else NAN
        cens = (np.where(died, s.fd, X.w1) - s.t).mean() / H
        return [label, len(s), f"{fm(s.usd.mean())} ({fm(100 * s.usd.mean() / X.pct_base, 1)} %)", fp(100 * (s.usd > 0).mean()),
                fn(1 + s.deaths.mean(), 2), fn(s.deaths.mean(), 2), f"{fn(ttd, 1)} ({int(died.sum())})", fn(cens, 1),
                fm(s.usd.sum() / ((X.w1 - s.t) / H).sum()), int((s.fills == 0).sum())]

    hdr = ["arm", "n", "mean session $ (%)", "positive", "lives", "deaths / session", "h to 1st death (n)", "censored h", "$ per h alive", "0-trade"]
    for grp, arms, key in (("RL", S.rl_arms(), "rl"), ("PLACEBO", pl_arms, "pl")):
        if not arms:
            continue
        rows = [sess_row(f"{grp} seed {a.name.split('_')[1]}", a.sess) for a in arms]
        mean_row = ["**mean of seeds**", n, f"{fm(np.mean([a.sess.usd.mean() for a in arms]))} "
                    f"({fm(100 * np.mean([a.sess.usd.mean() for a in arms]) / X.pct_base, 1)} %)",
                    fp(np.mean([100 * (a.sess.usd > 0).mean() for a in arms])),
                    fn(np.mean([1 + a.sess.deaths.mean() for a in arms]), 2), fn(np.mean([a.sess.deaths.mean() for a in arms]), 2),
                    "", "", fm(np.mean([a.sess.usd.sum() / ((X.w1 - a.sess.t) / H).sum() for a in arms])),
                    fn(np.mean([(a.sess.fills == 0).sum() for a in arms]), 1)]
        L += table(hdr, rows + [mean_row])
    rows = [sess_row(nm.upper().replace("_PL", " placebo"), rules[nm].sess) for nm in RULES if nm in rules]
    if rows:
        L += table(hdr, rows)

    rnd = S.rnd_means() if S.rnd else np.zeros(0)
    if len(rnd):
        L += [f"RND ({len(rnd)} seeds; the distribution of the mean session $ over the start points): mean {fm(rnd.mean())}, "
              f"p5 {fm(np.percentile(rnd, 5))}, p50 {fm(np.percentile(rnd, 50))}, p95 {fm(np.percentile(rnd, 95))}, "
              f"p99 {fm(np.percentile(rnd, 99))}, max {fm(rnd.max())}.", ""]

    # ═════════ 3. Immortal stream ═════════
    L += ["### 3. Immortal stream (the session from the first start point)", "",
          "Trade = flat → flat (a flip closes one trade and opens the next). wins = trades with P&L > 0; stops = losing trades closed by a "
          "stop-market; forced = losing trades closed by liquidation or death; small minuses = the other losing trades (market / limit / take / "
          "W-end exit); max stops / minuses in a row = longest run of consecutive stops / of losing trades; R:R = avg win / |avg loss| "
          "(all losing trades, counts given); «engine trips» = the engine's own count of closed trades (must equal the trades built from the fills); "
          "«chain» = stream $ − Σ trade $ − funding (must be ~0). Funding is booked per session, not per fill.", ""]

    def trade_row(label, si):
        m = si["m"]
        return [label, f"{m['n']} ({si['trips']})", fp(m["wr"]), nusd(m["win_n"], m["win_s"]), nusd(m["stop_n"], m["stop_s"]),
                nusd(m["forced_n"], m["forced_s"]), nusd(m["small_n"], m["small_s"]), m["max_stops"], m["max_minus"],
                f"{fm(m['avg_win'])} ({m['win_n']}) / {fm(m['avg_loss'])} ({m['lose_n']}) = {fn(m['rr'], 2)}", fm(m["pnl"]),
                fm(si["funding"]), fm(si["chain"], 3)]

    thdr = ["stream", "trades (engine trips)", "WR", "wins n·$", "stops n·$", "forced n·$", "small minuses n·$", "max stops in a row", "max minuses in a row",
            "avg win (n) / avg loss (n) = R:R", "Σ trades $", "funding $", "chain"]

    def mean_trade_row(label, sis):
        ms = [x["m"] for x in sis]
        g = lambda k: nmean([m[k] for m in ms])
        return [label, f"{fn(g('n'), 1)} ({fn(nmean([x['trips'] for x in sis]), 1)})", fp(g("wr")), nusd(g("win_n"), g("win_s")),
                nusd(g("stop_n"), g("stop_s")), nusd(g("forced_n"), g("forced_s")), nusd(g("small_n"), g("small_s")), fn(g("max_stops"), 1),
                fn(g("max_minus"), 1), f"{fm(g('avg_win'))} / {fm(g('avg_loss'))} = {fn(g('rr'), 2)}", fm(g("pnl")),
                fm(nmean([x["funding"] for x in sis])), ""]

    chead = ["stream", "Sharpe (hourly)", "Σ stream $", "max DD $", "перехай h (max to a new high)", "hours"]
    for grp, sis in (("RL", rl_si), ("PLACEBO", pl_si)):
        if not sis:
            continue
        L += [f"**{grp}** — per seed and mean of seeds:", ""]
        rows = [trade_row(f"{grp} seed {x['arm'].name.split('_')[1]}", x) for x in sis] + [mean_trade_row("**mean of seeds**", sis)]
        L += table(thdr, rows)
        em = stack_seed_mean([x["e"] for x in sis])
        cm = curve_metrics(em)
        rows = [[f"{grp} seed {x['arm'].name.split('_')[1]}", fn(x["cm"]["sharpe"], 3), fm(x["cm"]["sum"]), fn(x["cm"]["maxdd"], 2),
                 x["cm"]["perehai"], x["cm"]["hours"]] for x in sis]
        rows.append(["**seed-mean hourly series**", fn(cm["sharpe"], 3), fm(cm["sum"]), fn(cm["maxdd"], 2), cm["perehai"], cm["hours"]])
        L += table(chead, rows)
        if grp == "RL":
            V["seed_mean_curve"] = em
    rule_si = [(nm, SI[nm]) for nm in RULES if SI.get(nm)]
    if rule_si:
        L += ["**Rules** (one stream each):", ""]
        L += table(thdr, [trade_row(nm.upper().replace("_PL", " placebo"), si) for nm, si in rule_si])
        L += table(chead, [[nm.upper().replace("_PL", " placebo"), fn(si["cm"]["sharpe"], 3), fm(si["cm"]["sum"]), fn(si["cm"]["maxdd"], 2),
                            si["cm"]["perehai"], si["cm"]["hours"]] for nm, si in rule_si])

    # long / short separately
    if rl_si:
        L += ["**RL stream by side** (long = positive position; hourly Sharpe on the realised fill P&L of the side's trades, funding excluded):", ""]
        rows = []
        K = max(len(x["e"]) for x in rl_si) - 1
        side_m = {1: [], -1: []}
        for x in rl_si:
            for side, nm in ((1, "long"), (-1, "short")):
                tr = [q for q, ok in zip(x["tr"], x["side"] == side) if ok]
                m = trade_metrics(tr)
                hp = np.zeros(K)
                F, ft = x["F"], x["ft"]
                sel = (ft >= 0) & (x["side"][np.clip(ft, 0, None)] == side) if len(ft) and len(x["side"]) else np.zeros(len(ft), bool)
                if sel.any():
                    hk = np.clip(((F["t"][sel] - t_first) // H).astype(int), 0, K - 1)
                    np.add.at(hp, hk, F["pnl"][sel])
                sd_ = hp.std(ddof=1) if K > 1 else 0
                m["sharpe"] = hp.mean() / sd_ if sd_ > 0 else NAN
                side_m[side].append(m)
                rows.append([f"seed {x['arm'].name.split('_')[1]} {nm}", m["n"], fp(m["wr"]), nusd(m["win_n"], m["win_s"]),
                             nusd(m["stop_n"], m["stop_s"]), nusd(m["forced_n"], m["forced_s"]), nusd(m["small_n"], m["small_s"]),
                             m["max_stops"], m["max_minus"], fn(m["rr"], 2), fm(m["pnl"]), fn(m["sharpe"], 3)])
        for side, nm in ((1, "long"), (-1, "short")):
            ms = side_m[side]
            g = lambda k: nmean([m[k] for m in ms])
            rows.append([f"**mean of seeds {nm}**", fn(g("n"), 1), fp(g("wr")), nusd(g("win_n"), g("win_s")), nusd(g("stop_n"), g("stop_s")),
                         nusd(g("forced_n"), g("forced_s")), nusd(g("small_n"), g("small_s")), fn(g("max_stops"), 1), fn(g("max_minus"), 1),
                         fn(g("rr"), 2), fm(g("pnl")), fn(g("sharpe"), 3)])
        L += table(["stream", "trades", "WR", "wins n·$", "stops n·$", "forced n·$", "small minuses n·$", "max stops row", "max minuses row",
                    "R:R", "Σ trades $", "Sharpe (h)"], rows)

    # by time third (trades by entry time; stream $ by hours)
    def third_rows(label, sis):
        rows = []
        for i in range(3):
            ms, sums, perh = [], [], []
            for x in sis:
                ms.append(trade_metrics([q for q, ok in zip(x["tr"], x["third"] == i) if ok]))
                e = x["e"]
                hk = X.third_of(t_first + np.arange(len(e) - 1, dtype=np.int64) * H)
                pn = np.diff(e)
                sums.append(float(pn[hk == i].sum()))
                eq3 = np.concatenate([[0.0], np.cumsum(pn[hk == i])])
                perh.append(curve_metrics(eq3)["perehai"] if len(eq3) > 1 else NAN)
            g = lambda k: nmean([m[k] for m in ms])
            rows.append([label, X.third_label(i), fn(g("n"), 1), fp(g("wr")), nusd(g("win_n"), g("win_s")), nusd(g("stop_n"), g("stop_s")),
                         nusd(g("forced_n"), g("forced_s")), nusd(g("small_n"), g("small_s")), fm(nmean(sums)), fn(nmean(perh), 1)])
        return rows

    third_hdr = ["stream", "third", "trades (entry in the third)", "WR", "wins n·$", "stops n·$", "forced n·$", "small minuses n·$",
                 "stream Σ $ (hourly)", "перехай h within the third"]
    rows = []
    if rl_si:
        rows += third_rows("RL (mean of seeds)", rl_si)
    if pl_si:
        rows += third_rows("PLACEBO (mean of seeds)", pl_si)
    if SI.get("hold"):
        rows += third_rows("HOLD", [SI["hold"]])
    if rows:
        L += [f"**By time third** ({X.third_src}); trades by entry time, stream Σ $ = Σ of the hourly P&L inside the third:", ""]
        L += table(third_hdr, rows)

    # 12-h buckets / experience curve
    edges = [X.w0 + k * 12 * H for k in range(X.n12)]
    bh = [f"{fmt_t(e0)} (n {int((buck_t == k).sum())})" for k, e0 in enumerate(edges)]
    rows = []

    def bucket_mean(U):
        return [fm(U[buck_t == k].mean()) if (buck_t == k).any() else "n/a" for k in range(X.n12)]

    rows.append(["RL (mean of seeds)", *bucket_mean(U_rl)])
    if U_pl is not None:
        rows.append(["PLACEBO (mean of seeds)", *bucket_mean(U_pl)])
        rows.append(["RL − PLACEBO", *bucket_mean(U_rl - U_pl)])
    for nm in ("hold", "long", "short", "mom", "mr", "gm", "gm_pl"):
        if nm in rules:
            rows.append([nm.upper().replace("_PL", " placebo"), *bucket_mean(rules[nm].sess.usd)])
    L += ["**Experience curve — mean session $ by 12-h bucket of the START time** (bucket start UTC, n start points):", ""]
    L += table(["arm", *bh], rows)
    if rl_si:
        rows = []
        for k in range(X.n12):
            ms = []
            for x in rl_si:
                ms.append(trade_metrics([q for q, ok in zip(x["tr"], x["buck"] == k) if ok]))
            g = lambda kk: nmean([m[kk] for m in ms])
            rows.append([f"{fmt_t(edges[k])}", fn(g("n"), 1), fp(g("wr")), fm(g("pnl")), nusd(g("stop_n") + g("forced_n"), g("stop_s") + g("forced_s")),
                         nusd(g("small_n"), g("small_s"))])
        L += ["**RL stream by 12-h bucket of the ENTRY time** (mean of seeds):", ""]
        L += table(["bucket start", "trades", "WR", "Σ trades $", "stops + forced n·$", "small minuses n·$"], rows)

    # ═════════ 4. Verdict ═════════
    L += ["### 4. Verdict (PS-1258 §7 with amendment 10 §4: condition (4) at 95 %; mechanical, before the critic)", ""]
    n_seed = len(seeds)
    seed_means = np.array([S.rl[s].sess.usd.mean() for s in seeds])
    mean_rl = float(U_rl.mean())
    share_pos = float(np.mean([(S.rl[s].sess.usd > 0).mean() for s in seeds]) * 100)
    c1 = bool(mean_rl > 0 and share_pos > 50 and (seed_means > 0).all())
    # (2)
    em = V.get("seed_mean_curve")
    c2 = None
    if em is not None:
        hp = np.diff(em)
        if len(hp) < MIN_BLOCKS:
            d2 = f"mean hourly $ {fm(hp.mean(), 3)}, Σ {fm(hp.sum())}; only {len(hp)} 1-h blocks: the bootstrap is undefined below {MIN_BLOCKS} (not a verdict input)"
        else:
            bm = boot_means(hp, np.arange(len(hp)), X.nb, 9652)
            lo2, lo2_1s = lower_bounds(bm, 0.90)
            c2 = bool(lo2 > 0)
            d2 = (f"mean hourly $ {fm(hp.mean(), 3)}, Σ {fm(hp.sum())}; 90 % central lower bound {fm(lo2, 3)} "
                  f"(one-sided 10 % pct {fm(lo2_1s, 3)}), {len(hp)} 1-h blocks")
    else:
        d2 = "stream files missing"
    # (3)
    cmp_rows, c3_parts = [], []
    p95 = float(np.percentile(rnd, 95)) if len(rnd) else NAN
    p50 = float(np.percentile(rnd, 50)) if len(rnd) else NAN
    checks = [("RND p95", p95)] + [(nm.upper() if nm != "gm" else "greedy-median", float(rules[nm].sess.usd.mean()) if nm in rules else NAN)
                                  for nm in ("long", "mom", "mr", "gm")]
    for nm, v in checks:
        ok = bool(mean_rl > v) if np.isfinite(v) else None
        c3_parts.append(ok)
        cmp_rows.append([nm, fm(v), fm(mean_rl), tf(ok)])
    c3 = None if any(p is None for p in c3_parts) else all(c3_parts)
    if any(p is False for p in c3_parts):
        c3 = False
    # (4)
    c4 = None
    d4 = "placebo arms missing"
    seed_pair = {}
    if U_pl is not None:
        diff = U_rl - U_pl
        grp = (t - X.w0) // (4 * H)
        nblk = len(np.unique(grp))
        if nblk < MIN_BLOCKS:
            d4 = f"paired mean {fm(diff.mean(), 3)}; only {nblk} 4-h blocks: the bootstrap is undefined below {MIN_BLOCKS} (not a verdict input)"
        else:
            bm = boot_means(diff, grp, X.nb, 9654)
            lo4, lo4_1s = lower_bounds(bm, 0.95)
            c4 = bool(lo4 > 0)
            d4 = f"paired mean {fm(diff.mean(), 3)}; 95 % central lower bound {fm(lo4, 3)} (one-sided 5 % pct {fm(lo4_1s, 3)}); {nblk} 4-h blocks"
        for s in seeds:
            if s in S.pl:
                dd = S.rl[s].sess.usd - S.pl[s].sess.usd
                lo_s = lower_bounds(boot_means(dd, grp, X.nb, 9654 + s), 0.95)[0] if nblk >= MIN_BLOCKS else NAN
                seed_pair[s] = (float(dd.mean()), lo_s)
    # (5)
    top3 = {}
    for x in rl_si:
        s = int(x["arm"].name.split("_")[1])
        pn = sorted((q["pnl"] for q in x["tr"]), reverse=True)[:3]
        top3[s] = (x["total"], sum(pn), x["total"] - sum(pn))
    c5 = bool(np.mean([v[2] for v in top3.values()]) > 0) if top3 else None
    # (6)
    third_sums = None
    if rl_si:
        ts = []
        for x in rl_si:
            e = x["e"]
            hk = X.third_of(t_first + np.arange(len(e) - 1, dtype=np.int64) * H)
            pn = np.diff(e)
            ts.append([float(pn[hk == i].sum()) for i in range(3)])
        third_sums = np.mean(ts, axis=0)
    c6 = bool((third_sums > 0).sum() >= 2) if third_sums is not None else None
    # (7)

    c_all = [c1, c2, c3, c4, c5, c6]
    rows = [
        ["(1) mean session $ > 0, positive > 50 %, every seed mean > 0", tf(c1),
         f"mean {fm(mean_rl)} ({fm(100 * mean_rl / X.pct_base, 1)} %), positive {fp(share_pos)}, seed means " + ", ".join(f"{s}: {fm(v)}" for s, v in zip(seeds, seed_means))],
        ["(2) immortal stream, 1-h block bootstrap 90 %, lower bound > 0", tf(c2), d2],
        ["(3) mean session $ > RND p95 and LONG, MOM, MR, greedy-median", tf(c3),
         "; ".join(f"{r[0]} {r[1]} → {r[3]}" for r in cmp_rows)],
        ["(4) RL − PLACEBO paired by start point, 4-h block bootstrap, 95 % lower bound > 0", tf(c4), d4],
        ["(5) stream without its top-3 trades > 0 (mean of seeds)", tf(c5),
         "; ".join(f"seed {s}: Σ {fm(v[0])}, top-3 {fm(v[1])}, without {fm(v[2])}" for s, v in top3.items()) if top3 else "stream files missing"],
        ["(6) stream Σ $ > 0 in ≥ 2 of 3 time thirds (mean of seeds)", tf(c6),
         "; ".join(f"{THIRDS[i]} {fm(v)}" for i, v in enumerate(third_sums)) if third_sums is not None else "stream files missing"],
        ["(7) exploit audit clean", "HAND AUDIT", "numbers and the top-50 trades below; a fill error voids the run"],
    ]
    L += table(["condition", "result", "number"], rows)
    L += ["(3) in detail:", ""] + table(["against", "its mean session $", "RL mean session $", "RL >"], cmp_rows)
    if len(rnd):
        pl_mean = float(U_pl.mean()) if U_pl is not None else NAN
        L += [f"RND distribution (mean session $ per RND seed, n {len(rnd)}): p50 {fm(p50)}, p95 {fm(p95)}; RL mean {fm(mean_rl)} is above "
              f"{fp(100 * (rnd < mean_rl).mean())} of the RND seeds; PLACEBO mean {fm(pl_mean)} is above "
              f"{fp(100 * (rnd < pl_mean).mean()) if np.isfinite(pl_mean) else 'n/a'}.", ""]
    if all(c is True for c in c_all):
        outcome = "WORKS by (1)–(6); (7) pending the hand audit"
    elif (mean_rl <= 0) or (np.isfinite(p50) and mean_rl <= p50):
        outcome = "DOES NOT WORK (mean session $ ≤ 0 or ≤ RND p50)"
    else:
        outcome = "UNCLEAR"
        if any(c is None for c in c_all):
            outcome += " (some conditions n/a: missing arms)"
    L += [f"**Mechanical outcome: {outcome}.** «One pump» label (FIGHT alone).", ""]
    V.update({"c1": c1, "c2": c2, "c3": c3, "c4": c4, "c5": c5, "c6": c6, "c7": "HAND", "outcome": outcome, "mean_rl": mean_rl,
              "share_pos": share_pos})

    # seed sign agreement
    rows = []
    for s in seeds:
        sm = float(S.rl[s].sess.usd.mean())
        pr = seed_pair.get(s)
        tp = top3.get(s)
        rows.append([s, fm(sm), sgn(sm), fm(pr[0], 3) if pr else "n/a", sgn(pr[0]) if pr else "n/a", fm(pr[1], 3) if pr else "n/a",
                     fm(tp[0]) if tp else "n/a", sgn(tp[0]) if tp else "n/a", fm(tp[2]) if tp else "n/a", sgn(tp[2]) if tp else "n/a"])
    pos = lambda i: sum(1 for r in rows if r[i] == "+")
    rows.append(["**positive seeds**", "", f"{pos(2)} / {n_seed}", "", f"{pos(4)} / {n_seed}", "", "", f"{pos(7)} / {n_seed}", "", f"{pos(9)} / {n_seed}"])
    L += ["**Seed sign agreement** (RL − PL = the seed's RL vs its own placebo twin, with its own 95 % lower bound):", ""]
    L += table(["seed", "mean session $", "sign", "RL − PL paired", "sign", "95 % lower", "stream Σ $", "sign", "stream w/o top-3", "sign"], rows)

    # ═════════ 4b. Exploit audit ═════════
    L += ["#### Exploit audit numbers (condition 7; the hand audit decides)", ""]
    if rl_si:
        kinds_stream = {k: [] for k in KINDS}
        for x in rl_si:
            F = x["F"]
            for k in KINDS[:-1]:
                kinds_stream[k].append(float(F["pnl"][F["kind"] == k].sum()))
            kinds_stream["funding"].append(x["funding"])
        n_fills = {k: nmean([int((x["F"]["kind"] == k).sum()) for x in rl_si]) for k in KINDS[:-1]}
        tot = sum(nmean(v) for v in kinds_stream.values())
        pooled = {k: nmean([a.sess.kpnl[k].mean() for a in S.rl_arms()]) for k in KINDS}
        ptot = sum(pooled.values())
        gross = sum(abs(nmean(v)) for v in kinds_stream.values())
        pgross = sum(abs(v) for v in pooled.values())
        rows = []
        for k in KINDS:
            v = nmean(kinds_stream[k])
            rows.append([k + (" (limit entry / reduce, maker)" if k == "limit" else ""), fn(n_fills.get(k, NAN), 1) if k != "funding" else "—", fm(v),
                         (fm(100 * v / gross, 1) + " %") if gross > 0 else "n/a", fm(pooled[k]),
                         (fm(100 * pooled[k] / pgross, 1) + " %") if pgross > 0 else "n/a"])
        rows.append(["**total (net)**", "", fm(tot), "", fm(ptot), ""])
        L += ["P&L by fill type, RL, mean of seeds. Stream = the immortal stream's fills (fees included; funding is booked per session); "
              "per session = mean over all start points (sessions.csv `pnl_<kind>`). «Share of gross» = kind $ / Σ|kind $| (signed), so the shares "
              "read the same whether the net is positive or negative:", ""]
        L += table(["fill type", "stream fills n", "stream $", "stream share of gross", "per session $", "session share of gross"], rows)
        mk = nmean([a.sess.usd_mkt.sum() for a in S.rl_arms()])
        out = nmean([a.sess.usd_out.sum() for a in S.rl_arms()])
        mk0 = nmean([a.sess.usd_mkt[0] for a in S.rl_arms()])
        out0 = nmean([a.sess.usd_out[0] for a in S.rl_arms()])
        L += [f"Share of $ filled outside the ladder (market orders; prints beyond the stored depth): all sessions {fp(100 * out / mk, 3) if mk > 0 else 'n/a'} "
              f"(Σ ${fn(out, 0)} of ${fn(mk, 0)}); immortal stream {fp(100 * out0 / mk0, 3) if mk0 > 0 else 'n/a'}. "
              f"Leverage raised to the minimum feasible: {fn(nmean([a.sess.lev_raised.sum() for a in S.rl_arms()]), 0)} times, capped to the bracket: "
              f"{fn(nmean([a.sess.lev_capped.sum() for a in S.rl_arms()]), 0)}; liquidations per session {fn(nmean([a.sess.liqs.mean() for a in S.rl_arms()]), 4)}.", ""]
        # liquidation distance share
        has_liq = all("liq_dist_bps" in x["F"] for x in rl_si)
        if has_liq and X.p99 and X.p99 > 0:
            num, den = [], []
            for x in rl_si:
                tr = x["tr"]
                near = [q["pnl"] for q in tr if np.isfinite(q["liq"]) and q["liq"] < 2 * X.p99]
                num.append(sum(near))
                den.append(sum(q["pnl"] for q in tr))
            L += [f"P&L share of trades whose liquidation distance at entry < 2 × p99 1-min adverse mark move ({fn(2 * X.p99, 1)} bps): "
                  f"Σ ${fn(nmean(num), 2)} of trades Σ ${fn(nmean(den), 2)}.", ""]
        elif has_liq:
            L += ["P&L share of positions with liquidation distance < 2 × p99 1-min adverse mark move: the liquidation distance is in the outputs, "
                  "the p99 of the 1-min adverse mark move is not: pass `--p99-adverse-bps`.", ""]
        else:
            L += ["P&L share of positions with liquidation distance < 2 × p99 1-min adverse mark move: **NOT IN OUTPUTS** — stream_fills.csv has no "
                  "leverage / liquidation-distance column (`lev`, `liq_dist_bps` are read if a later binary writes them) and the p99 needs the mark stream "
                  "(`--p99-adverse-bps`).", ""]
        # top-50
        pool = []
        for x in rl_si:
            for q in x["tr"]:
                pool.append((abs(q["pnl"]), int(x["arm"].name.split("_")[1]), q))
        pool.sort(key=lambda z: -z[0])
        rows = []
        for i, (_, s, q) in enumerate(pool[:50]):
            rows.append([i + 1, s, fmt_t(q["t0"], True), "long" if q["side"] > 0 else "short", fn(q["maxpos"], 0),
                         (fn(q["lev"], 0) if np.isfinite(q["lev"]) else "range " + lev_range(q["maxpos"])), kinds_str(q["kinds"]),
                         f"{q['px0'] / X.px_scale:.6g}", f"{q['px1'] / X.px_scale:.6g}", fn((q["t1"] - q["t0"]) / 6e10, 1), fm(q["pnl"])])
        L += [f"**Top-50 trades by |$|** of the RL streams (all seeds pooled of {len(pool)} trades; size = max |position| $, prices = first / last fill; "
              "leverage is not in the outputs: «range» = the feasible leverage for that size, notional / $1,500 capital up to the bracket maximum; "
              "the full trade lists are on disk):", ""]
        L += table(["#", "seed", "entry UTC", "side", "size $", "lev", "fill types", "entry px", "exit px", "min", "$"], rows)
        if trades_dir:
            write_trades_csv(os.path.join(trades_dir, f"top50_{S.label.split()[0]}_rl.csv"), [dict(q, seed=s) for _, s, q in pool[:50]], X)

    # ═════════ 5. usage ═════════
    L += ["### 5. What the policy chose (usage of the greedy evaluation sessions per decision point, members counted)", ""]
    L += usage_section(S, X, t_first)
    return L, V


def lev_range(notional: float) -> str:
    """Feasible leverage for a position notional (policy.rs `lev_bounds`): >= notional / capital, <= the bracket maximum."""
    hi = next((lv for up, lv in ((5000.0, 20), (10000.0, 10), (50000.0, 5)) if notional <= up * 1.005), 5)
    lo = min(max(1, math.ceil(notional / 1500.0 - 1e-9)), hi)
    return f"{lo}-{hi}"


def kinds_str(kinds: list[str]) -> str:
    out, prev, c = [], None, 0
    for k in kinds + [None]:
        if k == prev:
            c += 1
            continue
        if prev is not None:
            out.append(prev + (f"×{c}" if c > 1 else ""))
        prev, c = k, 1
    return ">".join(out)


def write_trades_csv(path: str, trades: list[dict], X: Ctx):
    with open(path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["seed", "entry_t_ns", "entry_utc", "exit_t_ns", "side", "max_pos_usd", "lev", "entry_px", "exit_px", "fills", "kinds",
                    "exit_kind", "class", "pnl"])
        for q in trades:
            w.writerow([q.get("seed", ""), q["t0"], fmt_t(q["t0"], True), q["t1"], "long" if q["side"] > 0 else "short",
                        f"{q['maxpos']:.2f}", "" if not np.isfinite(q["lev"]) else q["lev"], f"{q['px0'] / X.px_scale:.8g}",
                        f"{q['px1'] / X.px_scale:.8g}", q["nf"], kinds_str(q["kinds"]), q["exit"], q["cls"], f"{q['pnl']:.4f}"])


def option_label(dim: int, k: int) -> str:
    if dim == 0:
        return f"{EXPO_GRID[k] * BOUND_USD:+,.0f} $ ({EXPO_GRID[k]:+.4g})"
    if dim == 1:
        return "market" if k == 0 else ("keep" if k == EXEC_KEEP else f"limit δ {DELTA_GRID[k - 1]} σ5")
    if dim == 2:
        return f"L {LEV_GRID[k]}"
    if k == 0:
        return "keep"
    if k == 1:
        return "none"
    j = k - 2
    return f"{DIST_GRID[j // 2]} σ5 {'trailing' if j % 2 else 'fixed'}"


def usage_section(S: ArmSet, X: Ctx, t_first: int) -> list[str]:
    L: list[str] = []

    def agg(arms: list[Arm]):
        us = [a.usage for a in arms if a.usage is not None]
        if not us:
            return None
        nh = max(len(u) for u in us)
        tot = np.zeros((nh, 5, 26))
        for u in us:
            tot[: len(u)] += u
        return tot

    rl, pl = agg(S.rl_arms()), agg(S.pl_arms())
    if rl is None:
        return ["usage.csv missing.", ""]

    def shares(u, dim):
        v = u[:, dim, : DIMS[dim]].sum(0)
        return v / v.sum() * 100 if v.sum() > 0 else np.full(DIMS[dim], NAN)

    n_steps = rl[:, 0, :].sum()
    L += [f"Session-steps counted (RL, all seeds): {n_steps:,.0f}; PLACEBO {pl[:, 0, :].sum() if pl is not None else 0:,.0f}. "
          "Shares are of session-steps (a step = one decision point of one evaluation session), so they weight decision points by the number of live sessions. "
          "A real difference RL vs PLACEBO is what the market models add to the policy.", ""]
    lv = np.array(LEV_GRID, dtype=float)

    def digest(u):
        e, x, lw, st, tk = (shares(u, d) for d in range(5))
        return [fn((lw / 100 * lv).sum(), 2), fp(x[0]), fp(x[1:EXEC_KEEP].sum()), fp(x[EXEC_KEEP]), fp(100 - st[0] - st[1]),
                fp(100 - tk[0] - tk[1]), fp(st[3::2].sum()), fp(tk[3::2].sum())]

    rows = [["RL", *digest(rl)]] + ([["PLACEBO", *digest(pl)]] if pl is not None else [])
    L += ["Digest (share of steps): market / limit = the execution chosen for the change, keep = the resting order kept; stop / take set = a new "
          "stop / take placed at the step (neither «keep» nor «none»); trailing = the new ones that trail.", ""]
    L += table(["policy", "mean leverage chosen", "market", "limit", "keep resting", "stop set", "take set", "trailing stop", "trailing take"], rows)
    ex = shares(rl, 0)
    exp_ = shares(pl, 0) if pl is not None else None
    vals = np.array(EXPO_GRID) * BOUND_USD
    rows = [[option_label(0, k), fn(ex[k], 2), fn(exp_[k], 2) if exp_ is not None else "n/a"] for k in range(DIMS[0])]
    L += ["**Target exposure** (share % of steps):", ""] + table(["exposure", "RL", "PLACEBO"], rows)

    def summ(sh):
        return [fp(sh[10]), fp(sh[11:].sum()), fp(sh[:10].sum()), fm((sh / 100 * vals).sum(), 0), fn((sh / 100 * np.abs(vals)).sum(), 0)]

    rows = [["RL", *summ(ex)]] + ([["PLACEBO", *summ(exp_)]] if exp_ is not None else [])
    L += table(["policy", "flat target", "long target", "short target", "mean target $", "mean |target| $"], rows)
    # by third (hour index -> time)
    nh = len(rl)
    hk = X.third_of(t_first + np.arange(nh, dtype=np.int64) * H)
    rows = []
    for i in range(3):
        if not (hk == i).any():
            continue
        v = rl[hk == i][:, 0, :21].sum(0)
        if v.sum() <= 0:
            continue
        sh = v / v.sum() * 100
        rows.append([X.third_label(i), *summ(sh)])
    if rows:
        L += ["Target exposure by time third (RL):", ""] + table(["third", "flat", "long", "short", "mean target $", "mean |target| $"], rows)
    for dim, title in ((1, "Execution of the change"), (2, "Leverage")):
        a, b = shares(rl, dim), shares(pl, dim) if pl is not None else None
        rows = [[option_label(dim, k), fn(a[k], 2), fn(b[k], 2) if b is not None else "n/a"] for k in range(DIMS[dim])]
        L += [f"**{title}** (share % of steps):", ""] + table(["option", "RL", "PLACEBO"], rows)
    for dim, title in ((3, "Protective stop-market"), (4, "Reduce-only take")):
        a = shares(rl, dim)
        b = shares(pl, dim) if pl is not None else None
        L += [f"**{title}** (share % of steps): keep {fp(a[0])}, none {fp(a[1])}"
              + (f"; PLACEBO keep {fp(b[0])}, none {fp(b[1])}" if b is not None else "")
              + f"; new fixed {fp(a[2::2].sum())}, new trailing {fp(a[3::2].sum())}.", ""]
        rows = [[f"{DIST_GRID[j]} σ5", fn(a[2 + 2 * j], 2), fn(a[3 + 2 * j], 2), fn(b[2 + 2 * j], 2) if b is not None else "n/a",
                 fn(b[3 + 2 * j], 2) if b is not None else "n/a"] for j in range(len(DIST_GRID))]
        L += table(["distance", "RL fixed", "RL trailing", "PLACEBO fixed", "PLACEBO trailing"], rows)
    return L


# ───────────────────────────── partial (a run still going) ─────────────────────────────

def partial_arm(path: str, w0: int, w1: int) -> tuple[list[str], dict]:
    """One RL arm of a run in progress from its live files; (report lines, summary)."""
    info: dict = {"rounds": 0, "clock": None}
    L: list[str] = []
    ls = os.path.join(path, "live_stats.csv")
    if os.path.exists(ls):
        c = read_cols(ls)
        if len(c.get("round", [])):
            i = len(c["round"]) - 1
            info.update(rounds=int(c["round"][i]), d=int(c["d"][i]), clock=int(c["t_ns"][i]), classes=int(c["classes"][i]),
                        deaths=int(c["stream_deaths"][i]), fills=int(c["stream_fills"][i]),
                        realised=float(c["stream_realised"][i]), marked=float(c["stream_marked"][i]))
    fp_ = os.path.join(path, "stream_fills.csv")
    trades: list[dict] = []
    if os.path.exists(fp_):
        F = read_fills(fp_)
        if len(F["t"]):
            trades, _ = build_trades(F)
            # the last trade may still be open: it is listed as open by build_trades and left out of the closed statistics
            closed = [t for t in trades if t["kinds"][-1] != "open"]
            info["trades"] = len(closed)
            info["trade_pnl"] = float(sum(t["pnl"] for t in closed))
            info["wr"] = 100.0 * sum(t["pnl"] > 0 for t in closed) / len(closed) if closed else NAN
            info["fill_rows"] = len(F["t"])
            if info["clock"] is None:
                info["clock"] = int(F["t"].max())
    cp = os.path.join(path, "calib.csv")
    cal = read_cols(cp) if os.path.exists(cp) else {}
    if len(cal.get("round", [])):
        n = cal["n"]
        half = slice(len(n) // 2, None)
        nn = n[half]
        w = nn / nn.sum()
        mg = float((cal["mean_return"][half] * w).sum())
        var = float(((cal["sd_return"][half] ** 2 + (cal["mean_return"][half] - mg) ** 2) * w).sum())
        sd = math.sqrt(var)
        bias = float((cal["bias"][half] * w).sum())
        qr = float(cal["mean_q"][half].max() - cal["mean_q"][half].min())
        info.update(cal_rounds=len(n), cal_bias=bias, cal_sd=sd, cal_ratio=abs(bias) / sd if sd > 0 else NAN,
                    cal_qrange=qr, cal_qratio=qr / sd if sd > 0 else NAN,
                    rho_hat=float(cal["rho_hat"][-1]), f_level=float(cal["f_level"][-1]))
    return L, info


def partial_report(out_dir: str, w0: int, w1: int) -> list[str]:
    arms = []
    for pre in ("rl", "pl"):
        for sd in SEEDS:
            p = os.path.join(out_dir, f"{pre}_{sd}")
            if os.path.isdir(p):
                arms.append((f"{pre}_{sd}", p))
    L = ["## PARTIAL report: the run is still going", "",
         f"W {fmt_t(w0)} → {fmt_t(w1)} UTC. Read from the live files each update round appends (stream fills, hourly rows, rounds, calibration, "
         "running snapshot). **No session means and none of the verdict conditions: a session finishes at W end; the numbers below are the "
         "immortal stream so far and the calibration, not a result.**", ""]
    rows, cal_rows, clocks = [], [], []
    for name, p in arms:
        _, I = partial_arm(p, w0, w1)
        clk = I.get("clock")
        clocks.append(clk if clk else 0)
        cov = 100.0 * (clk - w0) / (w1 - w0) if clk else NAN
        rows.append([name, I.get("rounds", 0), fmt_t(clk) if clk else "n/a", fp(cov), I.get("classes", "n/a"),
                     nusd(I.get("trades", 0), I.get("trade_pnl", 0.0)) if "trades" in I else "n/a",
                     fp(I.get("wr", NAN)), I.get("deaths", "n/a"),
                     fm(I.get("marked", NAN)) if "marked" in I else "n/a"])
        if "cal_ratio" in I:
            cal_rows.append([name, I["cal_rounds"], fn(I["cal_bias"], 3), fn(I["cal_sd"], 3), fn(I["cal_ratio"], 3), fn(I["cal_qrange"], 2),
                             fn(I["cal_qratio"], 2), fn(I["rho_hat"], 5), fn(I["f_level"], 3)])
    if not arms:
        return L + ["No `rl_<seed>` / `pl_<seed>` directory with live files under " + out_dir + "."]
    L += ["### Immortal stream so far (closed flat → flat trades; fees included, funding not)", ""]
    L += table(["arm", "rounds", "clock covered to (UTC)", "of W", "classes", "trades · Σ $", "win rate", "stream deaths", "marked equity $"], rows)
    clk = min(c for c in clocks if c) if any(clocks) else None
    if clk:
        L += [f"Clock covered by every arm: up to {fmt_t(clk)} UTC ({fp(100.0 * (clk - w0) / (w1 - w0))} of W).", ""]
    L += ["### Calibration so far (probes of the last half of the finished rounds; the gate of PS-1263 needs the complete run)", ""]
    L += table(["arm", "rounds", "bias", "sd of n-step return", "|bias| / sd", "range of mean Q", "range / sd", "ρ̂ (last)", "f_level (last)"], cal_rows)
    return L


# ───────────────────────────── main ─────────────────────────────

def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out_dir")
    ap.add_argument("--v2", help="output dir of the second RL arm (amendment 10)")
    ap.add_argument("--w0", default=PROTO_W0)
    ap.add_argument("--w1", default=PROTO_W1)
    ap.add_argument("--thirds", help="two UTC times t1,t2 (YYYY-MM-DDTHH:MM) between the thirds; default = protocol times for the FIGHT W, else equal thirds")
    ap.add_argument("--out", help="report path (default <out_dir>/report.md)")
    ap.add_argument("--nb", type=int, default=10_000)
    ap.add_argument("--px-scale", type=float, default=1e8)
    ap.add_argument("--pct-base", type=float, default=500.0, help="margin for the % columns (owner п. 42: $500)")
    ap.add_argument("--p99-adverse-bps", type=float, default=None)
    ap.add_argument("--no-trades-csv", action="store_true")
    ap.add_argument("--partial", action="store_true", help="a run still going: read the live files, no session means, no verdict")
    a = ap.parse_args(argv)
    if a.partial:
        out = a.out or os.path.join(a.out_dir, "report_partial.md")
        L = ["# TK-965 RL report — PARTIAL", ""] + partial_report(a.out_dir, iso_ns(a.w0), iso_ns(a.w1))
        os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
        with open(out, "w", encoding="utf-8") as f:
            f.write("\n".join(L) + "\n")
        print(f"partial report: {out} ({len(L)} lines)")
        return 0
    thirds = tuple(iso_ns(x) for x in a.thirds.split(",")) if a.thirds else None
    X = Ctx(a.w0, a.w1, thirds, a.nb, a.px_scale, a.pct_base, a.p99_adverse_bps)
    out = a.out or os.path.join(a.out_dir, "report.md")
    sets = [ArmSet(a.out_dir, None, "v1 (RL on the v1 market models)" if a.v2 else "RL")]
    if a.v2:
        sets.append(ArmSet(a.v2, a.out_dir, "v2 (RL on the v2 market models, amendment 10)"))
    L = ["# TK-965 RL report (PS-1258 / PS-1259 / PS-1260 / PS-1263; amendments 9, 9a, 10, 11a)", "",
         f"W {a.w0} → {a.w1} UTC; thirds ({X.third_src}): " + " · ".join(X.third_label(i) for i in range(3)) + f". Bootstrap {a.nb} resamples, seed fixed. "
         f"Money in $ per session; % of the ${a.pct_base:.0f} margin (owner п. 42; the account capital in this design is $1,500, position bound $5,000). "
         "FIGHT alone is «one pump». Trial count: 2 RL arms (v1, v2), both reported in full whatever the outcome.", ""]
    results, body = [], []
    for S in sets:
        td = os.path.join(os.path.dirname(os.path.abspath(out)), "report_trades") if not a.no_trades_csv else None
        lines, V = analyse(S, X, td)
        results.append((S.label, V))
        body += lines
    rows = [[lab, *(tf(V.get(k)) for k in ("c1", "c2", "c3", "c4", "c5", "c6")), "HAND", V.get("outcome", "")] for lab, V in results]
    limits = ["## Limits of this report (for the critic)", "",
              "- Sessions from neighbouring start points share almost the whole path: the effective number of independent sessions is far below n; "
              "the 4-h block bootstrap of (4) and the 1-h blocks of (2) only partly account for it.",
              "- The immortal stream is ONE path per seed (5 seeds): (2), (5), (6) and every trade-level number rest on it; the sessions "
              "(1), (3), (4) average over start points of the same path.",
              "- Condition (7) is not decided here: the numbers and the top-50 trades are for the hand audit against ticks. Leverage per fill and the "
              "1-min adverse mark move are not in the outputs (see the audit section).",
              "- Funding is booked per session, not per fill, so trade P&L excludes it; hourly P&L (2), (6) includes it.",
              "- Hours without a decision point carry the last marked equity; the thirds of the FIGHT W are the protocol's rise / top / rebound times (unequal).",
              "- Bootstrap bounds are percentile bounds of block resamples (no bias correction); «90 %» / «95 %» read as the central interval.", ""]
    L += ["## Summary", ""] + table(["set", "(1)", "(2)", "(3)", "(4)", "(5)", "(6)", "(7)", "mechanical outcome"], rows) + body + limits
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")
    print(f"report: {out} ({len(L)} lines)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
