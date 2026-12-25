# Glue: names only (which contract, did it trade 24 h before the stamp); reads file NAMES of Binance's public archive, no price
"""pairs.tsv of H-569: `python3 -I pairs.py <list.tsv> <markets-past.tsv> <fapi.json> <syms.txt> <out.tsv>`."""
import json, re, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta, timezone

BASE = "https://s3-ap-northeast-1.amazonaws.com/data.binance.vision"
PREFIX = "data/futures/um/daily/aggTrades/"
# the coins whose contract has another name, and the look-alikes that are another coin
RENAMED = {"BEAM": "BEAMXUSDT", "MET2": "METUSDT", "BONK": "1000BONKUSDT", "PEPE": "1000PEPEUSDT"}
# a second contract of the same coin, asked after the plain name: RAYUSDT was taken off, the coin trades as RAYSOLUSDT
ALSO = {"RAY": "RAYSOLUSDT"}


def candidates(coin, known):
    """The contract names a coin of a post may trade as, in the order they are asked, among those `known`."""
    plain = [RENAMED[coin]] if coin in RENAMED else [f"{coin}USDT", f"1000{coin}USDT", f"1000000{coin}USDT"]
    return [s for s in plain + ([ALSO[coin]] if coin in ALSO else []) if s in known]


WHY = {
    "RAY": "RAYSOLUSDT is Raydium on Solana; RAYUSDT had no file then",
    "BEAM": "Beam of the gaming chain (ex Merit Circle) is BEAMXUSDT",
    "MET2": "Upbit writes Meteora as MET2; METUSDT is Meteora",
    "SONIC": "Sonic SVM is SONICUSDT; SUSDT is another coin (Sonic ex Fantom)",
    "GAL": "Galxe is GALUSDT; GUSDT (Gravity) came after the post",
    "BONK": "contract of 1000 coins",
    "PEPE": "contract of 1000 coins",
    "RENDER": "RENDERUSDT; the old RNDRUSDT was taken off in July 2024",
}

def names(sym, marker, n):
    """The days of the next daily files after `marker` (file names, at most `n` keys with their checksums)."""
    q = urllib.parse.urlencode({"delimiter": "/", "prefix": f"{PREFIX}{sym}/", "marker": marker, "max-keys": n})
    body = urllib.request.urlopen(f"{BASE}?{q}", timeout=30).read().decode()
    return set(re.findall(rf"{sym}-aggTrades-(\d{{4}}-\d{{2}}-\d{{2}})\.zip<", body))


first_of = {}


def archive(sym, t):
    """(the first day of the contract's files, the days present around `t`)."""
    if sym not in first_of:
        first_of[sym] = min(names(sym, "", 4), default="-")
    near = names(sym, f"{PREFIX}{sym}/{sym}-aggTrades-{day(t - timedelta(days=3))}", 16)
    return first_of[sym], near


day = lambda t: t.strftime("%Y-%m-%d")


def one(row):
    pid, stamp, coin, mk, _ = row
    t = datetime.fromisoformat(stamp).astimezone(timezone.utc)
    ms = int(t.timestamp() * 1000)
    kind = "won" if "KRW" in mk.split(",") else "other_new"
    names = candidates(coin, syms | set(onboard))
    contract, trading, same, why, first, on = "-", "no", "-", "no contract of this name in the public archive or in exchangeInfo", "-", "-"
    for sym in names:
        first, have = archive(sym, t)
        born = onboard.get(sym)
        on = day(datetime.fromtimestamp(born / 1000, timezone.utc)) if born else "-"
        before = t - timedelta(hours=24)
        files = day(before) in have and day(t) in have
        old = first != "-" and (first < day(before) or (born is not None and born <= ms - 86_400_000))
        contract, trading = sym, "yes" if files and old else "no"
        same = "yes"
        why = WHY.get(coin, "ticker and Korean name of the title agree with the contract's asset")
        if trading == "no":
            same = "-"
            if first == "-":
                why = "no daily file of this contract"
            elif first > day(t):
                why = f"contract listed after the post (first file {first})"
            elif not files:
                why = f"no daily file of the day or the day before (first file {first})"
            else:
                why = f"contract under 24 h old at the stamp (first file {first}, onboard {on})"
        if trading == "yes":
            break
    title = posts[pid][3]
    earlier = any(f"({coin})" in q[3] and q[1] < posts[pid][1] for q in posts.values() if "안내" in q[3] and ("마켓" in q[3] or "상장" in q[3]))
    new_coin = "yes" if "신규" in title or ("KRW" in title and "BTC" in title and not earlier) else "no"
    return f"{pid}\t{stamp}\t{ms}\t{kind}\t{coin}\t{contract}\t{trading}\t{same}\t{why}\t{first}\t{on}\t{new_coin}"


def main(listing, markets, fapi, syms_path, out):
    global onboard, syms, posts
    onboard = {s["symbol"]: s["onboardDate"] for s in json.load(open(fapi))["symbols"]}
    syms = set(open(syms_path).read().split())
    posts = {l.split("\t")[0]: l.rstrip("\n").split("\t") for l in open(listing, encoding="utf-8")}
    rows = [l.split("\t") for l in open(markets, encoding="utf-8").read().splitlines()[1:]]
    lines = ["id\tstamp_kst\tstamp_ms\tkind\tcoin\tcontract\ttrading_24h\tsame_coin\twhy\tfirst_file\tonboard\tnew_coin"]
    with ThreadPoolExecutor(8) as pool:
        lines += pool.map(one, [r for r in rows if "2024-01-01" <= r[1][:10] < "2025-12-12"])
    open(out, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:6])
