"""TK-985 amendment 10: the read of the event rules — tables of PS-1347 §3 per line-period and month (written BEFORE any count; run only after the critic passes the code).

  python3 ev_read.py <ev out dir> <out.md>        (rows.csv + samples.npz + uncond.csv + anchor.csv of ev_twin.run; numpy only)

Per rule x line (K0N, K5N) x period (Aug-Dec 2025, Jan-13 Nov 2026):
1. Signal: firings n (of N eligible trades), «of 100 firings N before a stop / before a minus (stop + small) / before a plus» + the same shares over the eligible trades (base rate),
   the twin's shares at the same count, ΔAUC over price alone (logistic of excursion + minutes + state, fitted on the other period, with vs without the flag «the rule has fired by this
   second»; labels stop / minus; paired cluster bootstrap by trade, 200 draws), n with / without the data the rule needs (E4: BTC liquidations, E5 / E8: the coin's liquidations, the others:
   L2 book), n cut (C2 / C4).
2. Action: vessels (stops / small / wins: n a month, Σ % of deposit a month) base -> rule -> twin; Δ month % of each vessel; class changes on the trades touched (base -> rule: n, Δ $);
   WR, R:R, months < 0, days to a new high, max DD, max stops / minuses in a row, Sharpe (TK-983 metrics, `lib.metrics`, whole deposit, L1, first-come as extracted); ex-stop loss vs the
   amendment 6 budget (T 3 / 4 / 5); paired Δ net per trade vs the base and vs the twin with its paired SE and MDE = 2 x SE (C3).
«Real» = Δ vs the twin >= 2 SE and Δ vs the base >= 2 SE in all 4 line-periods (the vessels budget beside). Holm over the 12 rules is printed for information. E6 / E9 twins are the random draw
of the same count (exact expectation), their vessel columns are not printed.

Amendment 13 (critic round 13, V1 - V7):
- V1 the rules are printed in two groups: «Event family (E3, E8, E11; E12 no book)» first, then «Indicators and timers / filters (not events)»; the verdict table has the class column; the
  claim «event-driven» is made only for a rule of the event family.
- V2 the trade-length control: t_min = the earliest possible firing second after the entry (`ev_rules.earliest_s`); b_t = the stop / minus / plus shares among the eligible trades still open
  then (base exit > entry + t_min), printed beside the eligible base rate; «alive at t_min»: n and % of the eligible stops vs the rest.
  Round 17 item 3: b_fire = per firing at age a (seconds after the entry), the stop / minus / plus shares among the eligible trades still open at age a, averaged over the firings; the hit
  rate is printed against b_fire (pp difference), with b_t beside it. Item 4: the class `evstop` (exit on a stop the rule placed: capstop, flipstop) has its own line n · % and is never a stop.
  Note (b): E4 / E5 / E8 are read only in a line-period where >= 50 % of the trades have the liquidation data and the rule fires on >= 20 trades, else «no read». Note (a): E3 label + the
  horizon closes of E3 and of its comparator.
- V3 the unconditional rate: the state-free condition of the rule on every second of the 30-min pre-signal window, pooled per line-period (`uncond.csv`); > 10 % = «not an event (holds on
  N % of seconds)» beside the rule; a rule without a state-free condition prints the reason.
- V4 E3 is read as Δ vs the comparator «same action, no event» (`e3nb_pnl`: every hard stop held on the 5-s VWAP with the 4 % cap, no burst clause), paired SE, MDE = 2 SE; the E3 hit rate is
  100 % by definition (every firing is a trade whose base exit is a hard stop). The «real» test of E3 is against the comparator, not the twin.
- V6 E11: n trades where it fires before the base exit per line-period; < 20 -> «no read» for E11 in that line-period.
- V7 liquidation coverage per rule (E4 BTC, E5, E8): n with / without data (all · fired), like the book column.
"""
from __future__ import annotations

import csv
import datetime as dt
import math
import os
import sys

import numpy as np

import lib as L
from ev_twin import auc, fit_logit
from ev_cf import ANCHOR_XS
from ev_rules import CLASS, EVENT_FAMILY, RULES, UNCOND_MAX, UNCOND_REASON

PERIODS = {"Aug–Dec 2025": ("2025", "2025-08-01", "2026-01-01"), "Jan–13 Nov 2026": ("2026", "2026-01-01", "2026-11-14")}
L.YEARS.update({k: (v[1], v[2]) for k, v in PERIODS.items()})
LINES = ("K0N", "K5N")
BUD = {("K0N", "2025"): {3: 1.49, 4: 1.24, 5: 0.99}, ("K0N", "2026"): {3: 1.75, 4: 1.25, 5: 0.75},
       ("K5N", "2025"): {3: 1.69, 4: 1.40, 5: 1.10}, ("K5N", "2026"): {3: 2.27, 4: 1.54, 5: 0.80}}
NAMES = dict(E1="absorption", E2="exhaustion", E3="stop-hunt spike", E4="leader against", E5="break with fuel (add)", E6="no fuel (half size)", E7="flow flip (stop behind the high)",
             E8="liquidations end", E9="wall (skip)", E10="stall", E11="trap after break", E12="sweep (no book)")
INT = ("fired", "ent", "ext", "sig", "t_fire", "px_fire_e8", "cf_ext", "twin_t", "twin_cf_ext", "tape_cut", "cut", "changed", "elig")
FLT = ("base_pnl", "cf_pnl", "cf_pnl_eq", "twin_cf_pnl", "exc_bps", "sec_in_trade", "t_min_s", "e3nb_pnl", "hz", "e3nb_hz")
HEAD_EVENT = "Event family (E3, E8, E11; E12 no book)"
HEAD_REST = "Indicators and timers / filters (not events)"
NOREAD_MIN = {"E11": 20}                                           # V6: fewer firings than this in a line-period = no read
COVER_RULES = {"E4": 20, "E5": 20, "E8": 20}                       # round 17 note (b): liquidation-based rules are read only where >= 50 % of the line-period's trades have the data and fired n >= 20
COVER_MIN = 0.5
SWITCH_MS = int(dt.datetime(2026, 4, 14, 3, 32, tzinfo=dt.timezone.utc).timestamp() * 1000)   # liquidation feed regime switch 14.04.2026 03:32 UTC (TK-986 audit §1.2: first print with E - T > 900 ms at 03:32:47; critic round 18 A1)
SPLIT_RULES = ("E4", "E5", "E8")                                  # rules on liquidation notional: printed split at the switch (print size x2, another order of the burst)
NOT_EVENT_PCT = 100.0 * UNCOND_MAX
UNIT = {"E4": "BTC minutes"}                                       # the unit of the unconditional rate (default: seconds)


def read_rows(path: str) -> list[dict]:
    out = []
    for r in csv.DictReader(open(path, encoding="utf-8")):
        for k in INT:
            if k in r:
                r[k] = int(float(r[k]))
        for k in FLT:
            if k in r:
                r[k] = float(r[k]) if r[k] != "" else float("nan")
        out.append(r)
    return out


def read_uncond(path: str) -> list[dict]:
    out = []
    for r in csv.DictReader(open(path, encoding="utf-8")):
        r["n_eval"], r["n_hold"] = int(float(r["n_eval"])), int(float(r["n_hold"]))
        out.append(r)
    return out


def day_of(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date().isoformat()


def ylds(rows: list[dict], which: str) -> list[dict]:
    """rows -> lib.Year rows of the base / the rule / the twin (skipped trades and expectation twins dropped)."""
    out = []
    for r in rows:
        pnl, cl, ext = {"base": (r["base_pnl"], r["base_cl"], r["ext"]), "rule": (r["cf_pnl"], r["cf_cl"], r["cf_ext"]),
                        "eq": (r["cf_pnl_eq"], r["cf_cl"], r["cf_ext"]), "twin": (r["twin_cf_pnl"], r["twin_cf_cl"], r["twin_cf_ext"])}[which]
        if cl == "evstop":                                  # round 17 item 4: the metrics keep three classes; an exit on a rule-placed stop is a win / small by its sign, never a stop
            cl = "win" if pnl > 0 else "small"
        if cl not in ("win", "small", "stop"):
            continue
        d = day_of(r["ent"])
        out.append(dict(sym=r["sym"], ent=r["ent"], ext=ext, day=d, mo=d[:7], pnl=pnl, cl=cl, notional=2500.0, kind="x"))
    return out


def metrics_of(rows: list[dict], which: str, pname: str):
    yr = ylds(rows, which)
    if len(yr) < 3:
        return None
    Y = L.Year(yr, pname)
    if len(Y.x) < 3 or len(Y.mos) < 2:
        return None
    m = L.metrics(Y)
    x = Y.x * 100
    nm = len(Y.mos)
    for k, c in (("w", 0), ("sm", 1), ("st", 2)):
        v = x[Y.c == c]
        m["n_" + k], m["s_" + k] = len(v), float(v.sum()) / nm            # Σ % of deposit a month
        m["a_" + k] = float(v.mean()) if len(v) else 0.0
    m["month"] = float(x.sum()) / nm
    return m


def paired(d: np.ndarray) -> tuple[float, float, float]:
    """mean, SE (paired, ddof 1), MDE = 2 SE."""
    n = len(d)
    if n < 2:
        return (float(d.mean()) if n else 0.0, float("nan"), float("nan"))
    se = float(d.std(ddof=1) / math.sqrt(n))
    return float(d.mean()), se, 2 * se


def holm(p: dict) -> dict:
    items = sorted(p.items(), key=lambda kv: kv[1])
    out, mx, m = {}, 0.0, len(items)
    for i, (k, v) in enumerate(items):
        mx = max(mx, min(1.0, (m - i) * v))
        out[k] = mx
    return out


def _is_win(r: dict, key: str) -> bool:
    """plus = class win; a rule-placed stop exit (`evstop`) is a plus or a minus by the sign of its pnl (key `x_cl` -> `x_pnl`)."""
    return r[key] == "win" or (r[key] == "evstop" and r[key.replace("_cl", "_pnl")] > 0)


def share(rows: list[dict], key: str = "base_cl") -> tuple[int, float, float, float]:
    """(n, stop %, minus %, plus %); stop = the hard-stop family only (an `evstop` is never a stop; it is a minus or a plus by its pnl; its own line: `evshare`)."""
    n = len(rows)
    if n == 0:
        return 0, float("nan"), float("nan"), float("nan")
    s = sum(r[key] == "stop" for r in rows)
    w = sum(_is_win(r, key) for r in rows)
    return n, 100.0 * s / n, 100.0 * (n - w) / n, 100.0 * w / n


def evshare(rows: list[dict], key: str = "cf_cl") -> tuple[int, float]:
    """(n, %) of the rows that ended on a stop the rule placed (class `evstop`): its own line, never merged with the stops."""
    n = sum(r[key] == "evstop" for r in rows)
    return n, (100.0 * n / len(rows) if rows else float("nan"))


def b_fire(el: list[dict], fi: list[dict]) -> tuple[int, float, float, float]:
    """round 17 item 3: per firing at age a (seconds after the entry, 0 for a firing before it), the stop / minus / plus shares among the ELIGIBLE trades still open at age a (base exit >
    entry + a), averaged over the firings. (n firings used, stop %, minus %, plus %); the plain base (b) and b_t (at t_min) are the same number for a rule whose firing second is 0."""
    acc = []
    for f_ in fi:
        age = max(0.0, (f_["t_fire"] - f_["ent"]) / 1000.0)
        pool = [r for r in el if (r["ext"] - r["ent"]) / 1000.0 > age]
        if pool:
            acc.append(share(pool)[1:])
    if not acc:
        return 0, float("nan"), float("nan"), float("nan")
    m = np.mean(np.array(acc), axis=0)
    return len(acc), float(m[0]), float(m[1]), float(m[2])


def alive_at_tmin(rows: list[dict]) -> list[dict]:
    """V2: the trades of `rows` still open at the rule's earliest possible firing second (base exit > entry + t_min_s; t_min_s = nan: the rule cannot fire on the trade = not alive)."""
    return [r for r in rows if not math.isnan(r["t_min_s"]) and (r["ext"] - r["ent"]) > r["t_min_s"] * 1000.0]


def alive_stats(el: list[dict]):
    """V2: (alive trades, b_t = share() of the alive trades, (alive stops n, % of the eligible stops), (alive rest n, % of the eligible rest)); the rest = not a stop."""
    al = alive_at_tmin(el)
    st_all, rest_all = [r for r in el if r["base_cl"] == "stop"], [r for r in el if r["base_cl"] != "stop"]
    a_st, a_rest = [r for r in al if r["base_cl"] == "stop"], [r for r in al if r["base_cl"] != "stop"]
    pc = lambda a, b: 100.0 * len(a) / len(b) if b else float("nan")  # noqa: E731
    return al, share(al), (len(a_st), pc(a_st, st_all)), (len(a_rest), pc(a_rest, rest_all))


def uncond_share(U: list[dict] | None, rule: str, ln: str, per: str):
    """V3: pooled over the trades of the line-period: (share % of the evaluated seconds that hold, seconds holding, seconds evaluated, trades with a second evaluated); None = no data."""
    if not U:
        return None
    G = [u for u in U if u["rule"] == rule and u["line"] == ln and u["period"] == per]
    ev, hd = sum(u["n_eval"] for u in G), sum(u["n_hold"] for u in G)
    if not G or ev == 0:
        return None
    return 100.0 * hd / ev, hd, ev, sum(u["n_eval"] > 0 for u in G)


def not_event_note(sh: float, rule: str) -> str:
    return f"«not an event (holds on {sh:.0f} % of {UNIT.get(rule, 'seconds')})»" if sh > NOT_EVENT_PCT else ""


def f(v, d=2):
    return "n/a" if v is None or (isinstance(v, float) and (math.isnan(v) or math.isinf(v))) else f"{v:+.{d}f}"


def u(v, d=1):
    return "n/a" if v is None or (isinstance(v, float) and (math.isnan(v) or math.isinf(v))) else f"{v:.{d}f}"


def delta_auc(S: np.ndarray, rule_i: int, line_i: int, per_i: int, label_col: int, draws: int = 200, seed: int = 985):
    """ΔAUC (with flag - price alone) on the sampled seconds of this line-period; both logistics fitted on the other period; paired bootstrap by trade."""
    sel = (S[:, 1] == rule_i) & (S[:, 10] == line_i)
    tr, te = S[sel & (S[:, 9] != per_i)], S[sel & (S[:, 9] == per_i)]
    if len(tr) < 50 or len(te) < 50:
        return None

    def X(a, flag):
        st = a[:, 4]
        cols = [np.ones(len(a)), a[:, 3], a[:, 2], st == 0, st == 1, st == 2]
        if flag:
            cols.append(a[:, 5])
        return np.column_stack(cols).astype(np.float64)
    w0, w1 = fit_logit(X(tr, False), tr[:, label_col]), fit_logit(X(tr, True), tr[:, label_col])
    if w0 is None or w1 is None:
        return None
    s0, s1, y, ids = X(te, False) @ w0, X(te, True) @ w1, te[:, label_col], te[:, 0]
    a0, a1 = auc(s0, y), auc(s1, y)
    rng = np.random.default_rng(seed)
    uid = np.unique(ids)
    groups = {i: np.flatnonzero(ids == i) for i in uid}
    ds = []
    for _ in range(draws):
        pick = rng.choice(uid, len(uid))
        ix = np.concatenate([groups[i] for i in pick])
        d = auc(s1[ix], y[ix]) - auc(s0[ix], y[ix])
        if not math.isnan(d):
            ds.append(d)
    if len(ds) < 20:
        return (a0, a1, a1 - a0, float("nan"), float("nan"))
    return (a0, a1, a1 - a0, float(np.percentile(ds, 2.5)), float(np.percentile(ds, 97.5)))


def coverage_fn(rule: str):
    """V7: the data the rule needs (printed as n with / without): E4 the BTC liquidation files, E5 / E8 the coin's liquidation files, the others the L2 book."""
    if rule == "E4":
        return lambda r: r.get("btc_liq") == "ok"
    if rule in ("E5", "E8"):
        return lambda r: r.get("liq") == "ok"
    return lambda r: r["book"] == "ok"


def tmin_text(R: list[dict]) -> str:
    v = [r["t_min_s"] for r in R if not math.isnan(r["t_min_s"])]
    if not v:
        return "n/a (the rule cannot fire on any trade)"
    if min(v) == max(v):
        return f"{u(v[0], 0)} s"
    return f"per trade (median {u(float(np.median(v)), 0)} s, range {u(min(v), 0)}–{u(max(v), 0)} s)"


def read(rows: list[dict], S: np.ndarray | None = None, U: list[dict] | None = None) -> str:
    W: list[str] = []
    o = W.append
    o("### Rules E1–E12 (PS-1347 / amendment 10, critic round 13), counterfactual on the tick path — position = deposit, L1, first-come as extracted, Bybit VIP 3 taker 3.15 bp\n")
    o("Rules tried: 12 × 1 value. Counterfactual = labelled approximation (PS-1347 §4, `ev_cf.py`). MDE = 2 × paired SE of the Δ beside every delta (C3). «Real» = Δ vs twin ≥ 2 SE and Δ vs base ≥ 2 SE in all 4 line-periods "
      "(E3: vs the comparator «same action, no event»).\n")
    real: dict = {}
    zmin: dict = {}
    noread: dict = {}
    groups = ((HEAD_EVENT, tuple(r for r in RULES if r in EVENT_FAMILY),
               "Event-driven = a forced payer, an observable event, a reaction, an observable end (critic round 13). Only these rules may be called event-driven."),
              (HEAD_REST, tuple(r for r in RULES if r not in EVENT_FAMILY),
               "Flow indicators and timers / static filters: a rule on price, flow or the clock, whatever its story. Their result is read as such."))
    for head, members, note in groups:
        if not any(r["rule"] in members for r in rows):
            continue
        o(f"\n### {head}\n")
        o(note + "\n")
        for rule in members:
            R = [r for r in rows if r["rule"] == rule]
            if not R:
                continue
            cls = CLASS[rule]
            o(f"\n#### {rule} — {NAMES[rule]} · {cls}\n")
            # V3: the unconditional rate beside the rule
            if rule in UNCOND_REASON:
                o(f"Unconditional rate (V3): no state-free condition — {UNCOND_REASON[rule]}.\n")
            else:
                parts = []
                for ln in LINES:
                    for pn, (per, _a, _b) in PERIODS.items():
                        us = uncond_share(U, rule, ln, per)
                        if us is None:
                            parts.append(f"{ln} · {pn}: n/a")
                            continue
                        note_ne = not_event_note(us[0], rule)
                        parts.append(f"{ln} · {pn}: {u(us[0], 1)} % of {UNIT.get(rule, 'seconds')} ({us[1]} / {us[2]}, {us[3]} trades)" + (f" {note_ne}" if note_ne else ""))
                o("Unconditional rate (V3; the state-free condition on every second of the 30-min pre-signal window, pooled per line-period): " + "; ".join(parts) + ".\n")
            o(f"Trade-length control (V2): earliest possible firing second after the entry t_min = {tmin_text(R)}.\n")
            if rule == "E3":
                o("E3 hit rate is 100 % by definition: every E3 firing is a trade whose base exit is a hard stop (of 100 firings 100 are before a stop), so «of 100 firings» below is not a read; "
                  "E3 is read as its action against the comparator «same action, no event» (every hard stop held on the 5-s VWAP, cap 4 %, no burst clause). "
                  "Label (round 17 note a): the burst window includes the rest of the trigger second, so up to 1 s of it lies after the trigger millisecond (≤ 1 s look-ahead).\n")
            o("| line · period | N eligible | fires n | of 100 fires: stop / minus / plus | base rate (eligible) stop / minus / plus | b_t (eligible, still open at t_min): n · stop / minus / plus | "
              "b_fire (per firing, eligible still open at the firing age): n · stop / minus / plus | hit − b_fire stop / minus / plus (pp) | rule's own stop exits (evstop) of fires n · % | "
              "alive at t_min: stops n (% of eligible stops) · rest n (%) | twin: stop / minus / plus | with / without data of ALL trades of the line-period, not only the eligible (E4: BTC liquidations; E5, E8: liquidations; others: L2 book) (all · fired) | "
              "cut (tape / cf) | ΔAUC stop [CI] | ΔAUC minus [CI] |")
            o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            verdict = []
            nr_lines = []
            cover_lines = []
            good = coverage_fn(rule)
            for ln in LINES:
                for pn, (per, _a, _b) in PERIODS.items():
                    G = [r for r in R if r["line"] == ln and r["period"] == per]
                    if not G:
                        continue
                    el = [r for r in G if r["elig"] == 1]
                    fi = [r for r in G if r["fired"] == 1]
                    tw = [r for r in G if r["twin_t"] > 0]
                    a, b, c = share(fi), share(el), share(tw)
                    al, bt, a_st, a_rest = alive_stats(el)
                    bf = b_fire(el, fi)
                    evn = evshare(fi)
                    bk_all = (sum(good(r) for r in G), sum(not good(r) for r in G))
                    bk_fi = (sum(good(r) for r in fi), sum(not good(r) for r in fi))
                    da = ["n/a", "n/a"]
                    if S is not None and rule not in ("E6", "E9", "E12"):
                        for j, col in enumerate((6, 7)):
                            d = delta_auc(S, RULES.index(rule), LINES.index(ln), 1 if per == "2026" else 0, col)
                            if d:
                                da[j] = f"{f(d[2], 3)} [{f(d[3], 3)}; {f(d[4], 3)}] ({u(d[0], 3)} → {u(d[1], 3)})"
                    o(f"| {ln} · {pn} | {len(el)} | {len(fi)} | {u(a[1], 0)} / {u(a[2], 0)} / {u(a[3], 0)} | {u(b[1], 0)} / {u(b[2], 0)} / {u(b[3], 0)} | "
                      f"{len(al)} · {u(bt[1], 0)} / {u(bt[2], 0)} / {u(bt[3], 0)} | {bf[0]} · {u(bf[1], 0)} / {u(bf[2], 0)} / {u(bf[3], 0)} | "
                      f"{u(a[1] - bf[1], 0)} / {u(a[2] - bf[2], 0)} / {u(a[3] - bf[3], 0)} | {evn[0]} · {u(evn[1], 0)} % | "
                      f"{a_st[0]} ({u(a_st[1], 0)} %) · {a_rest[0]} ({u(a_rest[1], 0)} %) | "
                      f"{u(c[1], 0)} / {u(c[2], 0)} / {u(c[3], 0)} (n {len(tw)}) | {bk_all[0]} / {bk_all[1]} · {bk_fi[0]} / {bk_fi[1]} | "
                      f"{sum(r['tape_cut'] for r in G)} / {sum(r['cut'] for r in G)} | {da[0]} | {da[1]} |")
                    if rule in NOREAD_MIN and len(fi) < NOREAD_MIN[rule]:      # V6
                        nr_lines.append(f"{ln} · {pn}: no read — {rule} fires before the base exit on {len(fi)} trades (< {NOREAD_MIN[rule]})")
                        continue
                    if rule in COVER_RULES:                                    # round 17 note (b): the liquidation files exist only around the TK-931 trade hours
                        cov = bk_all[0] / max(1, bk_all[0] + bk_all[1])
                        if cov < COVER_MIN or len(fi) < COVER_RULES[rule]:
                            cover_lines.append(f"{ln} · {pn}: no read — {rule} has data on {u(100 * cov, 0)} % of all trades of the line-period (needs ≥ {u(100 * COVER_MIN, 0)} %) and fires on {len(fi)} (needs ≥ {COVER_RULES[rule]})")
                            continue
                    db = np.array([r["cf_pnl"] - r["base_pnl"] for r in G])
                    dt_ = np.array([r["cf_pnl"] - r["twin_cf_pnl"] for r in G])
                    verdict.append((ln, pn, per, G, paired(db), paired(dt_)))
            if rule in NOREAD_MIN:
                fl = [f"{ln} · {pn}: {sum(1 for r in R if r['line'] == ln and r['period'] == per and r['fired'] == 1)}" for ln in LINES for pn, (per, _a, _b) in PERIODS.items()]
                o(f"\nTrades where {rule} fires before the base exit (V6; fewer than {NOREAD_MIN[rule]} in a line-period = no read): " + "; ".join(fl) + ".\n")
                for t in nr_lines:
                    o(f"- {t}")
                noread[rule] = bool(nr_lines)
            if rule in COVER_RULES:
                o(f"\nData coverage gate (round 17 note b; {rule} is read only in a line-period with data on ≥ 50 % of the trades and ≥ {COVER_RULES[rule]} firings):")
                for t in cover_lines:
                    o(f"- {t}")
                if not cover_lines:
                    o("- all four line-periods pass.")
                noread[rule] = bool(cover_lines) or noread.get(rule, False)
            o("\nAction (per trade, simple, % of the 2 500 $ deposit):\n")
            o("| line · period | trades | touched | Δ vs base % / trade [SE · MDE] | Δ vs twin % / trade [SE · MDE] | z base | z twin | Δ month % vs base | stops base → rule → twin (n a month · % a month) | small | wins | rule's own stop exits (evstop, not stops) n a month · n · Σ % a month |")
            o("|---|---|---|---|---|---|---|---|---|---|---|---|")
            zs = []
            for ln, pn, per, G, pb, pt in verdict:
                mb, mr, mt = metrics_of(G, "base", pn), metrics_of(G, "rule", pn), (metrics_of(G, "twin", pn) if rule not in ("E6", "E9") else None)
                zb = pb[0] / pb[1] if pb[1] and pb[1] > 0 else float("nan")
                zt = pt[0] / pt[1] if pt[1] and pt[1] > 0 else float("nan")
                zread = zt
                if rule == "E3":                                   # V4: E3 is read against the comparator «same action, no event», not the twin (its table below)
                    pc_ = paired(np.array([r["cf_pnl"] - r["e3nb_pnl"] for r in G]))
                    zread = pc_[0] / pc_[1] if pc_[1] and pc_[1] > 0 else float("nan")
                zs.append((zb, zread))

                def vs(k):
                    if not mb or not mr:
                        return "n/a"
                    tw = f" → {u(mt['n_' + k] / len(mt['months']), 1)}·{f(mt['s_' + k])}" if mt else ""
                    nm = len(mb["months"])
                    return f"{u(mb['n_' + k] / nm, 1)}·{f(mb['s_' + k])} → {u(mr['n_' + k] / nm, 1)}·{f(mr['s_' + k])}{tw}"
                dm = f(mr["month"] - mb["month"]) if mb and mr else "n/a"
                o(f"| {ln} · {pn} | {len(G)} | {sum(r['changed'] for r in G)} | {f(pb[0] / 25.0, 3)} [{u(pb[1] / 25.0, 3)} · {u(pb[2] / 25.0, 3)}] | {f(pt[0] / 25.0, 3)} [{u(pt[1] / 25.0, 3)} · {u(pt[2] / 25.0, 3)}] | "
                  f"{f(zb)} | {f(zt)} | {dm} | {vs('st')} | {vs('sm')} | {vs('w')} | {u(sum(r['cf_cl'] == 'evstop' for r in G) / max(1, len({r['month'] for r in G})), 1)} · {sum(r['cf_cl'] == 'evstop' for r in G)} · {f(sum(r['cf_pnl'] for r in G if r['cf_cl'] == 'evstop') / 25.0 / max(1, len({r['month'] for r in G})))} % |")
            real[rule] = len(zs) == 4 and all(z[0] >= 2 and z[1] >= 2 for z in zs) and not noread.get(rule, False)
            zmin[rule] = min((z[1] for z in zs if not math.isnan(z[1])), default=float("nan")) if len(zs) == 4 else float("nan")
            if rule in SPLIT_RULES:
                o("\n2026 split at the liquidation-feed switch 14.04.2026 (critic round 18 A1: from that day a print carries another order of the burst, size x2, and E = T + 1.0 s; no notional statistic across the switch). Same columns as the first table, 2026 only:\n")
                o("| line · part | N eligible | fires n | of 100 fires: stop / minus / plus | base rate (eligible) stop / minus / plus | b_fire: n · stop / minus / plus | hit − b_fire stop / minus / plus (pp) | with / without data of ALL trades (all · fired) | Δ vs base % / trade [SE · MDE] | Δ vs twin % / trade [SE · MDE] |")
                o("|---|---|---|---|---|---|---|---|---|---|")
                for ln in LINES:
                    for pn, test in (("1 Jan–13 Apr 2026", lambda r: r["ent"] < SWITCH_MS), ("14 Apr–13 Nov 2026", lambda r: r["ent"] >= SWITCH_MS)):
                        G = [r for r in R if r["line"] == ln and r["period"] == "2026" and test(r)]
                        if not G:
                            o(f"| {ln} · {pn} | 0 |||||||||")
                            continue
                        el, fi = [r for r in G if r["elig"] == 1], [r for r in G if r["fired"] == 1]
                        a, b, bf = share(fi), share(el), b_fire(el, fi)
                        pb_ = paired(np.array([r["cf_pnl"] - r["base_pnl"] for r in G]))
                        pt_ = paired(np.array([r["cf_pnl"] - r["twin_cf_pnl"] for r in G]))
                        gd = coverage_fn(rule)
                        o(f"| {ln} · {pn} | {len(el)} | {len(fi)} | {u(a[1], 0)} / {u(a[2], 0)} / {u(a[3], 0)} | {u(b[1], 0)} / {u(b[2], 0)} / {u(b[3], 0)} | {bf[0]} · {u(bf[1], 0)} / {u(bf[2], 0)} / {u(bf[3], 0)} | "
                          f"{u(a[1] - bf[1], 0)} / {u(a[2] - bf[2], 0)} / {u(a[3] - bf[3], 0)} | {sum(gd(r) for r in G)} / {sum(not gd(r) for r in G)} · {sum(gd(r) for r in fi)} / {sum(not gd(r) for r in fi)} | "
                          f"{f(pb_[0] / 25.0, 3)} [{u(pb_[1] / 25.0, 3)} · {u(pb_[2] / 25.0, 3)}] | {f(pt_[0] / 25.0, 3)} [{u(pt_[1] / 25.0, 3)} · {u(pt_[2] / 25.0, 3)}] |")
            if rule == "E3":
                o("\nE3 vs the comparator «same action, no event» (every hard stop held on the 5-s VWAP with the 4 % cap from the first hard-stop trigger, no burst clause); "
                  "E3 holds only after a burst. Δ % / trade [SE · MDE], paired over all trades of the line-period:\n")
                o("| line · period | trades | hard-stop trades | E3 fires n | comparator touched | closed at the horizon (tape end): E3 n · comparator n | Δ E3 vs comparator % / trade [SE · MDE] | z | Δ comparator vs base % / trade [SE · MDE] |")
                o("|---|---|---|---|---|---|---|---|---|")
                for ln, pn, per, G, _pb, _pt in verdict:
                    pc_ = paired(np.array([r["cf_pnl"] - r["e3nb_pnl"] for r in G]))
                    pk = paired(np.array([r["e3nb_pnl"] - r["base_pnl"] for r in G]))
                    zc = pc_[0] / pc_[1] if pc_[1] and pc_[1] > 0 else float("nan")
                    o(f"| {ln} · {pn} | {len(G)} | {sum(not math.isnan(r['t_min_s']) for r in G)} | {sum(r['fired'] for r in G)} | {sum(r['e3nb_pnl'] != r['base_pnl'] for r in G)} | "
                      f"{sum(r['hz'] == 1 for r in G)} · {sum(r['e3nb_hz'] == 1 for r in G)} | "
                      f"{f(pc_[0] / 25.0, 3)} [{u(pc_[1] / 25.0, 3)} · {u(pc_[2] / 25.0, 3)}] | {f(zc)} | {f(pk[0] / 25.0, 3)} [{u(pk[1] / 25.0, 3)} · {u(pk[2] / 25.0, 3)}] |")
            o("\nOwner metrics (base → rule): WR %, R:R, months < 0, days to a new high, max DD %, stops / minuses in a row, Sharpe:\n")
            o("| line · period | WR | R:R | months < 0 | days to new high | max DD | st × / − × | Sharpe | ex-stop avg loss % (n) vs budget T3 / T4 / T5 |")
            o("|---|---|---|---|---|---|---|---|---|")
            for ln, pn, per, G, _pb, _pt in verdict:
                mb, mr = metrics_of(G, "base", pn), metrics_of(G, "rule", pn)
                if not mb or not mr:
                    o(f"| {ln} · {pn} | n/a |||||||")
                    continue
                ex = [r["cf_pnl"] / 25.0 for r in G if r["changed"] and r["base_cl"] == "stop" and r["cf_cl"] != "stop"]
                bud = BUD[(ln, per)]
                exs = f"{u(sum(ex) / len(ex), 2)} ({len(ex)}) vs {bud[3]} / {bud[4]} / {bud[5]}" if ex else f"— (0) vs {bud[3]} / {bud[4]} / {bud[5]}"
                o(f"| {ln} · {pn} | {u(mb['wr'], 1)} → {u(mr['wr'], 1)} | {u(mb['rr'], 2)} → {u(mr['rr'], 2)} | {mb['neg']} → {mr['neg']} | {u(mb['gap'], 0)} → {u(mr['gap'], 0)} | {u(mb['dd'], 1)} → {u(mr['dd'], 1)} | "
                  f"{mb['ss']}×{mb['mm']} → {mr['ss']}×{mr['mm']} | {u(mb['sharpe'], 2)} → {u(mr['sharpe'], 2)} | {exs} |")
            o("\nClass changes on the trades touched (base → rule: n, Δ $):\n")
            o("| line · period | " + " | ".join(f"{a}→{b}" for a in ("stop", "small", "win") for b in ("stop", "evstop", "small", "win", "skip") if a != b) + " |")
            o("|---|" + "---|" * 12)
            for ln, pn, per, G, _pb, _pt in verdict:
                cells = []
                for a in ("stop", "small", "win"):
                    for b in ("stop", "evstop", "small", "win", "skip"):
                        if a == b:
                            continue
                        x = [r for r in G if r["changed"] and r["base_cl"] == a and r["cf_cl"] == b]
                        cells.append(f"{len(x)} · {f(sum(r['cf_pnl'] - r['base_pnl'] for r in x), 0)}" if x else "0")
                o(f"| {ln} · {pn} | " + " | ".join(cells) + " |")
            if rule == "E5":
                o("\nE5 at equal max exposure (all lots × 0.8, C1): Δ vs base % / trade [SE · MDE]:\n")
                for ln, pn, per, G, _pb, _pt in verdict:
                    p = paired(np.array([r["cf_pnl_eq"] - r["base_pnl"] for r in G]))
                    o(f"- {ln} · {pn}: {f(p[0] / 25.0, 3)} [{u(p[1] / 25.0, 3)} · {u(p[2] / 25.0, 3)}]")
            o("\nBy month (Δ month % vs base of the rule · of the twin; fires n):\n")
            o("| line · period | " + " | ".join(sorted({r['month'] for r in R})) + " |")
            o("|---|" + "---|" * len({r['month'] for r in R}))
            months = sorted({r["month"] for r in R})
            for ln, pn, per, G, _pb, _pt in verdict:
                cells = []
                for mo in months:
                    x = [r for r in G if r["month"] == mo]
                    cells.append(f"{f(sum(r['cf_pnl'] - r['base_pnl'] for r in x) / 25.0)} · {f(sum(r['twin_cf_pnl'] - r['base_pnl'] for r in x) / 25.0)}; {sum(r['fired'] for r in x)}" if x else "—")
                o(f"| {ln} · {pn} | " + " | ".join(cells) + " |")
    o("\n#### Verdict table (read after the critic; nothing is called a setup from the counterfactual)\n")
    pv = {r: 0.5 * math.erfc(zmin[r] / math.sqrt(2)) for r in zmin if not math.isnan(zmin[r])}
    hp = holm(pv) if pv else {}
    o("| rule | class | real (≥ 2 SE above twin AND base in all 4; E3 above the comparator) | claim | min z over the 4 (vs twin; E3 vs comparator) | p (one-sided) | Holm p (12, info) |")
    o("|---|---|---|---|---|---|---|")
    for r in RULES:
        if r in real:
            nr = noread.get(r, False)
            if CLASS[r] == "EVENT":
                claim = "event-driven" if real[r] else "—"
            else:
                claim = "a rule on price / flow / time, not an event" if real[r] else "—"
            o(f"| {r} {NAMES[r]} | {CLASS[r]} | {'no read' if nr else ('yes' if real[r] else 'no')} | {claim} | {f(zmin[r])} | {u(pv.get(r, float('nan')), 3)} | {u(hp.get(r, float('nan')), 3)} |")
    return "\n".join(W) + "\n"


def read_anchor(A: list[dict]) -> str:
    """critic round 12 item 1: b_x = stops ÷ trades reaching −x (MAE >= x) and the trivial rule «exit at −x» (r = share of stops reached, p = b_x) — the price-alone anchor of every
    event rule that exits at −x; on the rules' window (2026 to 13.11, round 12 item 4)."""
    W: list[str] = []
    o = W.append
    o("\n### Price-alone anchor «exit at −x» (critic round 12 item 1; same window as the rules: Aug–Dec 2025, Jan–13 Nov 2026)\n")
    o("Reach −x = MAE (bar high over the lot's life vs the lot entry, 1-s path) >= x % of price. b_x = stops among the trades that reach −x (the base of a rule exiting at −x; "
      "of 100 firings of «exit at −x» b_x are future stops). Anchor action = every lot's stop at entry × (1 + x %) from the entry, fill stop + 1 bp (as E2). "
      "A rule exiting at −x is worth something only above this anchor (its p > b_x at its recall).\n")
    o("| line · period | x % | trades | stops | reach −x n | stops reaching (r = of all stops) | b_x % | reaching: win / small n | avg win of reaching % | "
      "anchor Δ vs base % / trade [SE · MDE] | Δ month % | stops → anchor: hard stops n a month · evstop (the anchor's own stop) n a month |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for ln in LINES:
        for pn, (per, _a, _b) in PERIODS.items():
            G = [r for r in A if r["line"] == ln and r["period"] == per]
            if not G:
                continue
            nm = len({r["month"] for r in G})
            st = [r for r in G if r["base_cl"] == "stop"]
            for x in ANCHOR_XS:
                re_ = [r for r in G if float(r["mae_bps"]) >= 100.0 * x]
                rs = [r for r in re_ if r["base_cl"] == "stop"]
                rw = [r for r in re_ if r["base_cl"] == "win"]
                rsm = [r for r in re_ if r["base_cl"] == "small"]
                d = np.array([float(r[f"a{x}_pnl"]) - float(r["base_pnl"]) for r in G])
                pm = paired(d)
                n_st = sum(r[f"a{x}_cl"] == "stop" for r in G)
                n_ev = sum(r[f"a{x}_cl"] == "evstop" for r in G)
                bx = 100.0 * len(rs) / len(re_) if re_ else float("nan")
                aw = sum(float(r["base_pnl"]) for r in rw) / len(rw) / 25.0 if rw else float("nan")
                o(f"| {ln} · {pn} | {x} | {len(G)} | {len(st)} | {len(re_)} | {len(rs)} ({u(100.0 * len(rs) / len(st), 0) if st else 'n/a'} %) | {u(bx, 1)} | {len(rw)} / {len(rsm)} | "
                  f"{f(aw)} | {f(pm[0] / 25.0, 3)} [{u(pm[1] / 25.0, 3)} · {u(pm[2] / 25.0, 3)}] | {f(d.sum() / 25.0 / nm)} | {u(len(st) / nm, 1)} → {u(n_st / nm, 1)} · {u(n_ev / nm, 1)} |")
    return "\n".join(W) + "\n"


def main(d: str, out: str):
    rows = read_rows(f"{d}/rows.csv")
    S = np.load(f"{d}/samples.npz")["S"]
    U = read_uncond(f"{d}/uncond.csv") if os.path.exists(f"{d}/uncond.csv") else None
    txt = read(rows, S, U)
    if os.path.exists(f"{d}/anchor.csv"):
        txt += read_anchor(list(csv.DictReader(open(f"{d}/anchor.csv", encoding="utf-8"))))
    open(out, "w", encoding="utf-8").write(txt)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
