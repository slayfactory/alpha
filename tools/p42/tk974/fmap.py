#!/usr/bin/env python3
"""TK-974: the feature map — every tested P-42 bank row → the owner's four lines per year, from STORED trades only (В-213: no engine run, no recompute
of any signal; only short-trades.csv of stored engine cells and the stored TK-972 lever deltas are read).

  python3 fmap.py <map.jsonl> <out.json> <out.md>        (srv, stdlib)

map.jsonl: one line per bank row (TK-974 mapping): {"id", "pairs": [{"label", "base": {"roots", "cell"}, "var": {"roots", "cell"}, "src", "params_diff"}],
"lev972": [lever names of /data/tk972/lev.json], "none_why", "card_numbers", "check": {...}}.

Money and classes (TK-945 / TK-972): $ = engine net × 5 (500 $ margin, lev 5); stop = engine stop exit, small loss = non-stop ≤ 0 $, win > 0 $.
Month % unleveraged = month Σ $ ÷ 75 (3 slots × 500 $ notional, TK-972); Δ %/month of a year = Δ Σ $ of the year ÷ months covered ÷ 75.
The owner's four lines (09.12: «1 - меньше стопов 2 - меньше минусов 3 - только на хороших сделках, больше объёма 4 - больше плюсовых сделок»), variant − base:
  1 stops n · $, 2 small losses n · $,
  3 $ on good trades from size = engine pair: Σ (var $ − base $) over trades that are wins in BOTH cells (same coin, signal ± 60 s) — more $ on the same good trade;
    TK-972 flag lever: the extra ×1,5 part on winning trades (w_sz),
  4 winning trades n · $ = Δ wins $ − line 3 (engine pair) / wins at 1× (flag lever).
Windows: 2025 = y01…y12, 2026 = m01…m06, wa, wb, wc, n1, fwd; months ≤ 2026-11 (TK-972); a window counts only when both cells have it.
"""
import collections
import csv
import datetime as dt
import json
import os
import re
import sys

DAY = 86_400_000
T25 = {"y01": "2024-12-12", "y02": "2025-01-12", "y03": "2025-02-09", "y04": "2025-03-12", "y05": "2025-04-11", "y06": "2025-05-12", "y07": "2025-06-11",
       "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11"}
WIN = [(f"y{m:02d}", T25[f"y{m:02d}"], f"2025-{m:02d}-01", (dt.date(2025 + m // 12, m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat()) for m in range(1, 13)]
WIN += [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
        ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
        ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
        ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")]
FWD_FORCED_AFTER = "2026-12-03"
LAST_MONTH = "2026-11"
YEARS = ("2025", "2026")
LEV972 = "/data/tk972/lev.json"
LINES972 = {"K5N + e 0,25": ("/data/tk960/b3/run", "k5n_e25"), "K0N + e 0,25": ("/data/tk960/b2/run", "x_e25_cn")}
FLAG972 = ("×1,5 after a stop on the coin ≤ 90 d (L90)", "×1,5 coin rose over 3 days (S1)", "×1,5 repeat coin ≤ 30 d (R30)", "×1,5 S1 or R30",
           "×1,5 open interest rising (OI up)", "skip open interest falling (OI down)", "OI both: skip down + ×1,5 up (O3)", "premium P5 ×1,5 / ×0,5",
           "skip young coin ≤ 90 d after a small loss ≤ 7 d")   # TK-972 per-trade flag bookings; its engine-pair / transfer levers are BUILTIN engine pairs here


def _p(label, br, bc, vr, vc, src):
    return {"label": label, "base": {"roots": [br], "cell": bc}, "var": {"roots": [vr], "cell": vc}, "src": src, "params_diff": "the lever only (TK-960 / TK-929 cells)"}


# stored engine pairs of the TK-972 levers that are not flag bookings (exact pairs instead of lev.json transfers)
BUILTIN = {
    "H-214": [_p("e 0,25 on K5N", "/data/tk960/b1/run", "c5n", "/data/tk960/b3/run", "k5n_e25", "TK-960 b1 c5n → b3 k5n_e25"),
              _p("e 0,25 on K0N", "/data/tk960/b1/run", "cn", "/data/tk960/b2/run", "x_e25_cn", "TK-960 b1 cn → b2 x_e25_cn")],
    "H-212": [_p("overheated skip on K0N + e 0,25 (→ K5N + e)", "/data/tk960/b2/run", "x_e25_cn", "/data/tk960/b3/run", "k5n_e25", "TK-960 b2 x_e25_cn → b3 k5n_e25"),
              _p("overheated skip on K0N (→ K5N)", "/data/tk960/b1/run", "cn", "/data/tk960/b1/run", "c5n", "TK-960 b1 cn → c5n")],
    "H-232": [_p("far take + alt-bounce exit 2 % (Y2) on K5N (no e)", "/data/tk929/run", "c5n", "/data/tk929/run", "c5nY2", "TK-929 c5n → c5nY2"),
              _p("far take H10 on K5N (no e)", "/data/tk929/run", "c5n", "/data/tk929/run", "c5nh10", "TK-929 c5n → c5nh10"),
              _p("far take + alt-bounce exit 2 % (Y2) on K0N (no e)", "/data/tk929/run", "cn", "/data/tk929/run", "cnY2", "TK-929 cn → cnY2")],
}
MATCH_MS = 60_000
NOISE_USD = 30.0   # |Δ $| of a line over a year below this = «0» in the gain / payment reading (≈ 0,03 pp/month)


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def t0_of(wdir, w, default):
    try:
        return json.load(open(f"{wdir}/run-env.json"))["env"]["P42_T0"]
    except (OSError, KeyError, ValueError):
        return default


def norm_root(r):
    """a window placeholder written as y{01..12} / m{01..06} / {w} → {w}"""
    return re.sub(r"/[a-z]*\{[^}]*\}", "/{w}", r)


def cell_path(roots, w, cell):
    for r in map(norm_root, roots):
        cand = (r.replace("{w}", w) + "/" + cell,) if "{w}" in r else (f"{r}/{w}/{cell}", f"{r}/hist/{w}/{cell}")
        for p in cand:
            if os.path.exists(f"{p}/short-trades.csv"):
                return p
    return None


def load_win(p, w, t0, lo, hi):
    b, out = ms(t0_of(os.path.dirname(p), w, t0)), []
    for r in csv.DictReader(open(f"{p}/short-trades.csv")):
        ent = b + int(r["entry_ms"])
        d = day_of(ent)
        if not (lo <= d <= hi) or d[:7] > LAST_MONTH:
            continue
        if w == "fwd" and d > FWD_FORCED_AFTER and r["kind"] == "forced":
            continue
        pnl = float(r["net"]) * 5.0
        cl = "stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"
        out.append(dict(sym=r["sym"], sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), mo=d[:7], pnl=pnl, cl=cl))
    return out


def load_pair(base, var):
    """→ base rows, var rows, windows used, windows missing (only windows both cells have)"""
    br, vr, used, miss = [], [], [], []
    for w, t0, lo, hi in WIN:
        pb, pv = cell_path(base["roots"], w, base["cell"]), cell_path(var["roots"], w, var["cell"])
        if pb and pv:
            br += load_win(pb, w, t0, lo, hi)
            vr += load_win(pv, w, t0, lo, hi)
            used.append(w)
        else:
            miss.append(w)
    return br, vr, used, miss


def match_wins(br, vr):
    """Σ (var $ − base $) over trades that are wins in both cells: same coin, signal ± 60 s, one-to-one by nearest signal"""
    by = collections.defaultdict(list)
    for i, r in enumerate(vr):
        by[r["sym"]].append(i)
    used, d = set(), collections.defaultdict(float)
    for r in br:
        best = None
        for i in by.get(r["sym"], ()):
            if i in used:
                continue
            g = abs(vr[i]["sig"] - r["sig"])
            if g <= MATCH_MS and (best is None or g < best[0]):
                best = (g, i)
        if best:
            used.add(best[1])
            v = vr[best[1]]
            if r["cl"] == "win" and v["cl"] == "win":
                d[r["mo"][:4]] += v["pnl"] - r["pnl"]
    return d, len(used)


def gap_days(rows, y):
    """max days to a new P&L high inside the year (closed trades by exit, TK-663 method)"""
    y0, y1 = f"{y}-01-01", (f"{y}-11-30" if y == "2026" else f"{y}-12-31")
    rows = sorted((r for r in rows if r["mo"].startswith(y)), key=lambda r: r["ext"])
    cum = peak = 0.0
    last, gaps = ms(y0), []
    for r in rows:
        cum += r["pnl"]
        if cum > peak + 1e-9:
            gaps.append(r["ext"] - last)
            peak, last = cum, r["ext"]
    gaps.append(ms(y1) + DAY - last)
    return round(max(gaps) / DAY)


def year_stats(rows, y):
    rs = [r for r in rows if r["mo"].startswith(y)]
    s = dict(n=len(rs), usd=sum(r["pnl"] for r in rs))
    for c, k in (("stop", "st"), ("small", "sm"), ("win", "w")):
        x = [r["pnl"] for r in rs if r["cl"] == c]
        s[k + "_n"], s[k + "_usd"] = len(x), sum(x)
    return s


def month_usd(rows):
    m = collections.defaultdict(float)
    for r in rows:
        m[r["mo"]] += r["pnl"]
    return m


def weak_lift(mb, mv, months, y):
    """months of the year with base < 3 % → ≥ 3 % with the variant; Δ pp per weak month"""
    wk = [m for m in months if m.startswith(y) and mb.get(m, 0.0) / 75 < 3]
    lift = sum(1 for m in wk if mv.get(m, 0.0) / 75 >= 3)
    dpp = sum((mv.get(m, 0.0) - mb.get(m, 0.0)) / 75 for m in wk) / len(wk) if wk else None
    return lift, len(wk), dpp


def months_of(used):
    out = set()
    for w, t0, lo, hi in WIN:
        if w in used:
            d = dt.date.fromisoformat(lo)
            while d.isoformat() <= hi and d.isoformat()[:7] <= LAST_MONTH:
                out.add(d.isoformat()[:7])
                d += dt.timedelta(days=1)
    return sorted(out)


def pair_row(p):
    br, vr, used, miss = load_pair(p["base"], p["var"])
    if not used:
        return None, "no window present in both cells"
    l3, nmatch = match_wins(br, vr)
    mons = months_of(used)
    mb, mv = month_usd(br), month_usd(vr)
    out = dict(windows=" ".join(used), missing=" ".join(miss), matched=nmatch)
    for y in YEARS:
        my = [m for m in mons if m.startswith(y)]
        if not my:
            out[y] = None
            continue
        b, v = year_stats(br, y), year_stats(vr, y)
        lift, nweak, dpp = weak_lift(mb, mv, my, y)
        out[y] = dict(months=len(my), n0=b["n"], n1=v["n"], st_n=v["st_n"] - b["st_n"], st_usd=v["st_usd"] - b["st_usd"], sm_n=v["sm_n"] - b["sm_n"],
                      sm_usd=v["sm_usd"] - b["sm_usd"], sz_usd=l3.get(y, 0.0), w_n=v["w_n"] - b["w_n"], w_usd=v["w_usd"] - b["w_usd"] - l3.get(y, 0.0),
                      usd=v["usd"] - b["usd"], pct0=b["usd"] / len(my) / 75, pct=(v["usd"] - b["usd"]) / len(my) / 75, lift=lift, weak=nweak, dpp=dpp,
                      wr0=100.0 * b["w_n"] / b["n"] if b["n"] else None, wr1=100.0 * v["w_n"] / v["n"] if v["n"] else None,
                      gap0=gap_days(br, y), gap1=gap_days(vr, y), base_st=(b["st_n"], b["st_usd"]), base_sm=(b["sm_n"], b["sm_usd"]), base_w=(b["w_n"], b["w_usd"]))
    return out, None


_L972 = {}


def lev972_row(line, lever):
    if not _L972:
        _L972.update(json.load(open(LEV972)))
    x = _L972[line][lever]
    root, cell = LINES972[line]
    br, _, used, _ = load_pair({"roots": [root], "cell": cell}, {"roots": [root], "cell": cell})
    base_m = month_usd(br)
    d = x["d"]
    out = dict(windows=" ".join(used), missing="", matched=None, booking=x["kind"])
    for y in YEARS:
        my = [m for m in sorted(d) if m.startswith(y) and m <= LAST_MONTH]
        b = year_stats(br, y)
        s = {k: sum(d[m][k] for m in my) for k in ("usd", "st_n", "st_usd", "sm_n", "sm_usd", "w_n", "w_usd1", "w_sz")}
        mv = {m: base_m.get(m, 0.0) + d[m]["usd"] for m in my}
        lift, nweak, dpp = weak_lift(base_m, mv, my, y)
        out[y] = dict(months=len(my), n0=b["n"], n1=b["n"] + s["st_n"] + s["sm_n"] + s["w_n"], st_n=s["st_n"], st_usd=s["st_usd"], sm_n=s["sm_n"], sm_usd=s["sm_usd"], sz_usd=s["w_sz"], w_n=s["w_n"],
                      w_usd=s["w_usd1"], usd=s["usd"], pct0=b["usd"] / len(my) / 75, pct=s["usd"] / len(my) / 75, lift=lift, weak=nweak, dpp=dpp,
                      wr0=100.0 * b["w_n"] / b["n"] if b["n"] else None, wr1=None, gap0=gap_days(br, y),
                      gap1=x["score"].get("gap_d", {}).get(y), base_st=(b["st_n"], b["st_usd"]), base_sm=(b["sm_n"], b["sm_usd"]), base_w=(b["w_n"], b["w_usd"]))
    return out


LINE_RU = {"st": "стопы", "sm": "мелкие минусы", "sz": "объём на хороших", "w": "плюсовые сделки"}
LINE_NO = {"st": "1", "sm": "2", "sz": "3", "w": "4"}


def paid(r):
    """gain → payment over both years: a line «gains» when its Δ $ (as the line's effect on P&L) ≥ +NOISE in the 2 years summed, «pays» when ≤ −NOISE"""
    ys = [r[y] for y in YEARS if r.get(y)]
    tot = {k: sum(y[k + "_usd"] for y in ys) for k in ("st", "sm", "sz", "w")}
    lim = NOISE_USD * len(ys)
    g = [k for k in ("st", "sm", "sz", "w") if tot[k] >= lim]
    p = [k for k in ("st", "sm", "sz", "w") if tot[k] <= -lim]
    word = lambda ks, s: " + ".join(("%s%s" % (s, LINE_RU[k])) for k in ks) or "ничего"
    return dict(gain="".join(LINE_NO[k] for k in g), pay="".join(LINE_NO[k] for k in p), text="%s → %s" % (word(g, "+$ "), word(p, "−$ ")) if (g or p) else "≈ 0 на всех линиях")


def sep_same(r):
    """«the feature separates trades the same way in both years»: both years present, the sign of Δ $ on stops / small / wins (|Δ| < NOISE = 0) is the
    same in 2025 and 2026 and the net sign is the same"""
    a, b = r.get("2025"), r.get("2026")
    if not a or not b:
        return "один год"
    sg = lambda v: 0 if abs(v) < NOISE_USD else (1 if v > 0 else -1)
    va = (sg(a["st_usd"]), sg(a["sm_usd"]), sg(a["sz_usd"] + a["w_usd"]), sg(a["usd"]))
    vb = (sg(b["st_usd"]), sg(b["sm_usd"]), sg(b["sz_usd"] + b["w_usd"]), sg(b["usd"]))
    if va == vb and va != (0, 0, 0, 0):
        return "одинаково"
    if va[3] and vb[3] and va[3] == vb[3]:
        return "нетто одинаково"
    return "по-разному"


def main():
    src, out_js, out_md = sys.argv[1:4]
    rows, errs = [], []
    for line in open(src, encoding="utf-8"):
        if not line.strip():
            continue
        m = json.loads(line)
        items, seen = [], set()
        pairs = list(m.get("pairs") or [])
        pairs = BUILTIN.get(m["id"], []) + pairs
        for i, p in enumerate(pairs):
            key = (tuple(p["base"]["roots"]), p["base"]["cell"], tuple(p["var"]["roots"]), p["var"]["cell"])
            if key in seen:
                continue
            seen.add(key)
            r, e = pair_row(p)
            if e:
                errs.append("%s %s: %s" % (m["id"], p.get("label"), e))
                continue
            r.update(kind="engine pair", label=p.get("label"), source="%s/%s → %s/%s" % (",".join(p["base"]["roots"]), p["base"]["cell"], ",".join(p["var"]["roots"]), p["var"]["cell"]),
                     src=p.get("src"), params_diff=p.get("params_diff"))
            items.append(r)
        levs = []
        for x in m.get("lev972") or []:
            x = x.replace("x1,5", "×1,5").replace("<=", "≤").replace(" x0,5", " ×0,5")   # the mapping wrote ASCII forms of the lev.json names
            if x in FLAG972:
                levs.append(x)
            elif not re.match(r"^(e 0,25|far take|overheated|drop the overheated)", x):
                errs.append("%s lev972 «%s»: not a TK-972 flag lever" % (m["id"], x))
        for lev in levs:
            for line_ in LINES972:
                if not _L972:
                    _L972.update(json.load(open(LEV972)))
                if lev not in _L972[line_]:
                    errs.append("%s lev972 %s: not in %s" % (m["id"], lev, line_))
                    continue
                r = lev972_row(line_, lev)
                r.update(kind="TK-972 " + r.pop("booking"), label="%s — on %s" % (lev, line_), source="%s [%s][%s]" % (LEV972, line_, lev), src="TK-972", params_diff="")
                items.append(r)
        for r in items:
            r["paid"] = paid(r)
            r["sep"] = sep_same(r)
        rows.append(dict(id=m["id"], items=items, none_why=m.get("none_why") or "", card_numbers=m.get("card_numbers") or "", check=m.get("check") or {}))
    json.dump(dict(rows=rows, errors=errs), open(out_js, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    W = ["| row | item | year | months | trades b→v | 1 stops n · $ | 2 small n · $ | 3 size on good $ | 4 wins n · $ | Δ %/month | base %/month | weak → ≥ 3 % | paid | both years |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for row in rows:
        if not row["items"]:
            W.append("| %s | — %s | | | | | | | | | | | | |" % (row["id"], row["none_why"][:80]))
        for it in row["items"]:
            for y in YEARS:
                s = it.get(y)
                if not s:
                    continue
                W.append("| %s | %s | %s | %d | %s→%s | %+d · %+.0f | %+d · %+.0f | %+.0f | %+d · %+.0f | %+.2f | %+.2f | %d of %d | %s | %s |" % (
                    row["id"], it["label"], y, s["months"], s["n0"], s["n1"], s["st_n"], s["st_usd"], s["sm_n"], s["sm_usd"], s["sz_usd"], s["w_n"], s["w_usd"],
                    s["pct"], s["pct0"], s["lift"], s["weak"], it["paid"]["text"], it["sep"]))
    W += ["", "errors:"] + errs
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("rows %d, items %d, errors %d" % (len(rows), sum(len(r["items"]) for r in rows), len(errs)))


if __name__ == "__main__":
    main()
