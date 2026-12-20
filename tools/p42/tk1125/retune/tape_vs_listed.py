"""TK-1125 retune spec v3 (F6 count 3): per calendar month, the coins with tick-store tape vs the USDT perpetuals listed that month.
Counts only (reducer over file names and one exchangeInfo snapshot, no computation of money). Glue; run on srv in an own systemd unit.
  tape   = symbols with at least one `<SYM>-YYYY-MM-DD.tk` of the month in the tick store; days = the count of such files
  listed = symbols of the snapshot (TRADING USDT PERPETUAL on 09.12.2026, `exchangeInfo-20261209.json`) with onboardDate before the month's end
           (a SURVIVOR list: a perpetual delisted before 09.12.2026 is not in the snapshot, so `listed` is a lower bound of the coins that were listed)
"""
import json, os, sys, datetime, collections
STORE = "/data/p42-tk599/tick-store"
INFO = "/data/tk955/fixtick/exchangeInfo-20261209.json"
info = json.load(open(INFO))
syms = {}
for s in info["symbols"]:
    if s.get("contractType") == "PERPETUAL" and s.get("quoteAsset") == "USDT":
        syms[s["symbol"]] = (s.get("onboardDate"), s.get("status"))
months = ["2025-12", "2026-01", "2026-02", "2026-03", "2026-04", "2026-05", "2026-06", "2026-07", "2026-08", "2026-09", "2026-10", "2026-11", "2026-12"]
cnt = collections.defaultdict(set); days = collections.Counter()
for sym in os.listdir(STORE):
    p = os.path.join(STORE, sym)
    if not os.path.isdir(p):
        continue
    for f in os.scandir(p):
        n = f.name
        if n.startswith(sym + "-") and n.endswith(".tk"):
            m = n[len(sym) + 1:len(sym) + 8]
            cnt[m].add(sym); days[m] += 1
def end_ms(m):
    y, mo = map(int, m.split("-"))
    return int(datetime.datetime(y + (mo == 12), mo % 12 + 1, 1, tzinfo=datetime.timezone.utc).timestamp() * 1000)
print("month\ttape_coins\ttape_coin_days\tlisted_survivors\ttape_not_in_snapshot\tlisted_without_tape")
for m in months:
    listed = {s for s, (ob, st) in syms.items() if ob is not None and ob < end_ms(m)}
    t = cnt.get(m, set())
    print(f"{m}\t{len(t)}\t{days[m]}\t{len(listed)}\t{len(t - set(syms))}\t{len(listed - t)}")
