# Glue: TK-1127 H-565 downloads the pools' own swap events of the three free days; the price inside an event is read in Rust (alpha-look).
import json
import os
import sys
import time
import urllib.error
import urllib.request

# SQD's public data portal of BNB Smart Chain: no key, the events filtered on its side
PORTAL = "https://portal.sqd.dev/datasets/binance-mainnet"
AGENT = {"User-Agent": "research-client", "content-type": "application/json"}
DAYS = [1790812800, 1793491200, 1796083200]
# the block stamped 1 October 00:00:00 UTC
ANCHOR = 125000755
# 2 requests a second at most
PAUSE = 0.6
# blocks asked at once
SPAN = 20000
# before the day: the last swap before the first row; after it: the last row's own seconds
BEFORE_S, AFTER_S = 900, 30
V3 = "0x19b47279256b2a23a1665c810c8d55a1758940ee09377d4f8d26497a3577dc83"
UNI3 = "0xc42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67"
SYNC = "0x1c411e9a96e071241c2f21f7726b17ae89e3cab4c78be50e062b03a9fffbbad1"
INFINITY = "0x04206ad2b7c0f463bff3dd4f33c5735b0f2957a351e4f79763a4fa9e775dd237"
MANAGER = "0xa0ffb9c1ce1fe56963b0321b32e7a0302114058b"

last = [0.0]
asked = [0]


def ask(path, body=None):
    """(status, text). 503 / 529 say «overloaded, try again later»: a minute or two is waited, ten times at most. 429 is waited for once;
    a second one or any other refusal stops the run."""
    refused = busy = 0
    while True:
        time.sleep(max(0.0, last[0] + PAUSE - time.time()))
        last[0] = time.time()
        asked[0] += 1
        try:
            req = urllib.request.Request(PORTAL + path, data=None if body is None else json.dumps(body).encode(), headers=AGENT)
            with urllib.request.urlopen(req, timeout=120) as r:
                return r.status, r.read().decode()
        except urllib.error.HTTPError as e:
            if e.code in (503, 529) and busy < 10:
                busy += 1
                print(f"overloaded ({e.code}), wait {busy}", flush=True)
                time.sleep(int(e.headers.get("retry-after") or min(30 * busy, 120)))
                continue
            if e.code != 429 or refused:
                sys.exit(f"refused {e.code} after {asked[0]} requests: {e.read()[:300]}")
            refused += 1
            time.sleep(int(e.headers.get("retry-after") or 65))
        except (urllib.error.URLError, TimeoutError, ConnectionError) as e:
            if refused > 2:
                sys.exit(f"no answer after {asked[0]} requests: {e}")
            refused += 1
            time.sleep(10)


def stamp(n):
    """The stamp of a block, out of the stream's own header."""
    status, text = ask("/stream", {"type": "evm", "fromBlock": n, "toBlock": n, "includeAllBlocks": True, "fields": {"block": {"number": True, "timestamp": True}}})
    if status != 200 or not text.strip():
        sys.exit(f"empty answer {status} at block {n}")
    return json.loads(text.splitlines()[0])["header"]["timestamp"]


def block_at(t):
    """A block within 3 s of t, from the block of 1 October 00:00:00 and about 0.45 s a block."""
    n = ANCHOR + int((t - DAYS[0]) / 0.4501)
    for _ in range(8):
        off = t - stamp(n)
        if abs(off) <= 3:
            break
        n += int(off / 0.4501)
    return n


def main():
    out, pools = sys.argv[1], sys.argv[2].lower().split(",")
    logs = [{"address": [p for p in pools if len(p) == 42], "topic0": [V3, UNI3, SYNC]}]
    ids = [p for p in pools if len(p) == 66]
    if ids:
        logs.append({"address": [MANAGER], "topic0": [INFINITY], "topic1": ids})
    fields = {"block": {"number": True, "timestamp": True}, "log": {"address": True, "topics": True, "data": True, "logIndex": True}}
    for day in DAYS:
        path = f"{out}/swaps-{day}.jsonl"
        if os.path.exists(path):
            continue
        first, end = block_at(day - BEFORE_S), block_at(day + 86400 + AFTER_S)
        at, n = first, 0
        if os.path.exists(path + ".at"):
            with open(path + ".at", encoding="utf-8") as g:
                at = int(g.read())
        with open(path + ".part", "a", encoding="utf-8") as f:
            while at <= end:
                status, text = ask("/stream", {"type": "evm", "fromBlock": at, "toBlock": min(at + SPAN - 1, end), "fields": fields, "logs": logs})
                if status != 200 or not text.strip():
                    sys.exit(f"empty answer {status} at block {at}")
                for line in text.splitlines():
                    b = json.loads(line)
                    h = b["header"]
                    for x in b.get("logs", []):
                        f.write(json.dumps(dict(x, blockNumber=h["number"], blockTimestamp=h["timestamp"])) + "\n")
                        n += 1
                    at = h["number"] + 1
                f.flush()
                with open(path + ".at", "w", encoding="utf-8") as g:
                    g.write(str(at))
        os.replace(path + ".part", path)
        os.remove(path + ".at")
        with open(f"{out}/swaps-{day}.meta", "w", encoding="utf-8") as g:
            g.write(f"first block {first}\nlast block {end}\nevents of the last run {n}\n")
        print(day, f"blocks {first} .. {end}, {n} events, {asked[0]} requests", flush=True)
    print("ok", asked[0])


if __name__ == "__main__":
    main()
