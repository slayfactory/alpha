# Glue: TK-1127 H-575, downloads the public files `alpha-look notices-delist --stage want` listed and unzips each into one directory; computes nothing.
# usage: python3 -I delist_fetch.py <files.txt> <dir>   (data.binance.vision, no key; a 404 is noted and passed, any other refusal stops)
import io, os, sys, urllib.error, urllib.request, zipfile
from concurrent.futures import ThreadPoolExecutor

BASE = "https://data.binance.vision/"


def one(args):
    path, out = args
    name = os.path.join(out, path.rsplit("/", 1)[1].replace(".zip", ".csv"))
    if os.path.exists(name):
        return None
    req = urllib.request.Request(BASE + path, headers={"User-Agent": "research-client"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            body = r.read()
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return path
        raise
    with zipfile.ZipFile(io.BytesIO(body)) as z:
        data = z.read(z.namelist()[0])
    with open(name + ".part", "wb") as f:
        f.write(data)
    os.replace(name + ".part", name)
    return None


def main(listing, out):
    os.makedirs(out, exist_ok=True)
    with open(listing, encoding="utf-8") as f:
        paths = [l.strip() for l in f if l.strip()]
    with ThreadPoolExecutor(8) as pool:
        missing = [p for p in pool.map(one, [(p, out) for p in paths]) if p]
    for p in missing:
        print("404", p)
    print(f"asked {len(paths)}, missing {len(missing)}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
