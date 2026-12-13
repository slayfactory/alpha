#!/usr/bin/env python3
"""TK-1049: extend the per-contract `funding.csv` of the П-42 window to a given UTC day from Binance's public funding-rate endpoint (no keys).

  python3 funding_fill.py --win /data/p42-daily/win --to 2026-12-12 [--dry] [--control] [--only SYM,SYM]     (srv; also imported by daily_day.py)

File format (as the store `/data/klines/binance/<SYM>/funding.csv`): header `funding_time,funding_rate,mark_price,rate_type`, then `ms,rate,mark,type` rows
exactly as the endpoint returns them (`fundingTime,fundingRate,markPrice,rateType`). Rules:
  - a contract whose window link `<win>/tree/klines/<SYM>/funding.csv` exists: the real file is extended in place, old bytes untouched (tmp + replace, prefix checked);
  - a contract without a funding file (71 of 522 on 13.12: its klines come from the daily downloader, no store dir): a new file `<extra>/<SYM>/funding.csv`
    from the window start T0 to the day, linked into the window tree; the store `/data/klines/binance` gets no new directories.
  - rows are taken in `(last row + 1 ms .. end of the day)`, so skipped days are filled as well; a re-run adds nothing.
The window cache (`.b42`) holds funding only after the next `breakout convert` (daily_day.py `--rebuild` or the next day's run)."""
import argparse, datetime as dt, fcntl, json, os, sys, time, urllib.error, urllib.parse, urllib.request

API = "https://fapi.binance.com/fapi/v1/fundingRate"
HEADER = "funding_time,funding_rate,mark_price,rate_type\n"
PAUSE = 0.65                                   # Binance: 500 requests / 5 min / IP for this endpoint (shared with fundingInfo)
EXTRA = "/data/p42-daily/funding"
LOCK = "/data/p42-daily/funding.lock"
DAY_MS = 86400000


def day_ms(day):
    return int(dt.datetime.fromisoformat(day).replace(tzinfo=dt.timezone.utc).timestamp()) * 1000


def get(url, tries=6):
    err = None
    for k in range(tries):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "alpha-funding"})
            with urllib.request.urlopen(req, timeout=30) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            err = e
            if e.code in (418, 429):
                time.sleep(float(e.headers.get("Retry-After", "30")) + 1)
            elif 400 <= e.code < 500:
                break                          # a real client error (bad symbol): no point in retrying
            else:
                time.sleep(2 * (k + 1))
        except Exception as e:  # noqa: BLE001 - network: retry with a pause
            err = e
            time.sleep(2 * (k + 1))
    raise RuntimeError("%s: %s" % (url, err))


def fetch(sym, start_ms, end_ms):
    """Rows `(fundingTime, rate, mark, type)` with start_ms <= t < end_ms, ascending, paged by 1000."""
    rows, cur = {}, start_ms
    while cur < end_ms:
        r = get("%s?symbol=%s&startTime=%d&endTime=%d&limit=1000" % (API, urllib.parse.quote(sym), cur, end_ms - 1))
        for x in r:
            t = int(x["fundingTime"])
            if start_ms <= t < end_ms:
                rows[t] = (x["fundingRate"], x.get("markPrice", ""), x.get("rateType", "Regular"))
        time.sleep(PAUSE)
        if len(r) < 1000:
            break
        cur = max(int(x["fundingTime"]) for x in r) + 1
    return [(t,) + rows[t] for t in sorted(rows)]


def last_time(b):
    """Last row's funding_time of a funding.csv bytes (None: no data row)."""
    for line in reversed(b.decode("utf-8", "replace").splitlines()):
        if line[:1].isdigit():
            return int(line.split(",")[0])
    return None


def fmt(rows):
    return "".join("%d,%s,%s,%s\n" % r for r in rows)


def write_atomic(path, old, add):
    """old bytes + new text -> path via tmp + replace; the old bytes must be an exact prefix of the result."""
    new = old + (b"" if not old or old.endswith(b"\n") else b"\n") + add.encode()
    assert new.startswith(old)
    tmp = path + ".tmp1049"
    with open(tmp, "wb") as f:
        f.write(new)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, path)


def fill(win, t0, to_day, syms=None, dry=False, extra=EXTRA, say=print):
    """One writer at a time (flock on `LOCK`), then `_fill`."""
    os.makedirs(os.path.dirname(LOCK), exist_ok=True)
    with open(LOCK, "a") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        return _fill(win, t0, to_day, syms, dry, extra)


def _fill(win, t0, to_day, syms, dry, extra):
    """Extend the funding of every window contract to the end of `to_day` (UTC). Returns a stats dict; raises on a fetch error (nothing half-written for that contract)."""
    all_syms = sorted(open(os.path.join(win, "universe", "symbols-crypto.txt")).read().strip().split(","))
    syms = [s for s in all_syms if not syms or s in syms]
    end = day_ms(to_day) + DAY_MS
    st = {"contracts": len(syms), "extended": 0, "created": 0, "rows_added": 0, "no_rows": [], "last_day_rows": 0, "last_day_contracts": 0}
    for s in syms:
        link = os.path.join(win, "tree", "klines", s, "funding.csv")
        path = os.path.realpath(link) if os.path.lexists(link) else None
        new_file = path is None or not os.path.exists(path)
        old = b"" if new_file else open(path, "rb").read()
        lt = None if new_file else last_time(old)
        start = day_ms(t0) if lt is None else lt + 1
        rows = fetch(s, start, end) if start < end else []
        if new_file:
            path = os.path.join(extra, s, "funding.csv")
        if rows and not dry:
            if new_file:
                os.makedirs(os.path.dirname(path), exist_ok=True)
                write_atomic(path, b"", HEADER + fmt(rows))
                if os.path.lexists(link):
                    os.remove(link)
                os.symlink(path, link)
            else:
                write_atomic(path, old, fmt(rows))
        st["created" if new_file and rows else "extended"] += bool(rows)
        st["rows_added"] += len(rows)
        if not rows:
            st["no_rows"].append(s)
        last = (rows[-1][0] if rows else lt)
        if last is not None and last >= end - DAY_MS:
            st["last_day_contracts"] += 1
        st["last_day_rows"] += sum(1 for r in rows if r[0] >= end - DAY_MS)
    return st


def control(win, to_day, say=print):
    """Format control: for BTCUSDT / ETHUSDT fetch the last 3 rows of the stored file again and compare the formatted text with the stored lines (byte equality)."""
    ok = True
    for s in ("BTCUSDT", "ETHUSDT"):
        p = os.path.realpath(os.path.join(win, "tree", "klines", s, "funding.csv"))
        lines = open(p, "rb").read().decode().splitlines()
        want = lines[-3:]
        t0, t1 = int(want[0].split(",")[0]), int(want[-1].split(",")[0])
        got = fmt(fetch(s, t0, t1 + 1)).splitlines()
        eq = got == want
        ok &= eq
        say("control %s: %d stored rows re-fetched, byte-equal %s" % (s, len(want), eq))
    return ok


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--win", default="/data/p42-daily/win")
    ap.add_argument("--t0", default=os.environ.get("P42_T0", "2026-11-05"))
    ap.add_argument("--to", default="", help="last UTC day (inclusive); default: the window's LAST_DAY")
    ap.add_argument("--only", default="")
    ap.add_argument("--dry", action="store_true")
    ap.add_argument("--control", action="store_true")
    a = ap.parse_args()
    to = a.to or open(os.path.join(a.win, "LAST_DAY")).read().strip()
    if a.control and not control(a.win, to):
        return 2
    st = fill(a.win, a.t0, to, a.only.split(",") if a.only else None, a.dry)
    print(json.dumps({k: (v if k != "no_rows" else {"n": len(v), "e.g.": v[:5]}) for k, v in st.items()}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
