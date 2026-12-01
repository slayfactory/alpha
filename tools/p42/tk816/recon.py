"""TK-816 stage 1: rebuild per-lot legs of every R2 trade from the engine order log (--keep-orders) and check it against short-trades.csv.
Engine units: size_u = micro-dollars of the 500 $ position (lot 250 $); px e8; times ms from window T0 (P42_T0)."""
import csv, datetime as dt, os, sys, collections
DAY_MS = 86_400_000
EPOCH = dt.date(1970, 1, 1)
TAKER_BPS, MAKER_BPS = 3.5 * 0.9, 1.4 * 0.9        # owner tariff (preferences п. 12): 3.15 / 1.26 bps after 10 % rebate
WIN = {  # window: (T0, orders dir, trades csv)
    "m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12",
    "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25",
}
FIRST = {"m01": "2026-01-01", "m02": "2026-02-01", "m03": "2026-03-01", "m04": "2026-04-01", "m05": "2026-05-01", "m06": "2026-06-01",
         "wa": "2026-07-01", "wb": "2026-08-26", "wc": "2026-09-25", "n1": "2026-11-14"}
LAST = {"m01": "2026-01-31", "m02": "2026-02-28", "m03": "2026-03-31", "m04": "2026-04-30", "m05": "2026-05-31", "m06": "2026-06-30",
        "wa": "2026-08-25", "wb": "2026-09-24", "wc": "2026-11-13", "n1": "2026-11-24"}
ORD_DIR = lambda w: ("/data/p42-tk816/orders/%s/r2" % w) if w in ("wc", "n1") else ("/data/p42-tk789/orders/%s/r2" % w)
OUT_FIX1 = "/data/p42-tk800/out-fix1"
ENTRY_ROLES = ("e1", "e2")

def base_ms(w):
    return (dt.date.fromisoformat(WIN[w]) - EPOCH).days * DAY_MS

def load_orders(w):
    """-> {(sym, level, sig_ms): {lot: [rows]}} rows = dict."""
    g = collections.defaultdict(lambda: collections.defaultdict(list))
    for r in csv.DictReader(open(ORD_DIR(w) + "/short-orders.csv")):
        r["lot"] = int(r["lot"]); r["oid"] = int(r["oid"]); r["ms"] = int(r["ms"]); r["px"] = int(r["px_e8"]); r["u"] = int(r["size_u"]); r["aux"] = int(r["aux_ms"])
        g[(r["sym"], int(r["level"]), int(r["sig_ms"]))][r["lot"]].append(r)
    return g

def load_trades(w):
    out = {}
    for r in csv.DictReader(open("%s/%s/r2/short-trades.csv" % (OUT_FIX1, w))):
        day = dt.date.fromisoformat(WIN[w]) + dt.timedelta(days=int(r["entry_ms"]) // DAY_MS)
        if dt.date.fromisoformat(FIRST[w]) <= day <= dt.date.fromisoformat(LAST[w]):
            k = (r["sym"], int(r["level"]), int(r["sig_ms"]))
            assert k not in out, k
            out[k] = dict(r, day=day, gross=float(r["gross"]), fees=float(r["fees"]), funding=float(r["funding"]), net=float(r["net"]),
                          entry_ms=int(r["entry_ms"]), exit_ms=int(r["exit_ms"]))
    return out

def build_lots(rows_by_lot):
    """lot -> dict(entry=(ms, px, u, trig_ms, role), legs=[(ms, px, u, maker, kind, trig_ms)]); lots without an entry fill are skipped."""
    lots = {}
    for lot, rows in rows_by_lot.items():
        ent, legs = None, []
        for r in rows:
            if r["event"] != "fill":
                continue
            if r["role"] in ENTRY_ROLES:
                trig = r["aux"] if r["aux"] > 0 else None
                ent = dict(ms=r["ms"], px=r["px"], u=r["u"], role=r["role"], trig=trig)
            else:
                legs.append(dict(ms=r["ms"], px=r["px"], u=r["u"], maker=(r["type"] == "limit"), kind=r["role"], trig=(r["aux"] if r["aux"] > 0 else None), note=r["note"]))
        if ent is not None:
            if ent["role"] == "e1":    # market at signal: trigger = signal time (= place ms)
                ent["trig"] = None
            lots[lot] = dict(entry=ent, legs=legs)
    return lots

def lot_money(entry_px, u_entry, legs, taker=TAKER_BPS, maker=MAKER_BPS):
    """as settle_tick for s = -1 (short): gross = sum u*(E-px)/E ; fees = entry taker + legs by flag; $ on the 500 $ position."""
    n0 = u_entry / 1e6
    e = float(entry_px)
    fee = n0 * taker / 1e4
    gross = 0.0
    for l in legs:
        u = l["u"] / 1e6
        gross += u * (e - l["px"]) / e
        fee += u * (l["px"] / e) * (maker if l["maker"] else taker) / 1e4
    return gross, fee

def main():
    bad = 0; n = 0; tot = collections.Counter()
    for w in WIN:
        orders, trades = load_orders(w), load_trades(w)
        miss = [k for k in trades if k not in orders]
        for k, t in trades.items():
            lots = build_lots(orders[k]) if k in orders else {}
            g = f = 0.0; usz = 0
            for lot, L in lots.items():
                gg, ff = lot_money(L["entry"]["px"], L["entry"]["u"], L["legs"])
                g += gg; f += ff
                sl = sum(l["u"] for l in L["legs"])
                if abs(sl - L["entry"]["u"]) > 1:
                    tot["size_mismatch_lots"] += 1
            n += 1
            if abs(g - t["gross"]) > 2e-5 or abs(f - t["fees"]) > 2e-5:
                bad += 1
                if bad <= 8:
                    print("MISMATCH", w, k, "gross", round(g, 6), t["gross"], "fees", round(f, 6), t["fees"], "lots", len(lots), file=sys.stderr)
        print(w, "trades", len(trades), "no-orders", len(miss), flush=True)
        roles = collections.Counter((r["role"], r["type"]) for k in orders for lot in orders[k].values() for r in lot if r["event"] == "fill")
        tot.update({"%s/%s" % a: c for a, c in roles.items()})
    print("TOTAL trades", n, "mismatch", bad, dict(tot))

if __name__ == "__main__":
    main()
