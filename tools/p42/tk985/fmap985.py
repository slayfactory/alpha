#!/usr/bin/env python3
"""TK-985 copy of tools/p42/tk974/fmap.py (TK-974 load 3), patched per PS-1333 items 5 / 7: per month the base class counts, $ and Σ pnl² per class;
per year max DD $ (simple, closed trades), max stops / minuses in a row for base and variant. Everything else byte-identical in logic.

TK-974: the feature map — every tested P-42 bank row → the owner's four lines per year, from STORED trades only (В-213: no engine run, no recompute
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


def align(br, vr):
    """engine pair → [(base row | None, var row | None)]: same coin, signal ± 60 s, one-to-one by nearest signal; unmatched rows stand alone"""
    by = collections.defaultdict(list)
    for i, r in enumerate(vr):
        by[r["sym"]].append(i)
    used, out = set(), []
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
            out.append((r, vr[best[1]]))
        else:
            out.append((r, None))
    out += [(None, v) for i, v in enumerate(vr) if i not in used]
    return out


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


def ddss(rows, y):
    """TK-985: max DD $ (simple cumulative, closed trades by exit), max stops in a row, max minuses (non-win) in a row, worst month $ of the year"""
    rows = sorted((r for r in rows if r["mo"].startswith(y)), key=lambda r: r["ext"])
    cum = peak = dd = 0.0
    a = b = ss = mm = 0
    mon = collections.Counter()
    for r in rows:
        cum += r["pnl"]
        peak = max(peak, cum)
        dd = max(dd, peak - cum)
        a = a + 1 if r["cl"] == "stop" else 0
        b = b + 1 if r["cl"] != "win" else 0
        ss, mm = max(ss, a), max(mm, b)
        mon[r["mo"]] += r["pnl"]
    return dict(dd=dd, ss=ss, mm=mm, worst_mo=min(mon.values()) if mon else 0.0)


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


AFF_USD = 0.5   # an engine-pair trade is «affected» when it is in one cell only, changes class, or its $ moves by more than this
CL = {"stop": "st", "small": "sm", "win": "w"}


def summarize(trip, mons, null_kind):
    """aligned trades [(base row | None, var row | None, weight | None)] → per month and per year (TK-974 load 2, critic F6 / F7 / F8 / F9):
    the four lines (1 stops n · $, 2 small n · $, 3 Σ var − base $ on trades that win in both cells, 4 Δ wins n · $ − line 3), affected trades,
    WR, base / variant $, months + / − (|Δ| > 1 $), Σ without the best month, перехай, weak-month lifts, and the random null of the same affected count:
      flag (×k / skip weights) — the same weights on random trades: Σ (w − 1) × mean base $ of the year;
      skip (engine pair, fewer trades) — a random skip of the same number: (n1 − n0) × mean;  size (engine add-on) — random ×1,5 on the affected: 0,5 × aff × mean.
    Price vs random: a skip gives up X $ of wins per 1 $ of stops + small saved (random skip = the base profit factor); a size lever pays back
    Y of its gain on stops + small (random ×1,5 = 1 ÷ profit factor)."""
    M = {m: collections.Counter() for m in mons}
    base_rows, var_rows = [], []
    for b, v, wt in trip:
        mo = (b or v)["mo"]
        if mo not in M:
            continue
        o = M[mo]
        for r, i in ((b, 0), (v, 1)):
            if r is None:
                continue
            (var_rows if i else base_rows).append(r)
            k = CL[r["cl"]]
            o["%s_n%d" % (k, i)] += 1
            o["%s_usd%d" % (k, i)] += r["pnl"]
            o["%s_ss%d" % (k, i)] += r["pnl"] ** 2
            o["n%d" % i] += 1
            o["usd%d" % i] += r["pnl"]
        if b and v and b["cl"] == "win" and v["cl"] == "win":
            o["sz"] += v["pnl"] - b["pnl"]
        if wt is not None:
            aff = wt != 1.0
        else:
            aff = b is None or v is None or b["cl"] != v["cl"] or abs(v["pnl"] - b["pnl"]) > AFF_USD
        if aff:
            o["aff"] += 1
            o["aff_w"] += (wt - 1.0) if wt is not None else 0.0

    def lines(o):
        d = {k + "_n": o[k + "_n1"] - o[k + "_n0"] for k in ("st", "sm", "w")}
        d.update({k + "_usd": o[k + "_usd1"] - o[k + "_usd0"] for k in ("st", "sm", "w")})
        d["sz_usd"] = o["sz"]
        d["w_usd"] -= o["sz"]
        d["usd"] = o["usd1"] - o["usd0"]
        return d
    month = {}
    for m in mons:
        o = M[m]
        month[m] = dict(lines(o), base_cls={k: (o[k + "_n0"], o[k + "_usd0"], o[k + "_ss0"]) for k in ("st", "sm", "w")}, aff=o["aff"], b_usd=o["usd0"], v_usd=o["usd1"], n0=o["n0"], n1=o["n1"],
                        wr0=100.0 * o["w_n0"] / o["n0"] if o["n0"] else None, wr1=100.0 * o["w_n1"] / o["n1"] if o["n1"] else None)
    mb = {m: M[m]["usd0"] for m in mons}
    mv = {m: M[m]["usd1"] for m in mons}
    year = {}
    for y in YEARS:
        my = [m for m in mons if m.startswith(y)]
        if not my:
            year[y] = None
            continue
        t = collections.Counter()
        for m in my:
            t.update(M[m])
        L = lines(t)
        d = [month[m]["usd"] for m in my]
        best = max(d)
        mean0 = t["usd0"] / t["n0"] if t["n0"] else 0.0
        null = {"flag": t["aff_w"] * mean0, "skip": (t["n1"] - t["n0"]) * mean0, "size": 0.5 * t["aff"] * mean0}.get(null_kind)
        lost0 = -(t["st_usd0"] + t["sm_usd0"])
        pf = t["w_usd0"] / lost0 if lost0 > 0 else None
        saved, gain = L["st_usd"] + L["sm_usd"], L["sz_usd"] + L["w_usd"]
        if saved > 0 and gain < 0:
            price, price0, pk = -gain / saved, pf, "skip"
        elif gain > 0 and saved < 0:
            price, price0, pk = -saved / gain, (1 / pf if pf else None), "size"
        else:
            price = price0 = pk = None
        lift, nweak, dpp = weak_lift(mb, mv, my, y)
        year[y] = dict(L, months=len(my), n0=t["n0"], n1=t["n1"], pct0=t["usd0"] / len(my) / 75, pct=L["usd"] / len(my) / 75, lift=lift, weak=nweak, dpp=dpp,
                       wr0=100.0 * t["w_n0"] / t["n0"] if t["n0"] else None, wr1=100.0 * t["w_n1"] / t["n1"] if t["n1"] else None,
                       gap0=gap_days(base_rows, y), gap1=gap_days(var_rows, y), aff=t["aff"], mpos=sum(1 for x in d if x > 1), mneg=sum(1 for x in d if x < -1),
                       xbest=sum(d) - best if best > 0 else sum(d), best_mo=my[d.index(best)] if best > 0 else None,
                       null_usd=null, xs_usd=(L["usd"] - null) if null is not None else None, price=price, price0=price0, price_kind=pk,
                       ddss0=ddss(base_rows, y), ddss1=ddss(var_rows, y), base_ss={k: t[k + "_ss0"] for k in ("st", "sm", "w")},
                       base_st=(t["st_n0"], t["st_usd0"]), base_sm=(t["sm_n0"], t["sm_usd0"]), base_w=(t["w_n0"], t["w_usd0"]))
    return month, year


SKIP_WORDS = ("skip", "nc24", "night", "overheated", "N1", "member cap", "pivot", "fx window", "ra4", "young", "filter", "C2", "C6")   # removals of trades


def null_kind_of(label):
    if "add-on" in label:
        return "size"
    return "skip" if any(w in label for w in SKIP_WORDS) else None


def pair_row(p):
    br, vr, used, miss = load_pair(p["base"], p["var"])
    if not used:
        return None, "no window present in both cells"
    trip = [(b, v, None) for b, v in align(br, vr)]
    nk = null_kind_of(p.get("label") or "")
    if nk == "skip" and len(vr) >= len(br):
        nk = None   # not a removal of trades (fu / pivots change the set both ways)
    month, year = summarize(trip, months_of(used), nk)
    return dict(windows=" ".join(used), missing=" ".join(miss), months=month, null_kind=nk, **year), None


_LEV = {}


def lev_rows(line, lever):
    """a TK-972 flag lever recomputed on the stored line trades with TK-972's own code (lev.py: same flags, same weights; no engine run)"""
    if not _LEV:
        sys.path.insert(0, "/data/tk972")
        import lev as LV   # noqa: E402
        fl, _ = LV.flags917()
        lst = LV.ages()
        for name, (run, cell, bare) in LV.LINES.items():
            rows = sorted(LV.load(run, cell), key=lambda r: r["ent"])
            L, _, _ = LV.row_levers(rows, fl, lst)
            _LEV[name] = (rows, {k: wt for k, (h, wt) in L.items()})
    rows, W = _LEV[line]
    wt = W[lever]
    trip = [(r, (None if k == 0 else dict(r, pnl=k * r["pnl"])), k) for r, k in zip(rows, wt)]
    mons = sorted({r["mo"] for r in rows if r["mo"] <= LAST_MONTH})
    month, year = summarize(trip, mons, "flag")
    return dict(windows="TK-972 line %s" % line, missing="", months=month, null_kind="flag", **year)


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
    """critic F8: «same in both years» by sign is met by construction by every ×1,5 and skip → the excess over the random null of the same affected
    count instead: выше случайного в оба года | не выше случайного | нет нуля (exit / entry lever) | один год"""
    a, b = r.get("2025"), r.get("2026")
    if not a or not b:
        return "один год"
    if a.get("xs_usd") is None or b.get("xs_usd") is None:
        return "нет нуля"
    if a["xs_usd"] >= NOISE_USD and b["xs_usd"] >= NOISE_USD:
        return "выше случайного в оба года"
    return "не выше случайного"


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
                r = lev_rows(line_, lev)
                r.update(kind="TK-972 rows", label="%s — on %s" % (lev, line_), source="%s [%s][%s]" % (LEV972, line_, lev), src="TK-972", params_diff="")
                items.append(r)
        for r in items:
            r["paid"] = paid(r)
            r["sep"] = sep_same(r)
        rows.append(dict(id=m["id"], items=items, none_why=m.get("none_why") or "", card_numbers=m.get("card_numbers") or "", check=m.get("check") or {}))
    json.dump(dict(rows=rows, errors=errs), open(out_js, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    W = ["| row | item | year | months | trades b→v | affected | 1 stops n · $ | 2 small n · $ | 3 same wins $ | 4 wins n · $ | Δ $ | months + / − | Δ $ w/o best month | Δ $ over random | Δ %/month | base %/month | weak → ≥ 3 % | paid | vs random |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for row in rows:
        if not row["items"]:
            W.append("| %s | — %s | | | | | | | | | | | | |" % (row["id"], row["none_why"][:80]))
        for it in row["items"]:
            for y in YEARS:
                s = it.get(y)
                if not s:
                    continue
                W.append("| %s | %s | %s | %d | %s→%s | %d | %+d · %+.0f | %+d · %+.0f | %+.0f | %+d · %+.0f | %+.0f | %d / %d | %+.0f | %s | %+.2f | %+.2f | %d of %d | %s | %s |" % (
                    row["id"], it["label"], y, s["months"], s["n0"], s["n1"], s["aff"], s["st_n"], s["st_usd"], s["sm_n"], s["sm_usd"], s["sz_usd"], s["w_n"], s["w_usd"],
                    s["usd"], s["mpos"], s["mneg"], s["xbest"], "—" if s["xs_usd"] is None else "%+.0f" % s["xs_usd"], s["pct"], s["pct0"], s["lift"], s["weak"],
                    it["paid"]["text"], it["sep"]))
    W += ["", "errors:"] + errs
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("rows %d, items %d, errors %d" % (len(rows), sum(len(r["items"]) for r in rows), len(errs)))


if __name__ == "__main__":
    main()
