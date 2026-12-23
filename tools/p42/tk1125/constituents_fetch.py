# Glue: TK-1125 H-535: today's index composition of every coin of a list (public fapi/v1/constituents), one call a second, into one json. A label only; computes nothing.
# usage: python3 -I constituents_fetch.py <list.tsv with column sym> <out.json>
import csv, json, sys, time, urllib.error, urllib.parse, urllib.request

src, out = sys.argv[1], sys.argv[2]
with open(src, encoding="utf-8") as f:
    syms = sorted({r["sym"] for r in csv.DictReader(f, delimiter="\t")})
got = {}
for i, s in enumerate(syms):
    url = "https://fapi.binance.com/fapi/v1/constituents?symbol=" + urllib.parse.quote(s)
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "research-client"}), timeout=30) as r:
            got[s] = json.load(r).get("constituents", [])
    except urllib.error.HTTPError as e:
        if e.code in (418, 429):
            sys.exit(f"refused HTTP {e.code} at {i} of {len(syms)}")
        got[s] = None
    except OSError:
        got[s] = None
    time.sleep(1.0)
with open(out, "w", encoding="utf-8") as f:
    json.dump(got, f)
names = {}
for v in got.values():
    for c in v or []:
        names[c.get("exchange")] = names.get(c.get("exchange"), 0) + 1
print("coins", len(syms), "answered", sum(v is not None for v in got.values()), "exchanges", json.dumps(names))
