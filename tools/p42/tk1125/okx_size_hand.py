# Glue: recounts the $ of two arrivals of `alpha-wickentry lagtake size` from the vendor's raw book file, by hand, to check the reader; no number rests on it
"""usage: okx_size_hand.py <size.tsv> <row> [<row>...]   (row = line of size.tsv after the header, from 1; the key in the env)"""
import csv, io, os, sys, time, urllib.request
import pyarrow.parquet as pq


class NoFollow(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a):
        return None


def get(url):
    """the vendor answers with a redirect; the key is not sent to where it points"""
    req = urllib.request.Request(url, headers={"X-API-Key": os.environ["CRYPTOHFTDATA_API_KEY"], "User-Agent": "research/1"})
    try:
        return urllib.request.build_opener(NoFollow).open(req, timeout=60).read()
    except urllib.error.HTTPError as e:
        if e.code not in (301, 302, 307):
            raise
        return urllib.request.urlopen(urllib.request.Request(e.headers["Location"], headers={"User-Agent": "research/1"}), timeout=60).read()


def main():
    rows = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
    for n in map(int, sys.argv[2:]):
        r = rows[n - 1]
        coin, at, d = r["coin"], int(r["arrive"]), float(r["dir"])
        base = coin[:-4]
        for p in ("1000000", "10000", "1000"):
            if base.startswith(p) and base != p:
                base = base[len(p):]
                break
        hour = time.strftime("%Y-%m-%d/%H", time.gmtime(at // 1000))
        t = pq.read_table(io.BytesIO(get(f"https://api.cryptohftdata.com/v1/download?file=okx_futures/{hour}/{base}-USDT-SWAP_orderbook.parquet")))
        book, was_snap, run, last = {}, False, 0, None
        for ev, tx, et, kind, side, px, q in zip(*(t[c].to_pylist() for c in ("event_time", "transaction_time", "event_time", "event_type", "side", "price", "quantity"))):
            run = max(run, tx or et)
            if run > at:
                break
            snap = kind == "snapshot"
            if snap and not was_snap:
                book = {}
            was_snap, last = snap, run
            if float(q) == 0:
                book.pop((side, float(px)), None)
            else:
                book[(side, float(px))] = float(q)
        ours = "ask" if d > 0 else "bid"
        for name, lim in (("cell", float(r["lim_cell"])), ("no band", float(r["lim_plain"]))):
            got = [(p, q) for (s, p), q in book.items() if s == ours and (p <= lim if d > 0 else p >= lim)]
            got.sort(reverse=d < 0)
            usd = sum(p * q * float(r["mult"]) for p, q in got)
            print(f"row {n} {coin} {at} dir {d:+.0f} {name}: age {at - last} ms, limit {lim:.8g}, {len(got)} levels {got[:4]} -> {usd:.2f} $ (reader {r['usd' if name == 'cell' else 'usd_noband']})")


main()
