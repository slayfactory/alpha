#!/usr/bin/env python3
"""TK-947 step 2: the coin universe each P-42 run used vs the honest one from the Binance listing (no engine).
honest(window) = crypto USDT perpetuals with an aggTrades file on >= 1 owned entry day of the window (TK-621 / TK-898 rule, causal: a coin
without a tape on a day cannot trade that day; the liquidity keys t24 / t1h / nc24 are per candidate minute in the engine).
crypto = not in /data/p42-tk695/tradfi.txt and, if in exchangeInfo, contractType PERPETUAL with underlyingType COIN.
  python3 audit.py <list dir with agg.tsv + exinfo.json> <out dir>      (srv, stdlib)
Outputs: <out>/windows.tsv, <out>/missing.tsv (coin, window, owned tape days, first / last tape day, status), <out>/months.tsv, <out>/honest/<w>.txt, audit.md
"""
import collections, datetime as dt, json, os, sys

LST, OUT = sys.argv[1], sys.argv[2]
os.makedirs(f"{OUT}/honest", exist_ok=True)
TRADFI = set(open("/data/p42-tk695/tradfi.txt").read().split())
EX = {s["symbol"]: s for s in json.load(open(f"{LST}/exinfo.json"))["symbols"]}
agg = collections.defaultdict(set)
for ln in open(f"{LST}/agg.tsv", encoding="utf-8"):
    s, d, _ = ln.rstrip("\n").split("\t")
    agg[s].add(d)


def crypto(s):
    if s in TRADFI:
        return False
    e = EX.get(s)
    return e is None or (e["contractType"] == "PERPETUAL" and e.get("underlyingType") == "COIN")


def rd(p):
    t = open(p).read().strip()
    return set(json.loads(t)) if t.startswith("[") else set(t.replace(",", " ").split())


def ms2d(ms):
    return dt.datetime.utcfromtimestamp(ms / 1000).strftime("%Y-%m-%d")


W = [(f"y{m:02d}", f"2025-{m:02d}-01", (dt.date(2025, m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat() if m < 12 else "2025-12-31",
      f"/data/tk904/w/y{m:02d}/symbols.txt") for m in range(1, 13)]
W += [("m01", "2026-01-01", "2026-01-31", "/data/p42-tk700/universe/m01.txt"), ("m02", "2026-02-01", "2026-02-28", "/data/p42-tk700/universe/m02.txt"),
      ("m03", "2026-03-01", "2026-03-31", "/data/p42-tk700/universe/m03.txt"), ("m04", "2026-04-01", "2026-04-30", "/data/p42-tk700/universe/m04.txt"),
      ("m05", "2026-05-01", "2026-05-31", "/data/p42-tk700/universe/m05.txt"), ("m06", "2026-06-01", "2026-06-30", "/data/p42-tk700/universe/m06.txt"),
      ("wa", "2026-07-01", "2026-08-25", "/data/p42-tk621/wa/symbols-crypto.txt"), ("wb", "2026-08-26", "2026-09-24", "/data/p42-tk621/wb/symbols-crypto.txt"),
      ("wc", "2026-09-25", "2026-11-13", "/data/p42-tk790/syms-wc.txt"), ("n1", "2026-11-14", "2026-11-24", "/data/p42-tk790/syms-n1.txt"),
      ("fwd", "2026-11-25", "2026-12-06", "/data/p42-tk803/w-2026-12-06/universe/symbols-crypto.txt")]
c539 = rd("/data/p42-tk621/universe/symbols-crypto.txt")
wrows, miss, extra_rows = [], [], []
for w, lo, hi, f in W:
    used = rd(f)
    hon = {s for s, ds in agg.items() if crypto(s) and any(lo <= d <= hi for d in ds)}
    open(f"{OUT}/honest/{w}.txt", "w").write(",".join(sorted(hon)) + "\n")
    m, x = hon - used, used - hon
    cd_m = sum(sum(1 for d in agg[s] if lo <= d <= hi) for s in m)
    cd_h = sum(sum(1 for d in agg[s] if lo <= d <= hi) for s in hon)
    wrows.append((w, lo, hi, len(used), len(hon), len(m), cd_m, cd_h, len(x), ",".join(sorted(x))))
    for s in sorted(m):
        ds = sorted(agg[s])
        e = EX.get(s, {})
        miss.append((w, s, sum(1 for d in ds if lo <= d <= hi), ds[0], ds[-1], e.get("status", "-"), ms2d(e["onboardDate"]) if e else "-",
                     "c539" if s in c539 else "-"))
with open(f"{OUT}/windows.tsv", "w") as f:
    f.write("window\tlo\thi\tused\thonest\tmissing\tmissing_coin_days\thonest_coin_days\tused_not_honest\tused_not_honest_list\n")
    for r in wrows:
        f.write("\t".join(map(str, r)) + "\n")
with open(f"{OUT}/missing.tsv", "w") as f:
    f.write("window\tsym\towned_tape_days\tfirst_tape\tlast_tape\tex_status\tex_onboard\tin_c539\n")
    for r in miss:
        f.write("\t".join(map(str, r)) + "\n")
# calendar months: coins with a tape on >= 1 day; listed (first tape day in the month), ended (last tape day in the month, before today - 2)
today = max(d for ds in agg.values() for d in ds)
with open(f"{OUT}/months.tsv", "w") as f:
    f.write("month\tcoins_tape\tlisted\tended\tlisted_list\tended_list\n")
    for y in (2025, 2026):
        for mo in range(1, 13):
            k = f"{y}-{mo:02d}"
            if k > today[:7]:
                break
            cs = [s for s, ds in agg.items() if crypto(s) and any(d[:7] == k for d in ds)]
            li = sorted(s for s in cs if min(agg[s]) [:7] == k and min(agg[s]) > "2024-12-01")
            en = sorted(s for s in cs if max(agg[s])[:7] == k and max(agg[s]) < today)
            f.write(f"{k}\t{len(cs)}\t{len(li)}\t{len(en)}\t{','.join(li)}\t{','.join(en)}\n")
# exchangeInfo cross-check: crypto perpetuals onboarded before today with no S3 tape at all in the listing window
noTape = sorted(s for s, e in EX.items() if e["quoteAsset"] == "USDT" and crypto(s) and e["contractType"] == "PERPETUAL" and s not in agg
                and ms2d(e["onboardDate"]) < today)
nonCoinUsed = sorted(s for s in c539 if s in EX and not crypto(s))
with open(f"{OUT}/xcheck.txt", "w") as f:
    f.write(f"listing last day {today}\ncoins with tape {len(agg)}\nexinfo crypto perpetual without S3 tape: {len(noTape)} {','.join(noTape)}\n")
    f.write("onboard dates: " + " ".join(f"{s}:{ms2d(EX[s]['onboardDate'])}:{EX[s]['status']}" for s in noTape) + "\n")
    f.write(f"c539 members not COIN perpetual in exinfo: {nonCoinUsed}\n")
print(open(f"{OUT}/xcheck.txt").read())
for r in wrows:
    print(*r[:9], r[9][:200], sep="\t")
