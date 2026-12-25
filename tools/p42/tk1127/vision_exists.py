# Glue: TK-1127 H-570, asks the public listing of data.binance.vision which contract names have daily files and whether one file exists; no file is downloaded.
# usage: python3 -I vision_exists.py symbols <symbols.txt>
#        python3 -I vision_exists.py exists <wanted.tsv: symbol, date> <exists.tsv>   (resumes; stops at the first refusal)
import os, re, sys, time, urllib.error, urllib.parse, urllib.request

BASE = "https://s3-ap-northeast-1.amazonaws.com/data.binance.vision"
ROOT = "data/futures/um/daily/aggTrades/"


def listing(**query):
    time.sleep(0.2)
    url = f"{BASE}?{urllib.parse.urlencode(query)}"
    req = urllib.request.Request(url, headers={"User-Agent": "research-client"})
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.read().decode("utf-8")
    except (urllib.error.HTTPError, OSError) as e:
        sys.exit(f"refused or no answer ({e}): stop")


def symbols(path):
    names, marker = [], ""
    while True:
        page = listing(delimiter="/", prefix=ROOT, marker=marker)
        names += re.findall(rf"<Prefix>{ROOT}([^<]+)/</Prefix>", page)
        if "<IsTruncated>true</IsTruncated>" not in page:
            break
        marker = f"{ROOT}{names[-1]}/"
    with open(path, "w", encoding="utf-8") as f:
        f.write("".join(n + "\n" for n in names))
    print(f"symbols {len(names)}")


def exists(wanted, out):
    done = set()
    if os.path.exists(out):
        with open(out, encoding="utf-8") as f:
            done = {tuple(l.split("\t")[:2]) for l in f}
    with open(wanted, encoding="utf-8") as f:
        asked = [tuple(l.rstrip("\n").split("\t")) for l in f if l.strip()]
    with open(out, "a", encoding="utf-8") as f:
        for symbol, date in asked:
            if (symbol, date) in done:
                continue
            key = f"{ROOT}{symbol}/{symbol}-aggTrades-{date}.zip"
            page = listing(prefix=key, **{"max-keys": 1})
            f.write(f"{symbol}\t{date}\t{'yes' if f'<Key>{key}</Key>' in page else 'no'}\n")
            f.flush()
    print(f"done: {len(asked)}")


if __name__ == "__main__":
    if sys.argv[1] == "symbols":
        symbols(sys.argv[2])
    else:
        exists(sys.argv[2], sys.argv[3])
