#!/usr/bin/env python3
"""TK-983 critic: independent re-count of «one position = the whole deposit» on the stored TK-960 engine cells (no engine run).

  nice -n 19 python3 slots_check.py > out.txt        (srv, /data/tk983; stdlib only)

Cells: K0N + e 0,25 = /data/tk960/b2 x_e25_cn; K5N + e 0,25 = /data/tk960/b3 k5n_e25 (binary alpha-tk903.ecd4e417).
Rows: the same window cut as /data/tk960/code/cmp.py `ld` (checked: n and Σ equal). $ = engine net × 5 (500 $ engine notional → 2 500 $).
Position = deposit: trade return = pnl / 2 500 × L (both lots filled = the whole deposit; lot 2 unfilled = half).
"""
import collections
import csv
import datetime as dt
import json
import math
import statistics as st
import sys

sys.path.insert(0, "/data/tk960/code")
import cmp as C  # noqa: E402

DAY = 86_400_000
CELLS = [("K0N+e", "/data/tk960/b2", "x_e25_cn"), ("K5N+e", "/data/tk960/b3", "k5n_e25")]
YEARS = (("2025", "2025-01-01", "2026-01-01"), ("2026", "2026-01-01", "2026-12-01"))
OUT = {}


def load(root, cell):
    rows, rej, lot2c = [], [0] * 6, [0] * 4
    for w, t0, lo, hi in C.W25 + C.W26:
        p = f"{root}/run/{w}/{cell}"
        b = C.ms(t0)
        meta = json.load(open(f"{p}/meta.json"))["short"]
        rk = [k for k in meta if k.startswith("rej_")][0]
        rej = [a + x for a, x in zip(rej, meta[rk])]
        lk = [k for k in meta if k.startswith("lot2_")][0]
        lot2c = [a + x for a, x in zip(lot2c, meta[lk])]
        lots = {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{p}/short-lots.csv"))}
        orders = collections.defaultdict(list)
        for r in csv.DictReader(open(f"{p}/short-orders.csv")):
            orders[(r["sym"], r["level"], r["sig_ms"])].append(r)
        ref = C.ld(p, w, t0, lo, hi)
        mine = []
        for r in csv.DictReader(open(f"{p}/short-trades.csv")):
            ent = b + int(r["entry_ms"])
            d = C.day_of(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > C.FWD_FORCED_AFTER and r["kind"] == "forced":
                continue
            k = (r["sym"], r["level"], r["sig_ms"])
            od = orders[k]
            fills = [o for o in od if o["role"] in ("e1", "e2") and o["event"] == "fill"]
            notional = sum(int(o["size_u"]) for o in fills) / 1e6 * 5
            e1 = {o["lot"]: int(o["px_e8"]) for o in fills}
            st0 = {o["lot"]: int(o["px_e8"]) for o in od if o["role"] == "stop" and o["event"] == "place" and o["note"] == "entry"}
            stops = collections.defaultdict(list)
            for o in od:
                if o["role"] == "stop" and o["event"] in ("place", "reprice"):
                    stops[o["lot"]].append(int(o["px_e8"]))
            sfill = {o["lot"]: int(o["px_e8"]) for o in od if o["role"] == "stop" and o["event"] == "fill"}
            # adverse bound per lot (short: adverse = price up): stopped → stop fill; else the widest stop the lot ever had
            mae_usd, widen = 0.0, 0
            for lot, ep in e1.items():
                u = sum(int(o["size_u"]) for o in fills if o["lot"] == lot) / 1e6 * 5
                worst = sfill.get(lot, max(stops.get(lot, [ep])))
                mae_usd += u * max(0.0, (worst - ep) / ep)
                if lot in st0 and max(stops[lot]) > st0[lot]:
                    widen += 1
            places = [int(o["ms"]) for o in od if o["event"] == "place"]
            ends = [int(o["ms"]) for o in od if o["event"] in ("fill", "cancel")]
            pnl = float(r["net"]) * 5
            lt = lots.get(k, {})
            mine.append(dict(w=w, sym=r["sym"], ent=ent, ext=b + int(r["exit_ms"]), day=d, mo=d[:7], pnl=pnl,
                             cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small", kind=r["kind"],
                             gross=float(r["gross"]) * 5, fees=float(r["fees"]) * 5, fund=float(r["funding"]) * 5, notional=notional,
                             lot2=lt.get("lot2", "?"), net12=(float(lt.get("net1", 0)) + float(lt.get("net2", 0))) * 5,
                             sdist=max(((st0[l] - e1[l]) / e1[l] for l in st0 if l in e1), default=float("nan")),
                             mae_usd=mae_usd, widen=widen, res0=b + min(places) if places else ent, res1=b + max(ends) if ends else 0,
                             nfill=len(fills)))
        assert len(mine) == len(ref) and abs(sum(x["pnl"] for x in mine) - sum(x["pnl"] for x in ref)) < 1e-6, (w, len(mine), len(ref))
        rows += mine
    return sorted(rows, key=lambda r: (r["ent"], r["sym"])), rej, lot2c


def overlap_stats(rs, lo, hi):
    ev = sorted([(r["ent"], 1) for r in rs] + [(r["ext"], -1) for r in rs])
    t_prev, k, t1, t2 = lo, 0, 0, 0
    for t, d in ev:
        if k >= 1:
            t1 += t - t_prev
        if k >= 2:
            t2 += t - t_prev
        k += d
        t_prev = t
    tot = hi - lo
    return 100 * t1 / tot, 100 * t2 / tot, st.median([(r["ext"] - r["ent"]) / 60000 for r in rs])


def first_come(rs):
    kept, drop, busy_until = [], [], -1
    for r in rs:
        if r["ent"] >= busy_until:
            kept.append(r)
            busy_until = r["ext"]
        else:
            drop.append(r)
    return kept, drop


def second_half(rs):
    """keep all; a trade that enters while another is open gets half the deposit (live-implementable at L ≥ 1,5)."""
    out, open_ = [], []
    for r in rs:
        open_ = [e for e in open_ if e > r["ent"]]
        out.append((r, 0.5 if open_ else 1.0))
        open_.append(r["ext"])
    return out


def metrics(wr, L, lo, hi):
    """wr = [(row, weight)]; trade return x = pnl / 2 500 × weight × L, compounded in exit order."""
    lo_ms, hi_ms = C.ms(lo), C.ms(hi)
    wr = sorted(wr, key=lambda t: t[0]["ext"])
    eq = pk = 1.0
    dd = 0.0
    last, gap = lo_ms, 0.0
    first_ent = wr[0][0]["ent"]
    last_c, gap_c = first_ent, 0.0
    mo = collections.OrderedDict()
    nd = round((hi_ms - lo_ms) / DAY)
    dayr = [1.0] * nd
    xs, cls = [], []
    for r, w in wr:
        x = r["pnl"] / 2500 * w * L
        eq *= 1 + x
        xs.append(x)
        cls.append(r["cl"])
        m = mo.setdefault(r["mo"], 1.0)
        mo[r["mo"]] = m * (1 + x)
        di = min(nd - 1, max(0, (r["ext"] - lo_ms) // DAY))
        dayr[di] *= 1 + x
        if eq > pk + 1e-12:
            gap = max(gap, (r["ext"] - last) / DAY)
            gap_c = max(gap_c, (r["ext"] - last_c) / DAY)
            pk, last, last_c = eq, r["ext"], r["ext"]
        dd = max(dd, 1 - eq / pk)
    gap = max(gap, (hi_ms - last) / DAY)
    gap_c = max(gap_c, (wr[-1][0]["ext"] - last_c) / DAY)
    mv = [(v - 1) * 100 for v in mo.values()]
    dr = [v - 1 for v in dayr]
    sh = st.mean(dr) / st.stdev(dr) * math.sqrt(365)
    stp = [x for x, c in zip(xs, cls) if c == "stop"]
    sml = [x for x, c in zip(xs, cls) if c == "small"]
    win = [x for x, c in zip(xs, cls) if c == "win"]
    ss = mm = a = b = 0
    for c in cls:
        a = a + 1 if c == "stop" else 0
        b = b + 1 if c != "win" else 0
        ss, mm = max(ss, a), max(mm, b)
    loss = stp + sml
    return dict(n=len(xs), comp=100 * (eq - 1), simple=100 * sum(xs), mean_mo=st.mean(mv), ge3=sum(v >= 3 for v in mv), neg=sum(v < 0 for v in mv), nmo=len(mv),
                worst_mo=min(mv), best_mo=max(mv), dd=100 * dd, gap=gap, gap_coord=gap_c, sharpe=sh, stops=(len(stp), 100 * sum(stp)), small=(len(sml), 100 * sum(sml)),
                avg_stop=100 * st.mean(stp) if stp else 0, worst_tr=100 * min(xs), wr=100 * len(win) / len(xs), ss=ss, mm=mm,
                rr=(st.mean(win) / abs(st.mean(loss))) if win and loss else float("nan"), months={k: round((v - 1) * 100, 2) for k, v in mo.items()})


def fmt(m):
    return (f"n {m['n']} | comp {m['comp']:+.1f} % simple {m['simple']:+.1f} | mean mo {m['mean_mo']:+.2f} | ≥3 % {m['ge3']}/{m['nmo']} | <0 {m['neg']} | "
            f"worst/best mo {m['worst_mo']:+.2f}/{m['best_mo']:+.2f} | maxDD {m['dd']:.1f} | new-high gap {m['gap']:.0f} d (coord method {m['gap_coord']:.0f}) | "
            f"Sharpe {m['sharpe']:.2f} | stops {m['stops'][0]}·{m['stops'][1]:+.1f} % | small {m['small'][0]}·{m['small'][1]:+.1f} % | avg stop {m['avg_stop']:+.2f} | "
            f"worst trade {m['worst_tr']:+.2f} | WR {m['wr']:.1f} | st×{m['ss']} −×{m['mm']} | R:R {m['rr']:.2f}")


def main():
    for name, root, cell in CELLS:
        rs, rej, lot2c = load(root, cell)
        print(f"\n######## {name}  rows {len(rs)}  rej [consumed,busy,coin_pause,global_pause,cap,no_outcome] {rej}  lot2 [now,later,cancelled,rejected] {lot2c}")
        # item 1: pnl identity, notional, funding
        idd = max(abs(r["pnl"] - (r["gross"] - r["fees"] + r["fund"])) for r in rs)
        lots_id = max(abs(r["pnl"] - r["net12"]) for r in rs)
        nd = collections.Counter(round(r["notional"]) for r in rs)
        fz = [r["fund"] for r in rs if r["fund"] != 0]
        print(f"item1: max|pnl-(gross-fees+funding)| {idd:.2e}; max|pnl-(net1+net2)×5| {lots_id:.2e}; filled notional $ {dict(nd)}; lot2 flags {dict(collections.Counter(r['lot2'] for r in rs))};"
              f" fills/trade {dict(collections.Counter(r['nfill'] for r in rs))}; fee % of filled notional mean {100 * st.mean(r['fees'] / r['notional'] for r in rs):.4f};"
              f" funding nonzero {len(fz)} Σ {sum(fz):+.2f} $ (all pnl Σ {sum(r['pnl'] for r in rs):+.1f})")
        print(f"item2: reserved before entry (first place < entry) max {max(r['ent'] - r['res0'] for r in rs)} ms; last order event after exit max {max(r['res1'] - r['ext'] for r in rs)} ms;"
              f" stop widened (lots) {sum(r['widen'] for r in rs)}")
        sd = [100 * r["sdist"] for r in rs if r["sdist"] == r["sdist"]]
        mae = sorted(100 * r["mae_usd"] / 2500 for r in rs)
        print(f"item3: initial stop dist % of price: median {st.median(sd):.2f} p95 {sorted(sd)[int(.95 * len(sd))]:.2f} max {max(sd):.2f}; adverse bound % of deposit at L1: p99 {mae[int(.99 * len(mae))]:.2f} max {mae[-1]:.2f} (L3 ×3 = {3 * mae[-1]:.2f})")
        kept, drop = first_come(rs)
        OUT[name] = {}
        for y, lo, hi in YEARS:
            ry = [r for r in rs if lo <= r["day"] < hi]
            o1, o2, hold = overlap_stats(ry, C.ms(lo), C.ms(hi))
            ky = [r for r in kept if lo <= r["day"] < hi]
            dy = [r for r in drop if lo <= r["day"] < hi]
            print(f"\n== {name} {y}: all {len(ry)} kept {len(ky)} dropped {len(dy)} (Σ {sum(r['pnl'] for r in dy):+.1f} $; stops {sum(r['cl'] == 'stop' for r in dy)}, wins {sum(r['cl'] == 'win' for r in dy)}, small {sum(r['cl'] == 'small' for r in dy)});"
                  f" open {o1:.2f} % of time, ≥2 open {o2:.3f} %, median hold {hold:.2f} min; dropped same coin as the open one: "
                  f"{sum(1 for r in dy if any(k['sym'] == r['sym'] and k['ent'] <= r['ent'] < k['ext'] for k in ky))}")
            OUT[name][y] = {}
            for lab, wr in (("first-come (coord rule)", [(r, 1.0) for r in ky]), ("keep all, each = deposit", [(r, 1.0) for r in ry]),
                            ("keep all, 2nd while open = ½", [t for t in second_half(rs) if lo <= t[0]["day"] < hi])):
                for L in (1, 3):
                    m = metrics(wr, L, lo, hi)
                    OUT[name][y][f"{lab} L{L}"] = m
                    print(f"  {lab:30s} L{L}: {fmt(m)}")
            dm = collections.defaultdict(lambda: [0, 0.0, 0])
            for r in dy:
                dm[r["mo"]][0] += 1
                dm[r["mo"]][1] += r["pnl"]
                dm[r["mo"]][2] += r["cl"] == "stop"
            print("  dropped by month (n, $, stops): " + "; ".join(f"{k} {v[0]}·{v[1]:+.1f}·{v[2]}" for k, v in sorted(dm.items())))
            m1 = OUT[name][y]["first-come (coord rule) L1"]["months"]
            m2 = OUT[name][y]["keep all, 2nd while open = ½ L1"]["months"]
            m3 = OUT[name][y]["keep all, each = deposit L1"]["months"]
            print("  months L1 first-come / ½ / all: " + "; ".join(f"{k} {m1.get(k, 0):+.2f}/{m2.get(k, 0):+.2f}/{m3.get(k, 0):+.2f}" for k in m3))
    json.dump(OUT, open("tk983-out.json", "w"), indent=1, default=str)


def vessels(rows, basis):
    """owner «сообщающиеся сосуды»: per class n and simple % of deposit (Σ pnl / basis × 100), plus mean filled position % of deposit."""
    out = {}
    for c in ("stop", "small", "win"):
        x = [r["pnl"] for r in rows if r["cl"] == c]
        out[c] = (len(x), 100 * sum(x) / basis)
    out["n"] = len(rows)
    out["net"] = 100 * sum(r["pnl"] for r in rows) / basis
    out["size"] = 100 * st.mean(r["notional"] / 5 / 500 * 2500 / basis for r in rows) if rows else 0.0
    return out


def vessels_main():
    for name, root, cell in CELLS:
        rs, _, _ = load(root, cell)
        kept, drop = first_come(rs)
        for y, lo, hi in YEARS:
            ms_ = sorted({r["mo"] for r in rs if lo <= r["day"] < hi})
            print(f"\n== vessels {name} {y}: month | A = 1/3 deposit, all trades (Σ/7 500) | B = whole deposit, one at a time (Σ/2 500) | dropped (Σ/2 500 at full size)")
            tot = {"A": [], "B": [], "D": []}
            for m in ms_ + ["MEAN/MONTH"]:
                if m == "MEAN/MONTH":
                    k = len(ms_)
                    vs = {}
                    for lab in tot:
                        v = tot[lab]
                        vs[lab] = {c: (sum(x[c][0] for x in v) / k, sum(x[c][1] for x in v) / k) for c in ("stop", "small", "win")}
                        vs[lab].update(n=sum(x["n"] for x in v) / k, net=sum(x["net"] for x in v) / k, size=st.mean(x["size"] for x in v if x["n"]))
                else:
                    vs = dict(A=vessels([r for r in rs if r["mo"] == m], 7500), B=vessels([r for r in kept if r["mo"] == m], 2500),
                              D=vessels([r for r in drop if r["mo"] == m], 2500))
                    for lab in tot:
                        tot[lab].append(vs[lab])
                print(f"  {m} | " + " | ".join(
                    f"{lab}: n {v['n']:.1f} st {v['stop'][0]:.1f}·{v['stop'][1]:+.2f} sm {v['small'][0]:.1f}·{v['small'][1]:+.2f} w {v['win'][0]:.1f}·{v['win'][1]:+.2f} net {v['net']:+.2f} size {v['size']:.0f}"
                    for lab, v in vs.items()))


if __name__ == "__main__":
    main()
    vessels_main()
