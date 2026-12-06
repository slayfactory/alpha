#!/usr/bin/env python3
"""TK-911 (SP7, SP1; prereg PS-1184): spot hypotheses of P-42 on the K0N / K5N trades of 2025 + 2026 (the TK-908 trade set).

  python3 spot.py trades <out.csv>                         TK-908 trades.csv + spot pair, «listed at signal time», abs signal minute
  python3 spot.py store <klines dir> <store dir> <jobs> <out.csv of trades>   spot `.m42` store (named by the FUTURES symbol, native spot prices)
                                                           from the TK-907 klines zips (open time µs → ms); only coins traded with a listed pair
  python3 spot.py gate <klines dir> <store dir> <rust store dir>   gate GS: the Python store = Rust `bars-add` on the ms days (12.2024)
  python3 spot.py syms <trades.csv> <dir>                  per window: listed-spot traded coins (+ .t0, .end) for bars-ref / levels-dump
  python3 spot.py join <trades.csv> <lvdir> <out.csv>      SPOT(X) flags (X = 10 / 25 / 50 bps) + «spot no data» (no spot bar in the 24 h before t)
  python3 spot.py report <joined.csv> <out.md> [months-done YYYY-MM]   SP7 + SP1 tables and the PS-1184 «differs» rule

Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; the МПП / МПУ columns are TK-908's (PS-1181).
"""
import collections
import csv
import datetime as dt
import math
import os
import sys
import zipfile
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import bars42 as B  # noqa: E402
import nested as N  # noqa: E402

MAP, FILES = "/data/spot/list/map.tsv", "/data/spot/list/files.tsv"
T908 = "/data/tk908/trades.csv"
XS = [10, 25, 50]
PRIMARY = 25
D = 1440


def spot_map():
    mp = {}
    for line in open(MAP):
        f, s, how = line.rstrip("\n").split("\t")
        if s != "-":
            mp[f] = (s, 1000 if how == "prefix" else 1)
    return mp


def cmd_trades(out):
    mp = spot_map()
    days = collections.defaultdict(set)
    for line in open(FILES):
        k, p, d = line.split("\t")[:3]
        if k == "aggTrades":
            days[p].add(d)
    x908 = {(r["year"], r["w"], r["cell"], r["sym"], r["sig_min"]): r for r in csv.DictReader(open(T908))}
    rows, seen = [], set()
    for year, w, t0, lo, hi, d, _ in N.windows():
        base = N.ms(t0)
        for cell in N.CELLS:
            for r, day in N.trades_of(d, cell, base, lo, hi, w):
                k = (year, w, cell, r["sym"], r["sig_min"])
                x = dict(x908[k])
                seen.add(k)
                sig = base + int(r["sig_ms"])
                sp, mult = mp.get(r["sym"], ("-", 1))
                x.update(t0=t0, entry_min=r["entry_min"], sig_abs=sig, ext_abs=base + int(r["exit_ms"]), spot=sp, mult=mult, listed=int(sp != "-" and N.day_of(sig) in days[sp]))
                rows.append(x)
    assert len(seen) == len(x908), (len(seen), len(x908))
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    print("trades", len(rows), "listed", sum(r["listed"] for r in rows))


# ---------------------------------------------------------------- spot store

def dec(s, digits):
    """= data::parse_dec: truncate the fraction to `digits`, pad with zeros."""
    neg = s.startswith("-")
    s = s[1:] if neg else s
    ip, _, fr = s.partition(".")
    v = int(ip or "0") * 10 ** digits + int((fr[:digits]).ljust(digits, "0"))
    return -v if neg else v


def parse_zip(path):
    """{abs_day: int64 (5, 1440)} of one daily klines zip (open time ms or µs)."""
    with zipfile.ZipFile(path) as z:
        buf = z.read(z.namelist()[0]).decode()
    out = {}
    for line in buf.split("\n"):
        line = line.rstrip("\r")
        if not line or not line[0].isdigit():
            continue
        f = line.split(",")
        ot = int(f[0])
        if ot >= 10 ** 14:  # µs (Binance spot from 01.01.2025)
            ot //= 1000
        m = ot // 60000
        d, i = m // D, m % D
        blk = out.get(d)
        if blk is None:
            blk = out[d] = np.zeros((5, D), np.int64)
        blk[0, i], blk[1, i], blk[2, i], blk[3, i], blk[4, i] = dec(f[1], 8), dec(f[2], 8), dec(f[3], 8), dec(f[4], 8), dec(f[7], 5)
    return out


def build_one(job):
    fut, spot, kdir, store = job
    src = f"{kdir}/{spot}"
    days = {}
    for fn in sorted(os.listdir(src)) if os.path.isdir(src) else []:
        if fn.endswith(".zip"):
            for d, blk in parse_zip(f"{src}/{fn}").items():
                if blk[0].any():
                    assert d not in days, f"{spot} day {d} twice"
                    days[d] = blk
    if not days:
        return fut, 0
    chunks = [(d, B.encode_day(days[d], 3)) for d in sorted(days)]
    p = f"{store}/{fut}.m42"
    with open(p + ".tmp", "wb") as f:
        f.write(B.store_bytes(chunks, []))
    os.replace(p + ".tmp", p)
    return fut, len(chunks)


def cmd_store(kdir, store, jobs, trades):
    os.makedirs(store, exist_ok=True)
    need = sorted({(r["sym"], r["spot"]) for r in csv.DictReader(open(trades)) if r["listed"] == "1"})
    with Pool(int(jobs)) as p:
        n = 0
        for fut, k in p.imap_unordered(build_one, [(f, s, kdir, store) for f, s in need]):
            n += k
    print("store coins", len(need), "days", n)


def cmd_gate(kdir, store, rust):
    """Every day the Rust bars-add put into <rust>/<SPOT>.m42 decodes equal to the Python store's day (spot pairs named as futures)."""
    rev = {s: f for f, (s, _) in spot_map().items()}
    n = bad = 0
    for fn in sorted(os.listdir(rust)):
        if not fn.endswith(".m42"):
            continue
        spot = fn[:-4]
        fut = rev.get(spot)
        if fut is None or not os.path.exists(f"{store}/{fut}.m42"):
            continue
        rb, rdays, _ = B.read_store(f"{rust}/{fn}")
        pb, pdays, _ = B.read_store(f"{store}/{fut}.m42")
        pd = {d: (o, ln) for d, o, ln in pdays}
        for d, o, ln in rdays:
            n += 1
            if d not in pd or not (B.decode_day(rb[o:o + ln]) == B.decode_day(pb[pd[d][0]:pd[d][0] + pd[d][1]])).all():
                bad += 1
    print(f"gate GS: {n} coin-days compared, {bad} differ")
    sys.exit(1 if bad or not n else 0)


def cmd_syms(trades, out):
    os.makedirs(out, exist_ok=True)
    win = {}
    for r in csv.DictReader(open(trades)):
        if r["listed"] == "1":
            win.setdefault(r["w"], (r["t0"], set()))[1].add(r["sym"])
    hi = {w: h for _, w, _, _, h, _, _ in N.windows()}
    for w, (t0, s) in win.items():
        open(f"{out}/{w}.t0", "w").write(t0)
        open(f"{out}/{w}.end", "w").write((dt.date.fromisoformat(hi[w]) + dt.timedelta(days=1)).isoformat())
        open(f"{out}/{w}.syms", "w").write(",".join(sorted(s)))
        print(w, len(s))


# ---------------------------------------------------------------- join

def cmd_join(trades, lvdir, out):
    rows = list(csv.DictReader(open(trades)))
    memo, dumps = {}, {}
    for r in rows:
        r.update({f"sp{x}": "" for x in XS}, sp_nodata="")
        if r["listed"] != "1":
            continue
        w, t = r["w"], int(r["sig_min"])
        if w not in dumps:
            p = f"{lvdir}/{w}/s30s.csv"
            dumps[w] = N.load_dump(p) if os.path.exists(p) else None
        if dumps[w] is None:
            continue
        cache = f"{lvdir}/{w}/cache"
        key = (w, r["sym"])
        if key not in memo:
            f = f"{cache}/{r['sym']}.b42"
            memo[key] = B.load_full(f)[1][0] if os.path.exists(f) else None
        o = memo[key]
        if o is None or not o[max(t - 1440, 0):t].any():
            r["sp_nodata"] = 1
            continue
        L = int(r["lvl_px"])
        ps = [p * int(r["mult"]) for p in N.alive_px(dumps[w].get(r["sym"], []), t)]
        for x in XS:
            r[f"sp{x}"] = int(any(abs(p / L - 1) <= x / 1e4 for p in ps))
        r["sp_nodata"] = 0
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    c = collections.Counter((r["year"], r["cell"], str(r["listed"]), str(r["sp_nodata"]), str(r[f"sp{PRIMARY}"])) for r in rows)
    for k in sorted(c):
        print(k, c[k])


# ---------------------------------------------------------------- klines features (PS-1185)

FEATS = ["sp12_7d", "sp12_24h", "sp12_15m", "sp16", "sp18a", "sp18b", "sp14b", "sp14a", "sp17_30", "sp17_90"]


def cmd_feat(joined, lvdir, out):
    rows = list(csv.DictReader(open(joined)))
    first = {}
    for line in open(FILES):
        k, p, d = line.split("\t")[:3]
        if k == "aggTrades" and (p not in first or d < first[p]):
            first[p] = d
    fcache = {w: c for _, w, _, _, _, _, c in N.windows()}
    fm_, sm_ = {}, {}
    for r in rows:
        r.update({f: "" for f in FEATS})
        if r["listed"] != "1":
            continue
        sday = N.day_of(int(r["sig_abs"]))
        fd = first[r["spot"]]
        old = fd <= "2024-12-12"
        age = (dt.date.fromisoformat(sday) - dt.date.fromisoformat(fd)).days
        r["sp17_30"], r["sp17_90"] = int(not old and age <= 30), int(not old and age <= 90)
        if r["sp_nodata"] != "0":
            continue
        w, t, e, mult, L = r["w"], int(r["sig_min"]), int(r["entry_min"]), int(r["mult"]), int(r["lvl_px"])
        k = (w, r["sym"])
        if k not in sm_:
            sm_[k] = B.load_full(f"{lvdir}/{w}/cache/{r['sym']}.b42")[1]
            fm_[k] = B.load_full(f"{fcache[w]}/{r['sym']}.b42")[1]
        S, F = sm_[k], fm_[k]
        a = max(t - 1440, 0)
        r["sp16"] = S[4, a:t].sum() / 1e5
        for nm, h in (("sp12_7d", 10080), ("sp12_24h", 1440), ("sp12_15m", 15)):  # PS-1188: spot $ / futures $, closed minutes [t − h, t)
            a = max(t - h, 0)
            fq = F[4, a:t].sum()
            r[nm] = S[4, a:t].sum() / fq if fq > 0 else ""
        sc = S[3, :t]
        live = np.nonzero(sc)[0]
        c1 = sc[live[-1]] if len(live) else 0
        if c1 and t - 1441 >= 0:
            prev = np.nonzero(sc[:t - 1440])[0]
            if len(prev):
                r["sp18a"] = c1 / sc[prev[-1]] - 1
        lo7 = S[2, max(t - 10080, 0):t]
        lo7 = lo7[lo7 > 0]
        if c1 and len(lo7):
            r["sp18b"] = c1 / lo7.min() - 1
        m = [i for i in range(max(t - 60, 0), t) if S[3, i] > 0 and F[3, i] > 0]
        if m and c1:
            b = np.mean([S[3, i] * mult / F[3, i] for i in m])
            Ls = L * b
            r["sp14b"] = int(c1 * mult < Ls)
            if e < S.shape[1] and S[3, e] > 0:
                r["sp14a"] = int(S[3, e] * mult < Ls)
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    for fn in FEATS:
        print(fn, sum(r[fn] != "" for r in rows))


# ---------------------------------------------------------------- report

SPAN = N.SPAN


def gap(xs, year):
    a, b = SPAN[year]
    daily = collections.Counter()
    for x in xs:
        daily[x["day"]] += x["pnl"]
    n = (dt.date.fromisoformat(b) - dt.date.fromisoformat(a)).days + 1
    eq = np.cumsum([daily.get((dt.date.fromisoformat(a) + dt.timedelta(days=i)).isoformat(), 0.0) for i in range(n)])
    best = last = -1
    peak = 0.0
    for i, v in enumerate(eq):
        if v > peak + 1e-9:
            best, last, peak = max(best, i - last - 1), i, v
    return max(best, n - 1 - last)


def summ(xs, year):
    n = len(xs)
    if not n:
        return "| 0 | – | – | – | – | – | – |"
    s = sum(x["pnl"] for x in xs)
    sh, dd = N.sharpe_dd(xs, *SPAN[year])
    return (f"| {n} | {N.pct(sum(x['pnl'] > 0 for x in xs), n)} | {N.fm(s)} ({N.pct(s, 500)}) | {sh:.2f}".replace(".", ",")
            + f" | {N.fm(dd).lstrip('+')} ({N.pct(dd, 500)}) | {gap(xs, year)} | {N.fm(s / n, 2)} |")


def boot_mean(g, r, seed=911, n=2000):
    """Δ mean $ per trade (g − r), day-block bootstrap over the year's trade days, 90 % interval."""
    days = sorted({x["day"] for x in g + r})
    di = {d: i for i, d in enumerate(days)}
    gs, rs = collections.defaultdict(list), collections.defaultdict(list)
    for x in g:
        gs[di[x["day"]]].append(x["pnl"])
    for x in r:
        rs[di[x["day"]]].append(x["pnl"])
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


CUTS = {}
TER = ["sp12_7d", "sp12_24h", "sp12_15m", "sp16", "sp18a", "sp18b", "sp3", "sp4", "sp8", "sp9", "sp11", "sp13"]   # terciles (PS-1185 / PS-1186)
FLAG = ["sp14b", "sp14a", "sp17_30", "sp17_90", "sp10p"]  # sp10p = SP10 large print (tick); sp10 = SP1 X = 10 bp
CAT = {"sp2": ["spot first", "together", "futures first", "neither"], "sp15": ["follows", "lags", "futures flat"]}
NUM = TER + FLAG + ["sp2_lag", "sp3_60", "sp9_1", "sp15_r10", "sp15_r30", "sp15_r60"]


def defined(v):
    return v == v and v != ""


def groups_of(rows, split):
    uni = lambda r: r["listed"] == 1 and r["sp_nodata"] == 0  # noqa: E731
    fn = split.split("-")[0].split("=")[0]
    if fn in TER:
        tt = split.split("-")[1]
        lo, hi = CUTS[fn]
        inb = {"T1": lambda v: v < lo, "T2": lambda v: lo <= v < hi, "T3": lambda v: v >= hi}[tt]
        ok = lambda r: uni(r) and defined(r[fn])  # noqa: E731
        return [(f"{split} in", lambda r: ok(r) and inb(r[fn])), (f"{split} rest", lambda r: ok(r) and not inb(r[fn]))]
    if fn in FLAG:
        base = (lambda r: r["listed"] == 1) if fn.startswith("sp17") else uni
        return [(f"{split} = 1", lambda r: base(r) and r[fn] == 1), (f"{split} = 0", lambda r: base(r) and r[fn] == 0)]
    if fn in CAT:
        val = split.split("=", 1)[1]
        ok = lambda r: uni(r) and r.get(fn, "") != ""  # noqa: E731
        return [(f"{split}", lambda r: ok(r) and r[fn] == val), (f"{fn} other", lambda r: ok(r) and r[fn] != val)]
    if split == "SP7":
        return [("S spot pair listed", lambda x: x["listed"] == 1), ("F futures-only", lambda x: x["listed"] == 0)]
    x = int(split.split("-")[1])
    ok = lambda r: r["listed"] == 1 and r["sp_nodata"] == 0  # noqa: E731
    return [(f"Y spot level ≤ {x} bp", lambda r: ok(r) and r[f"sp{x}"] == 1), (f"N no spot level ≤ {x} bp", lambda r: ok(r) and r[f"sp{x}"] == 0),
            ("F futures-only", lambda r: r["listed"] == 0), ("spot no data", lambda r: r["listed"] == 1 and r["sp_nodata"] == 1)]


def verdict(rows, split):
    """PS-1184 rule on the first two groups: per (cell, year) the Δ mean $ with its interval and the stop shares."""
    (ng, fg), (nr, fr) = groups_of(rows, split)[:2]
    res = {}
    for c in N.CELLS:
        for y in ("2025", "2026"):
            xs = [x for x in rows if x["cell"] == c and x["year"] == y]
            g, r = [x for x in xs if fg(x)], [x for x in xs if fr(x)]
            if not g or not r:
                res[(c, y)] = None
                continue
            dm = np.mean([x["pnl"] for x in g]) - np.mean([x["pnl"] for x in r])
            lo, hi = boot_mean(g, r)
            sg, sr = sum(x["kind"] == "stop" for x in g) / len(g), sum(x["kind"] == "stop" for x in r) / len(r)
            ns = sum(x["kind"] == "stop" for x in xs)
            res[(c, y)] = dict(ng=len(g), nr=len(r), dm=dm, lo=lo, hi=hi, sg=sg, sr=sr,
                               g_trade=len(g) / len(xs), g_stop=sum(x["kind"] == "stop" for x in g) / ns if ns else float("nan"))
    k = [res.get(("cn", y)) for y in ("2025", "2026")]
    q = [res.get(("c5n", y)) for y in ("2025", "2026")]
    if None in k or None in q:
        return res, "no data"
    if min(min(v["ng"], v["nr"]) for v in k) < 30:
        return res, "проверка слепа (< 30 trades in a group)"
    sgn = lambda v: np.sign(v["dm"])  # noqa: E731
    a = sgn(k[0]) == sgn(k[1]) == sgn(q[0]) == sgn(q[1]) and all(v["lo"] > 0 or v["hi"] < 0 for v in k)
    ds = [v["sg"] - v["sr"] for v in k]
    dq = [v["sg"] - v["sr"] for v in q]
    # the group with the higher stop share is the one a skip would remove: its share of the stops / its share of the trades
    enr = all(((1 - v["g_stop"]) / (1 - v["g_trade"]) if d < 0 else v["g_stop"] / v["g_trade"]) >= 1.3 for v, d in zip(k, ds))
    b = all(abs(d) >= 0.03 for d in ds) and np.sign(ds[0]) == np.sign(ds[1]) == np.sign(dq[0]) == np.sign(dq[1]) and enr
    return res, ("differs (a)" if a else "") + (" differs (b)" if b else "") if (a or b) else "does not differ"


def cmd_report(inp, out, done=None):
    rows = list(csv.DictReader(open(inp)))
    for r in rows:
        for k in ("pnl", "natr", "mfe_tr", "mae_tr", "mfe4", "mae_save", "saved", "post"):
            r[k] = float(r[k])
        r["listed"] = int(r["listed"])
        r["sp_nodata"] = int(r["sp_nodata"]) if r.get("sp_nodata", "") != "" else -1
        for x in XS:
            r[f"sp{x}"] = int(r[f"sp{x}"]) if r.get(f"sp{x}", "") != "" else -1
        for fn in NUM:
            v = r.get(fn, "")
            r[fn] = float(v) if v != "" else float("nan")
    if done:
        rows = [r for r in rows if r["day"][:7] <= done]
    splits = ["SP7"] + [f"SP1-{x}" for x in XS]
    first = [f"{fn}-T{i}" for fn in ("sp12_7d", "sp12_24h", "sp12_15m") for i in (1, 2, 3)]
    for fn in TER:
        h1 = (lambda r: r["day"] <= "2025-06-30") if fn.startswith("sp12") else (lambda r: True)  # PS-1188: SP12 cuts frozen on K0N 01.01–30.06.2025
        v = np.array([r[fn] for r in rows if r["cell"] == "cn" and r["listed"] == 1 and r["sp_nodata"] == 0 and defined(r[fn]) and h1(r)])
        if len(v):
            CUTS[fn] = tuple(np.percentile(v, [100 / 3, 200 / 3]))
            splits += [f"{fn}-T{i}" for i in (1, 2, 3)]
    splits += [fn for fn in FLAG if any(defined(r[fn]) for r in rows)]
    for fn, vals in CAT.items():
        if any(r.get(fn, "") != "" for r in rows):
            splits += [f"{fn}={v}" for v in vals]
    splits = [x for x in splits if x in first] + [x for x in splits if x not in first]  # owner's ratio first (PS-1188)
    print("cuts", {k: tuple(round(float(c), 6) for c in v) for k, v in CUTS.items()})
    o = []
    p = o.append
    p("# TK-911 tables (SP7, SP1; prereg PS-1184) — найдено на этих данных\n")
    p("Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L; Sharpe by day over all calendar days; dd by daily closes; gap = longest days between new highs. "
      "МПП / МПУ as TK-908 (PS-1181): MFE_4h in NATR, MAE_tr in %, stops saved to take 1 by a 3 % stop."
      + (f" **Partial: entry months ≤ {done} only.**" if done else "") + "\n")
    p("Tercile cuts (pooled K0N universe): " + "; ".join(f"{k} {a:.4g} / {b:.4g}" for k, (a, b) in CUTS.items()) + "\n")
    p("| split | rule PS-1184 / 1185 / 1186 |\n|---|---|")
    for split in splits:
        p(f"| {split} | {verdict(rows, split)[1]} |")
    p("")
    for split in splits:
        G = groups_of(rows, split)
        res, v = verdict(rows, split)
        p(f"## {split}\n")
        p(f"**Rule PS-1184: {v}.**\n")
        p("| base | year | group A n | rest n | Δ mean $ / trade [90 %] | stop share A / rest |")
        p("|---|---|---|---|---|---|")
        for (c, y), q in sorted(res.items()):
            if q:
                p(f"| {c} | {y} | {q['ng']} | {q['nr']} | {N.fm(q['dm'], 2)} [{N.fm(q['lo'], 2)}; {N.fm(q['hi'], 2)}] | {N.pct(q['sg'], 1)} / {N.pct(q['sr'], 1)} |")
        p("\n| base | year | group | trades | winrate | Σ $ (% of 500 $) | Sharpe | dd $ (%) | gap d | mean $ |")
        p("|---|---|---|---|---|---|---|---|---|---|")
        for c in N.CELLS:
            for y in ("2025", "2026"):
                xs = [x for x in rows if x["cell"] == c and x["year"] == y]
                p(f"| {c} | {y} | all " + summ(xs, y))
                for nm, f in G:
                    p(f"| {c} | {y} | {nm} " + summ([x for x in xs if f(x)], y))
        p("\n| base | year | group | wins n · Σ · avg | non-stop losses | stops |")
        p("|---|---|---|---|---|---|")
        for c in N.CELLS:
            for y in ("2025", "2026"):
                xs = [x for x in rows if x["cell"] == c and x["year"] == y]
                for nm, f in G:
                    p(f"| {c} | {y} | {nm} | {N.wls([x for x in xs if f(x)])} |")
        p("\n| base | year | group | n | MFE_4h NATR | ≥ 5 | ≥ 7 | ≥ 10 | beyond 5 | MAE_tr | stop share | stops saved by 3 % | rt then ≥ 2 NATR |")
        p("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for c in N.CELLS:
            for y in ("2025", "2026"):
                xs = [x for x in rows if x["cell"] == c and x["year"] == y]
                for nm, f in G:
                    p(f"| {c} | {y} | {nm} | " + " | ".join(N.exc([x for x in xs if f(x)])) + " |")
        p("\n### Months (trades | winrate | Σ $ | % of 500 $ | Sharpe | stops n · Σ $)\n")
        for c in N.CELLS:
            for y in ("2025", "2026"):
                xs = [x for x in rows if x["cell"] == c and x["year"] == y]
                gs = [(nm, [x for x in xs if f(x)]) for nm, f in G[:2]]
                p(f"**{c} {y}** — {gs[0][0]} ‖ {gs[1][0]}\n")
                p("| mo | A trades | A win | A Σ $ | A % | A Sharpe | A stops | B trades | B win | B Σ $ | B % | B Sharpe | B stops |")
                p("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
                for la, lb in zip(N.month_rows(gs[0][1], y), N.month_rows(gs[1][1], y)):
                    p(f"| {la} | {lb.split(' | ', 1)[1]} |")
                p("")
    open(out, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print("ok", out)


if __name__ == "__main__":
    a = sys.argv
    {"trades": lambda: cmd_trades(a[2]), "store": lambda: cmd_store(a[2], a[3], a[4], a[5]), "gate": lambda: cmd_gate(a[2], a[3], a[4]),
     "syms": lambda: cmd_syms(a[2], a[3]), "feat": lambda: cmd_feat(a[2], a[3], a[4]), "join": lambda: cmd_join(a[2], a[3], a[4]),
     "report": lambda: cmd_report(a[2], a[3], a[4] if len(a) > 4 else None)}[a[1]]()
