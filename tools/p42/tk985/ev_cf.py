"""TK-985 amendment 10: the counterfactual of an event rule on the stored tick path (labelled approximations of PS-1347 §4).

`counterfactual(ctx, rule, t)` applies the ACTION of `rule` at the decision moment t (ms, a bar end; the signal for E6 / E9) to the order-log position of the trade and re-prices it:
the P&L is rebuilt from fills with the engine's own formulas (gross = sum (entry - fill) / entry x size, taker 3.15 bp / maker 1.26 bp x size x fill / entry, TK-960 `fees` column) and only
the DIFFERENCE to the rebuilt base is added to the stored base pnl (so `cf = base` byte for byte when nothing changed; money = engine net x 5 as everywhere).

Actions (every fill is a taker fill at the first trade after t + `latx` = 4 ms unless said, from the stored `xp` / `xt`, WITHOUT the engine's 1 bp slippage (PS-1347 §4 as written;
the 1 bp is applied only to the stop fills, as the spec says); no tape after t = close at the last bar, flag `cut`):
- E2       every lot's stop -> lot entry x 1,01 (only if tighter than the base stop in force): hit = bar high >= stop on the 1-s path after t up to the bar of the lot's base exit
           (the base exit bar included), fill = stop x (1 + 1 bp) (engine slip_bps); price already beyond at t -> exit at the first trade after t + 4 ms. A lot stopped before the
           lot-2 fill cancels the pending lot 2 (as in the engine).
- E1       (amendment 13 / V5) the same path / fill (`act_caps`) with stop = the highest bar high of the 30-s absorption window ending at t, x (1 + 1 bp), the same price for every lot,
           only where tighter than the base stop in force.
- E7       (amendment 13 / V5) the same with stop = the highest bar high of the 30-s flip window ending at t, x (1 + 1 bp) (was: break-even at lot entry x (1 - 2 x 3,15 bp)); exit kind
           `flipstop` (class `evstop`, round 17 item 4: its own line, never a stop).
- E3       from t every base hard-stop exit whose trigger bar >= the fire bar is held: the stop becomes a 5-s VWAP stop (trailing 5 bars VWAP >= the stop price in force at the trigger ->
           exit at the first trade after the bar end + 4 ms), cap = lot entry x 1,04 (bar high >= cap -> cap x (1 + 1 bp)); the other base fills of the lot stay; the hold ends at the last
           bar of the tape (base exit + 15 min, close at its last price, flag `cut`). The base's later management (take ladder, trail) is NOT replayed after the hold.
           Comparator (amendment 13 / V4, `e3_comparator`, columns `e3nb_pnl` / `e3nb_cl` of the E3 rows): the same hold applied from the FIRST hard-stop trigger of the trade with no burst
           clause (every hard stop held on the 5-s VWAP, cap 4 %, flow ignored); a trade without a hard-stop exit = the base row. E3 is read as Δ vs it (ev_read).
- E4       close half of the remaining size of every lot at the exec price; every later fill of the position (also a lot-2 entry) is halved.
- E8 / E10 / E11 / E12  close the remainder of every lot at the exec price, cancel a pending lot 2.
- E5       add lot of half a lot (= 0,25 of the base max exposure -> 1,25 x), entry at the exec price, own stop = level x 1,0025 (bar high >= stop -> stop x (1 + 1 bp)), else exit with the
           remainder (the base final exit ms / price, taker). `cf_pnl_eq` = 0,8 x (the whole trade) for EVERY trade of the line (equal max exposure 1,25 x 0,8 = 1,0; C1).
- E6       every fill x 0,5 (half size from the entry).   - E9  the trade is not taken (pnl 0, class `skip`).
Not modelled (labelled): first-come slots are not refilled and a longer / shorter hold does not change which later trades the engine would have taken; funding = base funding x
min(1, cf hold / base hold) (11 of ~800 trades have a non-zero funding); the position is the engine's lots (size_u), position = deposit, L1.
Class of a changed trade: `stop` if the last exit of the base lots is a stop-type fill (hard stop, E1 / E2 stop, E3 cap / VWAP; NOT the E7 flip stop, which is an `rt`-type exit), else win (pnl > 0) / small.
Columns added by amendment 13 to every row: `cls` (V1), `t_min_s` (V2), `btc_liq` and the redefined `liq` (V7: the coin's files over bars 0 .. kl, i.e. the pre-signal reference window + the
trade), `e3nb_pnl` / `e3nb_cl` (V4, E3 rows only; nan / empty on the others).
"""
from __future__ import annotations

import numpy as np

from ev_rules import CLASS, MAKER_BP, SLIP_BP, TAKER_BP, Ctx, earliest_s, fire, fire_info, hard_stop_triggers, roll, window_high  # noqa: E402

FT, FM, SL = TAKER_BP / 1e4, MAKER_BP / 1e4, SLIP_BP / 1e4
HIGH_BUF = 1.0 / 1e4                                              # E1 / E7: the stop sits 1 bp above the window's high
STOP_KINDS = ("stop", "e3cap", "vwap")            # the hard-stop family: the base hard stop, and the E3 hold (5-s VWAP stop, 4 % cap)
EVSTOP_KINDS = ("capstop", "flipstop")            # exits by a stop the EVENT RULE placed (E1 / E2 absorption / calm cap, E7 flip stop): class `evstop`, never merged with the hard stops


def cf_class(last_kind: str, pnl: float) -> str:
    """class of a counterfactual trade: `stop` = it ended on the hard-stop family; `evstop` = it ended on a stop placed by the rule (own line, never counted as a stop); else win / small by the sign."""
    if last_kind in STOP_KINDS:
        return "stop"
    if last_kind in EVSTOP_KINDS:
        return "evstop"
    return "win" if pnl > 0 else "small"

ADD = "add"


# ───────────────────────────── the ledger ─────────────────────────────

def base_lots(ctx: Ctx) -> dict:
    return {k: dict(L, outs=list(L["outs"]), stops=list(L["stops"])) for k, L in ctx.lots.items() if k >= 0}


def lot_pnl(L: dict | None) -> float:
    """engine $ (500 $ margin scale) of one lot: entry taker fee + exits."""
    if L is None:
        return 0.0
    e, u0 = float(L["ent_px"]), L["size"] / 1e6
    pnl = -FT * u0
    for _ms, px, sz, maker, _k in L["outs"]:
        u = sz / 1e6
        pnl += (e - px) / e * u - (FM if maker else FT) * u * px / e
    return pnl


def book_pnl(lots: dict) -> float:
    return sum(lot_pnl(L) for L in lots.values())


def remaining(L: dict, ms: int) -> float:
    return L["size"] - sum(o[2] for o in L["outs"] if o[0] <= ms)


def exec_at(ctx: Ctx, t: int):
    """(ms, px, cut): the first trade after t + 4 ms (stored at the boundary t); none -> the last bar of the tape, cut."""
    j = t // 1000 - ctx.b0
    if 0 <= j <= ctx.n and ctx.xp[j] > 0:
        return int(ctx.xt[j]), int(ctx.xp[j]), False
    return int(ctx.t_end[-1]), int(ctx.last[-1]), True


def _close(L: dict, ms: int, px: float, kind: str) -> dict | None:
    """close the remainder of L at (ms, px) taker; a lot not yet entered is cancelled (None); an already closed lot is unchanged."""
    if L["ent_ms"] >= ms:
        return None
    rem = remaining(L, ms)
    if rem <= 1e-9:
        return L
    return dict(L, outs=[o for o in L["outs"] if o[0] <= ms] + [(ms, px, rem, False, kind)])


def _half(L: dict, ms: int, px: float) -> dict:
    """close half of the remaining size at (ms, px); every fill after ms (and the entry of a lot entering later) is halved."""
    if L["ent_ms"] >= ms:
        return dict(L, size=L["size"] * 0.5, outs=[(a, b, c * 0.5, d, e) for a, b, c, d, e in L["outs"]])
    rem = remaining(L, ms)
    if rem <= 1e-9:
        return L
    before = [o for o in L["outs"] if o[0] <= ms]
    after = [(a, b, c * 0.5, d, e) for a, b, c, d, e in L["outs"] if a > ms]
    return dict(L, outs=before + [(ms, px, rem * 0.5, False, "mkt")] + after)


def _stop_level(L: dict, starts: np.ndarray) -> np.ndarray:
    """the base stop in force at each ms of `starts` (int64 max when none)."""
    if not L["stops"]:
        return np.full(len(starts), np.iinfo(np.int64).max)
    sm = np.array([m for m, _ in L["stops"]], np.int64)
    sp = np.array([p for _, p in L["stops"]], np.int64)
    i = np.searchsorted(sm, starts, "right") - 1
    return np.where(i >= 0, sp[np.maximum(i, 0)], np.iinfo(np.int64).max)


# ───────────────────────────── actions ─────────────────────────────

def act_caps(ctx: Ctx, lots: dict, t: int, cap_fn, kind: str = "capstop", skip_now: bool = False) -> tuple[dict, bool]:
    """E1 / E2 / E7: a tighter stop on every lot (cap_fn(L) = price) from t on. `skip_now` (the anchor, t = the entry ms, not a grid point): no immediate-hit test on the bar that ends before t
    (that bar is BEFORE the entry: its last price is not on the path); the scan starts at the first bar after the entry bar."""
    kf = ctx.k_of_t(t)
    out, cut = dict(lots), False
    exit0 = None
    for key in sorted(k for k in lots if isinstance(k, int)):
        L = out.get(key)
        if L is None:
            continue
        if exit0 is not None and L["ent_ms"] >= exit0:
            out[key] = None                                       # lot 2 cancelled: lot 1 closed first
            continue
        base_exit = L["exit_ms"] if L.get("exit_ms") is not None else max((o[0] for o in L["outs"]), default=None)
        if base_exit is None or base_exit <= t:
            continue
        cap = cap_fn(L)
        hit = None
        if not skip_now and L["ent_ms"] <= t and ctx.last[kf] >= cap:
            ms, px, c = exec_at(ctx, t)
            hit, cut = (ms, px), cut or c
        else:
            k0 = max(kf + 1, L["ent_ms"] // 1000 - ctx.b0 + 1)
            k1 = min(ctx.n - 1, base_exit // 1000 - ctx.b0)
            if k1 >= k0:
                ks = np.arange(k0, k1 + 1)
                lvl = _stop_level(L, (ctx.b0 + ks) * 1000)
                m = (ctx.hi[k0:k1 + 1] >= cap) & (cap < lvl)
                if m.any():
                    k = int(ks[np.argmax(m)])
                    hit = ((ctx.b0 + k) * 1000, cap * (1.0 + SL))
        if hit is not None:
            ms, px = hit
            L = _close(L, ms, px, kind) if not (ms <= L["ent_ms"]) else None
            out[key] = L
            if key == 0 and exit0 is None:
                exit0 = ms
    return out, cut


def act_e3(ctx: Ctx, lots: dict, t: int) -> tuple[dict, bool]:
    """E3: hold through the spike (see the module docstring)."""
    kf = ctx.k_of_t(t)
    out, cut = dict(lots), False
    trig = {lot: (kt, px) for lot, kt, px in hard_stop_triggers(ctx)}
    vw = roll(ctx.bv + ctx.sv, 5) / np.where(roll(ctx.qty, 5) > 0, roll(ctx.qty, 5), np.nan) * 1e8
    for key, (kt, spx) in trig.items():
        L = out.get(key)
        if L is None or kt < kf or kt >= ctx.n:
            continue
        outs = [o for o in L["outs"] if o[4] != "stop"]
        rem = L["size"] - sum(o[2] for o in outs)
        cap = L["ent_px"] * 1.04
        new = None
        for k in range(kt, ctx.n):
            if ctx.hi[k] >= cap:
                new = ((ctx.b0 + k) * 1000, cap * (1.0 + SL), "e3cap")
                break
            if spx and vw[k] >= spx:
                ms, px, c = exec_at(ctx, ctx.t_of_k(k))
                new, cut = (ms, px, "vwap"), cut or c
                break
        if new is None:
            new, cut = (int(ctx.t_end[-1]), float(ctx.last[-1]), "horizon"), True
        out[key] = dict(L, outs=outs + [(new[0], new[1], rem, False, new[2])])
    return out, cut


def act_add(ctx: Ctx, lots: dict, t: int) -> tuple[dict, bool]:
    """E5: a third lot of half a lot."""
    ms, px, cut = exec_at(ctx, t)
    stop = ctx.level * 1.0025
    base_ext = max((o[0] for L in lots.values() if L for o in L["outs"]), default=None)
    if cut or px >= stop or base_ext is None or ms >= base_ext:
        return dict(lots), False
    size = 0.5 * lots[0]["size"]
    k0, k1 = ms // 1000 - ctx.b0, min(ctx.n - 1, base_ext // 1000 - ctx.b0)
    hit = np.flatnonzero(ctx.hi[k0:k1 + 1] >= stop) if k1 >= k0 else []
    if len(hit):
        ms_x, px_x, kind = (ctx.b0 + k0 + int(hit[0])) * 1000, stop * (1.0 + SL), "addstop"
    else:
        last = max((o for L in lots.values() if L for o in L["outs"]), key=lambda o: o[0])
        ms_x, px_x, kind = last[0], float(last[1]), "rt"
    out = dict(lots)
    out[ADD] = dict(ent_ms=ms, ent_px=px, size=size, outs=[(max(ms_x, ms), px_x, size, False, kind)], stops=[], exit_ms=ms_x, exit_kind=kind, trig_ms=0)
    return out, False


def counterfactual(ctx: Ctx, rule: str, t: int | None, eq: float = 0.8) -> dict:
    """The cf row fields of one (trade, rule) at the decision moment t (None = the rule does not fire = the base row exactly)."""
    m = ctx.m
    lots0 = base_lots(ctx)
    cut = bool(m.get("cut", False))
    res = dict(cf_pnl=m["pnl"], cf_cl=m["cl"], cf_ext=int(m["ext"]), cut=int(cut), changed=0, cf_pnl_eq=(eq * m["pnl"] if rule == "E5" else m["pnl"]))
    if t is None:
        return res
    lots, c = dict(lots0), False
    if rule == "E9":
        res.update(cf_pnl=0.0, cf_cl="skip", cf_ext=int(m["ent"]), changed=1, cf_pnl_eq=0.0)
        return res
    if rule == "E6":
        lots = {k: dict(L, size=L["size"] * 0.5, outs=[(a, b, c_ * 0.5, d, e) for a, b, c_, d, e in L["outs"]]) for k, L in lots.items()}
    elif rule == "E1":                                            # amendment 13: the stop behind the absorption window's high + 1 bp (only where tighter than the base stop in force)
        cap = window_high(ctx, ctx.k_of_t(t)) * (1.0 + HIGH_BUF)
        lots, c = act_caps(ctx, lots, t, lambda L: cap)
    elif rule == "E2":
        lots, c = act_caps(ctx, lots, t, lambda L: L["ent_px"] * 1.01)
    elif rule == "E7":                                            # amendment 13: the stop behind the flip window's high + 1 bp (was: break-even)
        cap = window_high(ctx, ctx.k_of_t(t)) * (1.0 + HIGH_BUF)
        lots, c = act_caps(ctx, lots, t, lambda L: cap, "flipstop")
    elif rule == "E3":
        lots, c = act_e3(ctx, lots, t)
    elif rule == "E4":
        ms, px, c = exec_at(ctx, t)
        lots = {k: _half(L, ms, px) for k, L in lots.items()}
    elif rule in ("E8", "E10", "E11", "E12"):
        ms, px, c = exec_at(ctx, t)
        lots = {k: _close(L, ms, px, "mkt") for k, L in lots.items()}
    elif rule == "E5":
        lots, c = act_add(ctx, lots, t)
    else:
        raise ValueError(rule)
    lots = {k: v for k, v in lots.items() if v is not None}
    if lots == lots0:
        return res                                                # nothing changed: the base row exactly
    delta = book_pnl(lots) - book_pnl(lots0)
    exits = [o for k, L in lots.items() if k != ADD for o in L["outs"]]
    ext = max([o[0] for k, L in lots.items() for o in L["outs"]] or [int(m["ent"])])
    last_kind = max(exits, key=lambda o: o[0])[4] if exits else "none"
    pnl = m["pnl"] + 5.0 * delta
    fund = m.get("fund", 0.0)
    if fund and ext < m["ext"]:
        pnl += fund * min(1.0, (ext - m["ent"]) / max(1, m["ext"] - m["ent"])) - fund
    res.update(cf_pnl=pnl, cf_cl=cf_class(last_kind, pnl), cf_ext=int(ext), cut=int(cut or c), changed=1, hz=int(any(o[4] == "horizon" for L in lots.values() for o in L["outs"])),
               cf_pnl_eq=(eq * pnl if rule == "E5" else pnl))
    return res


def e3_comparator(ctx: Ctx) -> dict:
    """V4, «same action, no event»: every hard stop of the trade held on the 5-s VWAP with the 4 % cap exactly as `act_e3`, but WITHOUT the burst clause: from the FIRST hard-stop trigger of
    the trade, no matter the flow. A trade without a hard-stop exit is the base row exactly. E3 is read as its Δ vs this comparator (the E3 hit rate is 100 % by definition)."""
    trig = [kt for _lot, kt, _px in hard_stop_triggers(ctx) if ctx.ke <= kt < ctx.n]
    return counterfactual(ctx, "E3", ctx.t_of_k(min(trig)) if trig else None)


def recon_error(ctx: Ctx) -> float:
    """|rebuilt base pnl - stored pnl| in $ (engine net x 5, funding included): the order-log reader check."""
    return abs(5.0 * book_pnl(base_lots(ctx)) + ctx.m.get("fund", 0.0) - ctx.m["pnl"])


def row(ctx: Ctx, rule: str, twin: dict | None = None, eq: float = 0.8) -> dict:
    """One output row (trade, rule): columns of amendment 10 §3. `twin` = dict(t=, cf_pnl=, cf_cl=) from ev_twin (None = not computed)."""
    f = fire(ctx, rule)
    m = ctx.m
    t, state = (f if f is not None else (None, ""))
    cf = counterfactual(ctx, rule, t, eq)
    info = fire_info(ctx, t) if t is not None else dict(k=-1, px=0, exc=float("nan"), sec=float("nan"))
    # liquidation coverage (V7): the coin's files over the whole tape up to the base exit (the pre-signal reference window + the trade), the BTC files over the stored BTC minutes
    kk = np.arange(0, ctx.kl + 1)
    liq = "none" if (len(kk) == 0 or not ctx.liq_ok[kk].any()) else ("ok" if ctx.liq_ok[kk].all() else "part")
    bl = np.asarray(ctx.bars["btc_liq_ok"], bool) if "btc_liq_ok" in ctx.bars else np.zeros(0, bool)
    btc_liq = "none" if not bl.any() else ("ok" if bl.all() else "part")
    r = dict(sym=m["sym"], sig=m["sig"], ent=m["ent"], ext=m["ext"], w=m["w"], line=m["line"], period=m["period"], month=m["mo"], rule=rule, cls=CLASS[rule], fired=int(t is not None),
             state_at_t=state, t_fire=t if t is not None else 0, px_fire_e8=info["px"], exc_bps=info["exc"], sec_in_trade=info["sec"], t_min_s=earliest_s(ctx, rule),
             base_kind=m["kind"], base_cl=m["cl"], base_pnl=m["pnl"], book=("ok" if ctx.book is not None else "none"), liq=liq, btc_liq=btc_liq, tape_cut=int(bool(m.get("cut", False))))
    r.update(cf)
    r.setdefault("hz", 0)                                         # round 17 note (a): closed at the horizon (the last bar of the tape) by the E3 hold
    if rule == "E3":                                              # V4: the comparator «same action, no burst clause» (only E3 rows carry it)
        nb = e3_comparator(ctx)
        r.update(e3nb_pnl=nb["cf_pnl"], e3nb_cl=nb["cf_cl"], e3nb_hz=nb.get("hz", 0))
    else:
        r.update(e3nb_pnl=float("nan"), e3nb_cl="", e3nb_hz=float("nan"))
    tw = twin or {}
    r.update(twin_t=tw.get("t") or 0, twin_cf_pnl=tw.get("cf_pnl", m["pnl"]), twin_cf_cl=tw.get("cf_cl", m["cl"]), twin_cf_ext=tw.get("cf_ext", int(m["ext"])))
    return r


# ───────────────────────────── the price-alone anchor «exit at −x» (critic round 12 item 1) ─────────────────────────────

ANCHOR_XS = (0.2, 0.3, 0.5, 1.0)                                  # x, % of price adverse from the lot entry (the evspec.py grid)


def mae_bps(ctx: Ctx) -> float:
    """maximum adverse excursion of the trade, bps: max over the base lots of (bar high − lot entry) / lot entry on the 1-s path from the bar after the lot entry to the bar of
    the lot's base exit (the same path `act_caps` scans; a lot not entered = skipped)."""
    out = 0.0
    for k, L in ctx.lots.items():
        if k < 0:
            continue
        base_exit = L["exit_ms"] if L.get("exit_ms") is not None else max((o[0] for o in L["outs"]), default=None)
        if base_exit is None:
            continue
        k0, k1 = L["ent_ms"] // 1000 - ctx.b0 + 1, min(ctx.n - 1, base_exit // 1000 - ctx.b0)
        if k1 >= k0:
            out = max(out, (float(ctx.hi[k0:k1 + 1].max()) - L["ent_px"]) / L["ent_px"] * 1e4)
    return out


def anchor(ctx: Ctx, x: float) -> dict:
    """«exit at −x»: from the entry every lot's stop -> lot entry x (1 + x %) (only where tighter than the base stop in force), the same path / fill as E1 / E2
    (`act_caps`, hit = bar high >= stop, fill = stop x (1 + 1 bp)); = the trivial price-alone rule every event rule exiting at −x must beat (r 1, p = b_x)."""
    m = ctx.m
    lots0 = base_lots(ctx)
    lots, _ = act_caps(ctx, lots0, int(m["ent"]), lambda L: L["ent_px"] * (1.0 + x / 100.0), skip_now=True)
    lots = {k: v for k, v in lots.items() if v is not None}
    if lots == lots0:
        return dict(cf_pnl=m["pnl"], cf_cl=m["cl"], changed=0)
    pnl = m["pnl"] + 5.0 * (book_pnl(lots) - book_pnl(lots0))
    ext = max(o[0] for L in lots.values() for o in L["outs"])
    fund = m.get("fund", 0.0)
    if fund and ext < m["ext"]:
        pnl += fund * min(1.0, (ext - m["ent"]) / max(1, m["ext"] - m["ent"])) - fund
    last_kind = max((o for L in lots.values() for o in L["outs"]), key=lambda o: o[0])[4]
    return dict(cf_pnl=pnl, cf_cl=cf_class(last_kind, pnl), changed=1)


def anchor_row(ctx: Ctx) -> dict:
    """one row per trade: MAE + the anchor counterfactual at every x of ANCHOR_XS."""
    m = ctx.m
    r = dict(sym=m["sym"], sig=m["sig"], ent=m["ent"], period=m["period"], month=m["mo"], base_cl=m["cl"], base_pnl=m["pnl"], mae_bps=mae_bps(ctx))
    for x in ANCHOR_XS:
        a = anchor(ctx, x)
        r[f"a{x}_pnl"], r[f"a{x}_cl"], r[f"a{x}_ch"] = a["cf_pnl"], a["cf_cl"], a["changed"]
    return r
