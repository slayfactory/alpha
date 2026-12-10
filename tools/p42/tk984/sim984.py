#!/usr/bin/env python3
"""TK-984 part B core: replay one P-42 short trade at a position size S on the captured Binance book + tape (pure functions, no IO).

Prices are ints in 1e-8 (book, tape, engine px_e8 share the unit), book / tape sizes ints in 1e-3 coin, money in $ (floats).
Short side: entries sell (walk the bids), exits buy (takes = buy limits on the bid side; stop / rt = market buys walking the asks).

Rules (prereg TK-984):
- Book at T = the captured state after every message with event time < T (ext984), brought forward with the prints in [tb, T)
  (tb = event time of the last applied message): a seller print at p removes every bid above p and q at p; a buyer print at p removes
  every ask below p and q at p. Prints at or after T are never used (no look-ahead). New quotes after tb are unknown and not added.
- Market order (e1, e2 = conditional market, stop, rt) at the engine fill ms (= trigger + 4 ms): walk the book; orders of one trade on
  one side at the same ms are one walk. Past the captured depth (±25 % of the mid) the rest fills at the deepest captured price, flagged.
- Take the engine filled (buy limit at X, placed at place_ms, arrives place_ms + 4; an engine-unfilled take is already inside the
  engine market exit and is not placed): queue ahead = the bid qty at X in the book at arrival (never reduced
  by our own entry walk, never by cancels: only by prints at X). Fill credit from seller prints at t >= arrival and t < the lot's end:
  a print below X fills us directly (it traded through our price; queue at X is then gone); a print at X first eats the queue ahead.
  One print's qty is given once, to our live orders in price priority (highest bid first). Unfilled take qty is bought back at the
  lot's last exit (market walk at that ms) together with the engine's own market exit of that lot.
- Fees (В-63 / В-269 Bybit VIP 3 with the 10 % rebate, as the engine): taker 3.15 bps on market fills, maker 1.26 bps on takes.
- P&L simple: gross = Σ exit qty × (entry vwap − exit px); funding = the engine funding × S / 500.
"""
from dataclasses import dataclass, field

LAT = 4
TAKER_BPS = 3.5 * 0.9
MAKER_BPS = 1.4 * 0.9
PX = 1e8
QX = 1e3
LOT_U = 250e6  # the engine lot, size_u (µ$)


# ---------------------------------------------------------------- book
def freshen(bids, asks, tape, tb, T):
    """bids [(p, q)] best first (desc), asks [(p, q)] asc; tape = iterable of (t, p, q, seller_aggr) in time order.
    -> (bids, asks) after the prints with tb <= t < T."""
    b = dict(bids)
    a = dict(asks)
    for t, p, q, sell in tape:
        if t < tb:
            continue
        if t >= T:
            break
        if sell:
            for x in [x for x in b if x > p]:
                del b[x]
            if p in b:
                b[p] -= q
                if b[p] <= 0:
                    del b[p]
        else:
            for x in [x for x in a if x < p]:
                del a[x]
            if p in a:
                a[p] -= q
                if a[p] <= 0:
                    del a[p]
    return sorted(b.items(), reverse=True), sorted(a.items())


def walk_usd(levels, usd):
    """sell / buy `usd` notional through levels [(p int, q int)] -> (qty coin, vwap px float in 1e-8 units, exhausted)."""
    need, qty, cost = usd, 0.0, 0.0
    last = None
    for p, q in levels:
        px, qc = p / PX, q / QX
        last = p
        v = px * qc
        if v >= need:
            take = need / px
            qty += take
            cost += need
            return qty, cost / qty * PX, False
        qty += qc
        cost += v
        need -= v
    if last is None:
        return 0.0, float("nan"), True
    take = need / (last / PX)
    qty += take
    cost += need
    return qty, cost / qty * PX, True


def walk_qty(levels, qty):
    """buy / sell `qty` coin through levels -> (vwap px in 1e-8 units, exhausted)."""
    need, cost, last = qty, 0.0, None
    if qty <= 0:
        return 0.0, False
    for p, q in levels:
        qc = q / QX
        last = p
        if qc >= need:
            cost += need * p
            return cost / qty, False
        cost += qc * p
        need -= qc
    if last is None:
        return float("nan"), True
    cost += need * last
    return cost / qty, True


# ---------------------------------------------------------------- trade structure
@dataclass
class Lot:
    lot: int
    ent_ms: int
    ent_px: int  # engine (with slip)
    ent_u: int
    takes: list = field(default_factory=list)  # (place_ms, px, size_u, fill_ms or None)
    mkt: list = field(default_factory=list)  # (ms, px, size_u, role)
    end_ms: int = 0


def parse(orders):
    """engine order log of one trade -> {lot: Lot} (only filled lots)."""
    lots = {}
    for lot, oid, role, typ, ev, ms, px, su, note in orders:
        if role in ("e1", "e2") and ev == "fill":
            lots[lot] = Lot(lot, ms, px, su)
    takes = {}
    for lot, oid, role, typ, ev, ms, px, su, note in orders:
        if lot not in lots:
            continue
        L = lots[lot]
        if typ == "limit":
            k = (lot, oid)
            if ev == "place":
                takes[k] = [ms, px, su, None]
            elif ev == "fill":
                takes[k][3] = ms
                takes[k][1] = px
        elif ev == "fill" and role not in ("e1", "e2"):
            L.mkt.append((ms, px, su, role))
    for (lot, oid), v in takes.items():
        lots[lot].takes.append(tuple(v))
    for L in lots.values():
        L.end_ms = max([m for m, *_ in L.mkt] + [t[3] for t in L.takes if t[3] is not None] + [L.ent_ms])
    return lots


def engine_mirror(lots, k=1.0):
    """the engine's own fills (prices, sizes) through this accounting -> (gross, fees) at k × the engine size (gate I1)."""
    gross = fees = 0.0
    for L in lots.values():
        n = L.ent_u / 1e6 * k
        e = L.ent_px
        fees += n * TAKER_BPS / 1e4
        for ms, px, su, fill in [(t[3], t[1], t[2], True) for t in L.takes if t[3] is not None]:
            u = su / 1e6 * k
            gross += u * (e - px) / e
            fees += u * (px / e) * MAKER_BPS / 1e4
        for ms, px, su, role in L.mkt:
            u = su / 1e6 * k
            gross += u * (e - px) / e
            fees += u * (px / e) * TAKER_BPS / 1e4
    return gross, fees


# ---------------------------------------------------------------- the size replay
def simulate(lots, book_at, tape, k, book_entry=True, book_takes=True, book_exit=True, exit_anchor=False):
    """lots = parse(); book_at(T) -> (bids, asks) fresh at T (freshen applied); tape = [(t, p, q, sell)] sorted;
    k = S / 500 (position size over the engine's 500 $). The three flags switch each part between the book rules and the engine's own
    fills (all False = the engine mirror at k; used for the decomposition engine -> +entry -> +takes -> +exits).
    exit_anchor (amendment 3): a market exit with an engine price fills at engine px + (walk VWAP − best fresh ask) — the depth cost of
    the size above the top of the book, shifted to the engine's fill price (the stale-ask level after a sweep removed).
    Takes the engine never filled are not placed: their quantity is already inside the engine's market exit of the lot.
    -> dict of $ and diagnostics."""
    out = dict(gross=0.0, fees=0.0, ent_usd=0.0, exh_ent=False, exh_exit=False, take_q=0.0, take_fill=0.0, legs=[], xslip_w=0.0, xslip_q=0.0,
               xgap_mkt=0.0, xgap_bb=0.0)  # $ paid over the engine price: engine market exits / buy-back of unfilled take qty
    # 1. entries (one walk per ms)
    by_ms = {}
    for L in lots.values():
        by_ms.setdefault(L.ent_ms, []).append(L)
    Q, PE = {}, {}
    for ms, ls in sorted(by_ms.items()):
        usd = sum(L.ent_u / 1e6 * k for L in ls)
        if book_entry:
            bids, _ = book_at(ms)
            q, vw, ex = walk_usd(bids, usd)
            out["exh_ent"] |= ex
            for L in ls:
                share = (L.ent_u / 1e6 * k) / usd
                Q[L.lot], PE[L.lot] = q * share, vw
        else:
            for L in ls:
                Q[L.lot], PE[L.lot] = L.ent_u / 1e6 * k / (L.ent_px / PX), float(L.ent_px)
            vw = sum(PE[L.lot] * Q[L.lot] for L in ls) / sum(Q[L.lot] for L in ls)
        out["ent_usd"] += usd
        out["fees"] += usd * TAKER_BPS / 1e4
        out["legs"].append(("ent", ms, usd, vw))
    # 2. takes the engine filled: queue at arrival, tape allocation (price priority, one print given once)
    orders = []
    for L in lots.values():
        for place, X, su, fill in L.takes:
            if fill is None:
                continue
            need = su / LOT_U * Q[L.lot]
            o = dict(lot=L.lot, X=X, arr=place + LAT, end=L.end_ms, need=need, got=0.0, queue=0.0)
            if not book_takes:
                o["got"] = need
            elif o["arr"] < o["end"]:
                bids, _ = book_at(o["arr"])
                o["queue"] = dict(bids).get(X, 0) / QX
            orders.append(o)
    out["take_q"] = sum(o["need"] for o in orders)
    live = sorted([o for o in orders if book_takes and o["arr"] < o["end"]], key=lambda o: (-o["X"], o["arr"]))
    if live:
        t0, xmax = min(o["arr"] for o in live), max(o["X"] for o in live)
        for t, p, q, sell in tape:
            if t < t0 or not sell or p > xmax:
                continue
            v = q / QX
            for o in live:
                if v <= 0:
                    break
                if not (o["arr"] <= t < o["end"]) or o["X"] < p:
                    continue
                if o["X"] > p:
                    o["queue"] = 0.0
                else:
                    use = min(v, o["queue"])
                    o["queue"] -= use
                    v -= use
                need = o["need"] - o["got"]
                if need <= 0 or v <= 0:
                    continue
                f = min(v, need)
                o["got"] += f
                v -= f
    for o in orders:
        out["take_fill"] += o["got"]
        e = PE[o["lot"]]
        out["gross"] += o["got"] * (e - o["X"]) / PX
        out["fees"] += o["got"] * o["X"] / PX * MAKER_BPS / 1e4
    # 3. market exits: the engine's own (fraction of the lot) + the unfilled take qty at the lot's last market exit (or its end)
    resid = {L.lot: 0.0 for L in lots.values()}
    for o in orders:
        resid[o["lot"]] += o["need"] - o["got"]
    buys = {}
    for L in lots.values():
        last = max(L.mkt, default=None)
        for ms, px, su, role in L.mkt:
            buys.setdefault(ms, []).append((L.lot, su / LOT_U * Q[L.lot], px, False))
        if resid[L.lot] > 1e-12:
            if last is not None:
                buys.setdefault(last[0], []).append((L.lot, resid[L.lot], last[1], True))
            else:
                buys.setdefault(L.end_ms, []).append((L.lot, resid[L.lot], None, True))
    for ms, parts in sorted(buys.items()):
        qty = sum(q for _, q, _, _ in parts)
        use_book = book_exit or any(px is None for _, _, px, _ in parts)
        if use_book:
            _, asks = book_at(ms)
            vw, ex = walk_qty(asks, qty)
            out["exh_exit"] |= ex
        for lot, q, px, bb in parts:
            x = vw if use_book else px
            if use_book and exit_anchor and px is not None and asks:
                x = px + (vw - asks[0][0])
            if px is not None:
                out["xgap_bb" if bb else "xgap_mkt"] += q * (x - px) / PX
            if use_book and px is not None:
                out["xslip_w"] += q * (vw - px) / px * 1e4
                out["xslip_q"] += q
            out["gross"] += q * (PE[lot] - x) / PX
            out["fees"] += q * x / PX * TAKER_BPS / 1e4
        out["legs"].append(("buy", ms, qty, vw if use_book else None))
    return out
