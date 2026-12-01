"""TK-821 control claims: six derived facts about R2 trades, all computed from raw short-trades.csv.
usage: python claims.py <dir with <window>/r2/short-trades.csv>   (default /data/p42-tk800/out-fix1)
Trades: entry day in the window's trade range (547 = 473 + 74); money = net x 3 (position 1 500 $); times UTC from window T0."""
import csv, datetime, collections, sys, json
D = datetime.date
DAY = 86400000
ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk800/out-fix1"
WIN = {"m01": ("2025-12-12", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28"),
       "m03": ("2026-02-09", "2026-03-01", "2026-03-31"), "m04": ("2026-03-12", "2026-04-01", "2026-04-30"),
       "m05": ("2026-04-11", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
       "wa": ("2026-06-17", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24"),
       "wc": ("2026-09-01", "2026-09-25", "2026-11-13"), "n1": ("2026-10-25", "2026-11-14", "2026-11-24")}
T = []
for w, (t0, lo, hi) in WIN.items():
    d0 = datetime.datetime.fromisoformat(t0).replace(tzinfo=datetime.timezone.utc)
    for r in csv.DictReader(open(f"{ROOT}/{w}/r2/short-trades.csv")):
        day = d0.date() + datetime.timedelta(days=int(r["entry_ms"]) // DAY)
        if D.fromisoformat(lo) <= day <= D.fromisoformat(hi):
            T.append(dict(sym=r["sym"], net=3 * float(r["net"]), takes=int(r["takes"]), px=int(r["entry_px_e8"]) / 1e8,
                          e=d0 + datetime.timedelta(milliseconds=int(r["entry_ms"])),
                          hold_ms=int(r["exit_ms"]) - int(r["entry_ms"])))
T.sort(key=lambda t: (t["e"], t["sym"]))
tot = sum(t["net"] for t in T)
R = {"n": len(T), "sum": round(tot, 1)}
# F1: longest run of losing trades in entry-time order
b = c = 0
for t in T:
    c = c + 1 if t["net"] < 0 else 0
    b = max(b, c)
R["F1_longest_losing_run"] = b
# F2: Σ $ by entry price tier (entry_px_e8 / 1e8, USDT)
PX = collections.defaultdict(lambda: [0, 0.0])
for t in T:
    p = t["px"]
    k = "<0.01" if p < 0.01 else "0.01-0.1" if p < 0.1 else "0.1-1" if p < 1 else "1-10" if p < 10 else ">=10"
    PX[k][0] += 1; PX[k][1] += t["net"]
R["F2_px_tiers"] = {k: [v[0], round(v[1], 1)] for k, v in PX.items()}
R["F2_tier_0.01-0.1_n"] = PX["0.01-0.1"][0]; R["F2_tier_0.01-0.1_sum"] = round(PX["0.01-0.1"][1], 1)
R["F2_tier_0.01-0.1_share_pct"] = round(100 * PX["0.01-0.1"][1] / tot)
# F3: top-20 trades
nets = sorted((t["net"] for t in T), reverse=True)
R["F3_top20_sum"] = round(sum(nets[:20]), 1); R["F3_top20_share_pct"] = round(100 * sum(nets[:20]) / tot)
R["F3_rest_sum"] = round(tot - sum(nets[:20]), 1)
R["F3_top10_sum"] = round(sum(nets[:10]), 1); R["F3_top10_share_pct"] = round(100 * sum(nets[:10]) / tot)
# F4: coins with positive Σ $
cs = collections.defaultdict(float)
for t in T:
    cs[t["sym"]] += t["net"]
R["F4_coins"] = len(cs); R["F4_coins_positive"] = sum(1 for v in cs.values() if v > 0)
R["F4_pos_pct"] = round(100 * R["F4_coins_positive"] / len(cs))
# F5: trades closed within 10 minutes of entry
q = [t for t in T if t["hold_ms"] <= 600000]
R["F5_le10_n"] = len(q); R["F5_le10_pct"] = round(100 * len(q) / len(T)); R["F5_le10_sum"] = round(sum(t["net"] for t in q), 1)
R["F5_rest_n"] = len(T) - len(q); R["F5_rest_sum"] = round(tot - sum(t["net"] for t in q), 1)
# F6: Σ $ by 6-hour block of entry hour (UTC)
hb = collections.defaultdict(lambda: [0, 0.0])
for t in T:
    k = t["e"].hour // 6
    hb[k][0] += 1; hb[k][1] += t["net"]
R["F6_blocks"] = {f"{6*k:02d}-{6*k+6:02d}": [v[0], round(v[1], 1)] for k, v in sorted(hb.items())}
R["F6_all_positive"] = all(v[1] > 0 for v in hb.values())
w = min(hb, key=lambda k: hb[k][1])
R["F6_weakest"] = f"{6*w:02d}-{6*w+6:02d}"; R["F6_weakest_n"] = hb[w][0]; R["F6_weakest_sum"] = round(hb[w][1], 1)
print(json.dumps(R, ensure_ascii=False, indent=1))
