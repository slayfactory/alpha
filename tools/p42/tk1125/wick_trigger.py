#!/usr/bin/env python3
"""TK-1125 wick-only v3: the ENTRY TRIGGER. The rungs of the v2 live ladder (40 / 55 / 80 sigma and 55 / 80 sigma below the live Kalman centre, exit at the live centre, NO time-out = rule a of v2) go live only
when the coin's move STARTS and are pulled when it fades, every threshold the COIN'S OWN walk-forward history of the last 30 minutes (owner words in `kb/task/TK-1125.md`):
«... строить там калман и что то типа границ/крокодила/стандартных отклонений ... будут разбросаны лимитки лимитки следуют за ценой. задержка 4 мс ... важно адаптироваться к ним в моменте на монете свои рисунки».

The trigger (a state per grid second s, built only from prints BEFORE the second starts; the kernel then adds the 4 ms: an order decided in second s rests from u_s + 4 ms):
  jump  x1[s] = the statistic of the last 1 s (range of the prints, or the number of prints = the tape speed) is ABOVE the q-quantile of the same statistic over the 1 800 s before s (the coin's own 30 min)
        AND above a floor that is the same for every coin (range >= 2 ticks, speed >= 3 prints): ARM the rungs.
  fade  x10[s] = the statistic of the last 10 s is back at or below the median of the same 10-s statistic over the 1 800 s before s (and the second is no jump): PULL the rungs (the resting orders are cancelled; a
        position already filled keeps its exit at the live centre).
Grid (fixed BEFORE any v3 money was seen, the same for every coin, no fit on money): statistic {1-s range, tape speed (prints in the last 1 s)} x q {0.99, 0.95} x ladder {A 40 / 55 / 80, B 55 / 80} = 8 trigger rows.
HEADLINE row (fixed before the run) = ladder A, 1-s range jump above the coin's own q99. Beside them, under the SAME code and tape, the rows of v2 rule a: the always-armed controls (ladder A, B) and the v2 moving gates
(8 rows, the headline of v2 = ladder A, 1-s range >= 1.5 sigma), plus the stored base (id 0, frozen target, 600-s exit, the reconcile and the base-deep comparison). The v2 rows are reconciled against the stored v2 fills.

Null: (1) FAMILY shuffle as in v2 (a random row of the 8 trigger rows per episode, 1 000 draws); (2) TIMING shuffle for the headline row and for the v2 headline row (1 000 draws): in every window the armed state is rolled
circularly over the seconds of the selector (the armed share inside the selector and the length of every armed stretch stay, the link to the burst is cut), the kernel is rerun. Fills of the last two months (14.09 - 13.11.2026)
are counted in the same draws. A DRAW COUNTS ONLY WHEN IT FILLS (verifier of v2: an empty draw counted as a beat on a coin whose base lost money, about 1.55 coins a draw): the per-coin quantiles are over the draws with at
least one fill, the count-of-coins nulls add a coin to a draw only if that coin's draw filled; the share of empty draws is reported.
Seen data only (the days of the tick store 2025-12-12 .. 2026-11-13), a DESCRIPTION, NOT a registered trial, no engine."""
import os
import sys
import time
import multiprocessing as mp

import numba
import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_kernel as wk
import wick_only as wo
from coin_fit import AI, DAY_MS, MINKNOWN, POS, PRE, POST, STEP, WARM, ladder_of, tick_of, grid_filter, known_mask

N_DRAWS = int(os.environ.get("N_DRAWS", "1000"))
SEED = 1125
NW = cf.NW                                                # 1 800 s: the coin's own prior 30 minutes
SMINQ = 300                                               # at least 300 seconds of history before a quantile is used (as the v2 fade statistic)
FLOOR_TICKS = 2.0                                         # a range jump is at least this many ticks
FLOOR_PRINTS = 3.0                                        # a speed jump is at least this many prints in the last second
OFF_Q = 0.50                                              # the fade: the 10-s statistic back to its own median
KINDS = ("range", "speed")
QS = (0.99, 0.95)
M2_START = None                                           # set below (the last two months start)


# ---------------------------------------------------------------------------------------------- the settings
def kind_name(kind):
    return "1-s range" if kind == "range" else "1-s print count"


def build_settings():
    """id 0 the stored base (reconcile, deep comparison); then the v2 rule-a rows (2 controls, 8 moving gates) unchanged (names as in v2 so that they reconcile); then the 8 trigger rows. HEADLINE_TRIG = the first trigger row."""
    S = []
    for st in wo.SETTINGS:
        if st["fam"] == "base" or (st["exit"] == 0 and st["fam"] in ("control", "live")):
            d = dict(st)
            d["id"] = len(S)
            d["v2_id"] = st["id"]
            S.append(d)
    for ln, lad in (("A", wo.LIVE_LADDER_A), ("B", wo.LIVE_LADDER_B)):
        for kind in KINDS:
            for q in QS:
                floor = f"{FLOOR_TICKS:g} ticks" if kind == "range" else f"{FLOOR_PRINTS:g} prints"
                nm = (f"[a] trigger: ladder {ln} {tuple(int(x) for x in lad)} sigma, ARM on a {kind_name(kind)} jump above the coin's own prior-30-min q{q * 100:g} (floor {floor}), "
                      "PULL when the 10-s statistic is back to its own median")
                S.append(dict(id=len(S), v2_id=-1, name=nm, fam="trig", lad=("live", lad), gate=("trig", kind, q), exit=0, k=len(S), kind="none", q=None, prm=wo._prm(), fs=(1.0, 1.0, 1.0, 1.0), twin=0))
    return S


SETTINGS = build_settings()
ID_BASE = 0
ID_CONTROL_A, ID_CONTROL_B = 1, 2
V2_GATE_IDS = tuple(s["id"] for s in SETTINGS if s["fam"] == "live")
TRIG_IDS = tuple(s["id"] for s in SETTINGS if s["fam"] == "trig")
ID_V2_HEAD = next(s["id"] for s in SETTINGS if s["fam"] == "live" and s["lad"] == ("live", wo.LIVE_LADDER_A) and s["gate"] == ("live", 1, wo.LIVE_K1[0]))
ID_HEAD = TRIG_IDS[0]                                     # ladder A, 1-s range jump above the coin's own q99: fixed before the run
assert SETTINGS[ID_HEAD]["gate"] == ("trig", "range", 0.99) and SETTINGS[ID_HEAD]["lad"] == ("live", wo.LIVE_LADDER_A)
NULL_IDS = (ID_HEAD, ID_V2_HEAD)


# ---------------------------------------------------------------------------------------------- the trigger statistics (only prints before the second)
def second_counts(t, w0, ns1):
    """cnt[s] = the number of prints with t in [w0 + s STEP, w0 + (s + 1) STEP) (ns1 values)."""
    k = (np.asarray(t, dtype=np.int64) - int(w0)) // STEP
    ok = (k >= 0) & (k < ns1)
    return np.bincount(k[ok], minlength=ns1)[:ns1].astype(np.float64)


def move_counts(t, w0, ns1):
    """n1[s], n10[s] = the number of prints of the last 1 s / 10 s BEFORE the second s starts (the tape speed)."""
    cnt = second_counts(t, w0, ns1)
    n1 = np.zeros(ns1)
    n1[1:] = cnt[:-1]
    cs = np.concatenate([[0.0], np.cumsum(cnt)])
    s = np.arange(ns1)
    n10 = cs[s] - cs[np.maximum(s - 10, 0)]
    return n1, n10


def own_quantile(x, q, a, hi):
    """out[s] = the q-quantile of x[s - NW .. s - 1] for s in [a, hi) (needs >= SMINQ values, else NaN; x[s] itself and later values are NOT used); NaN outside [a, hi)."""
    out = np.full(len(x), np.nan)
    if hi > a:
        out[a:hi] = pd.Series(np.asarray(x[a:hi], dtype=np.float64)).rolling(NW, min_periods=SMINQ).quantile(q).shift(1).to_numpy()
    return out


@numba.njit(cache=True)
def hysteresis(trig, fade, a, hi):
    """on[s] for s in [a, hi): ARMED from a jump second until the first later second that is no jump and has the fade condition."""
    out = np.zeros(len(trig), np.int8)
    on = False
    for s in range(a, hi):
        if trig[s]:
            on = True
        elif on and fade[s]:
            on = False
        out[s] = 1 if on else 0
    return out


def trig_state(kind, q, r1, r10, n1, n10, tick, lo, hi):
    """The armed state (int8 per grid second, before the selector) of one trigger row; the state before the second lo is only warm-up (the history starts NW + 1 s before lo)."""
    if kind == "range":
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


def shift_state(state, sel_idx, off):
    """The timing shuffle: the state at the selector seconds rolled circularly by off (the armed count inside the selector and the stretches stay)."""
    act = np.zeros(len(state), np.int8)
    m = len(sel_idx)
    act[sel_idx] = np.roll(state[sel_idx], int(off) % m)
    return act


# ---------------------------------------------------------------------------------------------- one window
def run_window3(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, r10, n1, n10, lo, hi, buf):
    """All settings over one window -> (rows (m, 13) as FCOLS without coin / D, armed seconds per setting (-1 = not run), states {key: int8 state before the selector})."""
    ns1 = len(c)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    states = {}
    armsec = np.full(len(SETTINGS), -1, np.int64)
    rows = []
    for st in SETTINGS:
        gate = st["gate"]
        if gate is None:
            act = sel
        elif gate[0] == "live":
            _, w, k = gate
            key = ("live", w, k)
            if key not in states:
                okc = sg == sg
                states[key] = (okc & ((r1 if w == 1 else r10) >= k * np.where(okc, sg, 1.0))).astype(np.int8)
            act = (sel * states[key]).astype(np.int8)
        else:
            _, kind, q = gate
            key = ("trig", kind, q)
            if key not in states:
                states[key] = trig_state(kind, q, r1, r10, n1, n10, tick, lo, hi)
            act = (sel * states[key]).astype(np.int8)
        armsec[st["id"]] = int(act.sum())
        if not act.any():
            continue
        lad = np.ascontiguousarray(ladder[list(st["lad"][1])], dtype=np.float64) if st["lad"][0] == "known" else np.array(st["lad"][1], dtype=np.float64)
        n = wk.machines3(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, st["prm"], nofade, nofade, buf, 0)
        if n > wo.CAP:
            raise RuntimeError(f"row buffer overflow: setting {st['id']} {n} rows")
        if n:
            r = buf[:n]
            rows.append(np.column_stack([np.full(n, st["id"]), r[:, 0], r[:, 1], r[:, 2], lad[r[:, 2].astype(int)], r[:, 3:11]]))
    return (np.concatenate(rows) if rows else np.zeros((0, 13))), armsec, states


def null_window(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, states, coin, D, buf, m2_start):
    """The timing shuffle of one window for the rows of NULL_IDS: N_DRAWS draws -> {setting id: (usd_all, usd_m2, fills_all, fills_m2), each (N_DRAWS,)}. The fills are kept: a draw that did not fill is not a result (the verifier's rule)."""
    ns1 = len(c)
    sel_idx = np.flatnonzero(sel)
    m = len(sel_idx)
    out = {}
    if m < 2:
        return out
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, ns1)
    mode, fi = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    rng = np.random.default_rng([SEED, int(coin), int(D)])
    offs = rng.integers(1, m, size=N_DRAWS)
    for sid in NULL_IDS:
        st = SETTINGS[sid]
        gate = st["gate"]
        key = ("live", gate[1], gate[2]) if gate[0] == "live" else ("trig", gate[1], gate[2])
        state = states[key]
        if not state[sel_idx].any():
            continue
        lad = np.array(st["lad"][1], dtype=np.float64)
        ua, um, na, nm = np.zeros(N_DRAWS), np.zeros(N_DRAWS), np.zeros(N_DRAWS), np.zeros(N_DRAWS)
        for d in range(N_DRAWS):
            act = shift_state(state, sel_idx, offs[d])
            n = wk.machines3(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, tick, mode, st["fs"][fi], vf, st["prm"], nofade, nofade, buf, 0)
            if n:
                r = buf[:n]
                u = r[:, 8] * POS / 1e4
                ua[d] = u.sum()
                na[d] = n
                m2 = r[:, 3] >= m2_start
                um[d] = u[m2].sum()
                nm[d] = int(m2.sum())
        out[sid] = (ua, um, na, nm)
    return out


WCOLS3 = ("coin", "D", "wend", "vf", "nk", "status", "n_sel", "tape_end_ms") + tuple(f"arm_{s['id']}" for s in SETTINGS)


def coin_job(job):
    """One coin: every frozen window of the coin under every setting, then the timing shuffle of NULL_IDS. -> (fills (m, 15), window rows, {setting id: (usd_all, usd_m2) summed over the coin's windows}, tape fallbacks, null wall s)."""
    sym, coin, A, ev, rank_c, wins = job
    tape = wo.Tape(sym)
    t_last, depth, cls = A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= lv.HALF_BACK_S
    buf = np.zeros((wo.CAP, 11))
    F, Wr = [], []
    tot = {sid: tuple(np.zeros(N_DRAWS) for _ in range(4)) for sid in NULL_IDS}
    tnull = 0.0
    do_null = os.environ.get("NO_NULL", "") == ""
    for D, wend, vf, nk0 in wins:
        D, wend, vf = float(D), float(wend), int(vf)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        wrow = [coin, D, wend, vf, nk, 0, 0, np.nan] + [-1] * len(SETTINGS)
        if ladder is None or nk < MINKNOWN:
            wrow[5] = 4
            Wr.append(wrow)
            continue
        w0 = ((int(D - WARM)) // STEP) * STEP
        t, pe8, nv, ok = tape.slice2(D - WARM, wend + cf.TIMEOUT + 60_000, need_a=D)
        if not ok or len(t) < 1000:
            wrow[5] = 1 if not ok else 2
            Wr.append(wrow)
            continue
        wrow[7] = float(t[-1])
        ns = (int(t[-1]) - w0) // STEP + 1
        p = pe8.astype(np.float64) / 1e8
        i0 = int(np.searchsorted(t, D, side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[i0:])
        y, c, sg = grid_filter(t, p, w0, ns)
        us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
        lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
        predA = lv.predict_class(cls, t_last, D)[0] == 0
        sel = np.zeros(ns + 1, np.int8)
        sel[lo:hi] = lv.gate_masks(us[lo:hi], tk, retk, retflag, rank_c, lv.SELECTORS[wo.MAIN_SEL], predA)
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        n1, n10 = move_counts(t, w0, ns + 1)
        rows, armsec, states = run_window3(t, p, i0, i1, w0, y, c, sg, sel, ladder, tick, vf, r1, r10, n1, n10, lo, hi, buf)
        wrow[6] = int(sel.sum())
        wrow[8:] = armsec.tolist()
        Wr.append(wrow)
        if len(rows):
            F.append(np.column_stack([np.full(len(rows), coin), np.full(len(rows), D), rows]))
        if do_null:
            t0 = time.time()
            for sid, arrs in null_window(t, p, i0, i1, w0, y, c, sg, sel, tick, vf, states, coin, D, buf, M2_START).items():
                for j in range(4):
                    tot[sid][j][:] += arrs[j]
            tnull += time.time() - t0
    Fa = np.concatenate(F) if F else np.zeros((0, len(wo.FCOLS)))
    return sym, Fa, np.array(Wr, dtype=np.float64).reshape(-1, len(WCOLS3)), tot, tape.fallback, tnull


def stage_run(attrs_path, events_path, watch_path, outd, nproc=8):
    """outd holds frozen.npz (the windows and the frozen variants, copied from the v2 run); writes run.npz (fills of every setting, window rows, the timing-shuffle sums per coin)."""
    M, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    z = np.load(f"{outd}/frozen.npz")
    Wf = z["Wf"]
    only = set(os.environ.get("ONLY_SYMS", "").split(",")) - {""}
    jobs = []
    for c in np.unique(Wf[:, 1]).astype(int):
        sym = str(asyms[c])
        if only and sym not in only:
            continue
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        w = Wf[Wf[:, 1] == c]
        w = w[np.argsort(w[:, 2])]
        jobs.append((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(lv.NH, np.int16), w[:, [2, 3, 4, 5]]))
    jobs.sort(key=lambda j: -len(j[5]))
    t0 = time.time()
    Fs, Ws, fb, null_rows, tn = [], [], 0, [], 0.0
    with mp.Pool(nproc) as pool:
        for k, (sym, Fa, Wr, tot, f, tnull) in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            Fs.append(Fa)
            Ws.append(Wr)
            fb += f
            tn += tnull
            for sid, arrs in tot.items():
                null_rows.append((sym, sid) + tuple(arrs))
            print(f"{k + 1} / {len(jobs)} {sym}: windows {len(Wr)}, fills {len(Fa)}, null {tnull:.0f} s, {time.time() - t0:.0f} s", flush=True)
    F = np.concatenate(Fs) if Fs else np.zeros((0, len(wo.FCOLS)))
    Wr = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS3)))
    nsym = np.array([r[0] for r in null_rows])
    nsid = np.array([r[1] for r in null_rows], dtype=int)
    nua, num, nna, nnm = (np.array([r[2 + j] for r in null_rows]).reshape(len(null_rows), N_DRAWS) for j in range(4))
    np.savez_compressed(f"{outd}/run.npz", F=F, W=Wr, fcols=np.array(wo.FCOLS), wcols=np.array(WCOLS3), settings=np.array([s["name"] for s in SETTINGS]), null_sym=nsym, null_sid=nsid, null_all=nua, null_m2=num, null_n_all=nna, null_n_m2=nnm)
    print(f"run: coins {len(jobs)}, windows {len(Wr)}, fills {len(F)}, settings {len(SETTINGS)}, draws {N_DRAWS}, null wall (sum over coins) {tn:.0f} s, decoder fallbacks {fb}, wall {time.time() - t0:.0f} s", flush=True)


def _init_m2():
    global M2_START
    import datetime as dt
    M2_START = float((dt.date(2026, 9, 14) - cf.EPOCH).days * DAY_MS)


_init_m2()

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        stage_run(*sys.argv[2:6], nproc=int(sys.argv[6]) if len(sys.argv) > 6 else 8)
    elif cmd == "agg":
        import wick_trigger_agg
        wick_trigger_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
