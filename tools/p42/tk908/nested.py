#!/usr/bin/env python3
"""TK-908 (H16): trades of K0N / K5N with a big higher-timeframe setup below («нижний крутой большой сетап») — dissection only, definition PS-1181.

  python3 nested.py syms <dir>                 per window: the traded coins of cn + c5n → <dir>/<w>.syms (comma list) + <dir>/<w>.t0 (P42_T0, YYYY-MM-DD) for `breakout levels-dump`
  python3 nested.py join <lvdir> <out.csv>     one row per trade (cn, c5n; 2025 + 2026): flags from the level dumps, excursions from the window minute cache
  python3 nested.py report <in.csv> <out.md>   month tables, wins / non-stop losses / stops, МПП / МПУ by flag, the relevance rule of PS-1181

Level dumps (`run.sh`): <lvdir>/<w>/<name>.csv, names g30s / g30l (cell keys; g30s = gate G1 + the cascade flag), b4s / b4l (tf 240, short / long side), b4ds / b4dl (tf 240, d 2,0),
w4s / w4l (tf 240, tau 1,0, l_days 14), w2s / w2l (tf 120, tau 0,5, l_days 14) — PS-1181 + amendment PS-1183.
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; months by entry day (UTC), owned entry days as TK-906 causes.py.
"""
import bisect
import collections
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
CELLS = ["cn", "c5n"]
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
       "wc": "/data/p42-tk621/wc/cache", "n1": "/data/p42-tk621/n1/cache", "fwd": "/data/tk908/fwd-cache"}
DUMPS = ["b4s", "b4l", "b4ds", "b4dl", "w4s", "w4l", "w2s", "w2l", "g30s", "g30l"]  # PS-1183 adds w4 / w2 / the own 30-min detector (cascade, descriptive)
XS = [2, 4, 8]
NEAR = 0.002  # 0,2 %: SAME band and the minimum gap of INTO / AWAY
H = 240       # minutes of the fixed horizon
STOP = 0.025  # the base stop per lot from entry
WIDE = 0.03   # owner cap per lot


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def windows():
    for w, t0, lo, hi in W25:
        yield "2025", w, t0, lo, hi, f"/data/tk904/run/hist/{w}", f"/data/tk904/w/{w}/cache"
    for w, t0, lo, hi in W26:
        d = "/data/tk903/run/fwd" if w == "fwd" else f"/data/tk903/run/hist/{w}"
        yield "2026", w, t0, lo, hi, d, C26[w]


def trades_of(d, cell, base, lo, hi, w):
    for r in csv.DictReader(open(f"{d}/{cell}/short-trades.csv")):
        ent = base + int(r["entry_ms"])
        day = day_of(ent)
        if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
            continue
        yield r, day


def cmd_syms(out):
    os.makedirs(out, exist_ok=True)
    for _, w, t0, lo, hi, d, _ in windows():
        open(f"{out}/{w}.t0", "w").write(t0)
        s = set()
        for cell in CELLS:
            s |= {r["sym"] for r, _ in trades_of(d, cell, ms(t0), lo, hi, w)}
        open(f"{out}/{w}.syms", "w").write(",".join(sorted(s)))
        print(w, len(s))


def load_dump(p):
    """sym → list of (born, end, [(from, px)])."""
    lv = collections.defaultdict(dict)
    for r in csv.DictReader(open(p)):
        k = int(r["lv"])
        e = lv[r["sym"]].setdefault(k, [int(r["born"]), int(r["end"]), []])
        e[2].append((int(r["from"]), int(r["px_e8"])))
    return {s: list(v.values()) for s, v in lv.items()}


def alive_px(levels, t):
    out = []
    for born, end, segs in levels:
        if born <= t < end:
            k = bisect.bisect_right([f for f, _ in segs], t)
            out.append(segs[max(k - 1, 0)][1])
    return out


def bars(cache, sym, memo):
    if sym not in memo:
        import bars42
        _, m, _ = bars42.load_full(f"{cache}/{sym}.b42")
        o, h, l = m[0], m[1], m[2]
        ok = o != 0
        memo[sym] = (np.where(ok, h, -1).astype(np.int64), np.where(ok, l, np.iinfo(np.int64).max).astype(np.int64))
    return memo[sym]


def excursions(hi, lo, e_min, x_min, epx, natr):
    """MFE / MAE (fractions of entry) — minutes strictly after the entry minute (PS-1181)."""
    n = len(hi)
    a, b = e_min + 1, min(x_min, n - 1)
    hs, ls = hi[a:b + 1], lo[a:b + 1]
    mfe_tr = (epx - ls.min()) / epx if b >= a and ls.min() < np.iinfo(np.int64).max else 0.0
    mae_tr = (hs.max() - epx) / epx if b >= a and hs.max() > 0 else 0.0
    h4, l4 = hi[a:min(e_min + H, n - 1) + 1], lo[a:min(e_min + H, n - 1) + 1]
    stop_px = epx * (1 + STOP)
    hit = np.nonzero(h4 >= stop_px)[0]
    cut = hit[0] if len(hit) else len(h4)  # the stop minute's low still counts (worst-case order inside the minute is not resolved: minute resolution)
    l4c = l4[:cut + 1] if len(hit) else l4
    l4c = l4c[l4c < np.iinfo(np.int64).max]
    mfe4 = (epx - l4c.min()) / epx if len(l4c) else 0.0
    # stops: highest high until take 1 is reached or 240 min
    t1 = epx * (1 - natr)
    reach = np.nonzero(l4 <= t1)[0]
    upto = reach[0] if len(reach) else len(h4)
    hh = h4[:upto + 1] if len(reach) else h4
    hh = hh[hh > 0]
    mae_save = (hh.max() - epx) / epx if len(hh) else 0.0
    saved = bool(mae_save < WIDE and len(reach))
    # rt: after the exit, within 240 min of entry and before a 2,5 % stop: the low reaches ≥ 2 NATR below entry
    post = 0.0
    if x_min < e_min + H:
        hp, lp = hi[x_min + 1:min(e_min + H, n - 1) + 1], lo[x_min + 1:min(e_min + H, n - 1) + 1]
        hit2 = np.nonzero(hp >= stop_px)[0]
        lp = lp[:hit2[0] + 1] if len(hit2) else lp
        lp = lp[lp < np.iinfo(np.int64).max]
        post = (epx - lp.min()) / epx if len(lp) else 0.0
    return mfe_tr, mae_tr, mfe4, mae_save, saved, post


def cmd_join(lvdir, out):
    cols = ["year", "w", "cell", "sym", "sig_min", "day", "kind", "pnl", "lvl_px", "epx", "natr", "g1"]
    for dmp in DUMPS:
        side_long = dmp.endswith("l")
        if side_long:
            cols += [f"{dmp}_away{x}" for x in XS]
        else:
            cols += [f"{dmp}_into{x}" for x in XS] + ([f"{dmp}_same"] if dmp != "g30s" else [])
    cols += ["mfe_tr", "mae_tr", "mfe4", "mae_save", "saved", "post"]
    rows, miss = [], collections.Counter()
    for year, w, t0, lo, hi_d, d, cache in windows():
        base = ms(t0)
        dumps = {n: load_dump(f"{lvdir}/{w}/{n}.csv") for n in DUMPS}
        memo = {}
        for cell in CELLS:
            lvl = {(r["sym"], r["sig_ms"]): int(r["px_e8"]) for r in csv.DictReader(open(f"{d}/{cell}/short-setup.csv")) if r["role"] == "level"}
            t1 = {}
            for r in csv.DictReader(open(f"{d}/{cell}/short-orders.csv")):
                if r["role"] == "take1" and r["event"] == "place" and r["lot"] == "0":
                    t1.setdefault((r["sym"], r["sig_ms"]), int(r["px_e8"]))
            for r, day in trades_of(d, cell, base, lo, hi_d, w):
                k = (r["sym"], r["sig_ms"])
                L, epx = lvl.get(k), int(r["entry_px_e8"])
                if L is None or k not in t1:
                    miss[(year, cell, "nolevel" if L is None else "notake")] += 1
                    continue
                natr = (epx - t1[k]) / epx
                t = int(r["sig_min"])
                g1 = int(L in alive_px(dumps["g30s"].get(r["sym"], []), t))
                x = dict(year=year, w=w, cell=cell, sym=r["sym"], sig_min=t, day=day, kind=r["kind"], pnl=5 * float(r["net"]), lvl_px=L, epx=epx, natr=natr, g1=g1)
                for dmp in DUMPS:
                    ps = alive_px(dumps[dmp].get(r["sym"], []), t)
                    if dmp.endswith("l"):
                        for xx in XS:
                            x[f"{dmp}_away{xx}"] = int(any(L * (1 + NEAR) < p <= L * (1 + xx / 100) for p in ps))
                    else:
                        for xx in XS:
                            x[f"{dmp}_into{xx}"] = int(any(L * (1 - xx / 100) <= p < L * (1 - NEAR) for p in ps))
                        if dmp != "g30s":  # the own 30-min detector always contains the trade's level
                            x[f"{dmp}_same"] = int(any(abs(p / L - 1) <= NEAR for p in ps))
                hb, lb = bars(cache, r["sym"], memo)
                mfe_tr, mae_tr, mfe4, mae_save, saved, post = excursions(hb, lb, int(r["entry_min"]), int(r["exit_min"]), epx, natr)
                x.update(mfe_tr=mfe_tr, mae_tr=mae_tr, mfe4=mfe4, mae_save=mae_save, saved=int(saved), post=post)
                rows.append(x)
        print(w, len(rows), flush=True)
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=cols)
        wr.writeheader()
        wr.writerows(rows)
    print("rows", len(rows), "missing", dict(miss))
    for year in ("2025", "2026"):
        for cell in CELLS:
            xs = [r for r in rows if r["year"] == year and r["cell"] == cell]
            print(f"G1 {year} {cell}: {sum(r['g1'] for r in xs)} of {len(xs)} trades have their level in the tf 30 dump")


# ---------------------------------------------------------------- report

def load(p):
    out = []
    for r in csv.DictReader(open(p)):
        for k, v in r.items():
            if k not in ("year", "w", "cell", "sym", "day", "kind"):
                r[k] = float(v)
        out.append(r)
    return out


def cls(x):
    return "stop" if x["kind"] == "stop" else "W" if x["pnl"] > 0 else "L"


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


def fm(v, d=1):
    s = f"{v:+,.{d}f}".replace(",", " ").replace(".", ",")
    return s


def pct(a, b):
    return f"{100 * a / b:.1f} %".replace(".", ",") if b else "–"


SPAN = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}


def month_rows(xs, year):
    out = []
    for mo in range(1, 13):
        a = f"{year}-{mo:02d}-01"
        b = (dt.date(int(year) + (mo == 12), mo % 12 + 1, 1) - dt.timedelta(days=1)).isoformat()
        b = min(b, SPAN[year][1])
        m = [x for x in xs if a <= x["day"] <= b]
        if not m:
            out.append(f"{mo:02d} | 0 | – | 0 | – | – | 0")
            continue
        s = sum(x["pnl"] for x in m)
        st = [x for x in m if x["kind"] == "stop"]
        sh, _ = sharpe_dd(m, a, b)
        out.append(f"{mo:02d} | {len(m)} | {pct(sum(x['pnl'] > 0 for x in m), len(m))} | {fm(s)} | {pct(s, 500)} | {sh:.2f}".replace(".", ",") + f" | {len(st)} · {fm(sum(x['pnl'] for x in st))}")
    return out


def wls(xs):
    parts = []
    for c, nm in (("W", "wins"), ("L", "non-stop losses"), ("stop", "stops")):
        g = [x["pnl"] for x in xs if cls(x) == c]
        parts.append(f"{len(g)} · {fm(sum(g))} · avg {fm(np.mean(g), 2) if g else '–'}")
    return " | ".join(parts)


def exc(xs):
    """МПП / МПУ columns of a set of trades."""
    n = len(xs)
    if not n:
        return ["0"] + ["–"] * 9
    m4 = np.array([x["mfe4"] / x["natr"] for x in xs])
    st = [x for x in xs if x["kind"] == "stop"]
    rt = [x for x in xs if x["kind"] == "rt"]
    rt_c = sum(x["post"] >= 2 * x["natr"] for x in rt)
    return [str(n), f"{m4.mean():.2f}".replace(".", ","), pct((m4 >= 5).sum(), n), pct((m4 >= 7).sum(), n), pct((m4 >= 10).sum(), n),
            f"{np.mean([max(v - 5, 0) for v in m4]):.2f}".replace(".", ","),
            f"{100 * np.mean([x['mae_tr'] for x in xs]):.2f} %".replace(".", ","),
            pct(len(st), n), f"{int(sum(x['saved'] for x in st))} of {len(st)} ({pct(sum(x['saved'] for x in st), len(st))}); <3 %: {sum(x['mae_save'] < WIDE for x in st)}",
            f"{rt_c} of {len(rt)} ({pct(rt_c, len(rt))})"]


def boot(g, r, seed=7, n=2000):
    """Δ mean MFE_4h (NATR), group − rest, day-block bootstrap over the year's days, 90 % interval."""
    days = sorted({x["day"] for x in g + r})
    di = {d: i for i, d in enumerate(days)}
    gs = collections.defaultdict(list)
    rs = collections.defaultdict(list)
    for x in g:
        gs[di[x["day"]]].append(x["mfe4"] / x["natr"])
    for x in r:
        rs[di[x["day"]]].append(x["mfe4"] / x["natr"])
    nd = len(days)
    blk = max(1, math.ceil(nd ** (1 / 3)))
    rng = np.random.default_rng(seed)
    out = []
    for _ in range(n):
        idx = []
        while len(idx) < nd:
            s0 = rng.integers(0, nd)
            idx.extend((s0 + j) % nd for j in range(blk))
        gv = [v for i in idx[:nd] for v in gs.get(i, [])]
        rv = [v for i in idx[:nd] for v in rs.get(i, [])]
        if gv and rv:
            out.append(np.mean(gv) - np.mean(rv))
    return np.percentile(out, 5), np.percentile(out, 95)


FLAGS = [f + s for d in ("b4", "b4d", "w4", "w2") for f, s in [(f"{d}s_into{x}", "") for x in XS] + [(f"{d}s_same", "")] + [(f"{d}l_away{x}", "") for x in XS]]
FLAGS += [f"g30s_into{x}" for x in XS] + [f"g30l_away{x}" for x in XS]
PRIMARY = "w4s_into4"  # PS-1183 (was b4s_into4 in PS-1181: blind, 0–2 trades)


def cmd_report(inp, out):
    rows = load(inp)
    o = []
    p = o.append
    p("# TK-908 tables (H16 nested setup, PS-1181)\n")
    p("Money = engine net × 5 (500 $ margin, lev 5, p = 3). NATR of a trade = (entry − take 1) / entry. MFE_4h — 240 min from entry, cut at the 2,5 % stop. Minute resolution.\n")
    p("## Group sizes (all flags)\n")
    p("| flag | " + " | ".join(f"{c} {y}" for y in ("2025", "2026") for c in CELLS) + " |")
    p("|---|" + "---|" * 4)
    for f in FLAGS:
        cells = []
        for y in ("2025", "2026"):
            for c in CELLS:
                xs = [x for x in rows if x["year"] == y and x["cell"] == c]
                cells.append(f"{int(sum(x[f] for x in xs))} of {len(xs)} ({pct(sum(x[f] for x in xs), len(xs))})")
        p(f"| {f} | " + " | ".join(cells) + " |")
    hdr = "| set | n | mean MFE_4h NATR | ≥ 5 NATR | ≥ 7 NATR | ≥ 10 NATR | mean beyond take 8 NATR | mean MAE_tr | stop rate | stops saved to take 1 by a 3 % stop | rt: ≥ 2 NATR after exit |"
    for c in CELLS:
        for y in ("2025", "2026"):
            xs = [x for x in rows if x["year"] == y and x["cell"] == c]
            p(f"\n## {c} {y}: МПП / МПУ by flag (group = flag 1, rest = flag 0)\n")
            p(hdr)
            p("|---|" + "---|" * 10)
            p("| all | " + " | ".join(exc(xs)) + " |")
            for f in FLAGS:
                g = [x for x in xs if x[f] == 1]
                r = [x for x in xs if x[f] == 0]
                p(f"| {f} = 1 | " + " | ".join(exc(g)) + " |")
                p(f"| {f} = 0 | " + " | ".join(exc(r)) + " |")
    p("\n## Primary group B4 INTO 4 %: months, wins / losses / stops\n")
    for c in CELLS:
        for y in ("2025", "2026"):
            xs = [x for x in rows if x["year"] == y and x["cell"] == c]
            for nm, sel in (("group", 1), ("rest", 0)):
                m = [x for x in xs if x[PRIMARY] == sel]
                sh, dd = sharpe_dd(m, *SPAN[y])
                s = sum(x["pnl"] for x in m)
                p(f"\n**{c} {y} {nm}**: {len(m)} trades, winrate {pct(sum(x['pnl'] > 0 for x in m), len(m))}, Σ {fm(s)} $ ({pct(s, 500)}), Sharpe {sh:.2f}, dd {fm(dd)} $; ".replace(".", ",", 1)
                  + f"wins / non-stop losses / stops: {wls(m)}\n")
                p("| month | trades | winrate | Σ $ | % of 500 $ | Sharpe | stops n · Σ |")
                p("|---|---|---|---|---|---|---|")
                for ln in month_rows(m, y):
                    p("| " + ln + " |")
    p("\n## Relevance rule (PS-1181)\n")
    p("| cell | year | group n | ≥ 7 NATR group − rest, pp | Δ mean MFE_4h NATR [90 % day-block] | stops saved group − rest, pp | (a) | (b) |")
    p("|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        for y in ("2025", "2026"):
            xs = [x for x in rows if x["year"] == y and x["cell"] == c]
            g = [x for x in xs if x[PRIMARY] == 1]
            r = [x for x in xs if x[PRIMARY] == 0]
            s7 = lambda z: 100 * np.mean([x["mfe4"] / x["natr"] >= 7 for x in z]) if z else float("nan")
            d7 = s7(g) - s7(r)
            dm = np.mean([x["mfe4"] / x["natr"] for x in g]) - np.mean([x["mfe4"] / x["natr"] for x in r]) if g else float("nan")
            lo_, hi_ = boot(g, r) if g else (float("nan"), float("nan"))
            sg = [x for x in g if x["kind"] == "stop"]
            sr = [x for x in r if x["kind"] == "stop"]
            sv = lambda z: 100 * np.mean([x["saved"] for x in z]) if z else float("nan")
            dsv = sv(sg) - sv(sr)
            a = len(g) >= 30 and d7 >= 5 and lo_ > 0
            b = len(g) >= 30 and dsv >= 10
            p(f"| {c} | {y} | {len(g)} (stops {len(sg)}) | {d7:+.1f} | {dm:+.2f} [{lo_:+.2f}; {hi_:+.2f}] | {dsv:+.1f} ({len(sg)} vs {len(sr)} stops) | {'yes' if a else 'no'} | {'yes' if b else 'no'} |".replace(".", ","))
    open(out, "w", encoding="utf-8").write("\n".join(o) + "\n")


if __name__ == "__main__":
    {"syms": lambda: cmd_syms(sys.argv[2]), "join": lambda: cmd_join(sys.argv[2], sys.argv[3]), "report": lambda: cmd_report(sys.argv[2], sys.argv[3])}[sys.argv[1]]()
