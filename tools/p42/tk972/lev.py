#!/usr/bin/env python3
"""TK-972 step 2: existing bank levers (H-NNN «работает» / «кандидат» / «не ясно», incl. the Fable 2026-only ones re-set to «не ясно»)
→ their monthly effect on the two lines, from STORED rows only (no engine run, В-213), ranked by months lifted to ≥ 3 % unleveraged.

  python lev.py <out.md> <out.json>          (srv, stdlib)

Lines: K0N + e 0,25 (TK-960 b2 x_e25_cn), K5N + e 0,25 (b3 k5n_e25); % = Σ $ ÷ 5 ÷ 1 500 × 100 (= Σ $ ÷ 75).
Lever classes and how each is booked (all named limits, a critic decides before any run):
  flag ×1,5 / skip  — per-trade flags joined on (coin, signal ± 60 s) from /data/tk917/out/rows-*.csv (S1, OI up / down, P5 factor) or recomputed on
                      the line itself (R30 repeat coin, L90 stop on the coin ≤ 90 d, young-after-small); ×1,5 = net × 1,5 (TK-971 booking);
                      skip = trade removed, freed slots NOT refilled (the engine would take other signals — unknown sign).
  engine pair       — two stored engine cells that differ only by the lever: overheated skip (TK-960 K0N + e ↔ K5N + e, exact);
                      e 0,25 (TK-960 K0N ↔ K0N + e, already in both lines, shown for scale); far take H10 + remedies (TK-929, cells on
                      K0N / K5N WITHOUT e 0,25, booked as the per-entry-month $ difference added to the line — transfer, not a run).
"""
import collections
import csv
import json
import os
import sys

sys.path.insert(0, "/data/tk960/code")
import cmp as C  # noqa: E402

DAY = 86_400_000
LINES = {"K0N + e 0,25": ("/data/tk960/b2/run", "x_e25_cn", "cn"), "K5N + e 0,25": ("/data/tk960/b3/run", "k5n_e25", "c5n")}
MONS = [f"{y}-{m:02d}" for y in (2025, 2026) for m in range(1, 13) if (y, m) <= (2026, 11)]
BARS = (0.6, 1.5, 3.0)


def f(x, d=2):
    return f"{x:+.{d}f}".replace(".", ",").replace("-", "−")


def u(x, d=1):
    return f"{x:.{d}f}".replace(".", ",")


def ld(path, w, t0, lo, hi):
    """cmp.ld + signal ms (same trade set: same filters)"""
    b, out = C.ms(t0), []
    for r in csv.DictReader(open(f"{path}/short-trades.csv")):
        ent = b + int(r["entry_ms"])
        d = C.day_of(ent)
        if not (lo <= d <= hi):
            continue
        if w == "fwd" and d > C.FWD_FORCED_AFTER and r["kind"] == "forced":
            continue
        pnl = float(r["net"]) * 5.0
        cl = "stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"
        out.append(dict(w=w, sym=r["sym"], ent=ent, ext=b + int(r["exit_ms"]), sig=b + int(r["sig_ms"]), day=d, mo=d[:7], pnl=pnl, cl=cl))
    return out


def load(run, cell, fwd=None):
    rows = []
    for w, t0, lo, hi in C.W25 + C.W26:
        p = f"{fwd}/{cell}" if (w == "fwd" and fwd) else f"{run}/{w}/{cell}"
        rows += ld(p, w, t0, lo, hi)
    return [r for r in rows if r["mo"] in MONS]


def msum(rows, wt=None):
    """per month: usd, stops n · $, small n · $, wins n · $ (wt: per-row factor, 0 = skipped)"""
    out = {m: dict(usd=0.0, st_n=0, st_usd=0.0, sm_n=0, sm_usd=0.0, w_n=0, w_usd=0.0, w_usd1=0.0, w_sz=0.0) for m in MONS}
    for i, r in enumerate(rows):
        k = 1.0 if wt is None else wt[i]
        if k == 0:
            continue
        o = out[r["mo"]]
        o["usd"] += k * r["pnl"]
        c = {"stop": "st", "small": "sm", "win": "w"}[r["cl"]]
        o[c + "_n"] += 1
        o[c + "_usd"] += k * r["pnl"]
        if c == "w":
            o["w_usd1"] += r["pnl"]           # owner line 4: winning trades at 1x size
            o["w_sz"] += (k - 1) * r["pnl"]   # owner line 3: extra size on good trades
    return out


def gaps(signed):
    """max days to a new high per year from a signed list [(ext ms, $, month)]"""
    out = {}
    for y, y0, y1 in (("2025", "2025-01-01", "2025-12-31"), ("2026", "2026-01-01", "2026-11-30")):
        rs = [dict(ext=e, pnl=p) for e, p, m in signed if m.startswith(y)]
        out[y] = C.curve(rs, y0, y1)[1]
    return out


def delta(a, b):
    return {m: {k: b[m][k] - a[m][k] for k in a[m]} for m in MONS}


def flags917():
    fl, conflict = {}, 0
    for y in ("2025", "2026"):
        for r in csv.DictReader(open(f"/data/tk917/out/rows-{y}.csv")):
            if r["cell"] != "none":
                continue
            k = (r["sym"], int(r["sig_abs"]))
            v = (r["s1"] == "1", r["oiup"] == "1", r["oidn"] == "1", float(r["p5"]))
            if k in fl and fl[k] != v:
                conflict += 1
            fl.setdefault(k, v)
    return fl, conflict


def ages():
    """listing day per coin from TK-957 / TK-946 trades (day − age_d, earliest)"""
    import datetime as dt
    lst = {}
    for r in csv.DictReader(open("/data/tk957/tk946-trades.csv")):
        try:
            a = float(r["age_d"])
        except ValueError:
            continue
        if a != a:
            continue
        d = dt.date.fromisoformat(r["day"]) - dt.timedelta(days=a)
        lst[r["sym"]] = min(lst.get(r["sym"], d), d)
    return {s: C.ms(d.isoformat()) for s, d in lst.items()}


def row_levers(rows, fl, lst):
    """name → (H id, factor per row); rows sorted by entry"""
    n = len(rows)
    by = collections.defaultdict(list)
    for (s_, t_), v in fl.items():
        by[s_].append((t_, v))

    def near(r):
        """same coin, signal within 60 s (the engines differ by a few ms of latency)"""
        c = [(abs(t_ - r["sig"]), v) for t_, v in by.get(r["sym"], ()) if abs(t_ - r["sig"]) <= 60_000]
        return min(c, key=lambda x: x[0])[1] if c else None
    j = [near(r) for r in rows]
    cov = sum(x is not None for x in j) / n
    s1 = [bool(x and x[0]) for x in j]
    oiu = [bool(x and x[1]) for x in j]
    oid = [bool(x and x[2]) for x in j]
    p5 = [x[3] if x else 1.0 for x in j]
    rep, l90, yas = [], [], []
    last_ent, stops, smalls = {}, collections.defaultdict(list), collections.defaultdict(list)
    for r in rows:
        s, t = r["sym"], r["ent"]
        rep.append(s in last_ent and t - last_ent[s] <= 30 * DAY)
        l90.append(any(0 <= t - e <= 90 * DAY for e in stops[s] if e <= t))
        young = s in lst and t - lst[s] <= 90 * DAY
        yas.append(young and any(0 <= t - e <= 7 * DAY for e in smalls[s] if e <= t))
        last_ent[s] = t
        if r["cl"] == "stop":
            stops[s].append(r["ext"])
        elif r["cl"] == "small":
            smalls[s].append(r["ext"])
    L = {
        "×1,5 after a stop on the coin ≤ 90 d (L90)": ("H-306", [1.5 if x else 1.0 for x in l90]),
        "×1,5 coin rose over 3 days (S1)": ("H-295", [1.5 if x else 1.0 for x in s1]),
        "×1,5 repeat coin ≤ 30 d (R30)": ("H-296", [1.5 if x else 1.0 for x in rep]),
        "×1,5 S1 or R30": ("H-298", [1.5 if (a or b) else 1.0 for a, b in zip(s1, rep)]),
        "×1,5 open interest rising (OI up)": ("H-300", [1.5 if x else 1.0 for x in oiu]),
        "skip open interest falling (OI down)": ("H-299", [0.0 if x else 1.0 for x in oid]),
        "OI both: skip down + ×1,5 up (O3)": ("H-299/300", [0.0 if b else 1.5 if a else 1.0 for a, b in zip(oiu, oid)]),
        "premium P5 ×1,5 / ×0,5": ("H-302", p5),
        "skip young coin ≤ 90 d after a small loss ≤ 7 d": ("H-260", [0.0 if x else 1.0 for x in yas]),
    }
    return L, cov, len(lst)


def score(base, dm):
    """base month % + lever Δ → counts at the bars, weak-month lifts, gap to 3 %"""
    pb = {m: base[m]["usd"] / 75 for m in MONS}
    pn = {m: (base[m]["usd"] + dm[m]["usd"]) / 75 for m in MONS}
    weak = [m for m in MONS if pb[m] < 3]
    o = dict(ge={str(b): (sum(pb[m] >= b for m in MONS), sum(pn[m] >= b for m in MONS)) for b in BARS},
             lift3=sum(pn[m] >= 3 for m in weak), lift06=sum(pn[m] >= 0.6 for m in MONS if pb[m] < 0.6),
             gap_b=sum(3 - pb[m] for m in weak) / len(weak), gap_n=sum(max(0.0, 3 - pn[m]) for m in weak) / len(weak),
             worse=sum(pn[m] < pb[m] - 1e-9 for m in weak), neg=(sum(pb[m] < 0 for m in MONS), sum(pn[m] < 0 for m in MONS)),
             worst=(min(pb.values()), min(pn.values())))
    for y in ("2025", "2026"):
        wy = [m for m in weak if m.startswith(y)]
        o["dpp_" + y] = sum(pn[m] - pb[m] for m in wy) / len(wy) if wy else 0.0
        o["usd_" + y] = sum(dm[m]["usd"] for m in MONS if m.startswith(y))
        for k in ("st_n", "st_usd", "sm_n", "sm_usd", "w_usd"):
            o[k + "_" + y] = sum(dm[m][k] for m in MONS if m.startswith(y))
    # owner's four lines (09.12 «1 - меньше стопов 2 - меньше минусов 3 - только на хороших сделках, больше объёма 4 - больше плюсовых сделок»),
    # Δ per weak month (< 3 %): what the lever gains on one line and pays on the other three
    nw = len(weak)
    o["four"] = {k: sum(dm[m][k] for m in weak) / nw for k in ("st_n", "st_usd", "sm_n", "sm_usd", "w_sz", "w_n", "w_usd1", "usd")}
    o["pn"] = pn
    return o


def main():
    out_md, out_js = sys.argv[1], sys.argv[2]
    fl, conflict = flags917()
    lst = ages()
    res, notes = {}, []
    for name, (run, cell, bare) in LINES.items():
        rows = sorted(load(run, cell), key=lambda r: r["ent"])
        base = msum(rows)
        R = {}
        L, cov, nl = row_levers(rows, fl, lst)
        notes.append(f"{name}: {len(rows)} trades, TK-917 flag join (same coin, signal ± 60 s) {u(100 * cov)} % (unjoined = flag off), coin ages for {nl} coins, flag conflicts across bases {conflict}")
        SG = {}
        line_sg = [(r["ext"], r["pnl"], r["mo"]) for r in rows]
        for lname, (hid, wt) in L.items():
            R[lname] = (hid, "rows", delta(base, msum(rows, wt)))
            SG[lname] = [(r["ext"], k * r["pnl"], r["mo"]) for r, k in zip(rows, wt)]

        def pair(ra, rb):
            return line_sg + [(r["ext"], r["pnl"], r["mo"]) for r in rb] + [(r["ext"], -r["pnl"], r["mo"]) for r in ra]
        # engine pairs, TK-960
        k0r, k5r = load("/data/tk960/b2/run", "x_e25_cn"), load("/data/tk960/b3/run", "k5n_e25")
        k0e, k5e = msum(k0r), msum(k5r)
        if name.startswith("K0N"):
            R["overheated-coin skip (K0N + e → K5N + e)"] = ("H-212", "engine", delta(k0e, k5e))
            SG["overheated-coin skip (K0N + e → K5N + e)"] = pair(k0r, k5r)
        else:
            R["drop the overheated skip (K5N + e → K0N + e)"] = ("H-212", "engine", delta(k5e, k0e))
            SG["drop the overheated skip (K5N + e → K0N + e)"] = pair(k5r, k0r)
        b1r = load("/data/tk960/b1/run", bare)
        b1 = msum(b1r)
        R["e 0,25 (already in the line; scored from the base without e)"] = ("H-214", "engine", delta(b1, base))
        SG["e 0,25 (already in the line; scored from the base without e)"] = line_sg
        SG["__base"] = line_sg
        SG["__bare"] = [(r["ext"], r["pnl"], r["mo"]) for r in b1r]
        # far take family, TK-929 (bases without e 0,25)
        fbr = load("/data/tk929/run/hist", bare, fwd="/data/tk929/run/fwd")
        fb = msum(fbr)
        notes.append(f"{name}: TK-929 base {bare} vs TK-960 {bare} Σ $ {sum(r['pnl'] for r in fbr):+.1f} vs {sum(r['pnl'] for r in b1r):+.1f}, trades {len(fbr)} vs {len(b1r)}")
        for c, lab in (("h10", "far take H10"), ("Y2", "far take + alt-bounce exit 2 % (Y2)"), ("Y1", "far take + alt-bounce exit 1 % (Y1)"),
                       ("B5e", "far take + far breakeven 5 NATR (B5e)"), ("B5t", "far take B5t"), ("L50", "far take lot 2 only 50 % (L50)")):
            fcr = load("/data/tk929/run/hist", bare + c, fwd="/data/tk929/run/fwd")
            R[lab] = ("H-232", "transfer", delta(fb, msum(fcr)))
            SG[lab] = pair(fbr, fcr)
        res[name] = {k: (h, kind, score(b1 if h == "H-214" else base, d), d) for k, (h, kind, d) in R.items()}
        res[name]["__base"] = score(base, delta(base, base))
        for k in R:
            res[name][k][2]["gap_d"] = gaps(SG[k])
        res[name]["__base"]["gap_d"] = gaps(SG["__base"])
        for k in R:
            if res[name][k][0] == "H-214":
                res[name][k][2]["gap_d_from"] = gaps(SG["__bare"])
    W = []
    o = W.append
    o("## TK-972 step 2 — bank levers on weak months (stored rows only; ranked by months lifted to ≥ 3 % unleveraged)\n")
    o("Booking: see `tools/p42/tk972/lev.py` header. " + "; ".join(notes) + ".\n")
    for name in res:
        b = res[name]["__base"]
        o(f"\n### {name} — base: months ≥ 0,6 / 1,5 / 3 % = {b['ge']['0.6'][0]} / {b['ge']['1.5'][0]} / {b['ge']['3.0'][0]} of 23; mean gap to 3 % in the {23 - b['ge']['3.0'][0]} weak months {u(b['gap_b'], 2)} pp; months < 0 {b['neg'][0]}, worst {f(b['worst'][0])} %; max days to a new high 2025 / 2026 {u(b['gap_d']['2025'], 0)} / {u(b['gap_d']['2026'], 0)}\n")
        o("| lever | bank | booking | weak months → ≥ 3 % | months ≥ 0,6 / 1,5 / 3 % | gap to 3 % pp (base → lever) | Δ pp / weak month 2025 · 2026 | weak months made worse | months < 0 · worst % | max days to a new high 2025 / 2026 | Δ $ 2025 · 2026 | stops n · $ 2025 / 2026 | small n · $ 2025 / 2026 | wins $ 2025 / 2026 |")
        o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        items = [(k, v) for k, v in res[name].items() if k != "__base"]
        items.sort(key=lambda kv: (-kv[1][2]["lift3"], kv[1][2]["gap_n"]))
        for k, (h, kind, s, _) in items:
            o(f"| {k} | {h} | {kind} | {s['lift3']} | {s['ge']['0.6'][1]} / {s['ge']['1.5'][1]} / {s['ge']['3.0'][1]} | {u(s['gap_b'], 2)} → {u(s['gap_n'], 2)} | "
              f"{f(s['dpp_2025'])} · {f(s['dpp_2026'])} | {s['worse']} | {s['neg'][1]} · {f(s['worst'][1])} | {u(s['gap_d']['2025'], 0)} / {u(s['gap_d']['2026'], 0)} | {f(s['usd_2025'], 0)} · {f(s['usd_2026'], 0)} | "
              f"{s['st_n_2025']:+d} · {f(s['st_usd_2025'], 0)} / {s['st_n_2026']:+d} · {f(s['st_usd_2026'], 0)} | {s['sm_n_2025']:+d} · {f(s['sm_usd_2025'], 0)} / {s['sm_n_2026']:+d} · {f(s['sm_usd_2026'], 0)} | "
              f"{f(s['w_usd_2025'], 0)} / {f(s['w_usd_2026'], 0)} |")
        o(f"\n#### {name} — the owner's four lines, Δ per weak month (< 3 %; {23 - b['ge']['3.0'][0]} months)\n")
        o("1 = stops, 2 = small losses (both incl. the ×1,5 part on them), 3 = extra size on winning trades $, 4 = winning trades at 1× (n · $); net = 1 + 2 + 3 + 4. "
          "+ $ = the line improves the month, − $ = the lever pays there.\n")
        o("| lever | 1 stops n · $ | 2 small losses n · $ | 3 size on good trades $ | 4 winning trades n · $ | net $ / weak month | net pp |")
        o("|---|---|---|---|---|---|---|")
        for k, (h, kind, s, _) in items:
            q = s["four"]
            o(f"| {k} ({h}) | {f(q['st_n'])} · {f(q['st_usd'], 1)} | {f(q['sm_n'])} · {f(q['sm_usd'], 1)} | {f(q['w_sz'], 1)} | {f(q['w_n'])} · {f(q['w_usd1'], 1)} | {f(q['usd'], 1)} | {f(q['usd'] / 75)} |")
        o(f"\n#### {name} — month % with the top 5 levers\n")
        top = items[:5]
        o("| month | base | " + " | ".join(k for k, _ in top) + " |")
        o("|---|---|" + "---|" * len(top))
        for m in MONS:
            o(f"| {m} | {f(b['pn'][m])} | " + " | ".join(f(v[2]["pn"][m]) for _, v in top) + " |")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
    json.dump({n: {k: dict(h=v[0], kind=v[1], score={kk: vv for kk, vv in v[2].items()}, d=v[3]) if k != "__base" else v for k, v in r.items()} for n, r in res.items()},
              open(out_js, "w", encoding="utf-8"), ensure_ascii=False, indent=1, default=str)
    print("\n".join(notes))


if __name__ == "__main__":
    main()
