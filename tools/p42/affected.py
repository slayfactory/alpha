#!/usr/bin/env python3
"""В-267 (09.12.2026): an action (skip, lot-2 cut, exit, entry timing, boost) is compared with the base on the AFFECTED setups only, vs a same-count
month-stratified random null, per year and month. ONE shared module (TK-968 Q3, TK-956 C5 …) — import it, never copy it.

Trades: dict key = setup (coin, signal epoch ms) -> row dict(sym, sig, ent, ext, day 'YYYY-MM-DD', y, mo 'YYYY-MM', pnl $, cl stop | small | win).
  stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $ (TK-945). A setup without a trade (no-fill, held touch, skipped) is absent.
  `load_trades` returns `Trades` (a dict + `.raw` = {year: Σ net × mult straight from the csv rows}); one row per setup is enforced (a duplicate key
  raises), and `check_identity` compares the affected Δ with the raw-csv Δ (not with the same dicts).
Affected = every setup whose engine outcome differs between the action run and the base run (presence, entry, exit, $) — incl. knock-on trades in freed
  slots; affected Δ = Σ (action − base) over them = the full-line Δ $ (by construction; `check_identity`).
A setup is placed in a year / month by its base trade's entry day, else the action trade's (the same rule for the null).

Decision (per year): affected Δ vs the null p50 / p95 (400 same-count draws stratified by month — and by base state traded / no-fill / held for entry actions, through the engine where slots change; a
short draw or fewer than 400 draws → «нулевая неполная», never «работает» / «кандидат»), day-block (7 d)
bootstrap 95 % CI of the affected Δ, months with ≥ 3 affected setups (share with Δ ≥ 0; fewer than 2 such months → the month check fails),
drop-best-month / drop-best-coin, full-line guards
(перехай ≤ base × 1,25; max stops in a row ≤ base + 1). Verdict (`verdict`): «работает» / «кандидат» / «мало сделок» / «нулевая неполная» / «не работает»; «работает» and «кандидат» also need the affected
Δ > 0 in BOTH years (Fable re-review 09.12 D2: the null is negative when the base earns, so «> null» alone can pass a loss).
Side lines (no decision): full-line Sharpe, Σ $, money at equal risk (max dd $ = base; daily SD = base) with 100 % reinvest.
"""
import collections
import csv
import datetime as dt

import numpy as np

DAY = 86_400_000
CLS = ("stop", "small", "win")
MIN_AFFECTED = 20
MONTH_MIN = 3
NULL_DRAWS = 400
MONTHS_MIN_N = 2
STATES = ("traded", "nofill", "held")


class Trades(dict):
    """setup -> trade row; raw = {year: Σ $ of the csv rows kept, summed row by row} for `check_identity`."""

    def __init__(self, *a, raw=None, **kw):
        super().__init__(*a, **kw)
        self.raw = dict(raw or {})


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def row(sym, sig, ent, ext, pnl):
    d = day_of(ent)
    return dict(sym=sym, sig=sig, ent=ent, ext=ext, day=d, y=d[:4], mo=d[:7], pnl=pnl, cl="win" if pnl > 0 else "small")


def load_trades(path_of, windows, mult=5.0, fwd_forced_after=None):
    """path_of(w) -> the variant dir with short-trades.csv; windows = [(w, T0 date, owned lo, owned hi)]. Money = net × mult (P-42: 5)."""
    out = Trades()
    for w, t0, lo, hi in windows:
        b = ms(t0)
        for r in csv.DictReader(open(f"{path_of(w)}/short-trades.csv")):
            ent = b + int(r["entry_ms"])
            d = day_of(ent)
            if not (lo <= d <= hi) or (fwd_forced_after and w == "fwd" and d > fwd_forced_after and r["kind"] == "forced"):
                continue
            x = row(r["sym"], b + int(r["sig_ms"]), ent, b + int(r["exit_ms"]), float(r["net"]) * mult)
            if r["kind"] == "stop":
                x["cl"] = "stop"
            x["w"] = w
            k = (x["sym"], x["sig"])
            if k in out:
                raise ValueError(f"duplicate setup {k}: window {out[k]['w']} and {w} ({path_of(w)})")
            out[k] = x
            out.raw[x["y"]] = out.raw.get(x["y"], 0.0) + float(r["net"]) * mult
    return out


def _same(a, b):
    return a is not None and b is not None and a["ent"] == b["ent"] and a["ext"] == b["ext"] and abs(a["pnl"] - b["pnl"]) < 1e-9


def place(k, base, act):
    x = base.get(k) or act.get(k)
    return x["y"], x["mo"]


def affected(base, act, y=None):
    """setups whose outcome differs (sorted); y = only that year (placement by `place`)."""
    ks = [k for k in set(base) | set(act) if not _same(base.get(k), act.get(k))]
    if y is not None:
        ks = [k for k in ks if place(k, base, act)[0] == y]
    return sorted(ks)


def delta(base, act, ks):
    return sum((act[k]["pnl"] if k in act else 0.0) - (base[k]["pnl"] if k in base else 0.0) for k in ks)


def _raw(t, y):
    if getattr(t, "raw", None) is None:
        raise ValueError("check_identity needs Trades with .raw (load_trades), not a plain dict")
    return t.raw.get(y, 0.0)


def check_identity(base, act, y):
    """affected Δ of year y vs the full-line Δ read straight from the csv rows (`Trades.raw`: Σ action − Σ base, each trade in its own entry year);
    returns (affected Δ, raw full Δ). A lost duplicate row or a mis-placed trade shows up as a mismatch."""
    return delta(base, act, affected(base, act, y)), _raw(act, y) - _raw(base, y)


def split(base, act, ks):
    """removed (base side) and added (action side) n · $ per class over the affected setups; Δ per class = added − removed."""
    rem = {c: [0, 0.0] for c in CLS}
    add = {c: [0, 0.0] for c in CLS}
    for k in ks:
        if k in base:
            rem[base[k]["cl"]][0] += 1
            rem[base[k]["cl"]][1] += base[k]["pnl"]
        if k in act:
            add[act[k]["cl"]][0] += 1
            add[act[k]["cl"]][1] += act[k]["pnl"]
    return dict(n=len(ks), delta=delta(base, act, ks), removed=rem, added=add, by_cls={c: add[c][1] - rem[c][1] for c in CLS})


def by_group(base, act, ks, key):
    """affected Δ and count per group: key(k, base row or None, act row or None) -> group."""
    g = collections.defaultdict(lambda: [0, 0.0])
    for k in ks:
        gk = key(k, base.get(k), act.get(k))
        g[gk][0] += 1
        g[gk][1] += (act[k]["pnl"] if k in act else 0.0) - (base[k]["pnl"] if k in base else 0.0)
    return dict(g)


def month_key(k, b, a):
    return (b or a)["mo"]


def coin_key(k, b, a):
    return k[0]


def daily(base, act, ks, lo, hi):
    """affected Δ per day of the placement day over [lo, hi) epoch ms."""
    nd = max(1, round((hi - lo) / DAY))
    d = np.zeros(nd)
    for k in ks:
        x = base.get(k) or act.get(k)
        i = min(nd - 1, max(0, (ms(x["day"]) - lo) // DAY))
        d[i] += (act[k]["pnl"] if k in act else 0.0) - (base[k]["pnl"] if k in base else 0.0)
    return d


def boot_ci(d, rng, block=7, draws=2000, q=(2.5, 97.5)):
    """day-block bootstrap CI of the sum of the daily series d (default 95 %; q = the two percentiles, e.g. (5, 95) for 90 %)."""
    n = len(d)
    if n < block:
        return float(d.sum()), float(d.sum())
    k = -(-n // block)
    st = rng.integers(0, n - block + 1, (draws, k))
    idx = (st[:, :, None] + np.arange(block)[None, None, :]).reshape(draws, -1)[:, :n]
    s = d[idx].sum(1)
    return float(np.percentile(s, q[0])), float(np.percentile(s, q[1]))


def _setup(v):
    """a setups value: 'YYYY-MM-DD' (signal day; state unknown → no-fill) or dict(day=..., state='nofill' | 'held')."""
    return (v, "nofill") if isinstance(v, str) else (v["day"], v.get("state", "nofill"))


def base_state(k, base, setups=None):
    """the base state of setup k: 'traded' (a base trade), else from setups (all signals incl. non-trades; optional): 'nofill' | 'held';
    'absent' = not in the base and not in setups."""
    if k in base:
        return "traded"
    if setups is not None and k in setups:
        return _setup(setups[k])[1]
    return "absent"


def strata(setups, base, by_state=False):
    """the null's strata: setups = {key: signal day | dict(day, state)} (every setup the action may touch, incl. no-fills / held touches);
    stratum = month (of the base entry, else the signal day), or (month, base_state) with by_state (entry actions, Deck critic 09.12).
    Any hashable stratum key works with `stratified_draw` / the acting counts: build both with the same key function."""
    out = collections.defaultdict(list)
    for k, v in setups.items():
        mo = base[k]["mo"] if k in base else _setup(v)[0][:7]
        out[(mo, base_state(k, base, setups)) if by_state else mo].append(k)
    return dict(out)


def stratified_draw(rng, pool_by_stratum, count_by_stratum, eligible=None, tries=50):
    """same count per stratum: pool_by_stratum / count_by_stratum share any hashable stratum key — month 'YYYY-MM', (month, base state) from
    `strata`, or the caller's own; draws without replacement from pool_by_stratum[s]; eligible(item) -> payload or None (e.g. a random delay that
    keeps the trade open); returns ({item: payload}, short) — short = [(stratum, count, got)] where the eligible pool was smaller than the count.
    Pass the number of draws with a non-empty short to `year_read(..., short=)`: a short null is incomplete."""
    out, short = {}, []
    for mo, n in count_by_stratum.items():
        pool = list(pool_by_stratum.get(mo, []))
        got = 0
        order = rng.permutation(len(pool)) if pool else []
        for i in order:
            if got >= n:
                break
            it = pool[i]
            pay = True
            if eligible is not None:
                pay = None
                for _ in range(tries):
                    pay = eligible(it)
                    if pay is not None:
                        break
                if pay is None:
                    continue
            out[it] = pay
            got += 1
        if got < n:
            short.append((mo, n, got))
    return out, short


def slot_draw(rng, pool_by_stratum, slots_by_stratum, eligible_at):
    """SLOT-WISE null draw (TK-968 amendment 13, Fable U4 / critic ruling FIX 28; `stratified_draw` is unchanged and stays for the callers that need it).
    Every effective row of the cell is one slot = (stratum, delay): slots_by_stratum = {stratum: [delay, ...]} (any hashable stratum key, as in `stratified_draw`;
    the delay is whatever number the caller measures after the signal, ms). Per slot (slots in a random order, so no delay is favoured) one item is drawn from
    pool_by_stratum[stratum] that is eligible AT THAT DELAY — `eligible_at(item, delay)` -> payload or None; the rejection is on the ITEM (a fresh random order of the
    pool per slot, the first unused eligible item), the delay is never redrawn — so the delays of the draw are exactly the delays of the cell's slots, except for the slots
    that found no item. Without replacement within the draw (an item serves one slot). Returns ({item: (delay, payload)}, short) with short = [(stratum, slots, got)] for
    the strata where some slot found no eligible unused item (a short draw: pass its count to `year_read(..., short=)` as with `stratified_draw`)."""
    out, short = {}, []
    for s, delays in slots_by_stratum.items():
        pool = pool_by_stratum.get(s, [])
        used = set()
        got = 0
        for di in rng.permutation(len(delays)):
            d = delays[di]
            for i in (rng.permutation(len(pool)) if len(pool) else ()):
                it = pool[i]
                if it in used:
                    continue
                pay = eligible_at(it, d)
                if pay is None:
                    continue
                used.add(it)
                out[it] = (d, pay)
                got += 1
                break
        if got < len(delays):
            short.append((s, len(delays), got))
    return out, short


def line(trades, y, lo, hi):
    """full-line owner metrics of year y: перехай (longest days without a new high), max stops / minuses in a row, Sharpe (daily × √365), Σ, dd, daily."""
    tr = sorted((r["ext"], r["pnl"], r["cl"]) for r in trades.values() if r["y"] == y)
    cum = peak = dd = 0.0
    last, gap = lo, 0.0
    nd = max(1, round((hi - lo) / DAY))
    dp = np.zeros(nd)
    ss = mm = cs = cm = 0
    for t, p, c in tr:
        cum += p
        if cum > peak + 1e-9:
            gap = max(gap, (min(t, hi) - max(last, lo)) / DAY)
            peak, last = cum, t
        dd = max(dd, peak - cum)
        dp[min(nd - 1, max(0, (t - lo) // DAY))] += p
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, mm = max(ss, cs), max(mm, cm)
    gap = max(gap, (hi - max(last, lo)) / DAY)
    sd = dp.std(ddof=1) if nd > 1 else 0.0
    return dict(gap=gap, ss=ss, mm=mm, sh=float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0, tot=float(cum), dd=dd, dp=dp, n=len(tr))


def equal_risk(bl, al, margin=500.0):
    """side line: the action's line scaled to the base's risk — (a) max dd $ = base, (b) daily SD = base; $ and % with 100 % reinvest (daily)."""
    out = {}
    for nm, f in (("dd", bl["dd"] / al["dd"] if al["dd"] > 0 else float("nan")),
                  ("sd", bl["dp"].std(ddof=1) / al["dp"].std(ddof=1) if al["dp"].std(ddof=1) > 0 else float("nan"))):
        if not np.isfinite(f):
            out[nm] = dict(f=f, usd=float("nan"), pct=float("nan"))
            continue
        out[nm] = dict(f=f, usd=f * al["tot"], pct=100 * (np.prod(1 + f * al["dp"] / margin) - 1))
    out["base_pct"] = 100 * (np.prod(1 + bl["dp"] / margin) - 1)
    return out


def year_read(base, act, y, lo, hi, null_deltas, rng, short=0):
    """everything В-267 needs for one year: affected n, Δ, split, null p50 / p95, CI, months, drop-best, guards, side lines.
    short = how many of the null draws were short (`stratified_draw`); > 0 or fewer than NULL_DRAWS deltas → the null is incomplete."""
    ks = affected(base, act, y)
    d = delta(base, act, ks)
    sp = split(base, act, ks)
    ci = boot_ci(daily(base, act, ks, lo, hi), rng)
    mon = by_group(base, act, ks, month_key)
    elig = {m: v for m, v in mon.items() if v[0] >= MONTH_MIN}
    share = (sum(1 for v in elig.values() if v[1] >= 0) / len(elig)) if elig else float("nan")
    coins = by_group(base, act, ks, coin_key)
    best_m = max(mon.values(), key=lambda v: v[1])[1] if mon else 0.0
    best_c = max(coins.values(), key=lambda v: v[1])[1] if coins else 0.0
    bl, al = line(base, y, lo, hi), line(act, y, lo, hi)
    nd = np.asarray(null_deltas, float)
    p50, p95 = (float(np.percentile(nd, 50)), float(np.percentile(nd, 95))) if len(nd) else (float("nan"), float("nan"))
    return dict(n=len(ks), delta=d, split=sp, ci=ci, p50=p50, p95=p95, null_n=len(nd), null_short=int(short), months=mon, month_share=share, n_months=len(elig),
                drop_month=d - max(best_m, 0.0), drop_coin=d - max(best_c, 0.0), base_line=bl, act_line=al,
                guard_gap=al["gap"] <= 1.25 * bl["gap"], guard_ss=al["ss"] <= bl["ss"] + 1, eqr=equal_risk(bl, al))


def year_pass(r):
    """the per-year checks of «работает» (except the cross-year parts)."""
    return dict(p95=r["delta"] > r["p95"], p50=r["delta"] > r["p50"], ci=r["ci"][0] > 0,
                months=r["n_months"] >= MONTHS_MIN_N and r["month_share"] >= 0.5, drop=r["drop_month"] > 0 and r["drop_coin"] > 0,
                guards=r["guard_gap"] and r["guard_ss"], few=r["n"] < MIN_AFFECTED,
                null_ok=r["null_short"] == 0 and r["null_n"] >= NULL_DRAWS, pos=r["delta"] > 0)


def verdict(r25, r26):
    """В-267 verdict from the two test-year reads of the picked variant (each read = the variant picked on the other year)."""
    a, b = year_pass(r25), year_pass(r26)
    if a["few"] or b["few"]:
        return "мало сделок"
    if not (a["null_ok"] and b["null_ok"]):
        return "нулевая неполная"
    if not (a["pos"] and b["pos"]):
        return "не работает"  # Fable re-review D2: the null of a skip / exit is negative when the base earns — beating it while losing money is no pass
    if a["p95"] and b["p95"] and (a["ci"] or b["ci"]) and all(x["months"] and x["drop"] and x["guards"] for x in (a, b)):
        return "работает"
    if (a["p95"] and b["p50"]) or (b["p95"] and a["p50"]):
        return "кандидат"
    return "не работает"
