"""TK-985 amendment 10 (PS-1347 §1 + PS-1348): the 12 event rules E1-E12 as pure functions of the stored tape.

A rule = `fire(ctx) -> (t_fire_ms, state) | None`; ctx = `Ctx(meta, bars, book)` of ONE trade (see `ev_tape.py` for the arrays). Nothing is tuned: every threshold is the one of PS-1347 §1.

Conventions (all stated here, checked by the critic):
- Grid. Bar k = second `b0 + k`; a rule is decided at the END of a bar, t = (b0 + k + 1) * 1000, from bars <= k only (causal: `tests` shift the data after t). The decision is
  needed only while the position is open: t > entry (the bar containing the entry ms ends after it) and t < base exit ms (E3: up to the bar of the stop trigger, see there).
- States at t (short, level below). P = lot 1 open and the lot-2 order pending (placed, neither filled nor cancelled); F = lot 2 filled, before the break; B = the price went
  0,1 % beyond the level (first bar whose low <= level x 0,999 at/after the entry bar; B from the end of that bar on, every lot-2 status); N = none of these (lot 2 cancelled or never
  placed, no break). `S` = the signal moment of the entry rules E6 / E9.
- Reference windows. «30-min pre-entry median» = median of ROLLING window sums (step 1 s, windows fully inside the 30 min before the signal bar = bars 0 .. ks - 1, ks = the signal bar):
  30-s taker-sell notional (E1, E5), 5-s taker-buy notional (E3), 60-s taker-sell notional (E6). Median 0 or a missing second in the reference = the rule is NOT evaluable on that trade
  (no firing; counted by `ref_status`). «volume» = notional (price x qty) of the taker side; sell = taker sell = the aggressor hits the bid, our way (down).
- E1  P, F: sum(sell, last 30 s) >= 2 x med30  and calm = NO LOWER LOW by more than 1 bp over the 30-s window (amendment 13 / V5; bar LOWS, not endpoints: (lo of the window's first
  bar - the lowest bar low of the window) <= 1 bp of that first low; a rise is calm, a dip-and-back is not). Action (ev_cf): every lot's stop -> the window's high x (1 + 1 bp).
- E2  P: from 30 bars after the entry bar (the last 30 s lie after the entry): sum(sell, last 30 s) < 1/3 x sum(sell, the 30 bars before the entry bar) (that sum > 0).
- E3  any state: a lot whose BASE exit is a hard-stop fill (role stop, note `stop`, trigger ms = aux) touched its stop on a burst: sum(taker-buy, 5 bars ending at the trigger bar) >=
  3 x med5b. t = end of the trigger bar. (The «5-s VWAP is back inside» of the thesis is the OUTCOME of the hold, not a causal condition: from t the hard stops are 5-s-VWAP
  stops, see ev_cf. If the VWAP is still beyond, the stop fires one bar later.)
- E4  any state, at the end of every BTCUSDT minute (amendment 13 / V5): the minute return r = close_m / close_{m-1} - 1 >= 3 x sigma, sigma = std (ddof 1) of the previous <= 60 minute
  returns (>= 30 required)  OR  a BTC short-liquidation burst: the minute's BTCUSDT short-liquidation notional (side BUY = a short liquidated = a forced buyer) > 0 and >= the MAX
  of the per-minute BTCUSDT short-liquidation notional of the previous <= 60 minutes (>= 30 minutes with data required; a minute without an hour file is not data; round 17 item 2: was the 95th pct).
- E5  B (amendment 13 / V5; the old volume clause is removed): fuel = the forced seller observed directly: sum(long-liquidation notional of the coin, the 30 bars AFTER the break bar kb:
  bars kb + 1 .. kb + 30) > 0 and >= the median of the rolling 30-s long-liquidation sums of the coin over the 30 min before the signal (bars 0 .. ks - 1; the median may be 0). One decision,
  at the end of bar kb + 30 (t = t_of_k(kb + 30)); every second of those windows needs `liq_ok`. Action: add a half lot (ev_cf, unchanged).
- E6  at the signal (t = sig): sum(sell, 60 bars before the signal bar) < median of the rolling 60-s sell sums of the 30 min before (strict <; median 0 -> not evaluable).
- E7  any state: MFE of lot 1 since the entry (entry price - lowest bar low) >= 0,5 % of the entry price and taker-buy share over the last 30 s >= 60 % (total > 0). Trigger unchanged;
  action (amendment 13 / V5, ev_cf): stop behind the flip window's (the last 30 s) high x (1 + 1 bp), only where tighter than the base stop in force.
- E8  F, B, in profit (last < the mean entry price of the filled lots) (amendment 13 / V5): start = a CLUSTER of long liquidations in the 60 s ending at bar k - 30 (bars k-89 .. k-30): the
  number of long-liquidation prints >= 3 OR (the coin's 95th pct p of the rolling 60-s long-liquidation notional over the 30 min before the signal, bars 0 .. ks - 1, is > 0 AND notional > 0 and
  notional >= p; where p = 0 the print clause alone, round 17 item 1); end = then NO long liquidation for 30 s (sum over bars k-29 .. k == 0). Fires at the first such k. All seconds k-89 .. k and the reference window need a liquidation file
  (`liq_ok`). (On a coin with no liquidation in the reference window the 95th pct is 0 and «>= 0» would hold on every second; round 17 item 1 drops the notional clause there.)
- E9  at the signal (t = sig): wall = the largest single bid level (price x qty) with level <= price <= best bid in the L2 snapshot at the entry (TK-984 capture at `cap_t` = e1 fill,
  status ok) >= 5 x the median bid level size of that snapshot. DEVIATION (stated): the captures hold one snapshot at the fill, no 30-min level history and no book after it, so the
  «30-min median» is the median of the snapshot's bid levels (+-25 % of the mid) and the «refilled >= 80 % within 5 s after a hit» clause cannot be evaluated: E9 = the size clause only.
- E10 P: the first bar end >= entry + 530 s, if the state there is P and the base position is still open.
- E11 B: after the break bar kb, last[k] >= level (returned through the level) and sum(buy, last 30 s) > sum(sell, the 30 bars ending at the break bar).
- E12 never evaluated: the sweep needs the book at the break moment and no capture holds it (amendment 10 §1); printed as «no book».

Amendment 13 (critic round 13, V1 - V7) adds to this module:
- `CLASS` (V1): EVENT = E3, E8, E11, E12; INDICATOR = E1, E4, E5, E7; TIMER-FILTER = E2, E6, E9, E10 (column `cls` of rows.csv). «Event» is claimed only for the event family.
- `earliest_s(ctx, rule)` (V2): the earliest possible firing second AFTER THE ENTRY, from the rule definition: E1 / E6 / E7 / E8 / E9 / E12 0 (their windows may use pre-entry seconds or
  they act at the signal), E2 30 (its 30-s window lies after the entry), E5 30 (the 30 s after the break, the break is at the entry bar at the earliest), E10 530, E11 1 (the bar after
  the break), E3 = the first hard-stop trigger of the trade (nan: no hard stop = the rule cannot fire), E4 = the first BTC minute end after the entry (0 .. 60 s, per trade).
  Column `t_min_s`; ev_read prints b_t = the base rate among trades still open at that second (base exit > entry + t_min_s).
- `uncond_counts(ctx, rule)` (V3): the STATE-FREE part of the condition (no state P / F / B, no entry, no our stop, no our level) evaluated on every second of the 30-min pre-signal
  window (bars 0 .. ks - 1, windows fully inside it): (seconds evaluated, seconds holding). E1: calm + sell >= 2 x med30; E2: sell 30 s < 1/3 x the 30 s before; E4: the BTC minute
  condition on the minute ends of the window (unit = minutes); E5: long-liquidation 30-s sum > 0 and >= the median of the 30-s sums; E7: taker-buy share of the last 30 s >= 60 % (the
  MFE clause is our position's); E8: cluster ending 30 s ago + quiet 30 s. No state-free condition (`UNCOND_REASON` is printed instead): E3, E6, E9, E10, E11, E12.
"""
from __future__ import annotations

import numpy as np

TAKER_BP = 3.15          # engine leg fees after the 10 % rebate (src/breakout/costs.rs: taker 3.5, maker 1.4 bps x 0.9)
MAKER_BP = 1.26
SLIP_BP = 1.0            # engine slip_bps
LATX_MS = 4              # engine lat_exit_ms
BREAK_FRAC = 0.001
P, F, B, N, S = "P", "F", "B", "N", "S"
RULES = ("E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9", "E10", "E11", "E12")
ENTRY_RULES = ("E6", "E9")
BOOK_RULES = ("E9", "E12")
EVENT, INDICATOR, TIMER = "EVENT", "INDICATOR", "TIMER-FILTER"
CLASS = dict(E1=INDICATOR, E2=TIMER, E3=EVENT, E4=INDICATOR, E5=INDICATOR, E6=TIMER, E7=INDICATOR, E8=EVENT, E9=TIMER, E10=TIMER, E11=EVENT, E12=EVENT)
EVENT_FAMILY = tuple(r for r in RULES if CLASS[r] == EVENT)                    # E3, E8, E11, E12
EARLIEST_S = dict(E1=0.0, E2=30.0, E5=30.0, E6=0.0, E7=0.0, E8=0.0, E9=0.0, E10=530.0, E11=1.0, E12=0.0)
UNCOND_REASON = dict(E3="needs our hard stop", E6="entry-time filter", E9="entry-time (the book at the entry)", E10="timer, no market condition", E11="needs our level break",
                     E12="no book")
UNCOND_MAX = 0.10        # a state-free condition holding on more than this share of the pre-signal seconds is not an event


# ───────────────────────────── trade structure from the order log ─────────────────────────────

def parse_lots(orders) -> dict:
    """Order log [lot, role, event, ms, px_e8, size_u, note, aux_ms] -> {lot: dict(ent_ms, ent_px, size, outs [(ms, px, size, maker, kind)], stops [(ms, px)], exit_ms, exit_kind, trig_ms)}
    plus the key -1: dict(e2_place, e2_fill, e2_cancel) of the lot-2 order."""
    lots: dict = {}
    e2 = dict(e2_place=None, e2_fill=None, e2_cancel=None)
    for lot, role, ev, ms, px, size, note, aux in sorted(orders, key=lambda o: o[3]):
        L = lots.setdefault(lot, dict(ent_ms=None, ent_px=None, size=0, outs=[], stops=[], exit_ms=None, exit_kind=None, trig_ms=0))
        if role in ("e1", "e2") and ev == "fill":
            L["ent_ms"], L["ent_px"], L["size"] = ms, px, size
            if role == "e2":
                e2["e2_fill"] = ms
        elif role == "e2" and ev == "place":
            e2["e2_place"] = ms
        elif role == "e2" and ev == "cancel":
            e2["e2_cancel"] = ms
        elif role == "stop" and ev in ("place", "reprice"):
            L["stops"].append((ms, px))
        elif role == "stop" and ev == "fill":
            L["exit_kind"] = "stop" if note == "stop" else "trail"
            L["outs"].append((ms, px, size, False, L["exit_kind"]))
            L["trig_ms"] = aux
        elif role == "take" and ev == "fill":
            L["outs"].append((ms, px, size, True, "take"))
            L["exit_kind"] = "take"
        elif role == "rt" and ev == "fill":
            L["outs"].append((ms, px, size, False, "rt"))
            L["exit_kind"] = "rt"
    lots = {k: v for k, v in lots.items() if v["ent_ms"] is not None}
    for L in lots.values():
        L["exit_ms"] = max((o[0] for o in L["outs"]), default=None)
    lots[-1] = e2
    return lots


def roll(x: np.ndarray, w: int) -> np.ndarray:
    """r[k] = sum of x[k - w + 1 .. k]; NaN for k < w - 1."""
    c = np.concatenate(([0.0], np.cumsum(x, dtype=np.float64)))
    r = np.full(len(x), np.nan)
    if len(x) >= w:
        r[w - 1:] = c[w:] - c[:-w]
    return r


def roll_min(x: np.ndarray, w: int) -> np.ndarray:
    """r[k] = min of x[k - w + 1 .. k]; NaN for k < w - 1."""
    r = np.full(len(x), np.nan)
    if len(x) >= w:
        r[w - 1:] = np.lib.stride_tricks.sliding_window_view(np.asarray(x, np.float64), w).min(axis=1)
    return r


def roll_max(x: np.ndarray, w: int) -> np.ndarray:
    """r[k] = max of x[k - w + 1 .. k]; NaN for k < w - 1."""
    r = np.full(len(x), np.nan)
    if len(x) >= w:
        r[w - 1:] = np.lib.stride_tricks.sliding_window_view(np.asarray(x, np.float64), w).max(axis=1)
    return r


def window_high(ctx: "Ctx", k: int, w: int = 30) -> float:
    """highest bar high of the w bars ending at bar k (the flip / absorption window of E1 / E7); fewer bars at the start of the tape."""
    return float(ctx.hi[max(0, k - w + 1):k + 1].max())


class Ctx:
    """One trade: meta (record of ev_tape), bars (dict of arrays of ev_tape incl. liq_* / btc_*), book (dict or None)."""

    def __init__(self, meta: dict, bars: dict, book: dict | None = None):
        self.m, self.bars, self.book = meta, bars, book
        self.b0 = int(bars["b0"])
        self.n = len(bars["last"])
        for k in ("hi", "lo", "first", "last", "bv", "sv", "qty", "cnt", "ok", "xp", "xt"):
            setattr(self, k, np.asarray(bars[k]))
        self.liq_long = np.asarray(bars["liq_long"]) if "liq_long" in bars else np.zeros(self.n)
        self.liq_ok = np.asarray(bars["liq_ok"]) if "liq_ok" in bars else np.zeros(self.n, bool)
        self.liq_long_n = np.asarray(bars["liq_long_n"]) if "liq_long_n" in bars else np.zeros(self.n)
        self.sym, self.sig, self.ent, self.ext = meta["sym"], int(meta["sig"]), int(meta["ent"]), int(meta["ext"])
        self.level = int(meta.get("level_e8", 0))
        self.lots = parse_lots(meta["orders"])
        self.ks = self.sig // 1000 - self.b0
        self.ke = self.ent // 1000 - self.b0
        self.kl = min(self.n - 1, (self.ext + 999) // 1000 - 2 - self.b0)          # last bar whose end is < the base exit
        self.t_end = (self.b0 + np.arange(self.n, dtype=np.int64) + 1) * 1000
        self._bad = np.concatenate(([0], np.cumsum(~self.ok)))
        self._lbad = np.concatenate(([0], np.cumsum(~self.liq_ok.astype(bool))))
        self._ref: dict = {}
        self._state = None
        self._brk = None

    # ---- helpers
    def k_of_t(self, t: int) -> int:
        """Bar that ENDS at t (t on the grid)."""
        return t // 1000 - self.b0 - 1

    def t_of_k(self, k: int) -> int:
        return (self.b0 + k + 1) * 1000

    def okw(self, k0: int, k1: int) -> bool:
        """no unreadable second in bars k0 .. k1 (and the window lies inside the tape)."""
        return k0 >= 0 and k1 < self.n and self._bad[k1 + 1] - self._bad[k0] == 0

    def wsum(self, x: np.ndarray, k0: int, k1: int) -> float:
        return float(x[k0:k1 + 1].sum())

    # ---- reference medians (30 min before the signal bar)
    def ref(self, name: str):
        """median of the rolling sums of the 30 min before the signal bar: 'sv30', 'bv5', 'sv60'; None = not evaluable (hole, short tape, median <= 0)."""
        if name in self._ref:
            return self._ref[name]
        x, w = dict(sv30=(self.sv, 30), bv5=(self.bv, 5), sv60=(self.sv, 60))[name]
        v = None
        k0, k1 = self.ks - 1800, self.ks - 1
        if k0 >= 0 and k1 < self.n and self.okw(k0, k1):
            r = roll(x[k0:k1 + 1], w)[w - 1:]
            med = float(np.median(r)) if len(r) else 0.0
            v = med if med > 0 else None
        self._ref[name] = v
        return v

    def ref_liq(self, name: str):
        """liquidation references of the coin over the 30 min before the signal bar (bars 0 .. ks - 1, rolling windows fully inside, step 1 s): 'lq30' = the median of the 30-s long-liquidation
        sums (E5), 'lq60' = the 95th pct of the 60-s long-liquidation sums (E8). May be 0 (no liquidation in the window); None = a second of the window has no liquidation file (not evaluable)."""
        key = "liq_" + name
        if key in self._ref:
            return self._ref[key]
        w, q = dict(lq30=(30, 50.0), lq60=(60, 95.0))[name]
        v = None
        k0, k1 = self.ks - 1800, self.ks - 1
        if k0 >= 0 and k1 < self.n and self.liqw(k0, k1):
            r = roll(self.liq_long[k0:k1 + 1], w)[w - 1:]
            v = float(np.percentile(r, q)) if len(r) else None
        self._ref[key] = v
        return v

    def liqw(self, k0: int, k1: int) -> bool:
        """a liquidation file covers every second of bars k0 .. k1 (and the window lies inside the tape)."""
        return k0 >= 0 and k1 < self.n and self._lbad[k1 + 1] - self._lbad[k0] == 0

    # ---- break / state
    def break_bar(self):
        """First bar >= the entry bar whose low is <= level x 0,999 (None: no break within the tape)."""
        if self._brk is None:
            kb = -1
            if self.level > 0:
                hit = np.flatnonzero(self.lo[self.ke:] <= self.level * (1.0 - BREAK_FRAC))
                hit = hit[self.cnt[self.ke:][hit] > 0] if len(hit) else hit
                kb = int(hit[0]) + self.ke if len(hit) else -1
            self._brk = kb
        return self._brk if self._brk >= 0 else None

    def states(self) -> np.ndarray:
        """State code per bar end: 0 P, 1 F, 2 B, 3 N."""
        if self._state is None:
            e2 = self.lots[-1]
            t = self.t_end
            st = np.full(self.n, 3, np.int8)
            pend_end = e2["e2_fill"] if e2["e2_fill"] is not None else e2["e2_cancel"]
            if e2["e2_place"] is not None:                              # pending: from the place to the fill / cancel (exclusive)
                st[(t > e2["e2_place"]) & ((t < pend_end) if pend_end is not None else True)] = 0
            if e2["e2_fill"] is not None:
                st[t >= e2["e2_fill"]] = 1
            kb = self.break_bar()
            if kb is not None:
                st[kb:] = 2
            self._state = st
        return self._state

    def state_at_k(self, k: int) -> str:
        return "PFBN"[int(self.states()[k])]

    def state_at_ms(self, ms: int) -> str:
        """state at an arbitrary ms (E3: at the stop trigger, before the base exit closed the position)."""
        e2 = self.lots[-1]
        kb = self.break_bar()
        if kb is not None and ms >= self.t_end[kb]:
            return B
        if e2["e2_fill"] is not None and ms >= e2["e2_fill"]:
            return F
        end = e2["e2_fill"] if e2["e2_fill"] is not None else e2["e2_cancel"]
        if e2["e2_place"] is not None and ms > e2["e2_place"] and (end is None or ms < end):
            return P
        return N

    # ---- position facts at a bar end
    def mean_entry(self) -> np.ndarray:
        """mean entry price of the lots filled by each bar end (nan before the entry)."""
        out = np.full(self.n, np.nan)
        ents = sorted((L["ent_ms"], L["ent_px"]) for k, L in self.lots.items() if k >= 0)
        for i, (t0, _p) in enumerate(ents):
            out[self.t_end >= t0] = np.mean([p for _t, p in ents[: i + 1]])
        return out

    def exc_bps(self, k: int) -> float:
        """excursion since entry, our way (down) = +, bps of the lot-1 entry price, at the last price of bar k."""
        e = self.lots[min(l for l in self.lots if l >= 0)]["ent_px"]
        return (e - int(self.last[k])) / e * 1e4


def _first(ctx: Ctx, mask: np.ndarray):
    """first True of mask -> (t_fire, state) or None."""
    idx = np.flatnonzero(mask)
    if len(idx) == 0:
        return None
    k = int(idx[0])
    return ctx.t_of_k(k), ctx.state_at_k(k)


def _window_mask(ctx: Ctx, k_from: int, k_to: int) -> np.ndarray:
    m = np.zeros(ctx.n, bool)
    if k_to >= k_from:
        m[k_from:k_to + 1] = True
    return m


def _ok_mask(ctx: Ctx, w: int) -> np.ndarray:
    """bars k where bars k - w .. k are all readable (the window of a rule needing w + 1 bars)."""
    c = ctx._bad
    k = np.arange(ctx.n)
    lo = np.maximum(k - w, 0)
    return (k - w >= 0) & (c[k + 1] - c[lo] == 0)


def _liq_ok_mask(ctx: Ctx, w: int) -> np.ndarray:
    """bars k where a liquidation file covers every second of bars k - w .. k."""
    c = ctx._lbad
    k = np.arange(ctx.n)
    lo = np.maximum(k - w, 0)
    return (k - w >= 0) & (c[k + 1] - c[lo] == 0)


# ───────────────────────────── condition masks (True = the rule condition holds at the end of bar k, in its eligible range) ─────────────────────────────

def calm_low(ctx: Ctx) -> np.ndarray:
    """E1 calm (amendment 13): at the end of bar k (30-s window = bars k-29 .. k) there is NO LOWER LOW by more than 1 bp: (the low of the window's first bar - the lowest bar low of the
    window) <= 1 bp of that first low. False where the window does not fit the tape."""
    lo = ctx.lo.astype(np.float64)
    first = np.full(ctx.n, np.nan)
    if ctx.n >= 30:
        first[29:] = lo[:ctx.n - 29]
    mn = roll_min(lo, 30)
    with np.errstate(invalid="ignore"):
        return (first - mn) <= 1e-4 * first


def cond_E1(ctx: Ctx) -> np.ndarray:
    med = ctx.ref("sv30")
    if med is None:
        return np.zeros(ctx.n, bool)
    r = roll(ctx.sv, 30)
    with np.errstate(invalid="ignore", divide="ignore"):
        vol = r >= 2.0 * med
    st = ctx.states()
    return _window_mask(ctx, ctx.ke, ctx.kl) & vol & calm_low(ctx) & np.isin(st, (0, 1)) & _ok_mask(ctx, 29)


def cond_E2(ctx: Ctx) -> np.ndarray:
    k0 = ctx.ke - 30
    if k0 < 0 or not ctx.okw(k0, ctx.ke - 1):
        return np.zeros(ctx.n, bool)
    base = ctx.wsum(ctx.sv, k0, ctx.ke - 1)
    if base <= 0:
        return np.zeros(ctx.n, bool)
    r = roll(ctx.sv, 30)
    with np.errstate(invalid="ignore"):
        low = r < base / 3.0
    return _window_mask(ctx, ctx.ke + 30, ctx.kl) & low & (ctx.states() == 0) & _ok_mask(ctx, 29)


def hard_stop_triggers(ctx: Ctx):
    """[(lot, trigger_bar, stop_px_at_trigger)] for lots whose base exit is a hard-stop fill."""
    out = []
    for lot, L in ctx.lots.items():
        if lot < 0 or L["exit_kind"] != "stop" or not L["trig_ms"]:
            continue
        px = [p for ms, p in L["stops"] if ms <= L["trig_ms"]]
        out.append((lot, L["trig_ms"] // 1000 - ctx.b0, px[-1] if px else 0))
    return out


def cond_E3(ctx: Ctx) -> np.ndarray:
    m = np.zeros(ctx.n, bool)
    med = ctx.ref("bv5")
    if med is None:
        return m
    r = roll(ctx.bv, 5)
    for lot, kt, _px in hard_stop_triggers(ctx):
        if ctx.ke <= kt < ctx.n and ctx.okw(kt - 4, kt) and r[kt] >= 3.0 * med:
            m[kt] = True
    return m


BTC_SIGMA_K = 3.0        # E4: the BTC minute return in sigmas


def btc_events(ctx: Ctx):
    """E4 on the stored BTCUSDT minutes: (t_end ms of each minute, evaluable, holds). Part A: the minute return >= 3 sigma of the previous <= 60 returns (>= 30 required, sigma > 0);
    part B (round 17 item 2): the minute's BTC short-liquidation notional > 0 and >= the MAX of the previous <= 60 minutes with data (>= 30 required, the minute itself needs data; the old «>= 95th pct»
    held on 1 minute in 20 by definition). evaluable = A or B can
    be evaluated at this minute; holds = A or B is true."""
    b = ctx.bars
    if "btc_c" not in b or len(b["btc_c"]) < 3:
        return np.zeros(0, np.int64), np.zeros(0, bool), np.zeros(0, bool)
    m0, c, ok = int(b["btc_m0"]), np.asarray(b["btc_c"], np.float64), np.asarray(b["btc_ok"])
    nm = len(c)
    ret = np.full(nm, np.nan)
    good = (c[:-1] > 0) & (c[1:] > 0) & ok[:-1] & ok[1:]
    ret[1:][good] = c[1:][good] / c[:-1][good] - 1.0
    lq = np.asarray(b["btc_liq_short"], np.float64) if "btc_liq_short" in b else np.zeros(nm)
    lok = np.asarray(b["btc_liq_ok"], bool) if "btc_liq_ok" in b else np.zeros(nm, bool)
    ev, hold = np.zeros(nm, bool), np.zeros(nm, bool)
    for i in range(1, nm):
        prev = ret[max(1, i - 60):i]
        prev = prev[~np.isnan(prev)]
        if len(prev) >= 30 and not np.isnan(ret[i]):
            ev[i] = True
            sd = float(prev.std(ddof=1))
            if sd > 0 and ret[i] >= BTC_SIGMA_K * sd:
                hold[i] = True
        if lok[i]:
            pl = lq[max(0, i - 60):i][lok[max(0, i - 60):i]]
            if len(pl) >= 30:
                ev[i] = True
                if lq[i] > 0 and lq[i] >= float(pl.max()):
                    hold[i] = True
    return (m0 + np.arange(nm, dtype=np.int64) + 1) * 60_000, ev, hold


def btc_signals(ctx: Ctx):
    """bool array over bars: True at the end of a BTCUSDT minute where E4 holds (inside the position: ke <= k <= kl)."""
    m = np.zeros(ctx.n, bool)
    t_end, _ev, hold = btc_events(ctx)
    k = t_end // 1000 - ctx.b0 - 1
    sel = hold & (k >= ctx.ke) & (k <= ctx.kl) & (k < ctx.n)
    m[k[sel]] = True
    return m


def cond_E4(ctx: Ctx) -> np.ndarray:
    return btc_signals(ctx)


def cond_E5(ctx: Ctx) -> np.ndarray:
    """E5 (amendment 13): one decision at the end of bar kb + 30 (kb = the break bar): the coin's long-liquidation notional of the 30 bars after the break > 0 and >= the median of the
    rolling 30-s sums of the 30 min before the signal."""
    m = np.zeros(ctx.n, bool)
    kb = ctx.break_bar()
    if kb is None:
        return m
    k = kb + 30
    if k > ctx.kl or k >= ctx.n or not ctx.liqw(kb + 1, k):
        return m
    med = ctx.ref_liq("lq30")
    if med is None:
        return m
    s = float(ctx.liq_long[kb + 1:k + 1].sum())
    if s > 0 and s >= med:
        m[k] = True
    return m


def cond_E7(ctx: Ctx) -> np.ndarray:
    e = ctx.lots[min(l for l in ctx.lots if l >= 0)]["ent_px"]
    mfe = np.full(ctx.n, np.nan)
    low = np.minimum.accumulate(ctx.lo[ctx.ke:])
    mfe[ctx.ke:] = (e - low) / e
    rb, rs = roll(ctx.bv, 30), roll(ctx.sv, 30)
    with np.errstate(invalid="ignore", divide="ignore"):
        share = rb / (rb + rs)
        ok = (mfe >= 0.005) & (share >= 0.6) & ((rb + rs) > 0)
    return _window_mask(ctx, ctx.ke, ctx.kl) & ok & _ok_mask(ctx, 29)


def cluster_quiet(ctx: Ctx) -> np.ndarray | None:
    """E8 liquidation pattern (amendment 13) at the end of bar k: a cluster of long liquidations in the 60 s ending at bar k - 30 (bars k-89 .. k-30: >= 3 prints, or notional > 0 and >=
    the coin's 95th pct of the rolling 60-s notional over the 30 min before the signal, used ONLY where that pct is > 0, else >= 3 prints alone) and then no long liquidation for 30 s (bars k-29 .. k).
    None = no reference (liquidation file missing)."""
    p95 = ctx.ref_liq("lq60")
    if p95 is None:
        return None
    la, ln, lb = roll(ctx.liq_long, 60), roll(ctx.liq_long_n, 60), roll(ctx.liq_long, 30)     # la / ln[k] = bars k-59..k ; lb[k] = bars k-29..k
    prev_a, prev_n = np.full(ctx.n, np.nan), np.full(ctx.n, np.nan)
    if ctx.n > 30:
        prev_a[30:], prev_n[30:] = la[:-30], ln[:-30]                       # bars k-89 .. k-30
    with np.errstate(invalid="ignore"):
        cl = prev_n >= 3
        if p95 > 0:                                                       # round 17 item 1: the notional clause only where the coin's reference 95th pct is above 0 (else it would be «any print»)
            cl = cl | ((prev_a > 0) & (prev_a >= p95))
        return cl & (lb == 0)


def cond_E8(ctx: Ctx) -> np.ndarray:
    cq = cluster_quiet(ctx)
    if cq is None:
        return np.zeros(ctx.n, bool)
    ent = ctx.mean_entry()
    with np.errstate(invalid="ignore"):
        prof = ctx.last < ent
    return _window_mask(ctx, ctx.ke, ctx.kl) & cq & prof & _liq_ok_mask(ctx, 89) & np.isin(ctx.states(), (1, 2))


def cond_E10(ctx: Ctx) -> np.ndarray:
    m = np.zeros(ctx.n, bool)
    k = int(np.searchsorted(ctx.t_end, ctx.ent + 530_000, "left"))
    if k <= ctx.kl and ctx.ke <= k < ctx.n and ctx.states()[k] == 0:
        m[k] = True
    return m


def cond_E11(ctx: Ctx) -> np.ndarray:
    kb = ctx.break_bar()
    m = np.zeros(ctx.n, bool)
    if kb is None or kb < 29 or not ctx.okw(kb - 29, kb):
        return m
    ref = ctx.wsum(ctx.sv, kb - 29, kb)
    if ref <= 0:
        return m
    with np.errstate(invalid="ignore"):
        ok = (roll(ctx.bv, 30) > ref) & (ctx.last >= ctx.level)
    ok[: kb + 1] = False
    return _window_mask(ctx, ctx.ke, ctx.kl) & ok & (ctx.states() == 2) & _ok_mask(ctx, 29)


COND = dict(E1=cond_E1, E2=cond_E2, E3=cond_E3, E4=cond_E4, E5=cond_E5, E7=cond_E7, E8=cond_E8, E10=cond_E10, E11=cond_E11)


# ───────────────────────────── entry rules (at the signal) ─────────────────────────────

def fire_E6(ctx: Ctx):
    med = ctx.ref("sv60")
    k0, k1 = ctx.ks - 60, ctx.ks - 1
    if med is None or not ctx.okw(k0, k1):
        return None
    return (ctx.sig, S) if ctx.wsum(ctx.sv, k0, k1) < med else None


def wall_at_entry(book: dict | None, sig: int, ent: int, level_e8: int):
    """E9 size clause on the capture at the entry: (fires, ratio, n_levels) or None when there is no usable snapshot."""
    if book is None or level_e8 <= 0:
        return None
    ct = np.asarray(book["cap_t"])
    idx = np.flatnonzero((ct >= sig) & (ct <= ent + 8))
    if len(idx) == 0:
        return None
    i = int(idx[0])
    a, b = int(book["cap_off_b"][i]), int(book["cap_off_b"][i + 1])
    bp, bq = np.asarray(book["bp"][a:b], np.float64), np.asarray(book["bq"][a:b], np.float64)
    if len(bp) < 5:
        return None
    size = bp / 1e8 * bq / 1e3
    med = float(np.median(size))
    if med <= 0:
        return None
    between = (bp >= level_e8) & (bp <= bp.max())
    if not between.any():
        return (False, 0.0, len(bp))
    r = float(size[between].max() / med)
    return (r >= 5.0, r, len(bp))


def fire_E9(ctx: Ctx):
    w = wall_at_entry(ctx.book, ctx.sig, ctx.ent, ctx.level)
    return (ctx.sig, S) if w is not None and w[0] else None


def fire_E12(ctx: Ctx):
    return None


def fire(ctx: Ctx, rule: str):
    """(t_fire_ms, state) of the rule on this trade, or None."""
    if rule == "E6":
        return fire_E6(ctx)
    if rule == "E9":
        return fire_E9(ctx)
    if rule == "E12":
        return fire_E12(ctx)
    if rule == "E3":                                                # state at the trigger ms, not at the bar end (the base exit has closed the position by then)
        idx = np.flatnonzero(cond_E3(ctx))
        if len(idx) == 0:
            return None
        k = int(idx[0])
        trig = min(L["trig_ms"] for _lot, kt, _px in hard_stop_triggers(ctx) if kt == k for L in [ctx.lots[_lot]])
        return ctx.t_of_k(k), ctx.state_at_ms(trig)
    return _first(ctx, COND[rule](ctx))


def ref_status(ctx: Ctx) -> dict:
    """which references exist for the trade (printed per rule: n not evaluable)."""
    return dict(sv30=ctx.ref("sv30") is not None, bv5=ctx.ref("bv5") is not None, sv60=ctx.ref("sv60") is not None,
                lq30=ctx.ref_liq("lq30") is not None, lq60=ctx.ref_liq("lq60") is not None,
                book=ctx.book is not None, btc="btc_c" in ctx.bars and len(ctx.bars["btc_c"]) > 2)


# ───────────────────────────── V2: the earliest firing second; V3: the state-free condition on the pre-signal window ─────────────────────────────

def earliest_s(ctx: Ctx, rule: str) -> float:
    """the earliest possible firing second after the entry, from the rule definition (module docstring); nan = the rule cannot fire on this trade (E3: no hard-stop exit)."""
    if rule == "E3":
        t = [L["trig_ms"] for k, L in ctx.lots.items() if k >= 0 and L["exit_kind"] == "stop" and L["trig_ms"]]
        return (min(t) - ctx.ent) / 1000.0 if t else float("nan")
    if rule == "E4":                                                  # the first BTC minute end whose bar is in the position (k >= ke)
        if not 0 <= ctx.ke < ctx.n:
            return float("nan")
        t1 = -(-int(ctx.t_end[ctx.ke]) // 60_000) * 60_000
        return (t1 - ctx.ent) / 1000.0
    return EARLIEST_S[rule]


def _pre_counts(ctx: Ctx, ev: np.ndarray, hold: np.ndarray) -> tuple[int, int]:
    """(seconds evaluated, seconds holding) over the bars of the 30-min pre-signal window (bars 0 .. ks - 1); `hold` counts only where `ev`."""
    pre = np.arange(ctx.n) <= ctx.ks - 1
    e = ev & pre
    return int(e.sum()), int((e & hold).sum())


def _u_E1(ctx: Ctx):
    med = ctx.ref("sv30")
    if med is None:
        return 0, 0
    with np.errstate(invalid="ignore"):
        hold = (roll(ctx.sv, 30) >= 2.0 * med) & calm_low(ctx)
    return _pre_counts(ctx, _ok_mask(ctx, 29), hold)


def _u_E2(ctx: Ctx):
    r = roll(ctx.sv, 30)
    prev = np.full(ctx.n, np.nan)
    if ctx.n > 30:
        prev[30:] = r[:-30]                                           # prev[k] = the 30 s before the window of bar k (bars k-59 .. k-30)
    with np.errstate(invalid="ignore"):
        hold = (prev > 0) & (r < prev / 3.0)
    return _pre_counts(ctx, _ok_mask(ctx, 59), hold)


def _u_E4(ctx: Ctx):
    t_end, ev, hold = btc_events(ctx)
    k = t_end // 1000 - ctx.b0 - 1
    sel = (k >= 0) & (k <= ctx.ks - 1) & ev
    return int(sel.sum()), int((sel & hold).sum())


def _u_E5(ctx: Ctx):
    med = ctx.ref_liq("lq30")
    if med is None:
        return 0, 0
    s = roll(ctx.liq_long, 30)
    with np.errstate(invalid="ignore"):
        hold = (s > 0) & (s >= med)
    return _pre_counts(ctx, _liq_ok_mask(ctx, 29), hold)


def _u_E7(ctx: Ctx):
    rb, rs = roll(ctx.bv, 30), roll(ctx.sv, 30)
    with np.errstate(invalid="ignore", divide="ignore"):
        hold = ((rb + rs) > 0) & (rb / (rb + rs) >= 0.6)
    return _pre_counts(ctx, _ok_mask(ctx, 29), hold)


def _u_E8(ctx: Ctx):
    cq = cluster_quiet(ctx)
    if cq is None:
        return 0, 0
    return _pre_counts(ctx, _liq_ok_mask(ctx, 89), cq)


UNCOND = dict(E1=_u_E1, E2=_u_E2, E4=_u_E4, E5=_u_E5, E7=_u_E7, E8=_u_E8)


def uncond_counts(ctx: Ctx, rule: str):
    """V3: (seconds evaluated, seconds holding) of the rule's state-free condition on the 30-min pre-signal window of this trade (E4: minute ends); None = the rule has no state-free
    condition (the reason is `UNCOND_REASON[rule]`)."""
    f = UNCOND.get(rule)
    return f(ctx) if f is not None else None


def fire_info(ctx: Ctx, t: int) -> dict:
    """the facts of a firing second: bar, last price, excursion since entry (our way +, bps), seconds since the entry."""
    if t == ctx.sig:
        k = ctx.ks - 1
        return dict(k=k, px=int(ctx.last[k]), exc=0.0, sec=0.0)
    k = ctx.k_of_t(t)
    return dict(k=k, px=int(ctx.last[k]), exc=ctx.exc_bps(k), sec=(t - ctx.ent) / 1000.0)
