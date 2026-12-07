"""TK-931: download plan. args: trades.csv coverage.csv out_plan.csv
all-hours = every hour touching [signal-60 min, exit] of a unique K0/K0N/K5N trade from the first covered hour,
+ 300 random covered hours (seed 931) = market base-rate sample;
coin = hours touching [t-60 min, t] for t = signal-1 d and signal-7 d (same coin) = coin base-rate controls."""
import csv, random, sys
import pandas as pd

H = 3_600_000
tr, cov, out = sys.argv[1:4]
c = pd.read_csv(cov)
c["ms"] = (pd.to_datetime(c.hour, format="%Y-%m-%d %H") - pd.Timestamp("1970-01-01")) // pd.Timedelta(milliseconds=1)
ok = c[(c.trades > 0) & (c.liquidations > 0)]
first = int(ok.ms.min())
d = pd.read_csv(tr)
d = d[(d.cell.isin(["c0", "cn", "c5n"])) & (d.sig_abs - 60 * 60_000 >= first)]
u = d.drop_duplicates(["sym", "sig_abs"])
fmt = lambda ms: pd.Timestamp(ms * 1_000_000).strftime("%Y-%m-%d %H")
allh = set()
for s, e in zip(u.sig_abs, u.ext):
    for h in range((s - 60 * 60_000) // H, e // H + 1):
        allh.add(h * H)
random.seed(931)
pool = [int(x) for x in ok.ms if x < 1796428800000]  # < 2026-12-05
samp = sorted(random.sample(pool, 300))
coin = set()
for sym, s in zip(u.sym, u.sig_abs):
    for lag in (86_400_000, 7 * 86_400_000):
        t = s - lag
        for h in range((t - 60 * 60_000) // H, t // H + 1):
            if h * H not in allh:
                coin.add((h * H, sym))
kl = set()
for sym, s in zip(u.sym, u.sig_abs):
    for h in range((s - 60 * 60_000) // H, s // H + 1):
        kl.add((h * H, sym))
with open(out, "w", newline="") as f:
    w = csv.writer(f); w.writerow(["kind", "hour", "symbol", "why"])
    for h in sorted(allh):
        w.writerow(["all", fmt(h), "", "trade"])
    for h in samp:
        if h not in allh:
            w.writerow(["all", fmt(h), "", "sample"])
    for h, s in sorted(coin):
        w.writerow(["coin", fmt(h), s, "control"])
    for h, s in sorted(kl):
        w.writerow(["kline", fmt(h), s, "signal turnover check"])
print("first covered hour", fmt(first), "trades", len(u), "all-hours", len(allh), "sample", len(samp), "coin", len(coin))
open(out + ".sample", "w").write("\n".join(fmt(h) for h in samp))
