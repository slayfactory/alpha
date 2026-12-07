#!/usr/bin/env python3
"""TK-939: forward check of the TK-938 book combo «S2 & not S7 & S9» on the paper bot's trades (prereg PS-1212 / L-805). srv, daily.

  python3 fwd.py run [--now-ms MS]      one pass: read the bot's closed trades, pull the CHFT L2 window of every trade not yet flagged, flags → DB
  python3 fwd.py status                 one line: forward trades, combo hits, three lines, the prereg rule state
  python3 fwd.py table                  every trade in the DB (coin, time, outcome, $, S2, S7, S9, combo)
  python3 fwd.py verify <rundir> <shapes-flags.csv> [jobs]   flags from TK-930 kept windows vs TK-935 / TK-938 flags (all trades)

The bot `p42-fwdbot` and its files under /data/tk855/ are only READ. Per trade (key = coin + signal abs ms):
1. the window = TK-930 `extract.one_event` unchanged (CryptoHFTData Binance USDT-M hourly orderbook + trades, warm replay from t − 90 min, normal
   over [t − 60 min, t − 60 s], book at t − 60 s ± 3 % of L + every diff row / trade in ±60 s, zero-price / zero-size prints dropped — TK-937);
   raw hours are deleted after the trade, the compact window is kept in ROOT/w/;
2. measures = TK-935 `shapes.measure` (micro.facts_full + pressure.pressure, R = the signal), serialised as the TK-935 measures.csv (csv str());
3. flags = TK-935 `shapes.flags` with the FROZEN TK-938 quartile cuts (Q below, never recomputed); combo = S2 and not S7 and S9, no data = no match.
A trade is pulled once its last needed hour (signal + 61 s) is DELAY_H hours old (CHFT publishes an hour ≈ 10 min after it ends, measured 07.12); a missing hour
(404 / notrades / download error) is retried at later passes for RETRY_DAYS, then kept as «no data». Outcome / $ are refreshed at every pass (the
bot recomputes its window). Money = engine net × 5 (500 $ margin, lev 5, simple P&L).
"""
from __future__ import annotations

import csv
import datetime as dt
import json
import os
import sqlite3
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
for _d in ("tk930", "tk935", "tk938"):
    sys.path.insert(0, os.path.join(HERE, "..", _d))

ROOT = os.environ.get("TK939_ROOT", "/data/tk939/fwd")
BOT = os.environ.get("TK939_BOT", "/data/tk855/bot/run")
TK938_MEASURES = os.environ.get("TK939_TK938", "/data/tk935/out/measures.csv")
TK938_FLAGS = os.environ.get("TK939_TK938_FLAGS", "/data/tk935/out/shapes-flags.csv")
VARIANT = "f190c"                       # the bot's traded line (K5N)
RULE_FROM = "2026-12-07"                # prereg PS-1212: counted forward trades = signal >= this UTC day
MIN_HITS = 8                            # prereg: verdict at >= 8 combo hits
STOP_X = 2                              # prereg: stop share of hits >= 2 × non-hits
USD = 5.0
DELAY_H = 1.5                           # hours after the last needed hour ends (measured CHFT lag ≈ 10 min, 07.12; margin)
RETRY_DAYS = 3
# FROZEN — shapes.quartiles over /data/tk935/out/measures.csv (md5 4405af11…, 1 627 events), the cuts TK-938 used
Q = dict(blink_b=0.035693822210801675, blink_a=0.04395599727524156, quiet=36.201)
H = 3_600_000
S2N, S7N, S9N = "S2 bid wall under the price, above L", "S7 taker-sell burst in the last 10 s", "S9 blinking bids (top 25 %)"


def log(*a):
    print(dt.datetime.now(dt.timezone.utc).strftime("%F %T"), *a, flush=True)


def day_ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def gmt4(t):
    return (dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%d.%m.%Y %H:%M")


def outcome(kind, usd):
    return "stop" if kind == "stop" else "win" if usd > 0 else "loss"


# ───────────── flags (TK-935 measure → TK-938 flags) ─────────────

def as_csv(v):
    """the value as TK-935's measures.csv holds it (csv.DictWriter: None → '', else str())."""
    return "" if v is None else str(v)


def measure_row(meta, z):
    """= shapes.measure for a trade (R = the signal), on an already loaded + cleaned window; returns the csv-string row."""
    import micro
    import pressure

    R = int(meta["t"])
    base = dict(sym=meta["sym"], t=meta["t"], t_in=meta["t_in"], ev=meta["ev"], src=meta["src"], out=meta["out"], pnl=meta["pnl"],
                day=meta["day"], R=R)
    mr = dict(meta, t=R)
    f, _ = micro.facts_full(mr, z, False)
    p = pressure.pressure(mr, z)
    out = dict(base)
    for k, v in f.items():
        if k not in out and k != "desc":
            out[k] = v
    for k, v in p.items():
        if k not in out:
            out[k] = v
    return {k: as_csv(v) for k, v in out.items()}


def combo_flags(r):
    """-> dict(S2, S7, S9 as 1 / 0 / None, combo 0 / 1) from one measures row (TK-938: a flag with no data = not matched)."""
    import shapes

    F = shapes.flags(r, Q)
    s2, s7, s9 = (None if F[n] is None else int(bool(F[n])) for n in (S2N, S7N, S9N))
    return dict(S2=s2, S7=s7, S9=s9, combo=int(s2 == 1 and s7 == 0 and s9 == 1))


_FZ = None


def frozen940():
    """TK-940 frozen values (amendment PS-1213): p60 blink cut, score cut, the 575 reference values of the four score measures."""
    global _FZ
    if _FZ is None:
        import numpy as np

        z = json.load(open(os.path.join(HERE, "tk940_frozen.json")))
        _FZ = dict(p60=z["p60"], cut=z["score_cut"], ref={k: np.array(v) for k, v in z["ref"].items()})
    return _FZ


def rank940(name, v):
    """share of TK-940's historical values <= v; missing -> 0 (= TK-940 prank on the 575, 0 mismatches)."""
    import numpy as np

    if v is None:
        return 0.0
    a = frozen940()["ref"][name]
    return float(np.searchsorted(a, v, side="right")) / len(a)


def variants(r):
    """TK-940 A and C (PS-1213) + the raw numbers: W wall multiple, D wall distance bps, B blink share, SB sell-burst ratio, PC bids
    cancel / add; nums = all 26 TK-938 numbers (JSON) for later variants."""
    import combos

    n = combos.numbers(r, Q)
    W, D, B, SB, PC = (n.get(k) for k in ("Wb_r_t", "Wb_bps_t", "blink_bids", "sell_burst", "bid_cancel_add"))
    fz = frozen940()
    A = int(W is not None and W >= 5 and D is not None and D <= 5 and B is not None and B >= fz["p60"] and SB is not None and SB < 5)
    wn = None if W is None or D is None else W / (1 + D / 15)
    score = min(rank940("wall_near", wn), rank940("blink", B), rank940("quiet", None if SB is None else -SB), rank940("pulled", PC))
    return dict(A=A, C=int(score >= fz["cut"]), score=score, W=W, D=D, B=B, SB=SB, PC=PC, nums=json.dumps(n, sort_keys=True))


def load_window(path):
    import micro
    import numpy as np

    return micro.clean(dict(np.load(path)))


def geom_set(meta, E=None, stop=None, take=None):
    """TK-935 micro needs a geometry for its (non-flag) zone numbers: the bot's own entry / stop / first take, nominal if missing."""
    import micro

    L = float(meta["L"])
    if not micro.NOMINAL:
        micro.NOMINAL = dict(E=25.6, stop=160.0, take=-60.0)  # only used when the trade has no E (never for bot trades)
    if E:
        micro.GEOM[(meta["sym"], int(meta["t_in"]))] = dict(E=E, stop=stop or E * 1.025, take=take or L * (1 - 0.006), exit_ms=None, exit_px=None)


# ───────────── the bot's trades ─────────────

def read_bot(bot=BOT):
    """closed f190c trades -> {(sym, sig_abs): dict}. Read twice until two reads agree (the bot rewrites its files every 5 min)."""
    for _ in range(5):
        a = _read_bot_once(bot)
        b = _read_bot_once(bot)
        if a == b:
            return a
        time.sleep(5)
    raise RuntimeError("bot files keep changing")


def _read_bot_once(bot):
    t0 = day_ms(json.load(open(f"{bot}/run-env.json"))["env"]["P42_T0"])
    d = f"{bot}/{VARIANT}"
    lvl, orders = {}, {}
    for r in csv.DictReader(open(f"{d}/short-setup.csv")):
        if r["role"] == "level":
            lvl[(r["sym"], int(r["sig_ms"]))] = int(r["px_e8"]) / 1e8
    if os.path.exists(f"{d}/short-orders.csv"):
        for r in csv.DictReader(open(f"{d}/short-orders.csv")):
            x = orders.setdefault((r["sym"], int(r["sig_ms"])), {})
            if r["role"] == "stop" and r["event"] == "place" and "stop" not in x:
                x["stop"] = int(r["px_e8"]) / 1e8
            elif r["role"] == "take1" and r["event"] == "place" and "take" not in x:
                x["take"] = int(r["px_e8"]) / 1e8
    out = {}
    for r in csv.DictReader(open(f"{d}/short-trades.csv")):
        if r["kind"] == "forced":
            continue  # still open at the window end
        k = (r["sym"], int(r["sig_ms"]))
        usd = float(r["net"]) * USD
        o = orders.get(k, {})
        out[(r["sym"], t0 + k[1])] = dict(sym=r["sym"], sig=t0 + k[1], entry_ms=t0 + int(r["entry_ms"]), exit_ms=t0 + int(r["exit_ms"]),
                                          kind=r["kind"], net=float(r["net"]), usd=round(usd, 4), out=outcome(r["kind"], usd),
                                          L=lvl.get(k), E=int(r["entry_px_e8"]) / 1e8, stop=o.get("stop"), take=o.get("take"))
    return out


def tk938_keys(path=TK938_MEASURES):
    """(sym, signal ms) of the 575 trades TK-938 searched on."""
    if not os.path.exists(path):
        return set()
    return {(r["sym"], int(r["t"])) for r in csv.DictReader(open(path, encoding="utf-8")) if r.get("ev") == "trade"}


# ───────────── DB ─────────────

SCHEMA = """
create table if not exists trade(
  sym text, sig_ms integer, day text, entry_ms integer, exit_ms integer, kind text, out text, net real, usd real, L real, E real,
  in_tk938 integer, in_rule integer, present integer, status text, why text, tries integer default 0,
  S2 integer, S7 integer, S9 integer, combo integer, A integer, C integer, score real,
  W real, D real, B real, SB real, PC real, nums text, tick real, n_norm integer, exact integer,
  chft_hours text, first_seen text, last_seen text, flagged_at text, primary key(sym, sig_ms));
create table if not exists run(
  run_at text primary key, bot_n integer, new_flagged integer, pending integer, nodata integer,
  fwd_n integer, hits_combo integer, hits_A integer, hits_C integer, state_combo text, state_A text, state_C text, secs real, note text);
"""


def db(path=None):
    path = path or f"{ROOT}/tk939.sqlite"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    c = sqlite3.connect(path, timeout=60)
    c.executescript(SCHEMA)
    return c


def upsert_bot(c, trades, keys938, now):
    """insert new bot trades, refresh outcome / $ of known ones, mark trades that left the bot's file (present = 0)."""
    rf = day_ms(RULE_FROM)
    have = {(s, t) for s, t in c.execute("select sym, sig_ms from trade")}
    for k, r in trades.items():
        vals = dict(day=day_of(r["sig"]), entry_ms=r["entry_ms"], exit_ms=r["exit_ms"], kind=r["kind"], out=r["out"], net=r["net"], usd=r["usd"],
                    L=r["L"], E=r["E"], in_tk938=int(k in keys938), in_rule=int(r["sig"] >= rf), present=1, last_seen=now)
        if k in have:
            c.execute("update trade set " + ", ".join(f"{a} = ?" for a in vals) + " where sym = ? and sig_ms = ?", [*vals.values(), *k])
        else:
            c.execute("insert into trade(sym, sig_ms, status, first_seen, " + ", ".join(vals) + ") values (?, ?, 'pending', ?, "
                      + ", ".join("?" * len(vals)) + ")", [*k, now, *vals.values()])
    gone = have - set(trades)
    for k in gone:
        c.execute("update trade set present = 0 where sym = ? and sig_ms = ?", k)
    c.commit()
    return len(gone)


def rule_state(hits, hit_usd, hit_stops, non_n, non_stops):
    """prereg PS-1212: < 8 hits → collecting; V = −Σ $ of hits; «работает» V > 0 and hit stop share ≥ 2 × non-hit; «не работает» V ≤ 0."""
    if hits < MIN_HITS:
        return f"collecting {hits} of {MIN_HITS} hits"
    V = -hit_usd
    if V <= 0:
        return "не работает"
    # exact: hit_stops / hits >= 2 * non_stops / non_n
    if non_n == 0 or hit_stops * non_n >= STOP_X * non_stops * hits:
        return "работает"
    return "не ясно"


FILTERS = ("combo", "A", "C")


def summary(c, forward=True, col="combo"):
    assert col in FILTERS
    w = "in_rule = 1 and in_tk938 = 0" if forward else "in_rule = 0 and in_tk938 = 0"
    rows = c.execute(f"select out, usd, {col} from trade where present = 1 and status = 'ok' and {w}").fetchall()
    hits = [r for r in rows if r[2] == 1]
    non = [r for r in rows if r[2] != 1]
    lines = {o: (sum(1 for r in hits if r[0] == o), sum(r[1] for r in hits if r[0] == o)) for o in ("stop", "loss", "win")}
    hu = sum(r[1] for r in hits)
    return dict(n=len(rows), hits=len(hits), lines=lines, hit_usd=hu, hit_stops=lines["stop"][0], non_n=len(non),
                non_stops=sum(1 for r in non if r[0] == "stop"), state=rule_state(len(hits), hu, lines["stop"][0], len(non), sum(1 for r in non if r[0] == "stop")))


def fmt_summary(s, name="combo"):
    ln = s["lines"]
    return (f"{s['n']} trades, {name} hits {s['hits']} (stops {ln['stop'][0]} · {ln['stop'][1]:+.1f} $, small {ln['loss'][0]} · {ln['loss'][1]:+.1f} $, "
            f"wins {ln['win'][0]} · {ln['win'][1]:+.1f} $; skip value {-s['hit_usd']:+.1f} $); non-hit stops {s['non_stops']} of {s['non_n']}")


# ───────────── one trade ─────────────

def pull(c, k, r, now_ms, now):
    """extract + flags of one trade; writes the row. Returns the new status."""
    import extract

    sym, sig = k
    meta_in = dict(ev="trade", src="bot", w="bot", sym=sym, t_ms=str(sig), L=str(r["L"]), out=r["out"], pnl=str(r["usd"]), kind=r["kind"], day=day_of(sig))
    os.makedirs(f"{ROOT}/w", exist_ok=True)
    extract.RAW, extract.OUT, extract.KEEP = f"{ROOT}/raw", ROOT, False
    F = extract.Files(sym)
    try:
        try:
            meta, rec = extract.one_event(F, meta_in)
        except RuntimeError as ex:  # download error (not 404)
            meta, rec = dict(meta_in, status="download", why=str(ex)[:300]), None
    finally:
        F.cleanup()
        # the .404 markers stay only for this pass (a late hour must be retried next pass)
        d = f"{ROOT}/raw/{sym}"
        if os.path.isdir(d):
            for fn in os.listdir(d):
                os.remove(f"{d}/{fn}")
    st = meta.get("status")
    if rec is not None and st == "ok":
        import numpy as np

        p = f"{ROOT}/w/{sym}-{meta['t']}.npz"
        np.savez_compressed(p, **rec)
        geom_set(meta, r["E"], r.get("stop"), r.get("take"))
        row = measure_row(meta, load_window(p))
        fl = dict(combo_flags(row), **variants(row))
        cols = ("S2", "S7", "S9", "combo", "A", "C", "score", "W", "D", "B", "SB", "PC", "nums")
        c.execute("update trade set status = 'ok', why = null, " + ", ".join(f"{k} = ?" for k in cols)
                  + ", tick = ?, n_norm = ?, exact = ?, chft_hours = ?, flagged_at = ?, tries = tries + 1 where sym = ? and sig_ms = ?",
                  [fl[k] for k in cols] + [meta.get("tick"), meta.get("n_norm"), int(bool(meta.get("exact"))), ",".join(meta.get("hours", [])), now, sym, sig])
        with open(f"{ROOT}/meta.jsonl", "a") as fo:
            fo.write(json.dumps(meta, default=str) + "\n")
        with open(f"{ROOT}/measures.jsonl", "a") as fo:  # the full TK-935 measures row (any later variant can be re-scored from it)
            fo.write(json.dumps(row) + "\n")
    else:
        tries = c.execute("select tries from trade where sym = ? and sig_ms = ?", k).fetchone()[0] + 1
        retry = st in ("nohour", "notrades", "download") and now_ms - sig < RETRY_DAYS * 86_400_000
        new = "pending" if retry else (st or "error")
        c.execute("update trade set status = ?, why = ?, tries = ? where sym = ? and sig_ms = ?",
                  [new, f"{st}: {meta.get('why', '')}"[:300], tries, sym, sig])
        st = new
    c.commit()
    return st


def run(now_ms=None):
    t_start = time.time()
    now_ms = now_ms or int(time.time() * 1000)
    now = dt.datetime.fromtimestamp(now_ms / 1000, dt.timezone.utc).strftime("%FT%TZ")
    c = db()
    trades = read_bot()
    gone = upsert_bot(c, trades, tk938_keys(), now)
    todo = [((s, t), trades[(s, t)]) for s, t in c.execute("select sym, sig_ms from trade where status = 'pending' and present = 1 order by sig_ms")
            if (s, t) in trades]
    ready_before = now_ms - int(DELAY_H * H)
    new_ok = 0
    for k, r in todo:
        last_hour_end = ((k[1] + 61_000) // H + 1) * H
        if last_hour_end > ready_before:
            continue
        if r["L"] is None:
            c.execute("update trade set status = 'nolevel' where sym = ? and sig_ms = ?", k)
            c.commit()
            continue
        try:
            st = pull(c, k, r, now_ms, now)
        except Exception as ex:  # noqa: BLE001 — logged and kept pending, never silent
            log(f"{k}: {type(ex).__name__}: {ex}\n{traceback.format_exc()}")
            c.execute("update trade set why = ?, tries = tries + 1 where sym = ? and sig_ms = ?", [f"error: {ex}"[:300], *k])
            c.commit()
            continue
        log(f"{k[0]} {gmt4(k[1])} GMT+4 -> {st}")
        new_ok += st == "ok"
    pend = c.execute("select count(*) from trade where status = 'pending' and present = 1").fetchone()[0]
    nod = c.execute("select count(*) from trade where status not in ('ok', 'pending') and present = 1").fetchone()[0]
    S = {f: summary(c, col=f) for f in FILTERS}
    c.execute("insert into run values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
              [now, len(trades), new_ok, pend, nod, S["combo"]["n"], S["combo"]["hits"], S["A"]["hits"], S["C"]["hits"],
               S["combo"]["state"], S["A"]["state"], S["C"]["state"], round(time.time() - t_start, 1), f"gone {gone}"])
    c.commit()
    log(f"pass: bot {len(trades)} closed trades, new flagged {new_ok}, pending {pend}, no data {nod}; forward: "
        + " | ".join(f"{fmt_summary(S[f], f)} → {S[f]['state']}" for f in FILTERS))


def same_as_tk938(c):
    """bot trades that are also in TK-938's sample, re-extracted here: flags equal to TK-938's? -> (equal, compared)."""
    if not os.path.exists(TK938_FLAGS):
        return 0, 0
    ref = ref_flags(TK938_FLAGS)
    n = eq = 0
    for s_, t, *v in c.execute("select sym, sig_ms, S2, S7, S9, combo, A, C from trade where in_tk938 = 1 and status = 'ok'"):
        if (s_, t) in ref:
            n += 1
            eq += all(ref[(s_, t)][f] == x for f, x in zip(("S2", "S7", "S9", "combo", "A", "C"), v))
    return eq, n


DAYMS = 86_400_000
NAMES = {"combo": "TK-938 flag", "A": "TK-940 A", "C": "TK-940 C"}


def highs(tr, start):
    """times of new P&L highs of the cumulative simple P&L (trades in signal order; the start = the zero line)."""
    eq, hi, out = 0.0, 0.0, []
    for t, usd in tr:
        eq += usd
        if eq > hi + 1e-9:
            hi = eq
            out.append(t)
    return out


def longest(hs, a, b):
    """the longest stretch (days) inside [a, b] without a new high (the stretch before a starts at a)."""
    pts = [a] + [h for h in hs if a < h <= b] + [b]
    return max((y - x for x, y in zip(pts, pts[1:])), default=0) / DAYMS


def report_rows(c, where, now_ms):
    """per month + total: base vs each filter (= base minus its hits): stops / small / wins n · $, Σ, new highs n, longest days w/o high."""
    rows = c.execute(f"select sig_ms, out, usd, combo, A, C from trade where present = 1 and status = 'ok' and {where} order by sig_ms").fetchall()
    if not rows:
        return ["(no trades)"]
    t0 = rows[0][0]  # the line starts at the first trade
    lines_ = ["| month | line | stops n · $ | small n · $ | wins n · $ | Σ $ | skipped n | new highs n | longest days w/o high |", "|---|---|---|---|---|---|---|---|---|"]
    variants_ = [("base", None)] + [(NAMES[f], i) for i, f in enumerate(FILTERS, 3)]
    curves = {}
    for name, i in variants_:
        tr = [(r[0], r[2]) for r in rows if i is None or r[i] != 1]
        curves[name] = (tr, highs(tr, t0))
    months = sorted({day_of(r[0])[:7] for r in rows})

    def bounds(m):
        a = day_ms(m + "-01")
        y, mo = int(m[:4]), int(m[5:])
        b = day_ms(f"{y + (mo == 12)}-{1 if mo == 12 else mo + 1:02d}-01")
        return max(a, t0), min(b, now_ms)

    for m in months + ["total"]:
        a, b = (t0, now_ms) if m == "total" else bounds(m)
        for name, i in variants_:
            sel = [r for r in rows if a <= r[0] < b and (i is None or r[i] != 1)]
            skipped = sum(1 for r in rows if a <= r[0] < b and i is not None and r[i] == 1)
            cell = lambda o: f"{sum(r[1] == o for r in sel)} · {sum(r[2] for r in sel if r[1] == o):+.1f}"  # noqa: E731
            hs = curves[name][1]
            lines_.append(f"| {m} | {name} | {cell('stop')} | {cell('loss')} | {cell('win')} | {sum(r[2] for r in sel):+.1f} | "
                          f"{'—' if i is None else skipped} | {sum(1 for h in hs if a <= h < b)} | {longest(hs, a, b):.1f} |")
    return lines_


def status():
    c = db()
    r = c.execute("select run_at, bot_n, pending, nodata from run order by run_at desc limit 1").fetchone()
    if not r:
        print("no pass yet")
        return
    print(f"last pass {r[0]} · bot {r[1]} closed · pending {r[2]} · no data {r[3]} · bot trades inside TK-938 re-extracted: flags equal %d of %d"
          % same_as_tk938(c))
    for f in FILTERS:
        s, b = summary(c, col=f), summary(c, forward=False, col=f)
        print(f"  {f}: FORWARD (signal ≥ {RULE_FROM}) {fmt_summary(s, f)} · state: {s['state']} · backfill (before {RULE_FROM}, not in TK-938): {fmt_summary(b, f)}")
    now_ms = int(time.time() * 1000)
    print(f"\nFORWARD trades (signal ≥ {RULE_FROM}, not in TK-938) — base vs each filter (= base without its hits), months by signal UTC; "
          "$ = 500 $ margin, lev 5, simple; new highs / longest days on the cumulative line from the first trade to now:")
    print("\n".join(report_rows(c, "in_rule = 1 and in_tk938 = 0", now_ms)))
    print(f"\nAll bot trades in the DB (labelled: before {RULE_FROM} they are inside TK-938's / TK-940's search sample — in-sample, not a check):")
    print("\n".join(report_rows(c, "1 = 1", now_ms)))


def table():
    c = db()
    print("coin | signal GMT+4 | outcome | $ | S2 | S7 | S9 | combo | A | C | wall × | wall bps | blink | sell burst | set | status")
    q = "select sym, sig_ms, out, usd, S2, S7, S9, combo, A, C, W, D, B, SB, in_rule, in_tk938, status, present from trade order by sig_ms"
    for r in c.execute(q):
        st = "forward" if r[14] and not r[15] else "in TK-938" if r[15] else "backfill"
        f = lambda v: "—" if v is None else str(v)  # noqa: E731
        g = lambda v, d: "—" if v is None else f"{v:.{d}f}"  # noqa: E731
        print(f"{r[0]} | {gmt4(r[1])} | {r[2]} | {r[3]:+.2f} | " + " | ".join(f(v) for v in r[4:10])
              + f" | {g(r[10], 1)} | {g(r[11], 1)} | {g(r[12], 4)} | {g(r[13], 2)} | {st} | {r[16]}{'' if r[17] else ' (gone)'}")


# ───────────── verify against TK-938 on the TK-930 kept windows ─────────────

def verify_one(arg):
    rundir, meta = arg
    try:
        geom_set(meta)  # no E: nominal geometry (S2 / S7 / S9 do not use the entry / stop / take)
        z = load_window(f"{rundir}/w/{meta['sym']}-{meta['t']}.npz")
        row = measure_row(meta, z)
        return (meta["sym"], int(meta["t"])), dict(combo_flags(row), **variants(row))
    except Exception as ex:  # noqa: BLE001
        return (meta["sym"], int(meta["t"])), dict(error=f"{type(ex).__name__}: {ex}")


def ref_flags(path):
    """(sym, t) -> TK-935 / TK-938 flags of the trades (shapes-flags.csv) + TK-940 A / C (tk940_frozen.json)."""
    z = json.load(open(os.path.join(HERE, "tk940_frozen.json")))
    v940 = {(k[0], int(k[1])): (a, c_) for k, a, c_ in zip(z["keys"], z["A"], z["C"])}
    out = {}
    for r in csv.DictReader(open(path, encoding="utf-8")):
        if r["ev"] != "trade":
            continue
        v = [None if r[n] == "" else int(r[n]) for n in (S2N, S7N, S9N)]
        k = (r["sym"], int(r["t"]))
        a940, c940 = v940.get(k, (None, None))
        out[k] = dict(S2=v[0], S7=v[1], S9=v[2], combo=int(v[0] == 1 and v[1] == 0 and v[2] == 1), A=a940, C=c940, out=r["out"])
    return out


def verify(rundir, flags_csv, jobs=4):
    from multiprocessing import Pool

    ref = ref_flags(flags_csv)
    metas = [json.loads(x) for x in open(f"{rundir}/meta.jsonl")]
    todo = [(rundir, m) for m in metas if m.get("status") == "ok" and (m["sym"], int(m["t"])) in ref]
    with Pool(jobs) as p:
        got = dict(p.map(verify_one, todo, chunksize=4))
    bad = [(k, ref[k], v) for k, v in got.items() if any(v.get(f) != ref[k][f] for f in ("S2", "S7", "S9", "combo", "A", "C"))]
    hits = sum(1 for k in got if ref[k]["combo"])
    print(f"verify: {len(got)} trades of {len(ref)}, combo hits {hits}, mismatches {len(bad)}")
    for b in bad[:20]:
        print("  MISMATCH", b)
    return len(bad)


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a or a[0] == "status":
        status()
    elif a[0] == "run":
        run(int(a[a.index("--now-ms") + 1]) if "--now-ms" in a else None)
    elif a[0] == "table":
        table()
    elif a[0] == "verify":
        sys.exit(1 if verify(a[1], a[2], int(a[3]) if len(a) > 3 else 4) else 0)
