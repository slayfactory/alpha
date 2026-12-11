#!/usr/bin/env python3
"""TK-1000 critic read (srv, read only): the new days 14.11–10.12.2026 of the four TK-999 lines, recomputed from the engine rows and the tick store.

  systemd-run --unit=tk1000c-read --wait --collect -p MemoryMax=8G -p CPUQuota=100% -p Nice=15 /data/tk592/venv/bin/python -I /data/tk1000/critic/critic_read.py > critic-read.txt

Sections: [store] coin-days of the 27 days in the tick store (522 live contracts, the 17 left out, sizes per day, headers of 08.12–10.12);
[rows] the new-day table by line and by sub-period (14.11–04.12 read before by the TK-998 critic for the base · 05.12–06.12 stored, not read · 10.12 new download), month split, trade list;
[stored] new `fwd` window against the stored TK-999 `fwd` (bot tree), all four cells, trade by trade;
[rule] the 60-s rule recomputed from the ticks for every new-day trade (10 bps our way, level touch, close at 60 s against the entry, busy flag X against the median) against the engine's exits;
[river] RIVERUSDT 10.12 second by second and the two 10 % stop fills; [page] the page files against the engine rows."""
import csv
import datetime as dt
import json
import os
import struct
import sys

sys.path.insert(0, "/data/tk891/code")
sys.path.insert(1, "/data/tk985/code-s1b-a3")
import numpy as np  # noqa: E402
import ev_tape as T  # noqa: E402
import tape as TP  # noqa: E402

ROOT, OLD = "/data/tk1000/p/run", "/data/tk999/p/run"
STORE, W = "/data/p42-tk599/tick-store", "/data/tk1000/w"
PAGE = "/data/pages/ml/data"
LAST = "2026-12-10"
LINES = [("tk999-base", "x_e25_cn"), ("tk999-sk1", "x_e25_cn_sk1"), ("tk999-s10-sk", "cn_s10p0_m1_sk"), ("tk999-s10f-sk", "cn_s10p0_m2_sk")]
N, HIST, FAV = 60, 1800, 10
DAY = 86_400_000


def days(lo, hi):
    a, b = dt.date.fromisoformat(lo), dt.date.fromisoformat(hi)
    return [(a + dt.timedelta(i)).isoformat() for i in range((b - a).days + 1)]


def utc(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%d.%m %H:%M:%S")


def store():
    print("## [store]")
    live = open(f"{W}/universe/symbols-crypto.txt").read().strip().split(",")
    c539 = open(f"{W}/universe/symbols-crypto-c539.txt").read().strip().split(",")
    con = {r["symbol"]: r for r in csv.DictReader(open(f"{W}/universe/contracts.csv"))}
    print(f"c539 {len(c539)}, live on D {len(live)}, live not in c539 {len(set(live) - set(c539))}")
    out = sorted(set(c539) - set(live))
    late = [(s, con[s]["last_day"], con[s]["status"]) for s in out if s in con and con[s]["last_day"] >= "2026-11-14"]
    print(f"left out {len(out)}: last archive day min {min(con[s]['last_day'] for s in out if s in con)} max {max(con[s]['last_day'] for s in out if s in con)}; with a day >= 14.11: {late}; not in contracts.csv: {[s for s in out if s not in con]}")
    stored = [s for s in out for d in days("2026-11-14", LAST) if os.path.exists(f"{STORE}/{s}/{s}-{d}.tk")]
    print(f"left-out contracts with a store file in 14.11–10.12: {sorted(set(stored))}")
    first_late = [(s, con[s]["first_day"]) for s in live if con[s]["first_day"] > "2026-11-14"]
    print(f"live contracts first listed after 14.11: {first_late}")
    miss, tot = [], 0
    print("day | files | GB | missing")
    for d in days("2026-11-14", LAST):
        n = b = 0
        for s in live:
            p = f"{STORE}/{s}/{s}-{d}.tk"
            try:
                b += os.path.getsize(p)
                n += 1
            except OSError:
                if con[s]["first_day"] <= d <= con[s]["last_day"]:
                    miss.append((s, d))
        tot += n
        print(f"{d} | {n} | {b / 1e9:.3f} | {sum(1 for x in miss if x[1] == d)}")
    print(f"coin-days present {tot} of {len(live) * 27}; missing inside a contract's listed life: {len(miss)} {miss[:10]}")
    bad = nq = rows = 0
    for d in days("2026-12-08", LAST):
        for s in live:
            try:
                head = open(f"{STORE}/{s}/{s}-{d}.tk", "rb").read(96)
            except OSError:
                continue
            ver, size, _, _, n = struct.unpack_from("<IQqII", head, 4)
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            _, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            bad += head[:4] != b"TK42" or ver != 2 or bool(flags & 7)
            nq += raw_q == 0 and n > 0
            rows += n
    print(f"08.12–10.12 headers: bad {bad}, trades without a quantity block {nq}, rows {rows}")
    # archive listing: every listed aggTrades day of the live contracts in 14.11–10.12
    want = 0
    for ln in open(f"{W}/list/files.tsv"):
        v = ln.split("\t")
        if v[0] == "aggTrades" and "2026-11-14" <= v[2] <= LAST and v[1] in con and v[1] in set(c539):
            want += 1
    print(f"archive listing: aggTrades coin-days 14.11–10.12 of c539 contracts {want}")


def load(root, cell, fwd_hi=LAST):
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", fwd_hi)
    T.FWD_FORCED_AFTER = "2026-11-24"
    return T.load_cell(root, cell)


def three(rows):
    o = []
    for c in ("stop", "small", "win"):
        v = [r["pnl"] / 25 for r in rows if r["cl"] == c]
        o.append(f"{len(v)} · {sum(v):+.2f}")
    return " | ".join(o) + f" | {sum(r['pnl'] for r in rows) / 25:+.2f}"


def rows_part():
    print("\n## [rows] % of the deposit, position = deposit, first-come")
    cells = {}
    for tag, cell in LINES:
        allr = load(ROOT, cell)
        nfc = sum(1 for r in allr if not r["fc"] and r["day"] >= "2026-11-14")
        rows = [r for r in allr if r["fc"]]
        cells[tag] = rows
        new = [r for r in rows if "2026-11-14" <= r["day"] <= LAST]
        old = [r for r in rows if r["day"] <= "2026-11-13"]
        print(f"\n### {tag} ({cell}); new-day rows dropped by first-come: {nfc}; forced rows in the new fwd file: {sum(1 for r in csv.DictReader(open(f'{ROOT}/fwd/{cell}/short-trades.csv')) if r['kind'] == 'forced')}")
        print("period | n | stops | small | wins | net")
        print(f"old to 13.11 | {len(old)} | {three(old)}")
        print(f"new 14.11–10.12 | {len(new)} | {three(new)}")
        for nm, lo, hi in (("14.11–04.12", "2026-11-14", "2026-12-04"), ("05.12–06.12", "2026-12-05", "2026-12-06"), ("07.12–09.12", "2026-12-07", "2026-12-09"), ("10.12", "2026-12-10", "2026-12-10"),
                           ("Nov 14–30", "2026-11-14", "2026-11-30"), ("Dec 1–10", "2026-12-01", "2026-12-10"), ("Nov 1–13", "2026-11-01", "2026-11-13"), ("Nov whole", "2026-11-01", "2026-11-30")):
            v = [r for r in rows if lo <= r["day"] <= hi]
            print(f"{nm} | {len(v)} | {three(v)}")
        worst = sorted(new, key=lambda r: r["pnl"])[:3]
        print("worst 3:", [(r["sym"], r["day"], r["kind"], round(r["pnl"] / 25, 2)) for r in worst], "| net without the worst:", round(sum(r["pnl"] for r in new) / 25 - worst[0]["pnl"] / 25, 2))
        best = sorted(new, key=lambda r: -r["pnl"])[:1]
        print("best:", [(r["sym"], r["day"], r["kind"], round(r["pnl"] / 25, 2)) for r in best])
        # day-level: the old period's worst 27-day stretches (rolling sum of daily %), to place the new 27 days
        d0 = dt.date(2025, 8, 1)
        S = [0.0] * ((dt.date(2026, 11, 13) - d0).days + 1)
        for r in old:
            S[(dt.date.fromisoformat(r["day"]) - d0).days] += r["pnl"] / 25
        roll = [sum(S[i:i + 27]) for i in range(len(S) - 26)]
        newsum = sum(r["pnl"] for r in new) / 25
        print(f"old period rolling 27-day sums: n {len(roll)}, min {min(roll):+.2f}, p5 {np.percentile(roll, 5):+.2f}, median {np.median(roll):+.2f}, share <= new ({newsum:+.2f}): {sum(1 for x in roll if x <= newsum) / len(roll) * 100:.1f} %, share < 0: {sum(1 for x in roll if x < 0) / len(roll) * 100:.1f} %")
        # win rate of the old period by rolling 24 trades
        wn = [1 if r["pnl"] > 0 else 0 for r in old]
        k = len(new)
        rw = [sum(wn[i:i + k]) for i in range(len(wn) - k + 1)]
        nw = sum(1 for r in new if r["pnl"] > 0)
        print(f"old period rolling {k}-trade win counts: min {min(rw)}, share <= new ({nw}): {sum(1 for x in rw if x <= nw) / len(rw) * 100:.1f} %")
    print("\n### trade list, new days (base | sk1 | s10-sk | s10f-sk: kind pct age_s)")
    keys = sorted({(r["ent"], r["sym"]) for t in cells for r in cells[t] if "2026-11-14" <= r["day"] <= LAST})
    idx = {t: {(r["ent"], r["sym"]): r for r in cells[t]} for t in cells}
    for k in keys:
        cols = []
        for t, _ in LINES:
            r = idx[t].get(k)
            cols.append("—" if r is None else f"{r['kind']} {r['pnl'] / 25:+.2f} {int((r['ext'] - r['ent']) / 1000)}s")
        print(f"{utc(k[0])} {k[1]} | " + " | ".join(cols))
    return cells


def stored_part():
    print("\n## [stored] new fwd (archive) against the stored TK-999 fwd (bot tree), owned days 25.11 on")
    for tag, cell in LINES:
        a = {(r["sym"], r["ent"]): (r["kind"], round(r["pnl"], 6), r["ext"]) for r in load(ROOT, cell) if r["w"] == "fwd"}
        b = {(r["sym"], r["ent"]): (r["kind"], round(r["pnl"], 6), r["ext"]) for r in load(OLD, cell) if r["w"] == "fwd"}
        same = [k for k in a if k in b and a[k] == b[k]]
        diff = [(k[0], utc(k[1]), b[k], a[k]) for k in a if k in b and a[k] != b[k]]
        print(f"{tag}: new {len(a)}, stored {len(b)}, identical {len(same)}, different {len(diff)} {diff[:4]}, only stored {[(k[0], utc(k[1]), b[k][0]) for k in b if k not in a]}, only new {[(k[0], utc(k[1]), a[k][0], round(a[k][1] / 25, 2)) for k in a if k not in b]}")
        n1a = {(r["sym"], r["ent"]): (r["kind"], round(r["pnl"], 6)) for r in T.load_cell(OLD, cell, ["n1"])}
        print(f"   n1 (owned 14.11–24.11): {len(n1a)} trades in the stored TK-999 run")
    # overlap n1 (T0 25.10) against the new fwd (T0 05.11) on 19.11–24.11, raw files
    for tag, cell in LINES[:1]:
        def raw(p, t0):
            b = T.ms_of(t0)
            return {(r["sym"], b + int(r["entry_ms"])): (r["kind"], r["net"]) for r in csv.DictReader(open(p))}
        x, y = raw(f"{OLD}/n1/{cell}/short-trades.csv", "2026-10-25"), raw(f"{ROOT}/fwd/{cell}/short-trades.csv", "2026-11-05")
        lo, hi = T.ms_of("2026-11-19"), T.ms_of("2026-11-25")
        xs, ys = {k: v for k, v in x.items() if lo <= k[1] < hi}, {k: v for k, v in y.items() if lo <= k[1] < hi}
        print(f"{tag} raw overlap 19.11–24.11: n1 {len(xs)}, new fwd {len(ys)}, identical {sum(1 for k in xs if ys.get(k) == xs[k])}")




def span(sym, a, b):
    ts, ps, qs, bs = [], [], [], []
    for d in range(a // DAY, b // DAY + 1):
        x = TP.read_day(sym, d)
        if x is None:
            print(f"   !! no store day {sym} {d}")
            continue
        t, p, q, bm = x
        i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "right")
        ts.append(t[i0:i1]); ps.append(p[i0:i1]); qs.append(q[i0:i1]); bs.append(bm[i0:i1])
    return np.concatenate(ts), np.concatenate(ps), np.concatenate(qs), np.concatenate(bs)


def rule(sym, ent, e, lvl, verbose=False):
    """The 60-s rule from the ticks (a short): returns dict(fav = best 1-s close our way bps, sec_fav = its second, c60 = close of bar ke + N against the entry bps (+ = against us), touch, x, med, busy, fire)."""
    ke = ent // 1000
    t, p, q, bm = span(sym, (ke - HIST) * 1000, (ke + N + 1) * 1000 + 120_000)
    sec = t // 1000
    # 1-s closes with carry: bars ke … ke + N
    closes, last = [], None
    i = np.searchsorted(t, ent, "left")      # the fill trade itself and later
    pre = p[:i]
    last = int(pre[-1]) if len(pre) else e
    for s in range(ke, ke + N + 1):
        m = (sec == s) & (t >= ent) if s == ke else (sec == s)
        if m.any():
            last = int(p[m][-1])
        closes.append(last)
    fav = [(e - c) / e * 1e4 for c in closes[1:]]
    best = max(fav)
    c60 = (closes[-1] - e) / e * 1e4
    win = (t >= ent) & (t < (ke + N + 1) * 1000)
    touch = bool((p[win] <= lvl).any()) if lvl else False
    lowest = (e - int(p[win].min())) / e * 1e4
    flow = np.where(bm, p.astype(np.float64) * q, 0.0)
    bins = np.zeros(HIST + 1 + N)
    k = sec - (ke - HIST)
    ok = (k >= 0) & (k < len(bins))
    np.add.at(bins, k[ok], flow[ok])
    x = bins[HIST + 1:].sum()
    cs = np.concatenate([[0.0], np.cumsum(bins[:HIST])])
    roll = cs[N:] - cs[:-N]
    med = float(np.median(roll))
    busy = x > 0 and x >= med
    dead = best >= FAV
    fire = (not dead) and (not touch) and closes[-1] >= e and busy
    tt = t[t >= (ke + N + 1) * 1000]
    out = dict(fav=best, sec_fav=int(np.argmax(np.array(fav) >= FAV)) + 1 if dead else None, low=lowest, c60=c60, touch=touch, x=x / 1e8, med=med / 1e8, pct=float((roll <= x).mean() * 100), busy=bool(busy), dead=dead, fire=bool(fire),
               t_dec=int(tt[0]) if len(tt) else None)
    if verbose:
        print("   sec | 1-s close our way, bps | taker-sell notional of the second, $")
        for j, s in enumerate(range(ke + 1, ke + N + 1)):
            if j % 5 == 4 or fav[j] >= FAV and (j == 0 or fav[j - 1] < FAV):
                print(f"   +{j + 1:2d} s | {fav[j]:+7.1f} | {bins[HIST + 1 + j] / 1e8:10.0f}")
    return out


def rule_part(cells):
    print("\n## [rule] the 60-s rule from the ticks, every new-day trade of the 10 % stop + rule line (tk999-s10-sk)")
    print("entry UTC | coin | base: kind pct age | rule line: kind pct | best 1-s close our way bps (sec) | lowest print our way bps | close 60 s against, bps | level touched | X $ / median $ (pct of history) | ticks say | engine | match")
    base = {(r["ent"], r["sym"]): r for r in cells["tk999-base"]}
    ok = n = 0
    for r in cells["tk999-s10-sk"]:
        if not ("2026-11-14" <= r["day"] <= LAST):
            continue
        b = base.get((r["ent"], r["sym"]))
        age = (r["ext"] - r["ent"]) / 1000
        z = rule(r["sym"], r["ent"], r["ent_px"], r["level_e8"])
        alive = z["t_dec"] is not None and (r["kind"] == "sb" or r["ext"] >= z["t_dec"])
        say = "exit" if z["fire"] and alive else ("closed before 60 s" if not alive else "no: " + ", ".join(w for w, f in (("went 10 bps our way", z["dead"]), ("level touched", z["touch"]), ("close under the entry", z["c60"] < 0), ("quiet coin", not z["busy"])) if f))
        eng = "exit" if r["kind"] == "sb" else "no"
        m = (say == "exit") == (eng == "exit")
        ok += m
        n += 1
        bs = "—" if b is None else f"{b['kind']} {b['pnl'] / 25:+.2f} {int((b['ext'] - b['ent']) / 1000)}s"
        print(f"{utc(r['ent'])} | {r['sym']} | {bs} | {r['kind']} {r['pnl'] / 25:+.2f} {int(age)}s | {z['fav']:+.1f} ({z['sec_fav']}) | {z['low']:+.1f} | {z['c60']:+.1f} | {int(z['touch'])} | {z['x']:.0f} / {z['med']:.0f} ({z['pct']:.0f}) | {say} | {eng} | {'ok' if m else 'DIFF'}")
    print(f"ticks against the engine: {ok} of {n}")


def river(cells):
    print("\n## [river] RIVERUSDT 10.12.2026")
    r = next(x for x in cells["tk999-s10-sk"] if x["sym"] == "RIVERUSDT" and x["day"] == LAST)
    b = next(x for x in cells["tk999-base"] if x["sym"] == "RIVERUSDT" and x["day"] == LAST)
    e, lvl, ent = r["ent_px"], r["level_e8"], r["ent"]
    print(f"entry {utc(ent)} UTC at {e / 1e8:.6f}, level {lvl / 1e8:.6f} ({(e - lvl) / e * 1e4:.1f} bps under the entry); base exit {b['kind']} {utc(b['ext'])} ({(b['ext'] - ent) / 1000:.0f} s) {b['pnl'] / 25:+.2f} %; 10 % line exit {r['kind']} {utc(r['ext'])} ({(r['ext'] - ent) / 1000:.0f} s) {r['pnl'] / 25:+.2f} %")
    for o in r["orders"]:
        if o[2] == "fill":
            print(f"   fill lot {o[0]} {o[1]} {utc(o[3])}.{o[3] % 1000:03d} px {o[4] / 1e8:.6f} ({(o[4] - e) / e * 1e4:+.1f} bps from the entry) trigger {utc(o[7]) if o[7] else '—'} note {o[6]}")
    z = rule(r["sym"], ent, e, lvl, verbose=True)
    print("   rule:", {k: (round(v, 1) if isinstance(v, float) else v) for k, v in z.items()})
    t, p, q, bm = span("RIVERUSDT", ent, r["ext"] + 60_000)
    adv = (p - e) / e * 1e4
    print("   path (against us, bps of the entry): age | last | worst so far | best so far")
    for a in (10, 30, 47, 60, 61, 90, 120, 180, 300, 549, 900, 1800, 3600, 5400, 7200, 9000, 10260, 10590):
        m = t <= ent + a * 1000
        if m.any():
            print(f"   {a:6d} s | {adv[m][-1]:+8.1f} | {adv[m].max():+8.1f} | {adv[m].min():+8.1f}")
    for thr in (10, 25, 50, 100, 250, 500, 1000):
        i = np.argmax(adv >= thr)
        print(f"   first print {thr} bps against: {(t[i] - ent) / 1000:.1f} s" if adv[i] >= thr else f"   never {thr} bps against")
    j = np.argmax(adv <= -10)
    print(f"   first print 10 bps our way: {(t[j] - ent) / 1000:.1f} s; first print at or under the level: {((t[np.argmax(p <= lvl)] - ent) / 1000) if (p <= lvl).any() else None}")
    for o in r["orders"]:
        if o[1] == "stop" and o[2] == "fill":
            trig, fms, fpx = o[7], o[3], o[4]
            stop_px = next(x[4] for x in r["orders"] if x[1] == "stop" and x[2] == "place" and x[0] == o[0])
            w = (t >= trig - 2000) & (t <= trig + 5000)
            w1 = (t >= trig) & (t <= trig + 1000)
            print(f"   stop lot {o[0]}: stop px {stop_px / 1e8:.6f}, trigger {utc(trig)}.{trig % 1000:03d}, fill +{fms - trig} ms at {fpx / 1e8:.6f} ({(fpx - stop_px) / stop_px * 1e4:+.1f} bps past the stop); prints in the next 1 s: n {int(w1.sum())}, min {p[w1].min() / 1e8:.6f}, max {p[w1].max() / 1e8:.6f} ({(p[w1].max() - stop_px) / stop_px * 1e4:+.1f} bps), buy-aggressor notional {float((p[w1] * q[w1] * ~bm[w1]).sum()) / 1e8:.0f} $; prints −2 … +5 s: {int(w.sum())}")
            k = np.searchsorted(t, trig, "left")
            print("      prints around the trigger:", [(int(t[x] - trig), round(p[x] / 1e8, 6), "buy" if not bm[x] else "sell", round(float(p[x] * q[x]) / 1e8)) for x in range(max(0, k - 3), min(len(t), k + 6))])
    print(f"   after the 10 % stop: highest print within 60 s {((p.max() - e) / e * 1e4):+.0f} bps of the entry")
    # the four base stops: age at the stop and the rule's read
    print("\n### the 4 stops of the base line")
    for b in cells["tk999-base"]:
        if "2026-11-14" <= b["day"] <= LAST and b["kind"] == "stop":
            z = rule(b["sym"], b["ent"], b["ent_px"], b["level_e8"])
            tt, pp, _, _ = span(b["sym"], b["ent"], b["ext"])
            lots = sorted({o[0] for o in b["orders"] if o[2] == "fill" and o[1] in ("e1", "e2", "e3")})
            print(f"{utc(b['ent'])} {b['sym']}: stop after {(b['ext'] - b['ent']) / 1000:.0f} s, {b['pnl'] / 25:+.2f} %, lots filled {lots}; best print our way {(b['ent_px'] - int(pp.min())) / b['ent_px'] * 1e4:.1f} bps; rule: best 1-s close our way {z['fav']:+.1f} bps, close 60 s {z['c60']:+.1f} against, level touched {int(z['touch'])}, X/median {z['x']:.0f}/{z['med']:.0f}, fire {z['fire']}; "
                  + " ; ".join(f"{t_}: {next((x['kind'] + ' ' + format(x['pnl'] / 25, '+.2f') + ' ' + str(int((x['ext'] - x['ent']) / 1000)) + 's' for x in cells[t_] if x['sym'] == b['sym'] and x['ent'] == b['ent']), '—')}" for t_, _ in LINES[1:]))


def page(cells):
    print("\n## [page] page files against the engine rows")
    for tag, cell in LINES:
        eq = json.load(open(f"{PAGE}/equity/runs/{tag}.json"))
        ix = json.load(open(f"{PAGE}/runs/{tag}/trades/index.json"))
        rows = [r for r in cells[tag] if r["day"] <= LAST]
        S = [0.0] * eq["days"]
        for d, v in zip(eq["d"], eq["v"]):
            S[d] += v
        acc, pk, dd = 500.0, 500.0, 0.0
        for x in S:
            acc *= 1 + x * eq["lev"] / 500.0
            pk = max(pk, acc)
            dd = max(dd, (pk - acc) / pk * 100)
        cut = (dt.date(2026, 11, 13) - dt.date(2025, 8, 1)).days
        old = sum(v for d, v in zip(eq["d"], eq["v"]) if d <= cut) / 5
        new = sum(v for d, v in zip(eq["d"], eq["v"]) if d > cut) / 5
        accn = 1.0
        for x in S[cut + 1:]:
            accn *= 1 + x / 500.0
        print(f"{tag}: equity lev {eq['lev']} n {eq['n']} days {eq['days']} {eq['lo']}–{eq['hi']} Σ {eq['sum']:+.2f} $ ({eq['sum'] / 5:+.2f} %); reinvest {acc - 500:+.2f} $ ({(acc / 500 - 1) * 100:+.1f} %), dd {dd:.1f} %; old part Σ {old:+.2f} %, new part Σ {new:+.2f} % (reinvest of the new days alone {(accn - 1) * 100:+.1f} %); index lev {ix.get('lev')} n {len(ix['trades'])} margin {ix.get('margin')} pos {ix.get('pos')} scale {ix.get('scale')} hi {ix['hi']}; engine rows n {len(rows)} Σ {sum(r['pnl'] for r in rows) / 5:+.2f} $")
        c = {k: i for i, k in enumerate(ix["cols"])}
        byk = {(t[c["sym"]], t[c["entry_ms"]]): t for t in ix["trades"]}
        bad = 0
        for r in rows:
            t = byk.get((r["sym"], r["ent"]))
            if t is None or t[c["exit_ms"]] != r["ext"] or t[c["kind"]] != r["kind"] or abs(t[c["pnl"]] - r["pnl"] / 5) > 1e-5 or abs(t[c["entry_px"]] - r["ent_px"] / 1e8) > 1e-8:
                bad += 1
        print(f"   page trades != engine rows (coin, entry ms, exit ms, kind, net, entry price): {bad} of {len(rows)}")
        for r in (next(x for x in rows if x["sym"] == "RIVERUSDT" and x["day"] == LAST), min((x for x in rows if x["day"] <= "2026-11-13"), key=lambda x: x["pnl"])):
            t = byk[(r["sym"], r["ent"])]
            print(f"   {r['sym']} {utc(r['ent'])}: page i {t[c['i']]} kind {t[c['kind']]} pnl {t[c['pnl']]:+.4f} $ = {t[c['pnl']] / 5:+.2f} % entry {t[c['entry_px']]} exit {t[c['exit_px']]} lvl {t[c['lvl']]} | engine kind {r['kind']} net {r['pnl'] / 5:+.4f} $ entry {r['ent_px'] / 1e8} exit ms equal {t[c['exit_ms']] == r['ext']}")
    runs = json.load(open(f"{PAGE}/equity/runs.json"))
    print("runs.json:", [(e["tag"], e["name"][:60]) for e in runs])
    for e in runs:
        if not e["tag"].startswith("tk999"):
            q = json.load(open(f"{PAGE}/equity/runs/{e['tag']}.json"))
            print(f"   other line {e['tag']}: lev {q.get('lev')} hi {q.get('hi')} n {q.get('n')}")


if __name__ == "__main__":
    part = sys.argv[1] if len(sys.argv) > 1 else "all"
    if part in ("all", "store"):
        store()
    cells = rows_part()
    stored_part()
    rule_part(cells)
    river(cells)
    page(cells)
