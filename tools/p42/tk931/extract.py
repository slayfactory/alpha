"""TK-931: download + extract binance_futures liquidations (CHD S3) into compact parquet; raw never stored.
plan.csv rows: kind,hour,symbol   kind=all -> every USDT symbol of the hour (listing); kind=coin -> one symbol.
Out: <out>/all/<YYYY-MM-DD_HH>.parquet, <out>/coin/part-<n>.parquet, <out>/log.csv (hour, symbol|*, status, rows)."""
import csv, os, sys, time
import multiprocessing as mp
from concurrent.futures import ThreadPoolExecutor
import pyarrow as pa, pyarrow.parquet as pq
import botocore.exceptions

COLS = ["symbol", "side", "trade_time", "event_time", "received_time", "filled_quantity", "average_price", "price", "order_status"]


def compact(tb):
    d = tb.select([c for c in COLS if c in tb.column_names]).to_pydict()
    q = [float(x) for x in d["filled_quantity"]]
    ap = [float(x) for x in d["average_price"]]
    return {
        "sym": d["symbol"], "side": d["side"], "trade_time": d["trade_time"], "event_time": d["event_time"],
        "recv_ms": [int(x // 1_000_000) for x in d["received_time"]], "qty": q, "avg_px": ap,
        "notional": [a * b for a, b in zip(q, ap)], "status": d["order_status"],
    }


def get(key):
    import chd
    for a in range(6):
        try:
            return "ok", compact(chd.read_table(key))
        except botocore.exceptions.ClientError as e:
            if e.response.get("Error", {}).get("Code") in ("NoSuchKey", "404"):
                return "absent", None
            err = repr(e)
        except Exception as e:  # noqa
            err = repr(e)
        time.sleep(1 + a)
    return "err:" + err[:80], None


def merge(parts):
    out = {}
    for p in parts:
        for k, v in p.items():
            out.setdefault(k, []).extend(v)
    return out


def do_all(hour):
    import chd
    pre = f"binance_futures/{hour[:10]}/{hour[11:13]}/"
    for a in range(6):
        try:
            keys = chd.list_hour(pre); break
        except Exception as e:  # noqa
            time.sleep(2 + a)
    else:
        return hour, "*", "listerr", 0, None
    # CHD switched the object suffix from .parquet.zst to .parquet in Aug 2026 — accept both
    lk = [k for k in keys if k.endswith("_liquidations.parquet.zst") or k.endswith("_liquidations.parquet")]
    syms = [k[len(pre):].rsplit("_liquidations.parquet", 1)[0] for k in lk]
    lk = [k for k, s in zip(lk, syms) if s.endswith("USDT")]
    with ThreadPoolExecutor(16) as ex:
        res = list(ex.map(get, lk))
    bad = [r[0] for r in res if r[0] != "ok"]
    data = merge([r[1] for r in res if r[1]])
    st = "ok" if not bad else f"partial:{len(bad)}:{bad[0]}"
    return hour, "*", st, len(data.get("sym", [])), data


def kline_compact(tb):
    d = tb.select(["symbol", "kline_start_time", "kline_quote_asset_volume", "kline_close_price"]).to_pydict()
    return {"sym": d["symbol"], "start": d["kline_start_time"],
            "qv": [float(x) for x in d["kline_quote_asset_volume"]], "close": [float(x) for x in d["kline_close_price"]]}


def do_coin(arg):
    hour, sym, typ = arg
    key = f"binance_futures/{hour[:10]}/{hour[11:13]}/{sym}_{typ}.parquet"
    import chd
    try:
        chd.client().head_object(Bucket=chd.BUCKET, Key=key + ".zst")
        key += ".zst"
    except Exception:  # noqa — newer objects have no .zst suffix
        pass
    if typ == "kline":
        import chd
        try:
            d = kline_compact(chd.read_table(key)); st = "ok"
        except botocore.exceptions.ClientError:
            d, st = None, "absent"
        except Exception as e:  # noqa
            d, st = None, "err:" + repr(e)[:60]
    else:
        st, d = get(key)
    return hour, sym + ":" + typ, st, len(d["sym"]) if d else 0, d


def main():
    plan, out = sys.argv[1], sys.argv[2]
    os.makedirs(f"{out}/all", exist_ok=True); os.makedirs(f"{out}/coin", exist_ok=True)
    rows = list(csv.DictReader(open(plan)))
    done = set()
    logp = f"{out}/log.csv"
    if os.path.exists(logp):
        for r in csv.reader(open(logp)):
            if r[2] in ("ok", "absent") and r[1] == "*":
                done.add(r[0])
    allh = [r["hour"] for r in rows if r["kind"] == "all" and r["hour"] not in done]
    coin = sorted({(r["hour"], r["symbol"], "liquidations") for r in rows if r["kind"] == "coin"}
                  | {(r["hour"], r["symbol"], "kline") for r in rows if r["kind"] in ("coin", "kline")})
    log = open(logp, "a", newline=""); w = csv.writer(log)
    with mp.Pool(int(os.environ.get("NPROC", "4"))) as pool:
        for i, (h, s, st, n, d) in enumerate(pool.imap_unordered(do_all, allh)):
            if d:
                pq.write_table(pa.table(d), f"{out}/all/{h.replace(' ', '_')}.parquet", compression="zstd")
            w.writerow([h, s, st, n]); log.flush()
            if i % 100 == 0:
                print("all", i, len(allh), flush=True)
        if coin:
            parts, kparts = [], []
            for h, s, st, n, d in pool.imap_unordered(do_coin, coin, chunksize=16):
                if d:
                    (kparts if s.endswith(":kline") else parts).append(d)
                w.writerow([h, s, st, n])
            log.flush()
            tag = int(time.time())
            if parts:
                pq.write_table(pa.table(merge(parts)), f"{out}/coin/liq-{tag}.parquet", compression="zstd")
            if kparts:
                pq.write_table(pa.table(merge(kparts)), f"{out}/coin/kline-{tag}.parquet", compression="zstd")
    print("DONE", flush=True)


if __name__ == "__main__":
    main()
