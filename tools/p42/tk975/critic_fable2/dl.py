#!/usr/bin/env python3
"""Critic TK-975 (fable2): Binance USDT-M 1m klines from data.binance.vision → per-symbol npz (minute grid).
  python3 dl.py <out_dir> <YYYY-MM first> <YYYY-MM last>"""
import io, os, re, sys, zipfile, urllib.parse, urllib.request, urllib.error
from concurrent.futures import ThreadPoolExecutor
import numpy as np, pandas as pd

OUT, M0, M1 = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
UA = {"User-Agent": "python-urllib"}
BASE = "https://data.binance.vision/data/futures/um/monthly/klines"
LIST = "https://s3-ap-northeast-1.amazonaws.com/data.binance.vision?delimiter=/&prefix=data/futures/um/monthly/klines/"


def get(url, tries=4):
    for k in range(tries):
        try:
            with urllib.request.urlopen(urllib.request.Request(urllib.parse.quote(url, safe=':/?=&%'), headers=UA), timeout=60) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
        except Exception:
            pass
    raise RuntimeError(url)


def symbols():
    syms, marker = [], ""
    while True:
        x = get(LIST + (f"&marker={marker}" if marker else "")).decode()
        syms += re.findall(r"<Prefix>data/futures/um/monthly/klines/([^/<]+)/</Prefix>", x)
        if "<IsTruncated>true</IsTruncated>" not in x:
            break
        marker = re.search(r"<NextMarker>([^<]+)</NextMarker>", x).group(1)
    return sorted(s for s in set(syms) if s.endswith("USDT"))


def months():
    y, m = map(int, M0.split("-"))
    out = []
    while f"{y}-{m:02d}" <= M1:
        out.append(f"{y}-{m:02d}")
        y, m = (y, m + 1) if m < 12 else (y + 1, 1)
    return out


def one(sym):
    dst = f"{OUT}/{sym}.npz"
    if os.path.exists(dst) or os.path.exists(dst + ".none"):
        return
    parts = []
    for mo in months():
        b = get(f"{BASE}/{sym}/1m/{sym}-1m-{mo}.zip")
        if b is None:
            continue
        z = zipfile.ZipFile(io.BytesIO(b))
        raw = z.read(z.namelist()[0])
        hdr = 0 if raw[:9] == b"open_time" else None
        df = pd.read_csv(io.BytesIO(raw), header=hdr, usecols=[0, 1, 2, 3, 4, 7])
        parts.append(df.to_numpy(np.float64))
    if not parts:
        open(dst + ".none", "w").close()
        return
    a = np.concatenate(parts)
    np.savez_compressed(dst, t=(a[:, 0] // 60000).astype(np.int64), o=a[:, 1], h=a[:, 2], l=a[:, 3], c=a[:, 4], qv=a[:, 5])
    print(sym, len(a), flush=True)


S = symbols()
print("symbols", len(S), flush=True)
with ThreadPoolExecutor(5) as ex:
    list(ex.map(one, S))
print("ALLDONE", flush=True)
