#!/usr/bin/env python3
"""TK-1125 wick page: LAYERS FROM THE WICK-ONLY RUNS (v1, v2 rule a / c2, v3 rungs from the burst, v3 exit on the return, v3 entry trigger).

A run keeps its OWN entries, episodes and windows; the base export (`wick_page_export.py`) assumes the entries of the stored base. This module turns one run (kb/task/TK-1125/data/wick-only/<dir>/: fills.csv.gz,
windows.csv.gz, per-coin-last-2-months.csv) into the inputs of that export and recomputes, from the tape and the stored selector intervals, what the chart draws for the run:
  fills     the headline setting of the run (`setting`) with the exit columns of the rule (`exit` suffix, e.g. `_p`), ENTRIES in the run's own period 14.09.2026 00:00 UTC .. 13.11.2026 23:59 UTC (the period of
            every `per-coin-last-2-months.csv`: the tick store days; the base layer uses GMT+4 days and a whole episode by its first fill, so its edges differ by a few hours - the per-coin $ of a run layer equals its csv to the cent);
  episodes  the chains of the base's wicks (`k` of the run = the chain index of the entry; checked), the windows = the frozen windows of the run's windows.csv.gz that sit in the chain (selector intervals from the levers shards);
  armed     the selector's seconds (`armed`, grey) and the run's own armed seconds (`act`: the selector AND the gate of the setting - the 1-s range >= k sigma of v2, or the own-history trigger of the entry trigger run);
            recomputed here and checked against the run's own per-window counts (n_sel, n_arm_*, arm_<id>);
  rungs     the levels of the setting as the kernel placed them: centre - side x m x sigma (ladder A 40 / 55 / 80 sigma) or centre - side x m x e_W (rungs from the burst: e_W = the excursion of the running extreme of the
            last 60 s from the live centre, no rung shallower than 15 sigma), rounded to the tick; the chart draws them per second on the armed seconds, from the stored per-second arrays.
Nothing is averaged; a sum exists only per coin and per episode. Pure numpy / pandas (no numba, no levers import)."""
import datetime as dt
import json
import os

import numpy as np
import pandas as pd

STEP = 1000
DAY_MS = 86_400_000
D0 = dt.date(1970, 1, 1)
ENTRY_FROM_MS = float((dt.date(2026, 9, 14) - D0).days * DAY_MS)        # the last two months of the aggs (UTC days of the tick store): 14.09.2026 00:00 UTC
ENTRY_TO_MS = float((dt.date(2026, 11, 14) - D0).days * DAY_MS)         # end of 13.11.2026 UTC
LAT_MS = 4                                                              # the kernel's order delay: a decision of second s rests from u_s + 4 ms
NW = 1800                                                               # the trigger's own history (wick_trigger.NW)
SMINQ = 300
FLOOR_TICKS = 2.0
FLOOR_PRINTS = 3.0
OFF_Q = 0.50
HOW = {0: "maker at the target", 1: "taker at arming", 2: "time-out taker", 3: "end of tape", 4: "cancel-and-exit taker", 5: "hard stop taker",
       6: "fade exit taker", 7: "maker at the pulled target", 8: "stall / trail cut taker", 9: "return-reaction cut taker"}
LAYER_ORDER = ("v1", "v2a", "v2c2", "v3rung", "v3exit", "v3trig", "h2", "h3", "h4", "h5", "h1", "h2b", "h1b", "h6", "h6c", "h7", "h8", "h9", "k1", "k23", "k8", "a9", "n1", "n2", "e1", "e2", "r1", "r2")


# ------------------------------------------------------------------ specs and fills
def load_specs(path=None):
    path = path or os.path.join(os.path.dirname(os.path.abspath(__file__)), "wick_page_layers.json")
    return json.load(open(path, encoding="utf-8"))


def spec_of(layer, path=None):
    specs = load_specs(path)
    if layer not in specs:
        raise SystemExit(f"layer {layer!r} is not in wick_page_layers.json: {sorted(specs)}")
    return specs[layer]


def run_fills(spec, root, from_ms=ENTRY_FROM_MS, to_ms=ENTRY_TO_MS):
    """The headline fills of the run in the casebook-fills vocabulary of the export (+ the run's own columns) -> DataFrame, one row a fill, entries in [from_ms, to_ms)."""
    path = os.path.join(root, spec["dir"], "fills.csv.gz")
    F = pd.read_csv(path, float_precision="round_trip")
    F = F[F["setting"] == spec["setting"]].copy()
    if not len(F):
        raise SystemExit(f"{path}: no fill of the setting {spec['setting']}")
    F = F[(F["t_in"] >= from_ms) & (F["t_in"] < to_ms)].copy()
    sx = spec.get("exit", "")
    out = pd.DataFrame(index=F.index)
    out["coin"] = F["sym"]
    out["coin_id"] = F["coin"].astype(int)
    out["k_run"] = F["k"].astype(int)
    out["side"] = np.where(F["sd"] > 0, "buy", "sell")
    out["sd"] = F["sd"].astype(float)
    out["rung"] = F["rung"].astype(int) + 1                                  # the page counts the limits from 1
    out["price_in"] = F["p_in"]
    out["price_out"] = F["p_out" + sx]
    out["t_in_ms"] = F["t_in"]
    out["t_out_ms"] = F["t_out" + sx]
    out["usd"] = F["usd" + sx]
    out["exit_kind"] = [HOW.get(int(h), f"exit code {int(h)}") for h in F["how" + sx]]
    out["window_ms"] = F["D"]
    out["pct_from_centre"] = (F["p_in"] - F["centre"]).abs() / F["centre"] * 100.0
    out["level"] = F["level"]
    out["centre"] = F["centre"]
    out["vid"] = F["vid"].astype(int)
    if "pos" in F.columns:                                                    # H7: the counted size of the position in $ (the exporter draws the order with it)
        out["pos"] = F["pos"].astype(float)
    out["mult"] = F["mult"] if "mult" in F.columns else F["d_sig"]            # v3 rungs: the multiple of the burst unit; the ladder runs: the multiple of the live sigma
    return out.reset_index(drop=True)


def assign_episodes(F, chain_starts):
    """ep_ms = the start of the chain (of the base's wicks of the coin) that holds the entry; `chain_starts` = {sym: sorted starts}. Checks the run's own `k`. -> F with ep_ms."""
    ep = np.zeros(len(F))
    for sym, ix in F.groupby("coin").indices.items():
        st = np.asarray(chain_starts[sym], dtype=np.float64)
        k = np.searchsorted(st, F["t_in_ms"].to_numpy()[ix], side="right") - 1
        if (k < 0).any():
            raise SystemExit(f"{sym}: an entry before the first chain")
        bad = k != F["k_run"].to_numpy()[ix]
        if bad.any():
            raise SystemExit(f"{sym}: the run's episode number k differs from the chain index for {int(bad.sum())} fills")
        ep[ix] = st[k]
    F = F.copy()
    F["ep_ms"] = ep
    return F


def windows_of_run(spec, root):
    """windows.csv.gz of the run: DataFrame keyed (coin id, D) with n_sel and the armed-seconds column of the gate (arm_ref) when it has one."""
    W = pd.read_csv(os.path.join(root, spec["dir"], "windows.csv.gz"), float_precision="round_trip")
    ref = spec.get("arm_ref")
    if ref:
        R = pd.read_csv(os.path.join(root, ref["dir"], "windows.csv.gz"), float_precision="round_trip")
        W = W.merge(R[["coin", "D", ref["col"]]].rename(columns={ref["col"]: "_arm"}), on=["coin", "D"], how="left")
    elif spec.get("arm_col"):
        W["_arm"] = W[spec["arm_col"]]
    else:
        W["_arm"] = np.nan
    W["coin"] = W["coin"].astype(int)
    return W.set_index(["coin", "D"])


def reconcile(spec, root, F, tol=0.005):
    """Per-coin $ of the fills of the layer against the run's per-coin csv (the column of the headline) -> (ok, rows [(coin, page $, csv $)], max |difference|)."""
    rc = spec["recon"]
    pc = pd.read_csv(os.path.join(root, spec["dir"], rc["file"]), float_precision="round_trip")
    for k, v in (rc.get("where") or {}).items():
        pc = pc[pc[k] == v]
    csv = pc.set_index("coin")[rc["col"]].fillna(0.0)
    page = F.groupby("coin")["usd"].sum()
    rows = []
    for c in sorted(set(csv.index) | set(page.index)):
        rows.append((c, float(page.get(c, 0.0)), float(csv.get(c, 0.0))))
    worst = max((abs(a - b) for _, a, b in rows), default=0.0)
    return worst < tol, rows, worst


# ------------------------------------------------------------------ the tape statistics (before the second only)
def second_minmax(t, p, w0, ns1):
    """Lowest / highest print of every second [w0 + s STEP, w0 + (s+1) STEP), s < ns1 -> (lo, hi); inf / -inf where there is none (as levers.second_arrays with lat 0)."""
    lo = np.full(ns1, np.inf)
    hi = np.full(ns1, -np.inf)
    t = np.asarray(t, dtype=np.int64)
    b = (t - int(w0)) // STEP
    ok = (b >= 0) & (b < ns1)
    if ok.any():
        bb, pp = b[ok], np.asarray(p, dtype=np.float64)[ok]
        st = np.flatnonzero(np.concatenate([[True], bb[1:] != bb[:-1]]))
        lo[bb[st]] = np.minimum.reduceat(pp, st)
        hi[bb[st]] = np.maximum.reduceat(pp, st)
    return lo, hi


def move_ranges(t, p, w0, ns1):
    """r1[s], r10[s] = the range of the prints of the last 1 s / 10 s BEFORE second s (wick_only.move_ranges)."""
    lo, hi = second_minmax(t, p, w0, ns1)
    has = np.isfinite(lo)
    r1 = np.zeros(ns1)
    r1[1:] = np.where(has[:-1], hi[:-1] - lo[:-1], 0.0)
    pl = np.concatenate([np.full(10, np.inf), lo])
    ph = np.concatenate([np.full(10, -np.inf), hi])
    wl = np.lib.stride_tricks.sliding_window_view(pl, 10)[:ns1]
    wh = np.lib.stride_tricks.sliding_window_view(ph, 10)[:ns1]
    mx, mn = wh.max(axis=1), wl.min(axis=1)
    return r1, np.where(mx >= mn, mx - mn, 0.0)


def move_counts(t, w0, ns1):
    """n1[s], n10[s] = the number of prints of the last 1 s / 10 s before second s (wick_trigger.move_counts)."""
    k = (np.asarray(t, dtype=np.int64) - int(w0)) // STEP
    ok = (k >= 0) & (k < ns1)
    cnt = np.bincount(k[ok], minlength=ns1)[:ns1].astype(np.float64)
    n1 = np.zeros(ns1)
    n1[1:] = cnt[:-1]
    cs = np.concatenate([[0.0], np.cumsum(cnt)])
    s = np.arange(ns1)
    return n1, cs[s] - cs[np.maximum(s - 10, 0)]


def own_quantile(x, q, a, hi):
    """out[s] = the q-quantile of x[s - NW .. s - 1] for s in [a, hi) (needs SMINQ values, else NaN); NaN outside (wick_trigger.own_quantile)."""
    out = np.full(len(x), np.nan)
    if hi > a:
        out[a:hi] = pd.Series(np.asarray(x[a:hi], dtype=np.float64)).rolling(NW, min_periods=SMINQ).quantile(q).shift(1).to_numpy()
    return out


def hysteresis(trig, fade, a, hi):
    """ARMED from a jump second until the first later second that is no jump and has the fade condition (wick_trigger.hysteresis)."""
    out = np.zeros(len(trig), np.int8)
    on = False
    for s in range(a, hi):
        if trig[s]:
            on = True
        elif on and fade[s]:
            on = False
        out[s] = 1 if on else 0
    return out


def trig_state(stat, q, r1, r10, n1, n10, tick, lo, hi):
    """The armed state of the entry trigger row (wick_trigger.trig_state): a jump of the 1-s statistic above its own prior 30-min q-quantile and a floor arms, the 10-s statistic back at its own median pulls."""
    if stat == "range":
        x1, x10, floor = r1, r10, FLOOR_TICKS * tick
    else:
        x1, x10, floor = n1, n10, FLOOR_PRINTS
    a = max(0, lo - NW - 1)
    qon = own_quantile(x1, q, a, hi)
    med = own_quantile(x10, OFF_Q, a, hi)
    with np.errstate(invalid="ignore"):
        trig = (x1 >= floor) & (x1 > qon)
        fade = x10 <= med
    return hysteresis(np.ascontiguousarray(trig), np.ascontiguousarray(fade), a, hi)


def burst_excursions(t, p, w0, ns1, y, c, W):
    """(e_buy, e_sell) per second: how far the running extreme of the last W s (prints before the second + the last print y) is from the live centre c: c - lowest, highest - c, floored at 0 (wick_burst E family)."""
    lo, hi = second_minmax(t, p, w0, ns1)
    has = np.isfinite(lo)
    lo_p = np.full(ns1, np.inf)
    hi_p = np.full(ns1, -np.inf)
    lo_p[1:] = np.where(has[:-1], lo[:-1], np.inf)
    hi_p[1:] = np.where(has[:-1], hi[:-1], -np.inf)
    yy = np.asarray(y)[:ns1]
    low = np.minimum(np.lib.stride_tricks.sliding_window_view(np.concatenate([np.full(W - 1, np.inf), lo_p]), W)[:ns1].min(axis=1), yy)
    high = np.maximum(np.lib.stride_tricks.sliding_window_view(np.concatenate([np.full(W - 1, -np.inf), hi_p]), W)[:ns1].max(axis=1), yy)
    return np.maximum(np.asarray(c)[:ns1] - low, 0.0), np.maximum(high - np.asarray(c)[:ns1], 0.0)


def burst_v(t, p, w0, ns1, y, W=10):
    """(low, high, V) per second (wick_burst family V, W = 10 s): the lowest / highest print of the last W s (prints before the second + the last print y) and V = the largest 1-s range inside those W seconds.
    Rung of the family: low - side x j x V (buy side), high + j x V (sell side)."""
    lo, hi = second_minmax(t, p, w0, ns1)
    has = np.isfinite(lo)
    lo_p = np.full(ns1, np.inf)
    hi_p = np.full(ns1, -np.inf)
    lo_p[1:] = np.where(has[:-1], lo[:-1], np.inf)
    hi_p[1:] = np.where(has[:-1], hi[:-1], -np.inf)
    r_p = np.where(np.isfinite(lo_p), hi_p - lo_p, 0.0)
    yy = np.asarray(y)[:ns1]
    sw = np.lib.stride_tricks.sliding_window_view
    low = np.minimum(sw(np.concatenate([np.full(W - 1, np.inf), lo_p]), W)[:ns1].min(axis=1), yy)
    high = np.maximum(sw(np.concatenate([np.full(W - 1, -np.inf), hi_p]), W)[:ns1].max(axis=1), yy)
    vv = sw(np.concatenate([np.zeros(W - 1), r_p]), W)[:ns1].max(axis=1)
    return low, high, vv


def gate_state(spec_gate, r1, r10, n1, n10, sg, tick, D, wend, w0, ns1):
    """The gate of a setting per second (1 = open): the 1-s / 10-s range >= k sigma of v2, or the own-history trigger of the entry trigger run. As window_overlay always did."""
    if spec_gate.get("kind") == "trig":
        us = w0 + np.arange(ns1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        return trig_state(spec_gate["stat"], spec_gate["q"], r1, r10, n1, n10, tick, lo, hi)
    okc = sg == sg
    return (okc & ((r1 if spec_gate["w"] == 1 else r10) >= spec_gate["k"] * np.where(okc, sg, 1.0))).astype(np.int8)


def selector_mask(armed, w0, ns1):
    """The selector's armed intervals [(t0 ms, t1 ms), ...] -> a per-second mask of the grid from w0."""
    sel = np.zeros(ns1, np.int8)
    for a0, a1 in armed:
        sa, sb = int((a0 - w0) // STEP), int((a1 - w0) // STEP)
        sel[max(sa, 0):max(min(sb, ns1), 0)] = 1
    return sel


# ------------------------------------------------------------------ the window overlay
def intervals(mask, base_ms):
    """Runs of ones of a per-second mask -> [[from ms, to ms), ...] (second s = [base + s STEP, base + (s + 1) STEP))."""
    ix = np.flatnonzero(mask)
    if not len(ix):
        return []
    br = np.flatnonzero(np.diff(ix) != 1)
    st = np.concatenate([[0], br + 1])
    en = np.concatenate([br, [len(ix) - 1]])
    return [[int(base_ms + ix[a] * STEP), int(base_ms + (ix[b] + 1) * STEP)] for a, b in zip(st, en)]


def window_overlay(spec, t, p, w0, ns, y, c, sg, armed, tick, D, wend):
    """The run's own armed seconds of one window. t, p = the prints from D - WARM to wend + 1 s, (y, c, sg) = grid_filter of that slice from w0 over ns + 1 seconds, armed = the selector intervals (ms).
    -> dict(sel, act (int8 per second of the window grid), n_sel, n_act, eb, es (burst rungs only))."""
    ns1 = ns + 1
    sel = selector_mask(armed, w0, ns1)
    r1, r10 = move_ranges(t, p, w0, ns1)
    n1, n10 = move_counts(t, w0, ns1) if spec["gate"].get("kind") == "trig" else (None, None)
    state = gate_state(spec["gate"], r1, r10, n1, n10, sg, tick, D, wend, w0, ns1)
    act = (sel * state).astype(np.int8)
    out = dict(sel=sel, act=act, n_sel=int(sel.sum()), n_act=int(act.sum()), eb=None, es=None)
    rg = spec["rungs"]
    if rg["kind"] == "burst":
        out["eb"], out["es"] = burst_excursions(t, p, w0, ns1, y, c, int(rg["W"]))
    return out


# ------------------------------------------------------------------ the rung level the chart draws (the same as the page: app.js levelAt)
def level_at(sd, mult, c, un, sg, tick, dfloor=0.0):
    """centre - side x mult x unit, rounded to the tick away from the centre; NaN when the unit is not positive or the rung is shallower than dfloor sigma (the kernel places no rung)."""
    if not (un == un) or un <= 0 or not (c == c):
        return float("nan")
    raw = c - sd * mult * un
    L = np.floor(raw / tick + 1e-9) * tick if sd > 0 else np.ceil(raw / tick - 1e-9) * tick
    if dfloor > 0 and (not (sg == sg) or sd * (c - L) < dfloor * sg):
        return float("nan")
    return float(L)
