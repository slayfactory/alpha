#!/usr/bin/env python3
"""TK-984 part B tables (PS-1334 + amendment 1 PS-1336 + amendment 2 PS-1339): the size ladder per cell, year and month.

  nice -n 19 python3 tables_b.py <p1 trades.jsonl> <cap p1.csv> [<p3 trades.jsonl> <cap p3.csv>] > tables-b.txt      (srv, stdlib)

Lines per cell × size S (position = both lots = the deposit, L1, fixed size, no compounding):
  engine  = the stored engine net × S / 500 (all trades);
  owner   = amendment-1 item 2: covered trades at their replayed net, uncovered at S × (engine net / 500 + mean_cov[net_S / S − engine / 500])
            of the same cell, year, class (stop / non-stop) and liquidity bucket (< 10 covered → year × class) — «extrapolated by bucket»;
  covered = covered trades only.
The 500 $ line of the owner rows is «the 500 $ book line» (rule 1a); rules 1b / 1c on readable months only (item 6); stops per size (item 5);
gates I1 (accounting) and I2 (identity at 500 $) first. Optional p3 inputs: July 2025 stored p 3 trades, descriptive (amendment 2 item 3).
"""
import collections
import csv
import datetime as dt
import json
import math
import statistics as st
import sys

SIZES = (500, 2_500, 5_000, 10_000, 25_000, 50_000, 100_000, 250_000)
YEARS = (("2025", "2025-08-01", "2026-01-01"), ("2026", "2026-01-01", "2026-12-01"))
BUCKETS = ((25_000, "<25k"), (100_000, "25-100k"), (500_000, "100-500k"), (float("inf"), ">=500k"))
CELLS = ("K0N+e", "K5N+e")
DAY = 86_400_000
FLOATS = ("net", "ent_usd", "take_q", "take_fill", "ent_slip_bps", "eng_net", "net_m", "net_e", "net_et", "dep1_usd", "exit_slip_bps", "xspread_bps", "net_xa", "xgap_mkt", "xgap_bb")


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def bucket(dep):
    return next(i for i, (hi, _) in enumerate(BUCKETS) if dep < hi)


def eng_notional(orders):
    return sum(o[7] for o in orders if o[2] in ("e1", "e2") and o[4] == "fill") / 1e6


def load(trades_path, cap_path):
    cap = collections.defaultdict(dict)
    status, mirror = {}, []
    for r in csv.DictReader(open(cap_path)):
        key = (r["sym"], int(r["sig"]))
        status[key] = r["status"]
        mirror.append((abs(float(r["mirror_dg"])), abs(float(r["mirror_df"]))))
        if r["status"] != "ok":
            continue
        cap[key][int(r["size"])] = {c: (float(r[c]) if r[c] != "" else float("nan")) for c in FLOATS} | {
            "exh": int(r["exh_ent"]) or int(r["exh_exit"])}
    out = []
    for ln in open(trades_path):
        t = json.loads(ln)
        key = (t["sym"], t["sig"])
        rows = cap.get(key, {})
        out.append(dict(cell=t["cell"], sym=t["sym"], sig=t["sig"], ent=t["ent"], ext=t["ext"], day=t["day"], mo=t["day"][:7], kind=t["kind"],
                        eng=t["net"], eng_not=eng_notional(t["orders"]), hold=(t["ext"] - t["ent"]) / 60000, status=status.get(key, "missing"),
                        cov=bool(rows) and all(s in rows for s in SIZES), rows=rows,
                        bk=bucket(rows[500]["dep1_usd"]) if 500 in rows and rows[500]["dep1_usd"] == rows[500]["dep1_usd"] else None))
    return out, mirror


def year_of(t):
    return next((y for y, lo, hi in YEARS if lo <= t["day"] < hi), None)


def cls_of(t, net):
    return "stop" if t["kind"] == "stop" else "win" if net > 0 else "small"


def extrapolate(ts, col="net"):
    """amendment 1 item 2: net at every size for every trade of one cell; returns {id(t): {S: (net, ent_usd, covered)}}.
    col = "net" (prereg book rules) or "net_xa" (amendment 3: exit-anchored)."""
    coin_bk = collections.defaultdict(list)
    for t in ts:
        if t["cov"] and t["bk"] is not None:
            coin_bk[(year_of(t), t["sym"])].append(t["bk"])
    dl = collections.defaultdict(list)  # (year, stop?, bucket or None, S) -> [net_S / S − eng / 500]
    for t in ts:
        if not t["cov"]:
            continue
        for S in SIZES:
            d = t["rows"][S][col] / S - t["eng"] / 500
            for b in (t["bk"], None):
                dl[(year_of(t), t["kind"] == "stop", b, S)].append(d)
    out = {}
    for t in ts:
        k = {}
        for S in SIZES:
            if t["cov"]:
                k[S] = (t["rows"][S][col], t["rows"][S]["ent_usd"], True)
                continue
            bs = coin_bk.get((year_of(t), t["sym"]))
            b = sorted(bs)[len(bs) // 2] if bs else None
            g = dl.get((year_of(t), t["kind"] == "stop", b, S), [])
            if len(g) < 10:
                g = dl.get((year_of(t), t["kind"] == "stop", None, S), [])
            delta = st.mean(g) if g else 0.0
            k[S] = (S * (t["eng"] / 500 + delta), t["eng_not"] * S / 500, False)
        out[id(t)] = k
    return out


def metrics(tn, S, lo, hi, months=None):
    """tn = [(trade, net $)] of one period; deposit = S, L1, fixed size. months: restrict the month mean to these."""
    tn = sorted(tn, key=lambda x: x[0]["ext"])
    lo_ms, hi_ms = ms(lo), ms(hi)
    nd = round((hi_ms - lo_ms) / DAY)
    dayr = [0.0] * nd
    mo = collections.OrderedDict()
    eq = pk = 1.0
    dd = gap = 0.0
    last = lo_ms
    xs, cls = [], []
    for t, net in tn:
        x = net / S
        xs.append(x)
        cls.append(cls_of(t, net))
        mo[t["mo"]] = mo.get(t["mo"], 0.0) + x
        dayr[min(nd - 1, max(0, (t["ext"] - lo_ms) // DAY))] += x
        eq += x
        if eq > pk + 1e-12:
            gap = max(gap, (t["ext"] - last) / DAY)
            pk, last = eq, t["ext"]
        dd = max(dd, (pk - eq) / pk)
    gap = max(gap, (hi_ms - last) / DAY)
    if not xs:
        return None
    mv = {m: 100 * v for m, v in mo.items()}
    sel = [v for m, v in mv.items() if months is None or m in months]
    sd = st.stdev(dayr) if len(dayr) > 1 else 0.0
    part = {c: [x for x, k in zip(xs, cls) if k == c] for c in ("stop", "small", "win")}
    ss = mm = a = b = 0
    for c in cls:
        a = a + 1 if c == "stop" else 0
        b = b + 1 if c != "win" else 0
        ss, mm = max(ss, a), max(mm, b)
    loss = part["stop"] + part["small"]
    return dict(n=len(xs), mean_mo=st.mean(sel) if sel else float("nan"), usd_mo=(st.mean(sel) * S / 100) if sel else float("nan"), nmo=len(sel),
                months=mv, dd=100 * dd, gap=gap, sharpe=st.mean(dayr) / sd * math.sqrt(365) if sd > 0 else float("nan"),
                wr=100 * len(part["win"]) / len(xs), ss=ss, mm=mm, rr=st.mean(part["win"]) / abs(st.mean(loss)) if part["win"] and loss else float("nan"),
                **{c: (len(v), 100 * sum(v), S * sum(v)) for c, v in part.items()})


def months_summary(mv):
    """В-271 ladder 2 → 3 → 4 → 5 % a month: the rung reached by the mean month and months at or above each rung; the next rung."""
    v = list(mv.values())
    mean = st.mean(v)
    rung = max([r for r in (2, 3, 4, 5) if mean >= r], default=None)
    nxt = "none (5 % is the top)" if rung == 5 else f"{(rung or 1) + 1} %"
    return (f"mean {mean:+.2f} % → rung {str(rung) + ' %' if rung else 'below 2 %'}, next {nxt} | months ≥ 2 / 3 / 4 / 5 %: "
            + " / ".join(str(sum(x >= r for x in v)) for r in (2, 3, 4, 5)) + f" of {len(v)} | < 0: {sum(x < 0 for x in v)} | worst {min(v):+.2f}")


def fmt(m):
    if m is None:
        return "no trades"
    return (f"n {m['n']} | mean mo {m['mean_mo']:+.2f} % ({m['nmo']} mo) = {m['usd_mo']:+,.0f} $/mo | WR {m['wr']:.1f} | Sharpe {m['sharpe']:.2f} | "
            f"new-high gap {m['gap']:.0f} d | maxDD {m['dd']:.1f} % | stops {m['stop'][0]}·{m['stop'][1]:+.1f} %·{m['stop'][2]:+,.0f} $ | "
            f"small {m['small'][0]}·{m['small'][1]:+.1f} %·{m['small'][2]:+,.0f} $ | wins {m['win'][0]}·{m['win'][1]:+.1f} %·{m['win'][2]:+,.0f} $ | "
            f"st×{m['ss']} −×{m['mm']} | R:R {m['rr']:.2f}")


def bps(rows):
    """rows = [(net, ent_usd)]: Σ net / Σ notional and the mean per trade, bps."""
    n = sum(e for _, e in rows)
    return (1e4 * sum(x for x, _ in rows) / n if n else float("nan"), 1e4 * st.mean(x / e for x, e in rows) if rows else float("nan"))


def readable(ts):
    """item 6: month -> (n, covered, readable); year -> readable months."""
    mo = collections.defaultdict(lambda: [0, 0])
    for t in ts:
        mo[t["mo"]][0] += 1
        mo[t["mo"]][1] += t["cov"]
    tab = {m: (n, c, c >= 5 and c >= 0.5 * n) for m, (n, c) in sorted(mo.items())}
    return tab, {y: {m for m, v in tab.items() if v[2] and lo[:7] <= m < hi[:7]} for y, lo, hi in YEARS}


def gates(ts, mirror):
    g1, f1 = max(x for x, _ in mirror), max(x for _, x in mirror)
    print(f"I1 accounting: max |engine gross − mirror| {g1:.2e} $, fees {f1:.2e} $ → {'PASS' if max(g1, f1) <= 1e-6 else 'FAIL'}")
    for y, lo, hi in YEARS:
        cv = [t for t in ts if t["cov"] and lo <= t["day"] < hi]
        if not cv:
            print(f"I2 {y}: no covered trades")
            continue
        r5 = [t["rows"][500] for t in cv]
        d = st.mean(1e4 * (r["net"] - t["eng"]) / r["ent_usd"] for r, t in zip(r5, cv))
        se, sb = sum(t["eng"] for t in cv), sum(r["net"] for r in r5)
        ok = abs(d) <= 3 and abs(sb - se) <= 0.2 * abs(se)
        dec = {k: sum(r[b] - r[a] for r in r5) for k, a, b in (("entry", "net_m", "net_e"), ("takes", "net_e", "net_et"), ("exits", "net_et", "net"))}
        print(f"I2 {y}: covered {len(cv)} | mean (book 500 − engine) {d:+.2f} bps of entry notional | Σ book {sb:+.2f} $ vs engine {se:+.2f} $ "
              f"({100 * (sb - se) / abs(se) if se else float('nan'):+.1f} %) → {'PASS' if ok else 'FAIL'} | gap by step $: mirror−engine "
              f"{sum(r['net_m'] for r in r5) - se:+.3f}, entry {dec['entry']:+.2f}, takes {dec['takes']:+.2f}, exits {dec['exits']:+.2f}")
        for lab, f in (("fresh exit spread ≤ 10 bps", lambda x: x <= 10), ("> 10 bps (stale asks after a sweep)", lambda x: x > 10)):
            g = [(r, t) for r, t in zip(r5, cv) if r["xspread_bps"] == r["xspread_bps"] and f(r["xspread_bps"])]
            print(f"   exits gap, {lab}: trades {len(g)}, Σ {sum(r['net'] - r['net_et'] for r, _ in g):+.2f} $, by exit kind "
                  + str({k: round(sum(r['net'] - r['net_et'] for r, t in g if t['kind'] == k), 2) for k in sorted({t['kind'] for _, t in g})}))


def coverage(ts, tab):
    print("coverage per month (n p 1 trades, covered, share, readable):")
    print("  " + "; ".join(f"{m} {n}/{c} {100 * c / n:.0f} %{' R' if r else ''}" for m, (n, c, r) in tab.items()))
    for lab, grp in (("covered", [t for t in ts if t["cov"]]), ("uncovered", [t for t in ts if not t["cov"]])):
        if not grp:
            print(f"  {lab}: 0")
            continue
        c = collections.Counter(cls_of(t, t["eng"]) for t in grp)
        st_ = collections.Counter(t["status"] for t in grp)
        print(f"  {lab}: n {len(grp)} | engine {bps([(t['eng'], t['eng_not']) for t in grp])[0]:+.1f} bps/trade | stops {100 * c['stop'] / len(grp):.0f} % "
              f"small {100 * c['small'] / len(grp):.0f} % wins {100 * c['win'] / len(grp):.0f} % | median hold {st.median(t['hold'] for t in grp):.1f} min | status {dict(st_)}")


def rules(per, years_ok, lab):
    """per[(y, S)] = (metrics on readable months, net bps on readable months) of one line. Rules 1b (bps vs the line's own 500 $ value;
    on the primary line that value = the engine) and 1c (mean month % ≥ 2 / 3 / 4 in each readable year)."""
    ys = list(years_ok)
    if not ys:
        print(f"{lab}: rules 1b / 1c — no readable year")
        return
    note = "" if len(ys) == 2 else f" (only {ys[0]} readable — read on it alone)"
    for thr in (0.9, 0.75, 0.5):
        best = [S for S in SIZES if all(per[(y, 500)][1] > 0 and per[(y, S)][1] >= thr * per[(y, 500)][1] for y in ys)]
        print(f"{lab}: rule 1b ≥ {100 * thr:.0f} % of its 500 $ bps{note}: "
              + (f"largest {max(best):,} $" if best else "none") + " | " + ", ".join(f"{y} 500 $ {per[(y, 500)][1]:+.1f} bps" for y in ys))
    for thr in (2, 3, 4):
        if not all(per[(y, 500)][0]["mean_mo"] >= thr for y in ys):
            print(f"{lab}: rule 1c ≥ {thr} %/month{note}: not reached at any size (500 $ "
                  + ", ".join(f"{y} {per[(y, 500)][0]['mean_mo']:+.2f} %" for y in ys) + ")")
            continue
        S = max(S for S in SIZES if all(per[(y, S)][0]["mean_mo"] >= thr for y in ys))
        print(f"{lab}: rule 1c ≥ {thr} %/month{note}: largest {S:,} $ → " + ", ".join(
            f"{y} {per[(y, S)][0]['mean_mo']:+.2f} % = {per[(y, S)][0]['usd_mo']:+,.0f} $/mo" for y in ys))


def cell_tables(name, ts):
    print(f"\n################ {name}: p 1 trades {len(ts)}, covered {sum(t['cov'] for t in ts)}")
    tab, rmo = readable(ts)
    coverage(ts, tab)
    years_ok = [y for y, *_ in YEARS if len(rmo[y]) >= 4]
    for y, *_ in YEARS:
        print(f"  {y}: readable months {sorted(rmo[y])} → " + ("rules read" if y in years_ok else "not enough months"))
    ex = extrapolate(ts)
    exa = extrapolate(ts, "net_xa")
    per, pan, pxa = {}, {}, {}
    for y, lo, hi in YEARS:
        ty = [t for t in ts if lo <= t["day"] < hi]
        if not ty:
            continue
        print(f"\n== {name} {y} (L1, deposit = size; «owner» = covered + extrapolated by bucket; months * = not readable)")
        for S in SIZES:
            own = [(t, ex[id(t)][S][0]) for t in ty]
            cvr = [(t, ex[id(t)][S][0]) for t in ty if t["cov"]]
            eng = [(t, t["eng"] * S / 500) for t in ty]
            mo_ok = rmo[y]
            m_own = metrics(own, S, lo, hi)
            m_rd = metrics([x for x in own if x[0]["mo"] in mo_ok], S, lo, hi, mo_ok) if mo_ok else None
            b_rd = bps([ex[id(t)][S][:2] for t in ty if t["mo"] in mo_ok]) if mo_ok else (float("nan"),) * 2
            per[(y, S)] = (m_rd or {"mean_mo": float("nan")}, b_rd[0])
            # engine-anchored: the engine trade + the size cost over the 500 $ replay of the same trade (owner values)
            anc = [(t, t["eng"] * S / 500 + ex[id(t)][S][0] - ex[id(t)][500][0] * S / 500) for t in ty]
            m_an = metrics([x for x in anc if x[0]["mo"] in mo_ok], S, lo, hi, mo_ok) if mo_ok else None
            pan[(y, S)] = (m_an or {"mean_mo": float("nan")}, bps([(n, ex[id(t)][S][1]) for t, n in anc if t["mo"] in mo_ok])[0] if mo_ok else float("nan"))
            xa = [(t, exa[id(t)][S][0]) for t in ty]
            m_xa = metrics([x for x in xa if x[0]["mo"] in mo_ok], S, lo, hi, mo_ok) if mo_ok else None
            pxa[(y, S)] = (m_xa or {"mean_mo": float("nan")}, bps([exa[id(t)][S][:2] for t in ty if t["mo"] in mo_ok])[0] if mo_ok else float("nan"))
            cv = [t for t in ty if t["cov"]]
            exh = sum(t["rows"][S]["exh"] for t in cv)
            lab = f"{S:>7,} $" + (" = 500 $ book line" if S == 500 else "")
            if S == 500:
                print(f"  engine (stored)      : {fmt(metrics(eng, S, lo, hi))}")
            print(f"  {lab}")
            print(f"     PRIMARY engine + size cost (book_S − book_500): {fmt(metrics(anc, S, lo, hi))} | net bps {bps([(n, ex[id(t)][S][1]) for t, n in anc])[0]:+.1f}")
            print(f"     bound: prereg book line (owner)  : {fmt(m_own)}")
            print(f"     bound: prereg book, readable mo  : {fmt(m_rd)}")
            print(f"     prereg book, covered only        : {fmt(metrics(cvr, S, lo, hi))}")
            print(f"     bound: exit-anchored (A3)        : {fmt(metrics(xa, S, lo, hi))} | net bps {bps([exa[id(t)][S][:2] for t in ty])[0]:+.1f}")
            ob, om = bps([ex[id(t)][S][:2] for t in ty])
            cb, cm = bps([ex[id(t)][S][:2] for t in cv]) if cv else (float("nan"),) * 2
            tq = sum(t["rows"][S]["take_q"] for t in cv)
            print(f"     net bps owner {ob:+.1f} (mean/trade {om:+.1f}), readable {b_rd[0]:+.1f}, covered {cb:+.1f} (mean/trade {cm:+.1f}) | "
                  f"entry slip vs engine {st.mean(t['rows'][S]['ent_slip_bps'] for t in cv) if cv else float('nan'):+.2f} bps | take fill share "
                  f"{100 * sum(t['rows'][S]['take_fill'] for t in cv) / tq if tq else float('nan'):.1f} % | exhausted {exh}/{len(cv)}"
                  + (" — book exhausted — optimistic" if cv and exh > 0.02 * len(cv) else ""))
            if m_own:
                m_pr = metrics(anc, S, lo, hi)
                print("     months (PRIMARY): " + months_summary(m_pr["months"]) + " | " + "; ".join(f"{m} {v:+.2f}" for m, v in m_pr["months"].items()))
                print("     months (bound: prereg book line): " + "; ".join(f"{m}{'' if m in mo_ok else '*'} {v:+.2f} % (cov {tab[m][1]}/{tab[m][0]})" for m, v in m_own["months"].items()))
        stops_block(name, y, ty)
        bucket_block(name, y, ty)
    print(f"\n== {name} answer (amendment 1 item 1, readable months only)")
    rules(pan, years_ok, "PRIMARY engine + size cost")
    rules(per, years_ok, "bound: prereg book line")
    rules(pxa, years_ok, "bound: exit-anchored")
    spread_split(name, ts)


def stops_block(name, y, ty):
    """item 5: stops per size separately; exit slippage; mean stop loss vs the 500 $ line."""
    cv = [t for t in ty if t["cov"] and t["kind"] == "stop"]
    print(f"  stops {name} {y} (covered stop trades {len(cv)}): size | n | Σ % of deposit | Σ $ | exit slip bps (notional-weighted) | mean stop loss % of position")
    if not cv:
        return
    base = None
    first = {}
    for S in SIZES:
        r = [t["rows"][S] for t in cv]
        w = [(x["exit_slip_bps"], x["ent_usd"]) for x in r if x["exit_slip_bps"] == x["exit_slip_bps"]]
        sl = sum(a * b for a, b in w) / sum(b for _, b in w) if w else float("nan")
        ml = 100 * st.mean(x["net"] / x["ent_usd"] for x in r)
        base = ml if S == 500 else base
        for k in (1.25, 1.5):
            if k not in first and base < 0 and ml < k * base:
                first[k] = S
        print(f"     {S:>7,} | {len(r)} | {100 * sum(x['net'] for x in r) / S:+.1f} | {sum(x['net'] for x in r):+,.0f} | {sl:+.2f} | {ml:+.3f}")
    print(f"     smallest size with mean stop loss > 1,25 × the 500 $ line: {first.get(1.25, 'none')}; > 1,5 ×: {first.get(1.5, 'none')}")


def spread_split(name, ts):
    """critic round 5 item 2: $ paid over the engine price at exits, by trade class (stop / trail / rt / other) and fresh exit spread
    (≤ 10 / > 10 bps), engine market exits apart from the buy-back of unfilled take qty; per year and size (covered)."""
    print(f"\n== {name} exit cost over the engine price (prereg book), covered: class | spread | n | market exits $ | take buy-backs $")
    for y, lo, hi in YEARS:
        cv = [t for t in ts if t["cov"] and lo <= t["day"] < hi]
        for S in SIZES:
            parts = []
            for kd in sorted({t["kind"] for t in cv}):
                for lab, f in (("≤10", lambda x: x <= 10), (">10", lambda x: not x <= 10)):
                    g = [t for t in cv if t["kind"] == kd and f(t["rows"][S]["xspread_bps"])]
                    if g:
                        parts.append(f"{kd} {lab}: n {len(g)} mkt {-sum(t['rows'][S]['xgap_mkt'] for t in g):+,.1f} bb {-sum(t['rows'][S]['xgap_bb'] for t in g):+,.1f}")
            print(f"  {y} {S:>7,} $ | " + " | ".join(parts))


def bucket_block(name, y, ty):
    cv = [t for t in ty if t["cov"]]
    print(f"  liquidity buckets {name} {y} (covered; bid $ within 1 % of mid at entry): size | " + " | ".join(lab for _, lab in BUCKETS))
    for S in SIZES:
        cells = []
        for i in range(len(BUCKETS)):
            g = [t for t in cv if t["bk"] == i]
            b = bps([(t["rows"][S]["net"], t["rows"][S]["ent_usd"]) for t in g]) if g else (float("nan"),)
            cells.append(f"n {len(g)} {b[0]:+.1f} bps Σ {sum(t['rows'][S]['net'] for t in g):+,.0f} $")
        print(f"     {S:>7,} | " + " | ".join(cells))


def july(trades_path, cap_path):
    ts, _ = load(trades_path, cap_path)
    print("\n== July 2025, p 3 stored trades (descriptive, outside rules 1b / 1c; no p 1 run possible, В-266)")
    for name in CELLS:
        g = [t for t in ts if t["cell"] == name and t["mo"] == "2025-07"]
        cv = [t for t in g if t["cov"]]
        print(f"  {name}: trades {len(g)}, covered {len(cv)}; engine Σ {sum(t['eng'] for t in g):+.2f} $ at 500 $")
        for S in SIZES:
            if cv:
                b = bps([(t["rows"][S]["net"], t["rows"][S]["ent_usd"]) for t in cv])
                print(f"     {S:>7,} $: covered Σ {sum(t['rows'][S]['net'] for t in cv):+,.0f} $ = {100 * sum(t['rows'][S]['net'] for t in cv) / S:+.2f} % | {b[0]:+.1f} bps")


def main(a):
    ts, mirror = load(a[0], a[1])
    ts = [t for t in ts if year_of(t)]
    gates(ts, mirror)
    for name in CELLS:
        cell_tables(name, [t for t in ts if t["cell"] == name])
    if len(a) >= 4:
        july(a[2], a[3])


if __name__ == "__main__":
    main(sys.argv[1:])
