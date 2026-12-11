# TK-995 probes — stored 616 trades (`/data/tk985/s1b/a3L/tr-0.pkl`, srv), read-only, 11.12.2026

Run: `ssh … root@5.231.25.224 "python3 -" < probe.py` (3 s, no unit). Trades = union of the two lines (K0N + e = all 616; K5N + e = the 528 `both`), 335 wins · 239 small minuses · 42 stops, Aug 2025 – 13 Nov 2026. Price = the 1-s last price of the record, bps of the lot-1 entry price, + = above the short entry (against us). Descriptive counts, found on these data; no cell is a rule.

## Script 1 — lifetimes, share of open seconds, price alone

```python
import pickle, numpy as np
ds = pickle.load(open("/data/tk985/s1b/a3L/tr-0.pkl", "rb"))
q = lambda a, ps=(10, 25, 50, 75, 90): [round(float(np.percentile(a, p)), 1) for p in ps]
life = {c: np.array([(x["ext"] - x["ent"]) / 1000 for x in ds if x["cl"] == c]) for c in ("win", "small", "stop")}
print("n", {c: len(v) for c, v in life.items()})
for c, v in life.items():
    print("life s", c, "p10/25/50/75/90", q(v), "mean", round(v.mean(), 1), "share<15s", round((v < 15).mean(), 2), "<30s", round((v < 30).mean(), 2), "<60s", round((v < 60).mean(), 2), ">=300s", round((v >= 300).mean(), 2))
tot = sum(v.sum() for v in life.values())
print("time share of open seconds: ", {c: round(v.sum() / tot * 100, 1) for c, v in life.items()})
allv = np.concatenate(list(life.values()))
print("all trades: share life <15s", round((allv < 15).mean(), 2), "<30", round((allv < 30).mean(), 2), "<60", round((allv < 60).mean(), 2), "<120", round((allv < 120).mean(), 2))
# random second with age cap: share of stop trades among trades open at age a
for a in (5, 15, 30, 60, 120, 300, 600):
    o = {c: int((v > a).sum()) for c, v in life.items()}
    s = sum(o.values())
    print("open at age", a, "s:", o, "stops of 100:", round(o["stop"] / s * 100, 1) if s else None)
# price alone: first second in life where last >= ent_px*(1+x)
def path(x):
    k0 = int(x["ent"] // 1000 - x["b0"]); k1 = int(x["ext"] // 1000 - x["b0"])
    k1 = min(k1, len(x["last"]) - 1)
    seg = np.asarray(x["last"][k0:k1 + 1], dtype=float)
    return (seg - x["ent_px"]) / x["ent_px"] * 1e4, k0, k1
print("--- price alone: trades whose 1-s last price reaches +x bps above the short entry before the exit second (exit second excluded)")
for xb in (5, 10, 20, 30, 50, 75, 100):
    r = {"win": 0, "small": 0, "stop": 0}; lead = []; age = []
    for x in ds:
        p, k0, k1 = path(x)
        p = p[:-1] if len(p) > 1 else p[:0]
        p = p[np.isfinite(p)] if False else p
        hit = np.where(np.nan_to_num(p, nan=-1e9) >= xb)[0]
        if len(hit):
            r[x["cl"]] += 1
            if x["cl"] == "stop":
                lead.append((x["ext"] - x["ent"]) / 1000 - hit[0]); age.append(int(hit[0]))
    n = sum(r.values())
    print(f"+{xb} bps: reached {n} of 616 = {r}; stops of 100 firings {round(r['stop'] / n * 100, 1) if n else None}; recall {r['stop']} of 42; stop lead s p25/50/75 {q(lead, (25, 50, 75)) if lead else None}; age at reach p50 {q(age, (50,)) if age else None}")
# stops: final adverse at exit, and max favourable before
fin = []; fav = []
for x in ds:
    if x["cl"] != "stop": continue
    p, k0, k1 = path(x)
    p = p[np.isfinite(p)]
    if len(p): fin.append(p[-1]); fav.append(p.min())
print("stops: adverse bps at last second p25/50/75", q(fin, (25, 50, 75)), "best favourable bps p25/50/75", q(fav, (25, 50, 75)))
# wins/small: max adverse excursion in life
for c in ("win", "small"):
    m = []
    for x in ds:
        if x["cl"] != c: continue
        p, k0, k1 = path(x); p = p[np.isfinite(p)]
        m.append(p.max() if len(p) else 0.0)
    m = np.array(m); print(c, "max adverse bps p50/75/90/95/99", q(m, (50, 75, 90, 95, 99)))
```

## Script 2 — stop share among open trades by age × adverse move × progress (32 cells)

```python
import pickle, numpy as np
ds = pickle.load(open("/data/tk985/s1b/a3L/tr-0.pkl", "rb"))
def path(x):
    k0 = int(x["ent"] // 1000 - x["b0"]); k1 = min(int(x["ext"] // 1000 - x["b0"]), len(x["last"]) - 1)
    seg = np.asarray(x["last"][k0:k1 + 1], dtype=float)
    return (seg - x["ent_px"]) / x["ent_px"] * 1e4
P = [(x["cl"], x["period"], path(x), (x["ext"] - x["ent"]) / 1000) for x in ds]
print("cells looked at: 4 ages x 4 adverse x 2 progress = 32, descriptive")
for age in (60, 120, 300, 600):
    for adv in (0, 30, 50, 100):
        for prog in (None, 10):
            r = {"win": 0, "small": 0, "stop": 0}; y = {"2025": [0, 0], "2026": [0, 0]}
            for cl, per, p, life in P:
                if life <= age or len(p) <= age: continue
                cur = p[age]
                if not np.isfinite(cur) or cur < adv: continue
                if prog is not None and np.nanmin(p[:age + 1]) <= -prog: continue
                r[cl] += 1; y[per][0] += 1; y[per][1] += cl == "stop"
            n = sum(r.values())
            if n: print(f"age {age:>3} s, now >= +{adv:>3} bps against, {'never ' + str(prog) + ' bps our way' if prog else 'any path':<22}: {n:>3} open = {r['win']:>3} w {r['small']:>3} sm {r['stop']:>2} st -> {r['stop'] / n * 100:5.1f} of 100; by year stops/open 2025 {y['2025'][1]}/{y['2025'][0]} 2026 {y['2026'][1]}/{y['2026'][0]}")
# stops: when does the adverse move start? adverse at ages
st = [p for cl, per, p, life in P if cl == "stop"]
for age in (15, 30, 60, 120, 300):
    v = [p[age] for p in st if len(p) > age and np.isfinite(p[age])]
    print("stops adverse bps at age", age, "n", len(v), "p25/50/75", [round(float(np.percentile(v, q)), 1) for q in (25, 50, 75)])
mo = len({x["mo"] for x in ds}); print("months with trades", mo, "lines", {l: sum(1 for x in ds if x["line"] == l) for l in ("both", "K0N")})
```

## Output 1

```
n {'win': 335, 'small': 239, 'stop': 42}
life s win p10/25/50/75/90 [0.0, 3.8, 34.9, 205.2, 773.5] mean 290.2 share<15s 0.37 <30s 0.48 <60s 0.56 >=300s 0.19
life s small p10/25/50/75/90 [0.2, 2.7, 29.8, 186.2, 705.3] mean 254.2 share<15s 0.42 <30s 0.5 <60s 0.6 >=300s 0.19
life s stop p10/25/50/75/90 [113.7, 394.9, 840.9, 1641.4, 3667.4] mean 1461.9 share<15s 0.05 <30s 0.05 <60s 0.07 >=300s 0.83
time share of open seconds:  {'win': 44.3, 'small': 27.7, 'stop': 28.0}
all trades: share life <15s 0.37 <30 0.46 <60 0.54 <120 0.63
open at age 5 s: {'win': 246, 'small': 168, 'stop': 42} stops of 100: 9.2
open at age 15 s: {'win': 211, 'small': 138, 'stop': 40} stops of 100: 10.3
open at age 30 s: {'win': 174, 'small': 119, 'stop': 40} stops of 100: 12.0
open at age 60 s: {'win': 146, 'small': 96, 'stop': 39} stops of 100: 13.9
open at age 120 s: {'win': 119, 'small': 72, 'stop': 37} stops of 100: 16.2
open at age 300 s: {'win': 65, 'small': 45, 'stop': 35} stops of 100: 24.1
open at age 600 s: {'win': 38, 'small': 29, 'stop': 29} stops of 100: 30.2
--- price alone: trades whose 1-s last price reaches +x bps above the short entry before the exit second (exit second excluded)
+5 bps: reached 401 of 616 = {'win': 208, 'small': 151, 'stop': 42}; stops of 100 firings 10.5; recall 42 of 42; stop lead s p25/50/75 [394.0, 840.9, 1640.4]; age at reach p50 [0.0]
+10 bps: reached 357 of 616 = {'win': 180, 'small': 135, 'stop': 42}; stops of 100 firings 11.8; recall 42 of 42; stop lead s p25/50/75 [394.0, 840.4, 1640.4]; age at reach p50 [1.0]
+20 bps: reached 292 of 616 = {'win': 143, 'small': 107, 'stop': 42}; stops of 100 firings 14.4; recall 42 of 42; stop lead s p25/50/75 [394.0, 840.4, 1630.6]; age at reach p50 [2.5]
+30 bps: reached 240 of 616 = {'win': 113, 'small': 85, 'stop': 42}; stops of 100 firings 17.5; recall 42 of 42; stop lead s p25/50/75 [394.0, 839.9, 1620.9]; age at reach p50 [4.0]
+50 bps: reached 182 of 616 = {'win': 81, 'small': 59, 'stop': 42}; stops of 100 firings 23.1; recall 42 of 42; stop lead s p25/50/75 [388.7, 829.9, 1598.0]; age at reach p50 [17.5]
+75 bps: reached 137 of 616 = {'win': 54, 'small': 41, 'stop': 42}; stops of 100 firings 30.7; recall 42 of 42; stop lead s p25/50/75 [358.1, 754.0, 1523.4]; age at reach p50 [36.0]
+100 bps: reached 113 of 616 = {'win': 37, 'small': 34, 'stop': 42}; stops of 100 firings 37.2; recall 42 of 42; stop lead s p25/50/75 [317.9, 620.3, 1243.8]; age at reach p50 [74.0]
stops: adverse bps at last second p25/50/75 [240.6, 249.8, 254.7] best favourable bps p25/50/75 [-4.6, 3.9, 20.0]
win max adverse bps p50/75/90/95/99 [15.4, 49.2, 107.5, 135.8, 219.7]
small max adverse bps p50/75/90/95/99 [21.7, 51.9, 117.0, 158.5, 208.7]
```

## Output 2

```
cells looked at: 4 ages x 4 adverse x 2 progress = 32, descriptive
age  60 s, now >= +  0 bps against, any path              : 210 open =  96 w  76 sm 38 st ->  18.1 of 100; by year stops/open 2025 18/95 2026 20/115
age  60 s, now >= +  0 bps against, never 10 bps our way  : 182 open =  84 w  60 sm 38 st ->  20.9 of 100; by year stops/open 2025 18/79 2026 20/103
age  60 s, now >= + 30 bps against, any path              : 117 open =  54 w  32 sm 31 st ->  26.5 of 100; by year stops/open 2025 13/50 2026 18/67
age  60 s, now >= + 30 bps against, never 10 bps our way  : 107 open =  49 w  27 sm 31 st ->  29.0 of 100; by year stops/open 2025 13/45 2026 18/62
age  60 s, now >= + 50 bps against, any path              :  78 open =  35 w  19 sm 24 st ->  30.8 of 100; by year stops/open 2025 9/31 2026 15/47
age  60 s, now >= + 50 bps against, never 10 bps our way  :  73 open =  33 w  16 sm 24 st ->  32.9 of 100; by year stops/open 2025 9/29 2026 15/44
age  60 s, now >= +100 bps against, any path              :  23 open =   6 w   6 sm 11 st ->  47.8 of 100; by year stops/open 2025 6/8 2026 5/15
age  60 s, now >= +100 bps against, never 10 bps our way  :  21 open =   5 w   5 sm 11 st ->  52.4 of 100; by year stops/open 2025 6/7 2026 5/14
age 120 s, now >= +  0 bps against, any path              : 167 open =  71 w  60 sm 36 st ->  21.6 of 100; by year stops/open 2025 17/79 2026 19/88
age 120 s, now >= +  0 bps against, never 10 bps our way  : 144 open =  63 w  46 sm 35 st ->  24.3 of 100; by year stops/open 2025 16/66 2026 19/78
age 120 s, now >= + 30 bps against, any path              : 112 open =  45 w  36 sm 31 st ->  27.7 of 100; by year stops/open 2025 13/52 2026 18/60
age 120 s, now >= + 30 bps against, never 10 bps our way  : 102 open =  41 w  30 sm 31 st ->  30.4 of 100; by year stops/open 2025 13/45 2026 18/57
age 120 s, now >= + 50 bps against, any path              :  78 open =  29 w  22 sm 27 st ->  34.6 of 100; by year stops/open 2025 10/33 2026 17/45
age 120 s, now >= + 50 bps against, never 10 bps our way  :  73 open =  27 w  19 sm 27 st ->  37.0 of 100; by year stops/open 2025 10/30 2026 17/43
age 120 s, now >= +100 bps against, any path              :  31 open =  12 w   4 sm 15 st ->  48.4 of 100; by year stops/open 2025 7/14 2026 8/17
age 120 s, now >= +100 bps against, never 10 bps our way  :  29 open =  10 w   4 sm 15 st ->  51.7 of 100; by year stops/open 2025 7/12 2026 8/17
age 300 s, now >= +  0 bps against, any path              : 122 open =  46 w  41 sm 35 st ->  28.7 of 100; by year stops/open 2025 16/59 2026 19/63
age 300 s, now >= +  0 bps against, never 10 bps our way  : 101 open =  35 w  33 sm 33 st ->  32.7 of 100; by year stops/open 2025 14/46 2026 19/55
age 300 s, now >= + 30 bps against, any path              :  95 open =  38 w  24 sm 33 st ->  34.7 of 100; by year stops/open 2025 14/43 2026 19/52
age 300 s, now >= + 30 bps against, never 10 bps our way  :  82 open =  30 w  20 sm 32 st ->  39.0 of 100; by year stops/open 2025 13/34 2026 19/48
age 300 s, now >= + 50 bps against, any path              :  77 open =  29 w  20 sm 28 st ->  36.4 of 100; by year stops/open 2025 11/34 2026 17/43
age 300 s, now >= + 50 bps against, never 10 bps our way  :  66 open =  23 w  16 sm 27 st ->  40.9 of 100; by year stops/open 2025 10/27 2026 17/39
age 300 s, now >= +100 bps against, any path              :  36 open =  10 w   6 sm 20 st ->  55.6 of 100; by year stops/open 2025 8/15 2026 12/21
age 300 s, now >= +100 bps against, never 10 bps our way  :  32 open =   7 w   6 sm 19 st ->  59.4 of 100; by year stops/open 2025 7/11 2026 12/21
age 600 s, now >= +  0 bps against, any path              :  82 open =  29 w  24 sm 29 st ->  35.4 of 100; by year stops/open 2025 15/44 2026 14/38
age 600 s, now >= +  0 bps against, never 10 bps our way  :  64 open =  20 w  17 sm 27 st ->  42.2 of 100; by year stops/open 2025 13/32 2026 14/32
age 600 s, now >= + 30 bps against, any path              :  71 open =  25 w  19 sm 27 st ->  38.0 of 100; by year stops/open 2025 13/36 2026 14/35
age 600 s, now >= + 30 bps against, never 10 bps our way  :  59 open =  18 w  15 sm 26 st ->  44.1 of 100; by year stops/open 2025 12/28 2026 14/31
age 600 s, now >= + 50 bps against, any path              :  63 open =  21 w  15 sm 27 st ->  42.9 of 100; by year stops/open 2025 13/33 2026 14/30
age 600 s, now >= + 50 bps against, never 10 bps our way  :  53 open =  15 w  12 sm 26 st ->  49.1 of 100; by year stops/open 2025 12/26 2026 14/27
age 600 s, now >= +100 bps against, any path              :  36 open =   9 w   5 sm 22 st ->  61.1 of 100; by year stops/open 2025 9/18 2026 13/18
age 600 s, now >= +100 bps against, never 10 bps our way  :  31 open =   6 w   4 sm 21 st ->  67.7 of 100; by year stops/open 2025 8/13 2026 13/18
stops adverse bps at age 15 n 40 p25/50/75 [20.7, 42.1, 80.4]
stops adverse bps at age 30 n 40 p25/50/75 [25.2, 51.2, 81.3]
stops adverse bps at age 60 n 39 p25/50/75 [41.9, 70.0, 100.3]
stops adverse bps at age 120 n 37 p25/50/75 [48.9, 84.6, 115.8]
stops adverse bps at age 300 n 35 p25/50/75 [65.9, 106.0, 147.7]
months with trades 16 lines {'both': 528, 'K0N': 88}
```

## Light srv reads (11.12 ~13:00 GMT+4)

- `ls /data/liq-vendor/all | wc -l` = 7 064 hour files (unit `tk986-liqrest` active — the download of all vendor liquidation hours is still running).
- `systemctl is-active collect-binance` = inactive (no live feed of any kind is being received).
- `/data/tk986/out/spot_gap.json`: 377 of 539 coins have a spot pair.
- `/data/tk986/out/liq_fix_cluster.md`, quiet rule 30 s, all coins but BTC / top 20: a new print within 30 s after 29,8 %, within 60 s after 44,1 % of 481 331 cluster ends (BTC 33,6 / 50,7 %).

## Script 3 — who ever goes our way; the adverse move inside the «open 300 s and ≥ 100 bps against» cell

```python
import pickle, numpy as np
ds = pickle.load(open("/data/tk985/s1b/a3L/tr-0.pkl", "rb"))
def path(x):
    k0 = int(x["ent"] // 1000 - x["b0"]); k1 = min(int(x["ext"] // 1000 - x["b0"]), len(x["last"]) - 1)
    seg = np.asarray(x["last"][k0:k1 + 1], dtype=float)
    return (seg - x["ent_px"]) / x["ent_px"] * 1e4
for c in ("stop", "win", "small"):
    m = [np.nanmin(path(x)) for x in ds if x["cl"] == c and len(path(x))]
    print(c, "n", len(m), "ever >= 10 bps our way:", sum(v <= -10 for v in m), "ever >= 5:", sum(v <= -5 for v in m), "ever >= 30:", sum(v <= -30 for v in m))
cur = {"stop": [], "win": [], "small": []}
for x in ds:
    p = path(x); life = (x["ext"] - x["ent"]) / 1000
    if life > 300 and len(p) > 300 and np.isfinite(p[300]) and p[300] >= 100: cur[x["cl"]].append(round(float(p[300])))
print("age 300 s, >= +100: current adverse bps", {k: (len(v), int(np.median(v)) if v else None) for k, v in cur.items()})
```

```
stop n 42 ever >= 10 bps our way: 4 ever >= 5: 10 ever >= 30: 0
win n 335 ever >= 10 bps our way: 307 ever >= 5: 313 ever >= 30: 277
small n 239 ever >= 10 bps our way: 175 ever >= 5: 197 ever >= 30: 71
age 300 s, >= +100: current adverse bps {'stop': (20, 141), 'win': (10, 129), 'small': (6, 133)}   # (n, median)
```

The exit second is inside the path: a win «goes our way» by definition (its take is in the path). The counts say how the classes differ over the whole life, not at a given second; the by-age table of script 2 is the causal view.
