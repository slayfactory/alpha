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
- E1  P, F: sum(sell, last 30 s) >= 2 x med30  and |last[k] / last[k - 30] - 1| <= 1 bp  (price moved at most 1 bp either way: «absorption»).
- E2  P: from 30 bars after the entry bar (the last 30 s lie after the entry): sum(sell, last 30 s) < 1/3 x sum(sell, the 30 bars before the entry bar) (that sum > 0).
- E3  any state: a lot whose BASE exit is a hard-stop fill (role stop, note `stop`, trigger ms = aux) touched its stop on a burst: sum(taker-buy, 5 bars ending at the trigger bar) >=
  3 x med5b. t = end of the trigger bar. (The «5-s VWAP is back inside» of the thesis is the OUTCOME of the hold, not a causal condition: from t the hard stops are 5-s-VWAP
  stops, see ev_cf. If the VWAP is still beyond, the stop fires one bar later.)
- E4  any state, at the end of every BTCUSDT minute: r = close_m / close_{m-1} - 1 > 1 x sigma, sigma = std (ddof 1) of the previous <= 60 minute returns (>= 30 required).
- E5  B: sum(sell, last 30 s) >= 2 x med30.
- E6  at the signal (t = sig): sum(sell, 60 bars before the signal bar) < median of the rolling 60-s sell sums of the 30 min before (strict <; median 0 -> not evaluable).
- E7  any state: MFE of lot 1 since the entry (entry price - lowest bar low) >= 0,5 % of the entry price and taker-buy share over the last 30 s >= 60 % (total > 0).
- E8  F, B, in profit (last < the mean entry price of the filled lots): sum(long liquidations, bars k-89 .. k-30) > 0 and sum(long liquidations, bars k-29 .. k) == 0, all those seconds with a
  liquidation file (`liq_ok`).
- E9  at the signal (t = sig): wall = the largest single bid level (price x qty) with level <= price <= best bid in the L2 snapshot at the entry (TK-984 capture at `cap_t` = e1 fill,
  status ok) >= 5 x the median bid level size of that snapshot. DEVIATION (stated): the captures hold one snapshot at the fill, no 30-min level history and no book after it, so the
  «30-min median» is the median of the snapshot's bid levels (+-25 % of the mid) and the «refilled >= 80 % within 5 s after a hit» clause cannot be evaluated: E9 = the size clause only.
- E10 P: the first bar end >= entry + 530 s, if the state there is P and the base position is still open.
- E11 B: after the break bar kb, last[k] >= level (returned through the level) and sum(buy, last 30 s) > sum(sell, the 30 bars ending at the break bar).
- E12 never evaluated: the sweep needs the book at the break moment and no capture holds it (amendment 10 §1); printed as «no book».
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
        self.sym, self.sig, self.ent, self.ext = meta["sym"], int(meta["sig"]), int(meta["ent"]), int(meta["ext"])
        self.level = int(meta.get("level_e8", 0))
        self.lots = parse_lots(meta["orders"])
        self.ks = self.sig // 1000 - self.b0
        self.ke = self.ent // 1000 - self.b0
        self.kl = min(self.n - 1, (self.ext + 999) // 1000 - 2 - self.b0)          # last bar whose end is < the base exit
        self.t_end = (self.b0 + np.arange(self.n, dtype=np.int64) + 1) * 1000
        self._bad = np.concatenate(([0], np.cumsum(~self.ok)))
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


# ───────────────────────────── condition masks (True = the rule condition holds at the end of bar k, in its eligible range) ─────────────────────────────

def cond_E1(ctx: Ctx) -> np.ndarray:
    med = ctx.ref("sv30")
    if med is None:
        return np.zeros(ctx.n, bool)
    r = roll(ctx.sv, 30)
    prev = np.concatenate((np.zeros(30, np.int64), ctx.last[:-30])) if ctx.n > 30 else np.zeros(ctx.n, np.int64)
    with np.errstate(invalid="ignore", divide="ignore"):
        calm = np.abs(ctx.last / np.where(prev > 0, prev, np.nan) - 1.0) <= 1e-4
        vol = r >= 2.0 * med
    st = ctx.states()
    return _window_mask(ctx, ctx.ke, ctx.kl) & vol & calm & np.isin(st, (0, 1)) & _ok_mask(ctx, 30)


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


def btc_signals(ctx: Ctx):
    """[(bar index, True)] at the ends of the BTCUSDT minutes with a return > 1 sigma: array over bars."""
    m = np.zeros(ctx.n, bool)
    b = ctx.bars
    if "btc_c" not in b or len(b["btc_c"]) < 3:
        return m
    m0, c, ok = int(b["btc_m0"]), np.asarray(b["btc_c"], np.float64), np.asarray(b["btc_ok"])
    ret = np.full(len(c), np.nan)
    good = (c[:-1] > 0) & (c[1:] > 0) & ok[:-1] & ok[1:]
    ret[1:][good] = c[1:][good] / c[:-1][good] - 1.0
    for i in range(1, len(c)):
        prev = ret[max(1, i - 60):i]
        prev = prev[~np.isnan(prev)]
        if len(prev) < 30 or np.isnan(ret[i]):
            continue
        sd = float(prev.std(ddof=1))
        if sd > 0 and ret[i] > sd:
            t_end = (m0 + i + 1) * 60_000                 # minute i ends here
            k = t_end // 1000 - ctx.b0 - 1
            if ctx.ke <= k <= ctx.kl:
                m[k] = True
    return m


def cond_E4(ctx: Ctx) -> np.ndarray:
    return btc_signals(ctx)


def cond_E5(ctx: Ctx) -> np.ndarray:
    med = ctx.ref("sv30")
    if med is None:
        return np.zeros(ctx.n, bool)
    with np.errstate(invalid="ignore"):
        vol = roll(ctx.sv, 30) >= 2.0 * med
    return _window_mask(ctx, ctx.ke, ctx.kl) & vol & (ctx.states() == 2) & _ok_mask(ctx, 29)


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


def cond_E8(ctx: Ctx) -> np.ndarray:
    la, lb = roll(ctx.liq_long, 60), roll(ctx.liq_long, 30)              # la[k] = bars k-59..k ; lb[k] = bars k-29..k
    k = np.arange(ctx.n)
    prev = np.full(ctx.n, np.nan)
    prev[30:] = la[:-30]                                                    # bars k-89 .. k-30
    lok = np.concatenate(([0], np.cumsum(~ctx.liq_ok)))
    lo = np.maximum(k - 89, 0)
    liq_ok = (k >= 89) & (lok[k + 1] - lok[lo] == 0)
    ent = ctx.mean_entry()
    with np.errstate(invalid="ignore"):
        cond = (prev > 0) & (lb == 0) & (ctx.last < ent)
    return _window_mask(ctx, ctx.ke, ctx.kl) & cond & liq_ok & np.isin(ctx.states(), (1, 2))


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
                book=ctx.book is not None, btc="btc_c" in ctx.bars and len(ctx.bars["btc_c"]) > 2)


def fire_info(ctx: Ctx, t: int) -> dict:
    """the facts of a firing second: bar, last price, excursion since entry (our way +, bps), seconds since the entry."""
    if t == ctx.sig:
        k = ctx.ks - 1
        return dict(k=k, px=int(ctx.last[k]), exc=0.0, sec=0.0)
    k = ctx.k_of_t(t)
    return dict(k=k, px=int(ctx.last[k]), exc=ctx.exc_bps(k), sec=(t - ctx.ent) / 1000.0)
