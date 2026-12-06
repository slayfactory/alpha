#!/usr/bin/env python3
"""TK-907: one spot coin-day — the `.tk` against the raw Binance CSV, independent of the Rust parser.
  python3 -I tk907_rawcheck.py <aggTrades zip> <.tk>
Raw: every CSV row of the zip (spot: no header, 8 columns, time ms before 2025-01-01 / µs from it, `True`/`False`) inside the file's UTC day;
`.tk` (store.rs format v2, header 96 bytes, blocks A and Q zstd, decoded by the `zstd` CLI): trades, quantity = int × step / 10^qty_dec.
Compared: trade count, Σ qty (exact decimal), buyer-maker count, Σ price ×1e8, first / last ms offset. JSON to stdout; exit 1 on a difference."""
import datetime as D
import io
import json
import re
import struct
import subprocess
import sys
import zipfile
from decimal import Decimal

ZIP, TK = sys.argv[1:3]
day = re.search(r"(\d{4}-\d{2}-\d{2})\.zip$", ZIP).group(1)
base = int(D.datetime.fromisoformat(day).replace(tzinfo=D.timezone.utc).timestamp() * 1000)
raw = {"rows": 0, "out_of_day": 0, "sum_qty": Decimal(0), "bm": 0, "sum_px_e8": 0, "first_off": None, "last_off": None, "us_rows": 0}
with zipfile.ZipFile(ZIP) as z, z.open(z.namelist()[0]) as f:
    for line in io.TextIOWrapper(f, encoding="ascii"):
        c = line.rstrip("\r\n").split(",")
        if not c[0][:1].isdigit():
            continue
        ts = int(c[5])
        if ts >= 10**14:
            raw["us_rows"] += 1
            ts //= 1000
        off = ts - base
        if not 0 <= off < 86_400_000:
            raw["out_of_day"] += 1
            continue
        raw["rows"] += 1
        raw["sum_qty"] += Decimal(c[2])
        raw["bm"] += c[6][:1] in "tT"
        raw["sum_px_e8"] += int(Decimal(c[1]) * 10**8)
        raw["first_off"] = off if raw["first_off"] is None else min(raw["first_off"], off)
        raw["last_off"] = off if raw["last_off"] is None else max(raw["last_off"], off)


def varints(b):
    v, s = 0, 0
    for x in b:
        v |= (x & 0x7F) << s
        s += 7
        if x < 0x80:
            yield v
            v, s = 0, 0


h = open(TK, "rb").read()
assert h[:4] == b"TK42" and struct.unpack_from("<I", h, 4)[0] == 2
n = struct.unpack_from("<I", h, 28)[0]
raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", h, 64)
step = struct.unpack_from("<Q", h, 80)[0]
raw_q, comp_q = struct.unpack_from("<II", h, 88)
unz = lambda b: subprocess.run(["zstd", "-dcq"], input=b, capture_output=True, check=True).stdout  # noqa: E731
A = unz(h[96:96 + comp_a])
Q = unz(h[96 + comp_a:96 + comp_a + comp_q])
assert len(A) == raw_a and len(Q) == raw_q
px, g = struct.unpack_from("<qQ", A, 0)
it = varints(A[16:])
tk = {"rows": n, "sum_qty": Decimal(0), "bm": 0, "sum_px_e8": 0, "first_off": None, "last_off": None}
off = 0
for _ in range(n):
    zz = next(it)
    px += ((zz >> 1) ^ -(zz & 1)) * g
    w = next(it)
    off += w >> 1
    tk["bm"] += w & 1
    tk["sum_px_e8"] += px
    tk["first_off"] = off if tk["first_off"] is None else tk["first_off"]
    tk["last_off"] = off
tk["sum_qty"] = sum((Decimal(q * step) for q in varints(Q)), Decimal(0)) / (Decimal(10) ** qty_dec)
keys = ("rows", "sum_qty", "bm", "sum_px_e8", "first_off", "last_off")
ok = all(raw[k] == tk[k] for k in keys) and flags == 0
print(json.dumps({"zip": ZIP, "tk": TK, "ok": ok, "flags": flags, "raw": {k: str(v) for k, v in raw.items()},
                  "tk_file": {k: str(v) for k, v in tk.items()}}, indent=1))
sys.exit(0 if ok else 1)
