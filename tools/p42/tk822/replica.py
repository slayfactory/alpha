"""TK-822 (PS-1115 §2): independent Python replica of the R2 lot exit path (src/breakout/tick/pos.rs, sim.rs, settle.rs).

R2 keys only (graph 0221): short, 8 limit takes x 1/16 of the lot (q = 50 %), stop s = 4 %, trail a = rr = 2 NATR,
return to level rf = 0.2 % / rk = 1 / rp = 1, breakeven off, xs = 1, lat = latx = 4 ms, slip = 1 bp, fees 3.15 / 1.26 bp.
Inputs of a lot come from the engine order log (ladder, stop, entry) and short-setup.csv (level price); the tape comes
from the proven tick store through tools/p42/tk816/tape.py (reader only). All prices are e8 integers; the lot runs in
the engine "long frame" (p = -px for a short) so every comparison is the engine's own.

Pessimistic knobs (engine values in brackets): rest_ms [0] - takes rest only from entry + rest_ms; need_q [0] - a take
fills only after the volume printed strictly through its price reached need_q coins; pend_takes [True] - takes keep
filling after the exit trigger; take_px_real - prices the takes are paid at (tick-rounded copy of the ladder).
"""
import sys

import numba
import numpy as np

sys.path.insert(0, "/data/p42-tk816/code")
import tape as tape_mod  # noqa: E402  (tick-store reader, TK-816 inventory)

DAY_MS = 86_400_000
LAT = 4
EW = 5
MULTS = [1000 + 4000 * i // 7 for i in range(8)]
K_STOP, K_TRAIL, K_RT, K_FORCED = 0, 1, 2, 3
KIND = {K_STOP: "stop", K_TRAIL: "trail", K_RT: "rt", K_FORCED: "forced"}
TAKER_BPS, MAKER_BPS = 3.15, 1.26
I64_MIN = -(2 ** 62)


@numba.njit(cache=True)
def sim_lot(t, px, bm, qty, i0, entry_ms, p0f, ef, tps, stop_base, lp, rt_d, a_dist, r_dist, touched0, rest_ms, need_q, pend_takes):
    """Frame prices (short: -px). Returns (exit_i, kind, n_takes, take_i[8], trig_ms). exit_i = -1: no exit in the data."""
    n_tp = tps.shape[0]
    take_i = np.full(n_tp, -1, np.int64)
    vol = np.zeros(n_tp, np.float64)
    next_tp = 0
    armed = False
    trail = I64_MIN
    maxp = p0f
    touched = touched0
    pend_due = -1
    pend_kind = -1
    trig = -1
    rest_t = entry_ms + rest_ms
    n = t.shape[0]
    for i in range(i0, n):
        ms = t[i]
        p = -px[i]
        if pend_due >= 0:
            if ms >= pend_due and not bm[i]:
                return i, pend_kind, next_tp, take_i, trig
            if not pend_takes:
                continue
            fill_only = True
        else:
            fill_only = False
            trail_lvl = trail if armed else I64_MIN
            sp = stop_base if stop_base > trail_lvl else trail_lvl
            if p <= sp:
                pend_kind = K_TRAIL if trail_lvl > stop_base else K_STOP
                pend_due = ms + LAT
                trig = ms
                continue
        # takes: prints strictly through, order resting, enough volume through
        if ms >= rest_t:
            for j in range(next_tp, n_tp):
                if p > tps[j]:
                    vol[j] += qty[i]
                else:
                    break
            while next_tp < n_tp and p > tps[next_tp] and vol[next_tp] >= need_q[next_tp]:
                take_i[next_tp] = i
                next_tp += 1
        if fill_only:
            continue
        if p > maxp:
            maxp = p
        if not armed and maxp - ef >= a_dist:
            armed = True
        if armed and maxp - r_dist > trail:
            trail = maxp - r_dist
        if not touched and p >= lp:
            touched = True
        if not touched:
            continue
        rtd = 0 if next_tp > 0 else rt_d
        if p <= lp - rtd:
            pend_kind = K_RT
            pend_due = ms + LAT
            trig = ms
    return -1, K_FORCED, next_tp, take_i, trig


def ladder_units(e, takes):
    """y = e * natr_e8 from the engine ladder (D_i = floor(y * m_i / 1e11)); returns (a_dist, exact, natr_e8 or None)."""
    lo, hi = 0, 1 << 200
    for tp, m in zip(takes, MULTS):
        d = e - tp
        lo = max(lo, -(-d * 10 ** 11 // m))
        hi = min(hi, -(-(d + 1) * 10 ** 11 // m) - 1)
    us = [u for u in range(-(-lo // e), hi // e + 1)]
    if len(us) >= 1:
        ys = {u * e * 2000 // 10 ** 11 for u in us}
        return min(ys), len(ys) == 1, us[0]
    a_lo, a_hi = lo * 2000 // 10 ** 11, hi * 2000 // 10 ** 11
    return a_lo, a_lo == a_hi, None


def ladder_from(e, natr_e8):
    return [e - e * natr_e8 * m // 10 ** 11 for m in MULTS]


class Tapes:
    def __init__(self, keep=6):
        self.t = {}
        self.keep = keep

    def span(self, sym, a, b):
        if sym not in self.t:
            if len(self.t) > 40:
                self.t.clear()
            self.t[sym] = tape_mod.Tape(sym, keep=self.keep)
        return self.t[sym].span(a, b)


def last_seller(t, px, bm, t_abs, cap=EW):
    """Engine entry proxy: last seller-aggressor print with time <= t_abs not older than cap ms -> (px, i) or None."""
    hi = int(np.searchsorted(t, t_abs, "right"))
    i = hi - 1
    while i >= 0 and t_abs - t[i] <= cap:
        if bm[i]:
            return int(px[i]), i
        i -= 1
    return None


def first_seller(t, px, bm, t_abs):
    """First seller-aggressor print with time >= t_abs -> (ms, px) or None."""
    i = int(np.searchsorted(t, t_abs, "left"))
    while i < len(t):
        if bm[i]:
            return int(t[i]), int(px[i])
        i += 1
    return None


def run_lot(tapes, sym, sig_abs, entry_abs, p0, e, takes, stop_px, lp, size_u, horizon_days=2, rest_ms=0, kvol=0.0, pend_takes=True, take_pay=None, mult=3.0):
    """One short lot. Prices real e8; times abs ms. Returns dict with legs and money on the engine notional (size_u micro-$)."""
    lots = [size_u * 50 // (100 * 8)] * 8
    a_dist, exact, _ = ladder_units(e, takes)
    rt_d = lp * 200 // 100_000
    need = np.array([kvol * (lots[j] / 1e6 * mult) / (takes[j] / 1e8) for j in range(8)], np.float64)
    tps = np.array([-x for x in takes], np.int64)
    days = horizon_days
    while True:
        t, px, q, bm = tapes.span(sym, sig_abs, (entry_abs // DAY_MS + days) * DAY_MS - 1)
        i0 = int(np.searchsorted(t, entry_abs, "right"))
        # rp: a print at or beyond the level between the signal and the fill (inclusive)
        j0 = int(np.searchsorted(t, sig_abs, "left"))
        touched0 = bool(np.any(px[j0:i0] <= lp))
        xi, kind, n_takes, take_i, trig = sim_lot(t, px, bm, q, i0, entry_abs, -p0, -e, tps, -stop_px, -lp, rt_d, a_dist, a_dist, touched0, rest_ms, need, pend_takes)
        if xi >= 0 or days > 40:
            break
        days += 8
    pay = take_pay or takes
    legs = [(int(t[take_i[j]]), pay[j], lots[j], True) for j in range(n_takes)]
    rem = size_u - sum(lots[:n_takes])
    if xi >= 0:
        xp = int(px[xi])
        legs.append((int(t[xi]), xp + xp // 10_000, rem, False))
        exit_ms = int(t[xi])
    else:
        xp = int(px[-1])
        legs.append((int(t[-1]), xp + xp // 10_000, rem, False))
        exit_ms = int(t[-1])
    gross = fees = 0.0
    n0 = size_u / 1e6
    fees += n0 * TAKER_BPS / 1e4
    for ms, lpx, u, maker in legs:
        uu = u / 1e6
        gross += uu * -1.0 * (lpx - e) / e
        fees += uu * (lpx / e) * (MAKER_BPS if maker else TAKER_BPS) / 1e4
    return {"legs": legs, "kind": KIND[kind], "takes": n_takes, "exit_ms": exit_ms, "trig": int(trig), "gross": gross, "fees": fees, "net": gross - fees, "a_exact": exact}
