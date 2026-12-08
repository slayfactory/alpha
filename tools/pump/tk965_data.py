"""TK-965 data: «весь фарш» for one Binance USDT-M symbol and window → raw files, one forward-replayable event stream, completeness table.

Usage (srv, key in env CRYPTOHFTDATA_API_KEY from /root/.chft.env — never printed):
  python3 tk965_data.py download --sym FIGHTUSDT --t0 2026-11-28T10:00 --t1 2026-12-03T08:00 --raw /data/tk965/raw
  python3 tk965_data.py build    --sym FIGHTUSDT --t0 2026-11-28T10:00 --t1 2026-12-03T08:00 --raw /data/tk965/raw --out /data/tk965/stream

Sources:
  CHFT (CryptoHFTData) binance_futures hourly: orderbook (hour snapshot + every diff), trades, liquidations (forceOrder), open_interest,
  mark_price (mark, index, funding), ticker  → raw/chft/<type>/<YYYY-MM-DD>-<HH>.pq (as delivered, zstd-wrapped parquet).
  data.binance.vision daily: aggTrades, metrics, bookDepth, premiumIndexKlines / markPriceKlines / indexPriceKlines 1m → raw/vision/<type>/;
  fapi REST fundingRate → raw/rest/fundingRate/funding.json.

Stream (out/<YYYY-MM-DD>-<HH>.parquet, zstd), one row per event, sorted by ts_ns (provider receive time = when a live client knows it),
stable within equal ts (file order kept: book rows of one message stay together):
  ts_ns int64 receive time · ex_ns int64 exchange time (book: transaction_time, else event_time; trade: trade_time; liq: trade_time;
  OI: timestamp; mark: event_time) · kind int8 (0 book snapshot row, 1 book diff row, 2 trade, 3 liquidation, 4 open interest, 5 mark/funding)
  · side int8 (+1 bid / taker buy / liq BUY, −1 ask / taker sell / liq SELL, 0 n/a) · px_e8 int64 (price ×1e8; mark: mark price)
  · qty_e8 int64 (quantity ×1e8; OI: sum_open_interest) · u int64 (book final_update_id; trade id) · pu int64 (book prev_final_update_id)
  · aux_e8 int64 (mark: index price; liq: average price; OI: OI value $) · aux2_e8 int64 (mark: funding rate; liq: filled quantity).
Decimals are parsed exactly from the provider's strings (decimal128 → ×1e8 → int64), no float rounding.

Completeness (out/completeness.csv): per hour × type: rows, first / last ts, gaps > 5 s (count, max s) by receive time, book: snapshots,
chain breaks (pu ≠ previous u), crossed-book messages; trades: share of taker groups whose first fill equals the reconstructed top of book.
"""
from __future__ import annotations

import argparse
import datetime as dt
import io
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.parse

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq

H_MS = 3_600_000
CHFT_TYPES = ("orderbook", "trades", "liquidations", "open_interest", "mark_price", "ticker")
URL = "https://api.cryptohftdata.com/v1/download?file=binance_futures/{d}/{h:02d}/{s}_{k}.parquet"
VISION = "https://data.binance.vision/data/futures/um/daily/{k}/{s}/{s}-{k}-{d}.zip"
VISION_1M = "https://data.binance.vision/data/futures/um/daily/{k}/{s}/1m/{s}-1m-{d}.zip"
GAP_NS = 5_000_000_000


def ms(s):
    return int(dt.datetime.fromisoformat(s).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def hname(h):
    x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
    return x.strftime("%Y-%m-%d"), x.hour


def hours(t0, t1):
    return list(range(t0, t1, H_MS))


def curl(url, path, hdr=None, rate="20M"):
    tmp = path + ".tmp"
    cmd = ["curl", "-sL", "--retry", "3", "--limit-rate", rate, "-o", tmp, "-w", "%{http_code}", url]
    if hdr:
        cmd[1:1] = ["-H", "@" + hdr]
    code = subprocess.run(cmd, capture_output=True, text=True, timeout=900).stdout.strip()
    if code == "200":
        os.replace(tmp, path)
        return code
    if os.path.exists(tmp):
        os.remove(tmp)
    return code


def download(a):
    t0, t1 = ms(a.t0), ms(a.t1)
    fd, hdr = tempfile.mkstemp(prefix="chft-", suffix=".hdr")
    with os.fdopen(fd, "w") as f:
        f.write("X-API-Key: " + os.environ["CRYPTOHFTDATA_API_KEY"] + "\n")
    log = open(f"{a.raw}/download.log", "a")
    try:
        for h in hours(t0, t1):
            d, hh = hname(h)
            for k in CHFT_TYPES:
                p = f"{a.raw}/chft/{k}/{d}-{hh:02d}.pq"
                if os.path.exists(p):
                    continue
                os.makedirs(os.path.dirname(p), exist_ok=True)
                code = curl(URL.format(d=d, h=hh, s=urllib.parse.quote(a.sym), k=k), p, hdr)
                print("chft", k, d, hh, code, file=log, flush=True)
                time.sleep(1.0)  # ≤ 60 files / min, light on the provider (TK-955 also downloads)
    finally:
        os.remove(hdr)
    days = sorted({hname(h)[0] for h in hours(t0, t1)})
    for d in days:
        for k in ("aggTrades", "metrics", "bookDepth"):
            p = f"{a.raw}/vision/{k}/{a.sym}-{k}-{d}.zip"
            os.makedirs(os.path.dirname(p), exist_ok=True)
            if not os.path.exists(p):
                print("vision", k, d, curl(VISION.format(k=k, s=a.sym, d=d), p), file=log, flush=True)
        for k in ("premiumIndexKlines", "markPriceKlines", "indexPriceKlines"):
            p = f"{a.raw}/vision/{k}/{a.sym}-1m-{d}.zip"
            os.makedirs(os.path.dirname(p), exist_ok=True)
            if not os.path.exists(p):
                print("vision", k, d, curl(VISION_1M.format(k=k, s=a.sym, d=d), p), file=log, flush=True)
    p = f"{a.raw}/rest/fundingRate/funding.json"
    os.makedirs(os.path.dirname(p), exist_ok=True)
    print("rest funding", curl(f"https://fapi.binance.com/fapi/v1/fundingRate?symbol={a.sym}&limit=1000&startTime={t0 - 3 * 86_400_000}", p), file=log, flush=True)


# ───────────────────────────── reading and exact decimals ─────────────────────────────

def read(path, columns=None):
    import zstandard
    b = open(path, "rb").read()
    if b[:4] != b"PAR1":
        b = zstandard.ZstdDecompressor().stream_reader(io.BytesIO(b)).read()
    return pq.read_table(io.BytesIO(b), columns=columns)


def e8(col):
    """Exact decimal string column → int64 ×1e8 (nulls → 0). Raises if a value has more than 8 decimals."""
    c = pc.fill_null(col, "0") if pa.types.is_string(col.type) or pa.types.is_large_string(col.type) else pc.cast(col, pa.string())
    d = pc.cast(c, pa.decimal128(38, 8))  # exact; Arrow refuses (error) if a value would lose digits below 1e-8
    if isinstance(d, pa.ChunkedArray):
        d = d.combine_chunks()
    w = np.frombuffer(d.buffers()[1], dtype=np.int64)[2 * d.offset: 2 * (d.offset + len(d))]
    lo, hi = w[0::2], w[1::2]
    assert ((hi == 0) & (lo >= 0) | (hi == -1) & (lo < 0)).all(), "decimal does not fit int64"
    return lo.copy()


def i64(col, fill=-1):
    return pc.fill_null(col, fill).to_numpy(zero_copy_only=False).astype(np.int64)


def hour_frames(raw, d, hh):
    """→ dict kind → dict of numpy columns for one hour; missing file → absent."""
    out = {}
    p = f"{raw}/chft/orderbook/{d}-{hh:02d}.pq"
    if os.path.exists(p):
        t = read(p)
        snap = pc.equal(t.column("event_type"), "snapshot").to_numpy(zero_copy_only=False)
        tt = i64(t.column("transaction_time"))
        ev = i64(t.column("event_time"))
        out["book"] = dict(ts=i64(t.column("received_time")), ex=np.where(tt >= 0, tt, ev) * 1_000_000,
                           kind=np.where(snap, 0, 1).astype(np.int8),
                           side=np.where(pc.equal(t.column("side"), "bid").to_numpy(zero_copy_only=False), 1, -1).astype(np.int8),
                           px=e8(t.column("price")), qty=e8(t.column("quantity")), u=i64(t.column("final_update_id")),
                           pu=i64(t.column("prev_final_update_id")))
    p = f"{raw}/chft/trades/{d}-{hh:02d}.pq"
    if os.path.exists(p):
        t = read(p)
        bm = t.column("is_buyer_maker").to_numpy(zero_copy_only=False).astype(bool)
        out["trades"] = dict(ts=i64(t.column("received_time")), ex=i64(t.column("trade_time")) * 1_000_000, kind=np.full(t.num_rows, 2, np.int8),
                             side=np.where(bm, -1, 1).astype(np.int8), px=e8(t.column("price")), qty=e8(t.column("quantity")),
                             u=i64(t.column("trade_id")), pu=np.full(t.num_rows, -1, np.int64),
                             otype=t.column("order_type").to_numpy(zero_copy_only=False))
    p = f"{raw}/chft/liquidations/{d}-{hh:02d}.pq"
    if os.path.exists(p):
        t = read(p)
        out["liquidations"] = dict(ts=i64(t.column("received_time")), ex=i64(t.column("trade_time")) * 1_000_000, kind=np.full(t.num_rows, 3, np.int8),
                                   side=np.where(pc.equal(t.column("side"), "BUY").to_numpy(zero_copy_only=False), 1, -1).astype(np.int8),
                                   px=e8(t.column("price")), qty=e8(t.column("quantity")), u=np.full(t.num_rows, -1, np.int64),
                                   pu=np.full(t.num_rows, -1, np.int64), aux=e8(t.column("average_price")), aux2=e8(t.column("filled_quantity")))
    p = f"{raw}/chft/open_interest/{d}-{hh:02d}.pq"
    if os.path.exists(p):
        t = read(p)
        out["open_interest"] = dict(ts=i64(t.column("received_time")), ex=i64(t.column("timestamp")) * 1_000_000, kind=np.full(t.num_rows, 4, np.int8),
                                    side=np.zeros(t.num_rows, np.int8), px=np.zeros(t.num_rows, np.int64), qty=e8(t.column("sum_open_interest")),
                                    u=np.full(t.num_rows, -1, np.int64), pu=np.full(t.num_rows, -1, np.int64), aux=e8(t.column("sum_open_interest_value")))
    p = f"{raw}/chft/mark_price/{d}-{hh:02d}.pq"
    if os.path.exists(p):
        t = read(p)
        out["mark_price"] = dict(ts=i64(t.column("received_time")), ex=i64(t.column("event_time")) * 1_000_000, kind=np.full(t.num_rows, 5, np.int8),
                                 side=np.zeros(t.num_rows, np.int8), px=e8(t.column("mark_price")), qty=np.zeros(t.num_rows, np.int64),
                                 u=i64(t.column("next_funding_time")), pu=np.full(t.num_rows, -1, np.int64), aux=e8(t.column("index_price")),
                                 aux2=e8(t.column("funding_rate")))
    p = f"{raw}/chft/ticker/{d}-{hh:02d}.pq"
    if os.path.exists(p):
        t = read(p, ["received_time"])
        out["ticker"] = dict(ts=i64(t.column("received_time")))  # raw only (rolling 24 h stats), counted for completeness, not in the stream
    return out


# ───────────────────────────── book replay check (numba) ─────────────────────────────

def book_check_factory():
    from numba import njit

    @njit(cache=True)
    def run(kind, side, px, qty, u, pu, ex, tr_ex, tr_side, tr_px, tr_first, lo_px, n_lv, bid, ask, last_u, nb_state, imp_hist, spr_hist):
        """Replay one hour of book rows (file order) and check trades against the top of book.
        Book arrays bid / ask: quantity per level index; px / tr_px are already level indices ((price_e8 − lo) // step). nb_state[0] = best bid idx, [1] = best ask idx, [2] = initialised flag.
        Returns counts: messages, snapshots, chain breaks, crossed messages, checked trade groups, equal top, worse-than-top (impossible), better."""
        n = len(kind)
        msgs = snaps = breaks = crossed = 0
        j = 0  # trade pointer (trades sorted by ex)
        ntr = len(tr_ex)
        chk = eq = imp = bet = 0
        i = 0
        bb, ba, init = nb_state[0], nb_state[1], nb_state[2]
        while i < n:
            # one message = consecutive rows with the same u and kind
            k0, u0 = kind[i], u[i]
            e = i
            while e < n and kind[e] == k0 and u[e] == u0:
                e += 1
            # trades at or before this message's exchange time see the book before it (a diff stamped T already contains the trades at T; amendment 6)
            while j < ntr and tr_ex[j] <= ex[i]:
                if init == 1 and tr_first[j] and bb >= 0 and ba < n_lv:
                    chk += 1
                    sp = ba - bb
                    spr_hist[min(sp, len(spr_hist) - 1)] += 1
                    dd = (ba - tr_px[j]) if tr_side[j] > 0 else (tr_px[j] - bb)  # > 0: price better than the book's top (impossible on a fresh book)
                    if dd == 0:
                        eq += 1
                    elif dd > 0:
                        imp += 1
                        imp_hist[min(dd, len(imp_hist) - 1)] += 1
                    else:
                        bet += 1
                j += 1
            if k0 == 0:
                if not (init == 1 and last_u == u0):
                    bid[:] = 0
                    ask[:] = 0
                    snaps += 1
                init = 1
            else:
                msgs += 1
                if init == 1 and last_u >= 0 and pu[i] != last_u:
                    breaks += 1
            full = k0 == 0
            for r in range(i, e):
                L = px[r]
                if L < 0 or L >= n_lv:
                    continue
                if side[r] > 0:
                    bid[L] = qty[r]
                    if not full:
                        if qty[r] > 0 and L > bb:
                            bb = L
                        elif qty[r] == 0 and L == bb:
                            while bb >= 0 and bid[bb] == 0:
                                bb -= 1
                else:
                    ask[L] = qty[r]
                    if not full:
                        if qty[r] > 0 and L < ba:
                            ba = L
                        elif qty[r] == 0 and L == ba:
                            while ba < n_lv and ask[ba] == 0:
                                ba += 1
            last_u = u0
            if full:  # snapshot: best levels from scratch
                bb = -1
                for L in range(n_lv - 1, -1, -1):
                    if bid[L] > 0:
                        bb = L
                        break
                ba = n_lv
                for L in range(0, n_lv):
                    if ask[L] > 0:
                        ba = L
                        break
            if init == 1 and bb >= 0 and ba < n_lv and bb >= ba:
                crossed += 1
            i = e
        nb_state[0], nb_state[1], nb_state[2] = bb, ba, init
        return msgs, snaps, breaks, crossed, chk, eq, imp, bet, last_u

    return run


def gaps(ts):
    if len(ts) < 2:
        return 0, 0.0
    d = np.diff(np.sort(ts))
    return int((d > GAP_NS).sum()), float(d.max() / 1e9)


def build(a):
    t0, t1 = ms(a.t0), ms(a.t1)
    os.makedirs(a.out, exist_ok=True)
    rows = []
    run = None
    # level grid: one level per price tick (tick = gcd of all book prices of the first hour, ×1e8)
    F0 = hour_frames(a.raw, *hname(t0))
    step = int(np.gcd.reduce(np.unique(F0["book"]["px"])))
    lo, n_lv = 0, int(100 * int(F0["book"]["px"][F0["book"]["qty"] > 0].max()) // step)  # levels up to 100 × the first hour's top price
    n_lv = min(n_lv, 20_000_000)
    print("tick e8", step, "levels", n_lv, flush=True)
    bid = np.zeros(n_lv, np.int64)
    ask = np.zeros(n_lv, np.int64)
    st = np.array([-1, n_lv, 0], np.int64)
    last_u = -1
    IH, SH = np.zeros(7, np.int64), np.zeros(12, np.int64)
    for h in hours(t0, t1):
        d, hh = hname(h)
        F = hour_frames(a.raw, d, hh)
        name = f"{d}-{hh:02d}"
        h_ns0, h_ns1 = h * 1_000_000, (h + H_MS) * 1_000_000
        for k in CHFT_TYPES:
            key = "book" if k == "orderbook" else k
            if key not in F:
                rows.append(dict(hour=name, type=k, rows=0, first="", last="", gaps5s=-1, max_gap_s=-1))
                continue
            ts = F[key]["ts"]
            g, mg = gaps(np.concatenate([[h_ns0], np.sort(ts), [h_ns1]]))
            rows.append(dict(hour=name, type=k, rows=len(ts), first=int(ts.min()), last=int(ts.max()), gaps5s=g, max_gap_s=round(mg, 1)))
        # book check
        if "book" in F:
            B = F["book"]
            assert (B["px"] % step == 0).all(), "price not on the 1e-7 grid"
            lv = (B["px"] - lo) // step
            lv = np.where(lv >= n_lv, -1, lv)
            if run is None:
                run = book_check_factory()
            T = F.get("trades")
            if T is not None:
                o = np.argsort(T["ex"], kind="stable")
                tex, tsd, tpx = T["ex"][o], T["side"][o], (T["px"][o] - lo) // step
                first = np.ones(len(tex), bool)
                first[1:] = ~((tex[1:] == tex[:-1]) & (tsd[1:] == tsd[:-1]))  # first fill of a taker group (same ms, same side)
            else:
                tex = np.zeros(0, np.int64); tsd = np.zeros(0, np.int8); tpx = np.zeros(0, np.int64); first = np.zeros(0, bool)
            ih, sh = np.zeros(7, np.int64), np.zeros(12, np.int64)
            msgs, snaps, breaks, crossed, chk, eq, imp, bet, last_u = run(B["kind"], B["side"], lv, B["qty"], B["u"], B["pu"], B["ex"], tex, tsd, tpx, first,
                                                                          lo, n_lv, bid, ask, last_u, st, ih, sh)
            IH += ih
            SH += sh
            rows.append(dict(hour=name, type="book_check", rows=msgs, snapshots=snaps, chain_breaks=breaks, crossed_msgs=crossed,
                             trade_groups=chk, top_equal=eq, top_impossible=imp, top_deeper=bet))
        else:
            bid[:] = 0; ask[:] = 0; st[:] = (-1, n_lv, 0); last_u = -1
            rows.append(dict(hour=name, type="book_check", rows=0, snapshots=0, chain_breaks=-1, crossed_msgs=-1))
        # stream
        parts = []
        for key in ("book", "trades", "liquidations", "open_interest", "mark_price"):
            if key not in F:
                continue
            X = F[key]
            n = len(X["ts"])
            parts.append(pa.table(dict(ts_ns=X["ts"], ex_ns=X["ex"], kind=X["kind"], side=X["side"], px_e8=X["px"], qty_e8=X["qty"], u=X["u"], pu=X["pu"],
                                       aux_e8=X.get("aux", np.zeros(n, np.int64)), aux2_e8=X.get("aux2", np.zeros(n, np.int64)))))
        if parts:
            t = pa.concat_tables(parts)
            o = np.argsort(t.column("ts_ns").to_numpy(), kind="stable")
            t = t.take(pa.array(o))
            pq.write_table(t, f"{a.out}/{name}.parquet", compression="zstd", compression_level=9)
        print(name, "done", flush=True)
    import csv
    keys = ["hour", "type", "rows", "first", "last", "gaps5s", "max_gap_s", "snapshots", "chain_breaks", "crossed_msgs", "trade_groups", "top_equal",
            "top_impossible", "top_deeper"]
    json.dump(dict(tick_e8=step, impossible_by_ticks_1_to_6plus=IH[1:].tolist(), spread_ticks_at_trade_0_to_11plus=SH.tolist()), open(f"{a.out}/book_top_hist.json", "w"))
    with open(f"{a.out}/completeness.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["download", "build"])
    ap.add_argument("--sym", required=True)
    ap.add_argument("--t0", required=True)
    ap.add_argument("--t1", required=True)
    ap.add_argument("--raw", required=True)
    ap.add_argument("--out")
    a = ap.parse_args()
    os.makedirs(a.raw, exist_ok=True)
    download(a) if a.cmd == "download" else build(a)


if __name__ == "__main__":
    main()
