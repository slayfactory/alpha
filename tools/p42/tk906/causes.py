#!/usr/bin/env python3
"""TK-906: causes of the 2025 vs 2026 differences of P-42 (dissection only, no engine run, no rule change).

  python3 causes.py join <out.csv>          one row per trade of the 4 base cells (c0 cn c5 c5n), 2025 (TK-904 run) and 2026 (TK-903 gate), with the candidate features
  python3 causes.py report <in.csv> <out.md> the month tables and the answers to the 3 questions                (srv, venv python with numpy)

Trades: 2025 = /data/tk904/run/hist/y01…y12/<cell>, 2026 = /data/tk903/gate/{hist/<w>,fwd}/<cell> (owned entry days, UTC, as matrix.py / matrix25.py; fwd: no «forced» after 03.12).
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L. Features (all causal, from the tables the runs used):
  n60, nc24, l685_n (= n60 / (nc24 / 24), the overheated ratio), qv60, qv24 ($ turnover), natr30, coin240, h3   — TK-878 ftab (2025 /data/tk904/run, 2026 /data/tk903/run m06 / wa, else /data/tk878/batch)
  m3 (3-day move, %)  — TK-881 ctx;   age_d — days since onboard_date (/data/p42-tk621/universe/contracts.csv; else the first aggTrades day of /data/tk898/list/files.tsv if after 12.2024;
                        else since 01.12.2024 = a lower bound for coins delisted before 2026 and listed before 12.2024)
  btc24 — 100 · (BTC close[e] / close[e − 1440] − 1), e = the last closed minute before the signal (window cache BTCUSDT.b42);  hour4 = signal hour GMT+4
  btc_hot — BTC $ turnover of the last 60 closed minutes / (last 1 440 minutes / 24): the market-wide form of the overheated ratio
  hold_min = exit − entry;  dist_bps = 1e4 · (entry px / level px − 1) (level px = short-setup role «level»);  lot2 = the second lot was filled (empty: the run kept no short-lots.csv)
"""
import collections
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
DAY = 86_400_000
CELLS = ["c0", "cn", "c5", "c5n"]
W25 = [("y01", "2024-12-12", "2025-01-01", "2025-01-31"), ("y02", "2025-01-12", "2025-02-01", "2025-02-28"), ("y03", "2025-02-09", "2025-03-01", "2025-03-31"),
       ("y04", "2025-03-12", "2025-04-01", "2025-04-30"), ("y05", "2025-04-11", "2025-05-01", "2025-05-31"), ("y06", "2025-05-12", "2025-06-01", "2025-06-30"),
       ("y07", "2025-06-11", "2025-07-01", "2025-07-31"), ("y08", "2025-07-12", "2025-08-01", "2025-08-31"), ("y09", "2025-08-12", "2025-09-01", "2025-09-30"),
       ("y10", "2025-09-11", "2025-10-01", "2025-10-31"), ("y11", "2025-10-12", "2025-11-01", "2025-11-30"), ("y12", "2025-11-11", "2025-12-01", "2025-12-31")]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")]
C26 = {"m01": "/data/p42-tk621/m01/cache", "m02": "/data/p42-tk621/m02/cache", "m03": "/data/p42-tk621/m03/cache", "m04": "/data/p42-tk621/m04/cache",
       "m05": "/data/p42-tk621/m05/cache", "m06": "/data/p42-tk686/wj/cache", "wa": "/data/p42-tk621/wa/cache", "wb": "/data/p42-tk621/wb/cache",
       "wc": "/data/p42-tk621/wc/cache", "n1": "/data/p42-tk621/n1/cache", "fwd": "/data/tk855/bot/cache"}
FEAT = ["n60", "nc24", "l685_n", "qv60", "qv24", "natr30", "coin240", "h3"]
COLS = ["year", "w", "cell", "sym", "sig_abs", "ent", "ext", "day", "kind", "pnl", "gross", "fees", "takes", "lot2"] + FEAT + ["m3", "age_d", "btc24", "btc_hot", "hour4", "hold_min", "dist_bps"]


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def num(x):
    try:
        return float(x) if x not in ("", None) else float("nan")
    except ValueError:
        return float("nan")


def btc_close(cache):
    import bars42
    p = f"{cache}/BTCUSDT.b42"
    try:
        _, m, _ = bars42.load_full(p)
        o, c, q = m[0], m[3], m[4]
    except AssertionError:
        n = (os.path.getsize(p) - 8) // 40
        m = np.memmap(p, dtype="<i8", mode="r", offset=8, shape=(5, n))
        o, c, q = np.asarray(m[0]), np.asarray(m[3]), np.asarray(m[4])
    c = np.where(o != 0, c / 1e8, np.nan)
    ok = np.isfinite(c)  # forward fill (TK-867)
    idx = np.where(ok, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    return c[idx], np.concatenate([[0.0], np.cumsum(q.astype(np.float64))])


def ages():
    on = {r["symbol"]: r["onboard_date"] for r in csv.DictReader(open("/data/p42-tk621/universe/contracts.csv", encoding="utf-8")) if r["onboard_date"]}
    first = {}
    for ln in open("/data/tk898/list/files.tsv", encoding="utf-8"):
        f = ln.rstrip("\n").split("\t")
        if f[0] == "aggTrades" and (f[1] not in first or f[2] < first[f[1]]):
            first[f[1]] = f[2]
    for s, d in first.items():
        if s not in on and d > "2024-12-05":
            on[s] = d
    return on


def join(out):
    on = ages()
    rows = []
    for year, wins, root, tdirs in (("2025", W25, "/data/tk904/run", {}), ("2026", W26, "/data/tk903/gate", {"m06": "/data/tk903/run", "wa": "/data/tk903/run"})):
        for w, t0, lo, hi in wins:
            base = ms(t0)
            if year == "2025":
                td, cache = "/data/tk904/run", f"/data/tk904/w/{w}/cache"
            else:
                td, cache = tdirs.get(w, "/data/tk878/batch"), C26[w]
            ft = {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(f"{td}/ftab_{w}.csv"))}
            cp = f"{td}/ctx_{w}.csv" if os.path.exists(f"{td}/ctx_{w}.csv") else f"/data/tk881/ctx/ctx_{w}.csv"
            ctx = {(r["sym"], int(r["sig_ms"])): r for r in csv.DictReader(open(cp))}
            btc, bq = btc_close(cache)
            for cell in CELLS:
                d = f"{root}/fwd/{cell}" if w == "fwd" else f"{root}/hist/{w}/{cell}"
                lvl = {(r["sym"], int(r["sig_ms"])): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/short-setup.csv")) if r["role"] == "level"}
                lots = {(r["sym"], int(r["sig_ms"])): r["lot2"] for r in csv.DictReader(open(f"{d}/short-lots.csv"))} if os.path.exists(f"{d}/short-lots.csv") else {}
                for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                    ent = base + int(r["entry_ms"])
                    day = day_of(ent)
                    if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                        continue
                    k = (r["sym"], int(r["sig_ms"]))
                    f = ft.get(k, {})
                    sig = base + k[1]
                    e = k[1] // 60000 - 1
                    b24 = 100 * (btc[e] / btc[e - 1440] - 1) if 1440 <= e < len(btc) else float("nan")
                    od = on.get(r["sym"]) or "2024-12-01"  # not in contracts.csv and aggTrades before 12.2024: the age is a lower bound
                    age = (dt.date.fromisoformat(day_of(sig)) - dt.date.fromisoformat(od)).days
                    bh = (bq[e + 1] - bq[e - 59]) / ((bq[e + 1] - bq[e - 1439]) / 24) if 1440 <= e < len(btc) and bq[e + 1] > bq[e - 1439] else float("nan")
                    lp = lvl.get(k)
                    rows.append(dict(year=year, w=w, cell=cell, sym=r["sym"], sig_abs=sig, ent=ent, ext=base + int(r["exit_ms"]), day=day, kind=r["kind"],
                                     pnl=float(r["net"]) * 5, gross=float(r["gross"]) * 5, fees=float(r["fees"]) * 5, takes=int(r["takes"]), lot2=lots.get(k, ""), **{c: f.get(c, "") for c in FEAT}, m3=ctx.get(k, {}).get("m3", ""),
                                     age_d=age, btc24=b24, btc_hot=bh, hour4=((sig // 3_600_000) + 4) % 24, hold_min=(int(r["exit_ms"]) - int(r["entry_ms"])) / 60000,
                                     dist_bps=1e4 * (int(r["entry_px_e8"]) / lp - 1) if lp else float("nan")))
    with open(out, "w", newline="") as fo:
        wr = csv.DictWriter(fo, COLS)
        wr.writeheader()
        wr.writerows(rows)
    miss = sum(1 for r in rows if r["l685_n"] == "")
    print(f"{len(rows)} rows, no ftab row {miss}, no age {sum(1 for r in rows if r['age_d'] != r['age_d'])}, no btc24 {sum(1 for r in rows if r['btc24'] != r['btc24'])}")


# ---------------------------------------------------------------- report
def load(path):
    rows = []
    for r in csv.DictReader(open(path)):
        for c in ("pnl", "gross", "fees", "hold_min", "dist_bps", "age_d", "btc24", "btc_hot", "m3") + tuple(FEAT):
            r[c] = num(r[c])
        r["hour4"], r["takes"] = int(r["hour4"]), int(r["takes"])
        r["ent"], r["sig_abs"] = int(r["ent"]), int(r["sig_abs"])
        r["m"] = r["day"][:7]
        rows.append(r)
    return rows


def cnt(year):
    """candidates per month (all signals of the signals-only dump = ftab rows) and the h3 share among them."""
    out = collections.defaultdict(lambda: [0, 0])
    wins = W25 if year == "2025" else W26
    for w, t0, lo, hi in wins:
        td = "/data/tk904/run" if year == "2025" else ("/data/tk903/run" if w in ("m06", "wa") else "/data/tk878/batch")
        for r in csv.DictReader(open(f"{td}/ftab_{w}.csv")):
            d = day_of(ms(t0) + int(r["sig_ms"]))
            if lo <= d <= hi and r["h3"] != "":
                out[d[:7]][0] += 1
                out[d[:7]][1] += r["h3"] == "1"
    return out


def ns(xs):
    return f"{len(xs)} · {sum(x['pnl'] for x in xs):+.1f}"


def nsa(xs):
    return f"{len(xs)} · {sum(x['pnl'] for x in xs):+.1f} · {sum(x['pnl'] for x in xs) / len(xs):+.2f}" if xs else "0"


def med(xs, c):
    v = [x[c] for x in xs if x[c] == x[c]]
    return float(np.median(v)) if v else float("nan")


def sharpe_dd(xs, a, b):
    daily = collections.Counter()
    for x in xs:
        daily[x["day"]] += x["pnl"]
    n = (dt.date.fromisoformat(b) - dt.date.fromisoformat(a)).days + 1
    v = np.array([daily.get((dt.date.fromisoformat(a) + dt.timedelta(days=i)).isoformat(), 0.0) for i in range(n)])
    sh = v.mean() / v.std(ddof=1) * math.sqrt(365) if n > 1 and v.std(ddof=1) > 0 else 0.0
    eq = np.cumsum(v)
    dd = float(np.max(np.maximum.accumulate(np.concatenate([[0], eq]))[1:] - eq)) if n else 0.0
    return sh, dd


def mend(m, last):
    a = dt.date.fromisoformat(m + "-01")
    b = dt.date(a.year + (a.month == 12), a.month % 12 + 1, 1) - dt.timedelta(days=1)
    return min(b.isoformat(), last)


def cls(x):
    return "stop" if x["kind"] == "stop" else "W" if x["pnl"] > 0 else "L"


def month_table(o, rows, year, last):
    o.append("| month | trades | winrate | Σ $ | % of 500 $ | Sharpe (day) | dd $ | wins n · Σ · avg | non-stop losses n · Σ · avg | stops n · Σ · avg |")
    o.append("|---|---|---|---|---|---|---|---|---|---|")
    bym = collections.defaultdict(list)
    for x in rows:
        bym[x["m"]].append(x)
    for m in sorted(bym):
        xs = bym[m]
        s = sum(x["pnl"] for x in xs)
        sh, dd = sharpe_dd(xs, m + "-01", mend(m, last))
        o.append(f"| {m} | {len(xs)} | {100 * sum(x['pnl'] > 0 for x in xs) / len(xs):.0f} % | {s:+.1f} | {s / 5:+.1f} % | {sh:.2f} | {dd:.1f} | "
                 f"{nsa([x for x in xs if cls(x) == 'W'])} | {nsa([x for x in xs if cls(x) == 'L'])} | {nsa([x for x in xs if cls(x) == 'stop'])} |")
    s = sum(x["pnl"] for x in rows)
    o.append(f"| **all** | {len(rows)} | {100 * sum(x['pnl'] > 0 for x in rows) / len(rows):.0f} % | {s:+.1f} | {s / 5:+.1f} % | | | "
             f"{nsa([x for x in rows if cls(x) == 'W'])} | {nsa([x for x in rows if cls(x) == 'L'])} | {nsa([x for x in rows if cls(x) == 'stop'])} |")


def report(inp, out):
    R = load(inp)
    by = collections.defaultdict(list)
    for x in R:
        by[(x["year"], x["cell"])].append(x)
    last = {"2025": "2025-12-31", "2026": "2026-12-04"}
    o = ["# TK-906 tables (generated by tools/p42/tk906/causes.py report)", ""]
    for cell, nm in (("cn", "K0N"), ("c5n", "K5N"), ("c0", "K0"), ("c5", "K5")):
        for y in ("2025", "2026"):
            o += [f"## {nm} {y}", ""]
            month_table(o, by[(y, cell)], y, last[y])
            o.append("")
    # ---- Q1: the overheated skip
    o += ["## Q1 overheated skip: cut trades per month (base → base + overheated)", ""]
    for b0, b5, nm in (("cn", "c5n", "K0N → K5N"), ("c0", "c5", "K0 → K5")):
        for y in ("2025", "2026"):
            cand = cnt(y)
            k5 = {(x["sym"], x["sig_abs"]) for x in by[(y, b5)]}
            base = by[(y, b0)]
            cut = [x for x in base if (x["sym"], x["sig_abs"]) not in k5]
            new = [x for x in by[(y, b5)] if (x["sym"], x["sig_abs"]) not in {(z["sym"], z["sig_abs"]) for z in base}]
            nh3 = sum(1 for x in cut if x["h3"] != 1.0)
            o += [f"### {nm} {y} — cut {len(cut)} (of them h3 ≠ 1: {nh3}), new trades in the skip cell {len(new)} · {sum(x['pnl'] for x in new):+.1f}", "",
                  "| month | candidates | h3 = 1 % of candidates | base trades | h3 = 1 % of base trades | cut W n · Σ | cut non-stop L n · Σ | cut stops n · Σ (% of base stops) | cut Σ | engine ΔΣ |",
                  "|---|---|---|---|---|---|---|---|---|---|"]
            for m in sorted({x["m"] for x in base}):
                bm = [x for x in base if x["m"] == m]
                cm = [x for x in cut if x["m"] == m]
                st = [x for x in bm if x["kind"] == "stop"]
                cs = [x for x in cm if x["kind"] == "stop"]
                d5 = sum(x["pnl"] for x in by[(y, b5)] if x["m"] == m) - sum(x["pnl"] for x in bm)
                c0, c1 = cand.get(m, [0, 0])
                o.append(f"| {m} | {c0} | {100 * c1 / max(c0, 1):.1f} % | {len(bm)} | {100 * len(cm) / len(bm):.1f} % | {ns([x for x in cm if cls(x) == 'W'])} | "
                         f"{ns([x for x in cm if cls(x) == 'L'])} | {ns(cs)} ({100 * len(cs) / max(len(st), 1):.0f} %) | {sum(x['pnl'] for x in cm):+.1f} | {d5:+.1f} |")
            st = [x for x in base if x["kind"] == "stop"]
            cs = [x for x in cut if x["kind"] == "stop"]
            ns_cut = [x for x in cut if x["kind"] != "stop"]
            ns_base = [x for x in base if x["kind"] != "stop"]
            o.append(f"| **all** | | | {len(base)} | {100 * len(cut) / len(base):.1f} % | {ns([x for x in cut if cls(x) == 'W'])} | {ns([x for x in cut if cls(x) == 'L'])} | "
                     f"{ns(cs)} ({100 * len(cs) / len(st):.0f} %) | {sum(x['pnl'] for x in cut):+.1f} | {sum(x['pnl'] for x in by[(y, b5)]) - sum(x['pnl'] for x in base):+.1f} |")
            mean = sum(x["pnl"] for x in base) / len(base)
            o += ["", f"Yardstick: stops cut {len(cs)} of {len(st)} = {100 * len(cs) / len(st):.0f} % for {100 * len(cut) / len(base):.0f} % of trades; "
                  f"removed non-stop $ / trade {sum(x['pnl'] for x in ns_cut) / max(len(ns_cut), 1):+.2f} vs base non-stop {sum(x['pnl'] for x in ns_base) / len(ns_base):+.2f}; "
                  f"excess over random removal {-sum(x['pnl'] for x in cut) + len(cut) * mean:+.1f} $.", ""]
    # features of the cut trades (K0N → K5N), by year × group
    o += ["### Cut trades vs kept (K0N → K5N): medians of the features", "",
          "| year | group | n | Σ $ | BTC hot | ratio n60/(nc24/24) | n60 | qv24 M$ | qv60 M$ | NATR30 % | coin 4 h % | 3-day move % | age d | BTC 24 h % | night 20–24 % | 04–12 % | 12–20 % |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    groups = {}
    for y in ("2025", "2026"):
        k5 = {(x["sym"], x["sig_abs"]) for x in by[(y, "c5n")]}
        base = by[(y, "cn")]
        cut = [x for x in base if (x["sym"], x["sig_abs"]) not in k5]
        kept = [x for x in base if (x["sym"], x["sig_abs"]) in k5]
        groups[y] = (base, cut, kept)
        for g, xs in (("kept", kept), ("cut all", cut), ("cut W", [x for x in cut if cls(x) == "W"]), ("cut non-stop L", [x for x in cut if cls(x) == "L"]),
                      ("cut stops", [x for x in cut if cls(x) == "stop"]), ("kept stops", [x for x in kept if cls(x) == "stop"])):
            if not xs:
                continue
            hb = lambda a, b: 100 * sum(a <= x["hour4"] < b for x in xs) / len(xs)  # noqa: E731
            o.append(f"| {y} | {g} | {len(xs)} | {sum(x['pnl'] for x in xs):+.1f} | {med(xs, 'btc_hot'):.2f} | {med(xs, 'l685_n'):.2f} | {med(xs, 'n60'):.0f} | {med(xs, 'qv24') / 1e6:.1f} | "
                     f"{med(xs, 'qv60') / 1e6:.2f} | {med(xs, 'natr30'):.2f} | {med(xs, 'coin240'):+.2f} | {med(xs, 'm3'):+.1f} | {med(xs, 'age_d'):.0f} | {med(xs, 'btc24'):+.2f} | "
                     f"{hb(20, 24):.0f} | {hb(4, 12):.0f} | {hb(12, 20):.0f} |")
    o.append("")
    # cut trades by bands: where does the 2025 cut lose its value
    for feat, bands, nm in (("l685_n", [(1.25, 2), (2, 4), (4, 1e9)], "ratio n60/(nc24/24)"), ("btc24", [(-1e9, -2), (-2, 0), (0, 2), (2, 1e9)], "BTC 24 h %"),
                            ("age_d", [(0, 30), (30, 180), (180, 365), (365, 1e9)], "age d"), ("qv24", [(0, 20e6), (20e6, 100e6), (100e6, 1e12)], "qv24 $"),
                            ("natr30", [(0, 2), (2, 3), (3, 5), (5, 1e9)], "NATR30 %"), ("m3", [(-1e9, 0), (0, 13.5), (13.5, 33.8), (33.8, 1e9)], "3-day move %"),
                            ("hour4", [(4, 12), (12, 20), (20, 24)], "hour GMT+4"), ("btc_hot", [(0, 1), (1, 1.25), (1.25, 2), (2, 1e9)], "BTC hot ratio (market-wide heat)")):
        o += [f"### Cut trades by {nm} (K0N → K5N)", "", "| band | 2025 n · Σ | W / L / stops | $ / trade | 2026 n · Σ | W / L / stops | $ / trade |", "|---|---|---|---|---|---|---|"]
        for a, b in bands:
            cells = []
            for y in ("2025", "2026"):
                xs = [x for x in groups[y][1] if a <= x[feat] < b]
                cells += [ns(xs), f"{sum(cls(x) == 'W' for x in xs)} / {sum(cls(x) == 'L' for x in xs)} / {sum(cls(x) == 'stop' for x in xs)}",
                          f"{sum(x['pnl'] for x in xs) / len(xs):+.2f}" if xs else "–"]
            o.append(f"| {a:g}…{b:g} | " + " | ".join(cells) + " |")
        o.append("")
    o += ["### Cut trades by exit kind (K0N → K5N)", "", "| kind | 2025 n · Σ · avg | 2026 n · Σ · avg | kept 2025 n · Σ · avg | kept 2026 n · Σ · avg |", "|---|---|---|---|---|"]
    for k in ("trail", "rt", "stop"):
        o.append(f"| {k} | " + " | ".join(nsa([x for x in groups[y][i] if x["kind"] == k]) for i in (1, 2) for y in ("2025", "2026")) + " |")
    o.append("")
    o += ["### Cut trades K0N → K5N 2025 by month: features", "", "| month | cut | Σ | ratio med | qv24 M$ med | BTC 24 h med | age med | NATR30 med | stops |", "|---|---|---|---|---|---|---|---|---|"]
    for y in ("2025", "2026"):
        cut = groups[y][1]
        for m in sorted({x["m"] for x in cut}):
            xs = [x for x in cut if x["m"] == m]
            o.append(f"| {m} | {len(xs)} | {sum(x['pnl'] for x in xs):+.1f} | {med(xs, 'l685_n'):.2f} | {med(xs, 'qv24') / 1e6:.1f} | {med(xs, 'btc24'):+.2f} | {med(xs, 'age_d'):.0f} | "
                     f"{med(xs, 'natr30'):.2f} | {sum(x['kind'] == 'stop' for x in xs)} |")
    o.append("")
    o += ["### Biggest cut winners 2025 (K0N → K5N)", ""]
    for x in sorted(groups["2025"][1], key=lambda x: -x["pnl"])[:15]:
        o.append(f"- {x['day']} {x['sym']} {x['kind']} {x['pnl']:+.1f} $ · ratio {x['l685_n']:.2f} · qv24 {x['qv24'] / 1e6:.1f} M$ · BTC 24 h {x['btc24']:+.2f} % · age {x['age_d']:.0f} d · hour {x['hour4']}")
    o.append("")
    # ---- Q2: losing months anatomy
    o += ["## Q2 anatomy of the months 2025", ""]
    for cell, nm in (("cn", "K0N"), ("c5n", "K5N")):
        o += [f"### {nm} 2025", "", "| month | Σ | wins n · avg | non-stop L n · Σ | stops n · Σ | stop days | worst 3 days (Σ, stops) | share of gross loss in worst 3 days | worst coins | coins with ≥ 2 stops |",
              "|---|---|---|---|---|---|---|---|---|---|"]
        for m in ("2025-01", "2025-08", "2025-10", "2025-11", "2025-02", "2025-03", "2025-04", "2025-05", "2025-06", "2025-07", "2025-09", "2025-12"):
            xs = [x for x in by[("2025", cell)] if x["m"] == m]
            if not xs:
                continue
            dd = collections.defaultdict(list)
            for x in xs:
                dd[x["day"]].append(x)
            worst = sorted(dd, key=lambda d: sum(x["pnl"] for x in dd[d]))[:3]
            gl = -sum(x["pnl"] for x in xs if x["pnl"] < 0)
            wl = -sum(x["pnl"] for d in worst for x in dd[d] if x["pnl"] < 0)
            coin = collections.defaultdict(float)
            sc = collections.Counter()
            for x in xs:
                coin[x["sym"]] += x["pnl"]
                sc[x["sym"]] += x["kind"] == "stop"
            wc = sorted(coin, key=lambda s: coin[s])[:3]
            st = [x for x in xs if x["kind"] == "stop"]
            o.append(f"| {m} | {sum(x['pnl'] for x in xs):+.1f} | {nsa([x for x in xs if cls(x) == 'W'])} | {ns([x for x in xs if cls(x) == 'L'])} | {ns(st)} | "
                     f"{len({x['day'] for x in st})} | " + ", ".join(f"{d[5:]} {sum(x['pnl'] for x in dd[d]):+.0f} ({sum(x['kind'] == 'stop' for x in dd[d])})" for d in worst)
                     + f" | {100 * wl / max(gl, 1e-9):.0f} % | " + ", ".join(f"{s.replace('USDT', '')} {coin[s]:+.0f}" for s in wc) + " | "
                     + (", ".join(f"{s.replace('USDT', '')} {k}" for s, k in sc.items() if k >= 2) or "–") + " |")
        o.append("")
        o += [f"Stops of the losing months ({nm} 2025): date · coin · $ · BTC 24 h % · ratio · hour GMT+4", ""]
        for m in ("2025-01", "2025-08", "2025-10", "2025-11"):
            st = sorted([x for x in by[("2025", cell)] if x["m"] == m and x["kind"] == "stop"], key=lambda x: x["ent"])
            o.append(f"- {m}: " + "; ".join(f"{x['day'][8:]} {x['sym'].replace('USDT', '')} {x['pnl']:+.0f} ({x['btc24']:+.1f}, {x['l685_n']:.2f}, {x['hour4']})" for x in st))
        o.append("")
    # stop and loss rates by BTC 24 h state per year
    o += ["### Trades by BTC 24 h state at the signal (K5N)", "", "| BTC 24 h % | 2025 n · Σ | winrate | stops % | 2026 n · Σ | winrate | stops % |", "|---|---|---|---|---|---|---|"]
    for a, b in ((-1e9, -3), (-3, -1), (-1, 1), (1, 3), (3, 1e9)):
        cells = []
        for y in ("2025", "2026"):
            xs = [x for x in by[(y, "c5n")] if a <= x["btc24"] < b]
            cells += [ns(xs), f"{100 * sum(x['pnl'] > 0 for x in xs) / max(len(xs), 1):.0f} %", f"{100 * sum(x['kind'] == 'stop' for x in xs) / max(len(xs), 1):.1f} %"]
        o.append(f"| {a:g}…{b:g} | " + " | ".join(cells) + " |")
    o.append("")
    # ---- Q3: winrate decomposition
    o += ["## Q3 winrate: exit kind, hold time, entry distance", ""]
    for cell, nm in (("cn", "K0N"), ("c5n", "K5N")):
        o += [f"### {nm}: by exit kind", "", "| kind | 2025 n (share) | winrate | Σ · avg | 2026 n (share) | winrate | Σ · avg |", "|---|---|---|---|---|---|---|"]
        a25, a26 = by[("2025", cell)], by[("2026", cell)]
        kinds = sorted({x["kind"] for x in a25 + a26})
        for k in kinds:
            cells = []
            for xs0 in (a25, a26):
                xs = [x for x in xs0 if x["kind"] == k]
                cells += [f"{len(xs)} ({100 * len(xs) / len(xs0):.1f} %)", f"{100 * sum(x['pnl'] > 0 for x in xs) / max(len(xs), 1):.0f} %",
                          f"{sum(x['pnl'] for x in xs):+.1f} · {sum(x['pnl'] for x in xs) / max(len(xs), 1):+.2f}"]
            o.append(f"| {k} | " + " | ".join(cells) + " |")
        wr = lambda xs: sum(x["pnl"] > 0 for x in xs) / len(xs)  # noqa: E731
        w25, w26 = wr(a25), wr(a26)
        mix = sum((sum(x["kind"] == k for x in a25) / len(a25) - sum(x["kind"] == k for x in a26) / len(a26)) * (wr([x for x in a26 if x["kind"] == k]) if any(x["kind"] == k for x in a26) else 0) for k in kinds)
        o += ["", f"Winrate {100 * w25:.1f} % (2025) vs {100 * w26:.1f} % (2026), Δ {100 * (w25 - w26):+.1f} pp; of it the exit-kind mix (2025 shares × 2026 winrate per kind) {100 * mix:+.1f} pp, "
              f"within kinds {100 * (w25 - w26 - mix):+.1f} pp.", ""]
        for feat, bands, lab in (("hold_min", [(0, 2), (2, 10), (10, 60), (60, 240), (240, 1e9)], "hold min"), ("dist_bps", [(-1e9, 0), (0, 10), (10, 30), (30, 60), (60, 1e9)], "entry vs level bps"),
                                 ("lot2", None, "lot 2 filled (2026: only m06 / wa / fwd kept short-lots.csv)")):
            o += [f"### {nm}: by {lab}", "", "| band | 2025 n (share) | winrate | Σ · avg | stops | 2026 n (share) | winrate | Σ · avg | stops |", "|---|---|---|---|---|---|---|---|---|"]
            bl = [("0", "0"), ("1", "1")] if bands is None else bands
            for a, b in bl:
                cells = []
                for xs0 in (a25, a26):
                    xs = [x for x in xs0 if (x[feat] == a if bands is None else a <= x[feat] < b)]
                    cells += [f"{len(xs)} ({100 * len(xs) / len(xs0):.1f} %)", f"{100 * sum(x['pnl'] > 0 for x in xs) / max(len(xs), 1):.0f} %",
                              f"{sum(x['pnl'] for x in xs):+.1f} · {sum(x['pnl'] for x in xs) / max(len(xs), 1):+.2f}", str(sum(x["kind"] == "stop" for x in xs))]
                o.append(f"| {a if bands is None else f'{a:g}…{b:g}'} | " + " | ".join(cells) + " |")
            o.append("")
        o += [f"### {nm}: rt exits by P&L sign (the breakeven band)", "", "| | 2025 | 2026 |", "|---|---|---|"]
        for lab, f in (("rt n", lambda xs: len(xs)), ("rt with pnl > 0", lambda xs: sum(x["pnl"] > 0 for x in xs)), ("rt in −1…0 $", lambda xs: sum(-1 <= x["pnl"] <= 0 for x in xs)),
                       ("rt < −1 $", lambda xs: sum(x["pnl"] < -1 for x in xs)), ("rt avg $", lambda xs: f"{sum(x['pnl'] for x in xs) / max(len(xs), 1):+.2f}")):
            o.append(f"| {lab} | {f([x for x in a25 if x['kind'] == 'rt'])} | {f([x for x in a26 if x['kind'] == 'rt'])} |")
        o.append("")
        o += [f"### {nm}: rt exits by the number of takes before the return", "", "| takes | 2025 n (share of rt) | winrate | avg $ | gross avg $ | 2026 n (share of rt) | winrate | avg $ | gross avg $ |", "|---|---|---|---|---|---|---|---|---|"]
        for t in sorted({x["takes"] for x in a25 + a26 if x["kind"] == "rt"}):
            cells = []
            for xs0 in (a25, a26):
                rt = [x for x in xs0 if x["kind"] == "rt"]
                xs = [x for x in rt if x["takes"] == t]
                cells += [f"{len(xs)} ({100 * len(xs) / len(rt):.1f} %)", f"{100 * sum(x['pnl'] > 0 for x in xs) / max(len(xs), 1):.0f} %",
                          f"{sum(x['pnl'] for x in xs) / max(len(xs), 1):+.2f}", f"{sum(x['gross'] for x in xs) / max(len(xs), 1):+.2f}"]
            o.append(f"| {t} | " + " | ".join(cells) + " |")
        o.append("")
        o += [f"### {nm}: winrate per month and exit mix", "", "| month | n | winrate | rt % | trail % | stop % | other % | median hold min |", "|---|---|---|---|---|---|---|---|"]
        for xs0 in (a25, a26):
            for m in sorted({x["m"] for x in xs0}):
                xs = [x for x in xs0 if x["m"] == m]
                sh = lambda k: 100 * sum(x["kind"] == k for x in xs) / len(xs)  # noqa: E731
                o.append(f"| {m} | {len(xs)} | {100 * wr(xs):.0f} % | {sh('rt'):.0f} | {sh('trail'):.0f} | {sh('stop'):.0f} | {100 - sh('rt') - sh('trail') - sh('stop'):.0f} | {med(xs, 'hold_min'):.1f} |")
        o.append("")
    open(out, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print(f"{out}: {len(o)} lines")


if __name__ == "__main__":
    {"join": join, "report": report}[sys.argv[1]](*sys.argv[2:])
