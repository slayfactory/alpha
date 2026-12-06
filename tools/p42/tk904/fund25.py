#!/usr/bin/env python3
"""TK-904 step 1: Binance USDT-M funding of 2025 (public REST `fapi/v1/fundingRate`: time, rate, mark — the columns the engine settles with,
`tick/settle.rs`) → funding rows of the merged minute store `/data/bars/m42/<SYM>.m42` (TK-899 format, `src/breakout/bars42.rs`).

  python3 fund25.py fetch <universe.json> <out dir>          → <out>/<SYM>.tsv (abs_min, rate_e8, mark_e8), window FROM … END (exclusive)
  python3 fund25.py ingest <out dir> <store> [--go]           → add the rows to <SYM>.m42 (dry run without --go)

Rows are added only where the store has no funding row at that minute and only before 2026-01-01 (the store holds rows from 2026-09-01 on, TK-899);
no 2026 window reads them: the 2026 history references carry fund_last_min = −1 (m01…m06, wa, wb) or T0 ≥ 2026-08 (wc, n1) — see the TK-904 card, gate C.
Ingest keeps every day chunk byte-for-byte (checked after the rewrite), writes tmp + rename. В-258: the .tsv files are deleted after the ingest.
abs_min = floor(fundingTime ms / 60 000) (= `parse_funding` of `data.rs` with the grid T0 added back); rate and mark — exact decimals × 1e8.
"""
import json
import os
import struct
import sys
import time
import urllib.parse
import urllib.request

FROM_MS = 1733961600000          # 2024-12-12 00:00 UTC (warm-up start of the January window)
END_MS = 1767225600000           # 2026-01-01 00:00 UTC (exclusive)
LIMIT_MIN = END_MS // 60000
PAUSE = 0.35


def e8(s):
    s = s.strip()
    neg = s.startswith("-")
    s = s.lstrip("+-")
    a, _, b = s.partition(".")
    b = (b + "0" * 8)[:8] if len(b) <= 8 else None
    if b is None:
        raise ValueError("more than 8 decimals: " + s)
    v = int(a or "0") * 10**8 + int(b)
    return -v if neg else v


def get(url, tries=6):
    err = None
    for k in range(tries):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "alpha-funding"}), timeout=20) as r:
                return json.load(r)
        except Exception as e:  # noqa: BLE001 — network / limit: retry with a pause
            err = e
            time.sleep(2.0 * (k + 1))
    raise RuntimeError(f"{url}: {err}")


def fetch(univ, out):
    os.makedirs(out, exist_ok=True)
    syms = json.load(open(univ))
    tot = 0
    for i, s in enumerate(syms):
        p = f"{out}/{s}.tsv"
        if os.path.exists(p):
            continue
        rows, cur = {}, FROM_MS
        while cur < END_MS:
            r = get(f"https://fapi.binance.com/fapi/v1/fundingRate?symbol={urllib.parse.quote(s)}&startTime={cur}&endTime={END_MS - 1}&limit=1000")
            time.sleep(PAUSE)
            for x in r:
                t = int(x["fundingTime"])
                if FROM_MS <= t < END_MS:
                    rows[t // 60000] = (e8(x["fundingRate"]), e8(x["markPrice"] or "0"))
            if len(r) < 1000:
                break
            cur = int(r[-1]["fundingTime"]) + 1
        with open(p + ".tmp", "w") as f:
            for m in sorted(rows):
                f.write(f"{m}\t{rows[m][0]}\t{rows[m][1]}\n")
        os.rename(p + ".tmp", p)
        tot += len(rows)
        if i % 50 == 0:
            print(f"{i + 1}/{len(syms)} {s} {len(rows)} rows", flush=True)
    print(f"fetched {len(syms)} coins, {tot} new rows this pass", flush=True)


def read_store(b):
    nd, nf = struct.unpack_from("<II", b, 4)
    idx = [struct.unpack_from("<iII", b, 12 + 12 * i) for i in range(nd)]
    q = 12 + 12 * nd
    fund = [struct.unpack_from("<qqq", b, q + 24 * i) for i in range(nf)]
    chunks = [(d, b[o:o + n]) for d, o, n in idx]
    return chunks, fund


def store_bytes(chunks, fund):
    v = bytearray(b"M42\x01")
    v += struct.pack("<II", len(chunks), len(fund))
    off = 12 + 12 * len(chunks) + 24 * len(fund)
    for d, c in chunks:
        v += struct.pack("<iII", d, off, len(c))
        off += len(c)
    for m, r, k in fund:
        v += struct.pack("<qqq", m, r, k)
    for _, c in chunks:
        v += c
    return bytes(v)


def ingest(out, store, go):
    n_coins = n_rows = n_skip = n_nostore = 0
    for fn in sorted(os.listdir(out)):
        if not fn.endswith(".tsv"):
            continue
        s = fn[:-4]
        p = f"{store}/{s}.m42"
        new = [tuple(int(x) for x in ln.split("\t")) for ln in open(f"{out}/{fn}") if ln.strip()]
        if not os.path.exists(p):
            n_nostore += 1
            continue
        b = open(p, "rb").read()
        assert b[:4] == b"M42\x01", p
        chunks, fund = read_store(b)
        have = {m for m, _, _ in fund}
        add = [r for r in new if r[0] < LIMIT_MIN and r[0] not in have]
        n_skip += len(new) - len(add)
        if not add:
            continue
        merged = sorted(fund + add)
        nb = store_bytes(chunks, merged)
        c2, f2 = read_store(nb)
        assert c2 == chunks and f2 == merged, s
        n_coins += 1
        n_rows += len(add)
        if go:
            tmp = f"{store}/.{s}.m42.tmp"
            st = os.stat(p)
            open(tmp, "wb").write(nb)
            os.chmod(tmp, st.st_mode & 0o7777)
            os.rename(tmp, p)
            c3, f3 = read_store(open(p, "rb").read())
            assert c3 == chunks and f3 == merged, s
    print(f"{'ingested' if go else 'dry run'}: {n_coins} coins, {n_rows} rows added, {n_skip} rows already present / ≥ 2026-01-01, {n_nostore} coins without a store file")


if __name__ == "__main__":
    if sys.argv[1] == "fetch":
        fetch(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == "ingest":
        ingest(sys.argv[2], sys.argv[3], "--go" in sys.argv)
    else:
        sys.exit(__doc__)
