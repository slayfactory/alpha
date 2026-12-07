#!/usr/bin/env python3
"""TK-947 prep (srv, stdlib; reuses tk686_probe):
  python3 prep.py hist  <list dir>                    full aggTrades day history (2019 …) of the coins whose tape starts on the first listed day 2024-12-01 → <list>/agg-old.tsv
  python3 prep.py need  <list dir> <audit dir> <out>  klines 1m coin-days the 2026 honest windows m01…m06 need for the coins outside the old universe (T0 … hi, tape days) → <out>/need.tsv + size
  python3 prep.py fetch <out>                         download need.tsv from data.binance.vision (sha256 vs .CHECKSUM) → <out>/kl/<SYM>/<SYM>-1m-<day>.zip
  python3 prep.py ftab25 <list dir>                   files.tsv-format listing (aggTrades rows) for win25.py → <list>/files.tsv
"""
import hashlib, os, sys, time, urllib.request
sys.path.insert(0, "/data/p42-tk695/code")
import tk686_probe as P
from concurrent.futures import ThreadPoolExecutor

WIN = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30")]


def agg_days(lst):
    a = {}
    for ln in open(f"{lst}/agg.tsv", encoding="utf-8"):
        s, d, _ = ln.rstrip("\n").split("\t")
        a.setdefault(s, set()).add(d)
    return a


def hist(lst):
    a = agg_days(lst)
    old = sorted(s for s, ds in a.items() if min(ds) == "2024-12-01")
    with ThreadPoolExecutor(8) as pool:
        res = dict(zip(old, pool.map(lambda s: P.list_kind("aggTrades", s, "2019-01-01", "2024-11-30"), old)))
    with open(f"{lst}/agg-old.tsv.tmp", "w") as f:
        for s in old:
            for d, z, _ in res[s]:
                f.write(f"{s}\t{d}\t{z}\n")
    os.replace(f"{lst}/agg-old.tsv.tmp", f"{lst}/agg-old.tsv")
    print("coins", len(old), "files", sum(len(v) for v in res.values()))


def need(lst, aud, out):
    a = agg_days(lst)
    os.makedirs(out, exist_ok=True)
    rows = set()
    for w, t0, lo, hi in WIN:
        used = set(open(f"/data/p42-tk700/universe/{w}.txt").read().replace(",", " ").split())
        hon = set(open(f"{aud}/honest/{w}.txt").read().replace(",", " ").split())
        for s in hon - used:
            rows |= {(s, d) for d in a[s] if t0 <= d <= hi}
    with open(f"{out}/need.tsv", "w") as f:
        for s, d in sorted(rows):
            f.write(f"{s}\t{d}\n")
    print("coins", len({s for s, _ in rows}), "coin-days", len(rows), "est MB (48 KB/zip)", round(len(rows) * 0.048, 1))


def fetch(out):
    rows = [ln.split() for ln in open(f"{out}/need.tsv")]

    def one(r):
        s, d = r
        dst = f"{out}/kl/{s}/{s}-1m-{d}.zip"
        if os.path.exists(dst):
            return "have"
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        url = f"{P.CDN}/data/futures/um/daily/klines/{s}/1m/{s}-1m-{d}.zip"
        for k in range(6):
            try:
                b = urllib.request.urlopen(url, timeout=60).read()
                c = urllib.request.urlopen(url + ".CHECKSUM", timeout=60).read().split()[0].decode()
                if hashlib.sha256(b).hexdigest() != c:
                    raise OSError("sha256")
                open(dst + ".tmp", "wb").write(b)
                os.replace(dst + ".tmp", dst)
                return "ok"
            except Exception as e:  # noqa: BLE001
                if "404" in str(e):
                    return "404"
                time.sleep(2 * (k + 1))
        return "fail"

    with ThreadPoolExecutor(8) as pool:
        res = list(pool.map(one, rows))
    bad = [r for r, x in zip(rows, res) if x not in ("ok", "have")]
    open(f"{out}/fetch-miss.tsv", "w").write("".join(f"{s}\t{d}\n" for s, d in bad))
    print({k: res.count(k) for k in set(res)}, "miss", len(bad))
    sys.exit(1 if bad else 0)


def ftab25(lst):
    with open(f"{lst}/files.tsv", "w") as f:
        for ln in open(f"{lst}/agg.tsv", encoding="utf-8"):
            s, d, z = ln.rstrip("\n").split("\t")
            f.write(f"aggTrades\t{s}\t{d}\t{z}\t-\n")


if __name__ == "__main__":
    c = sys.argv[1]
    {"hist": lambda: hist(sys.argv[2]), "need": lambda: need(*sys.argv[2:5]), "fetch": lambda: fetch(sys.argv[2]), "ftab25": lambda: ftab25(sys.argv[2])}[c]()
