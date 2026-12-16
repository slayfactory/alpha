#!/usr/bin/env python3
"""TK-1123 lever 1 (protocol PS-1414): the reading of the 23 engine cells by the pre-registered § 11 rules. Money = % of the deposit, position = the whole deposit (pnl = engine net x 5 / 25, as tools/p42/tk1024/lib.py).

  python3 lever1_report.py <engine root = <out>/l1/run> <stored TK-1024 root> <out dir> [--sealed-out FILE]      (srv; numpy only)

Order (protocol § 5): (1) RECONCILIATION of the base cell - windows <-> months, entries cut at the TK-1024 end, base 615 trades / 42 stops / Σ +50.47, the month series equal to tools/p42/tk1123/months.py
(each month +-0.01, Σ +50.46) and the stops by month equal to TK-1001 (5 4 7 2 2 4 1 2 3 2 4 2 2 1 1 0); on any miss: write reconcile.txt, exit 3, NO lever number is computed.
(2) the cells: per cell the four vessels per month, months >= 3 %, R1 - R5 and the label of § 11, the saved / crossed row, the paired 7-day-block interval, Holm / deflated Sharpe as info columns.
(3) the sealed row (entries 14.11 - 10.12.2026) is written to its own file and never printed.
The reader of the trade lists is tools/p42/tk985/ev_tape.load_cell reduced to short-trades.csv (the cells are run without --keep-orders: no short-orders.csv): owned entry days of the window, kind `fwd forced` rule, first-come flag, sorted by (entry, sym)."""
from __future__ import annotations

import argparse
import collections
import csv
import datetime as dt
import hashlib
import json
import math
import os
import sys
from statistics import NormalDist

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for _p in (os.path.join(HERE, "..", "..", "..", ".claude", "skills", "alpha-research", "scripts"), os.path.join(HERE, "..", "tk985"), HERE):
    sys.path.insert(0, _p)
import ev_tape as T  # noqa: E402  (WINDOWS table, ms_of, day_str only)

try:
    import selection_bias as SB  # noqa: E402
except Exception:  # pragma: no cover
    SB = None

UTC = dt.timezone.utc
LAST_DAY = "2026-11-13"
SEALED_FROM, SEALED_TO = "2026-11-14", "2026-12-10"
MONTHS16 = ["2025-08", "2025-09", "2025-10", "2025-11", "2025-12"] + [f"2026-{m:02d}" for m in range(1, 12)]
NAMED = ["2025-08", "2025-09", "2025-10"]
YEARS = {"2025": (5.0, MONTHS16[:5]), "2026": (11.0, MONTHS16[5:])}
BASE, HEAD = "x_e25_cn", "cn_s6p0_m1"
ARMS = {
    "A": (["x_e25_cn", "cn_s3p0_m1", "cn_s3p5_m1", "cn_s4p0_m1", "cn_s5p0_m1", "cn_s6p0_m1", "cn_s7p0_m1", "cn_s8p0_m1", "cn_s10p0_m1", "cn_s12p0_m1"], [2.5, 3, 3.5, 4, 5, 6, 7, 8, 10, 12]),
    "A'": (["cn_s1p5_m1", "cn_s2p0_m1"], [1.5, 2.0]),
    "B": (["cn_s2p5_m2", "cn_s4p0_m2", "cn_s6p0_m2", "cn_s8p0_m2", "cn_s10p0_m2"], [2.5, 4, 6, 8, 10]),
    "C": (["l1c_s4p0_rf0", "l1c_s6p0_rf0", "l1c_s8p0_rf0", "l1c_s10p0_rf0"], [4, 6, 8, 10]),
    "C'": (["l1c_s6p0_rf0_m2", "l1c_s10p0_rf0_m2"], [6, 10]),
}
CELLS = [c for a in ARMS.values() for c in a[0]]
ARM_OF = {c: a for a, (cs, _) in ARMS.items() for c in cs}
S_OF = {c: s for _, (cs, ss) in ARMS.items() for c, s in zip(cs, ss)}
BAND = ["cn_s4p0_m1", "cn_s5p0_m1", "cn_s6p0_m1", "cn_s7p0_m1", "cn_s8p0_m1"]
# months.py `base` (TK-1001 / TK-1024 recorded month series) and TK-1001's hard stops by month
BASE_MONTHS = [-2.14, -0.22, -0.01, 10.46, 7.16, 5.22, 4.28, 1.36, 3.58, 8.48, -0.12, 1.87, 1.90, 5.30, 0.04, 3.30]
BASE_STOPS = [5, 4, 7, 2, 2, 4, 1, 2, 3, 2, 4, 2, 2, 1, 1, 0]
# § 1 table of the protocol: re-walk of the 42 base stops at stop S: (saved n, crossed n, net vs base pp 16 months, 2025, 2026)
PRED = {4: (17, 25, 12.14, 3.28, 8.86), 5: (22, 20, 12.89, 7.19, 5.70), 6: (28, 14, 24.12, 11.71, 12.41), 8: (31, 11, 20.75, 12.02, 8.72), 10: (33, 9, 19.30, 7.05, 12.24)}
ND = NormalDist()


# ───────────────────────────── reader ─────────────────────────────
def load(root: str, cell: str, hi_fwd: str | None = None, forced_after: str | None = None) -> list[dict]:
    """Owned trades of a cell, absolute ms, pnl = engine net x 5, first-come flag `fc` (tools/p42/tk985/ev_tape.load_cell, trades file only)."""
    out = []
    forced_after = forced_after or T.FWD_FORCED_AFTER
    for w, (t0, lo, hi) in T.WINDOWS.items():
        if w == "fwd" and hi_fwd:
            hi = hi_fwd
        f = f"{root}/{w}/{cell}/short-trades.csv"
        if not os.path.exists(f):
            continue
        b = T.ms_of(t0)
        for r in csv.DictReader(open(f, encoding="utf-8")):
            ent = b + int(r["entry_ms"])
            d = T.day_str(ent)
            if not (lo <= d <= hi):
                continue
            if w == "fwd" and d > forced_after and r["kind"] == "forced":
                continue
            pnl = float(r["net"]) * 5
            out.append(dict(w=w, sym=r["sym"], level=int(r["level"]), sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d, mo=d[:7], kind=r["kind"], pnl=pnl,
                            cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"))
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    for r in out:
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy = r["ext"]
    return out


def windows_present(root: str, cell: str) -> list[str]:
    return [w for w in T.WINDOWS if os.path.exists(f"{root}/{w}/{cell}/short-trades.csv")]


def key(r) -> tuple:
    return (r["w"], r["sym"], r["level"], r["sig"])


def pct(r) -> float:
    return r["pnl"] / 25.0


def cut_rows(rows: list[dict], last_ms: int) -> list[dict]:
    """16-month table rows: first-come, entry day <= LAST_DAY (as lib.rows) and entry time <= the last entry time of the stored reference (protocol § 5)."""
    return [r for r in rows if r["fc"] and r["day"] <= LAST_DAY and r["ent"] <= last_ms]


def month_sums(rows: list[dict]) -> dict:
    out = {m: dict(win=[0, 0.0], small=[0, 0.0], stop=[0, 0.0], n=0, net=0.0) for m in MONTHS16}
    for r in rows:
        v = out[r["mo"]]
        v[r["cl"]][0] += 1
        v[r["cl"]][1] += pct(r)
        v["n"] += 1
        v["net"] += pct(r)
    return out


# ───────────────────────────── reconciliation ─────────────────────────────
def reconcile(eng_root: str, ref_root: str, lines: list[str]) -> tuple[bool, int, list]:
    ok = True

    def chk(name: str, good: bool, detail: str):
        nonlocal ok
        ok &= bool(good)
        lines.append(f"{'PASS' if good else 'FAIL'}  {name}: {detail}")

    wref, weng = windows_present(ref_root, BASE), windows_present(eng_root, BASE)
    chk("windows of the base cell (engine = stored = the 16 of ev_tape.WINDOWS)", len(wref) == 16 and weng == wref == list(T.WINDOWS), f"engine {len(weng)}, stored {len(wref)}")
    allref = load(ref_root, BASE)
    reff = [r for r in allref if r["fc"] and r["day"] <= LAST_DAY]
    try:
        alt = [r for r in T.load_cell(ref_root, BASE) if r["fc"] and r["day"] <= LAST_DAY]
        same = len(alt) == len(reff) and all((x["w"], x["sym"], x["level"], x["sig"], x["ent"], x["ext"], x["kind"]) == (y["w"], y["sym"], y["level"], y["sig"], y["ent"], y["ext"], y["kind"]) and abs(x["pnl"] - y["pnl"]) < 1e-9 for x, y in zip(alt, reff))
        chk("this reader = ev_tape.load_cell on the stored base (rows, order, pnl)", same, f"{len(alt)} vs {len(reff)} rows")
    except Exception as ex:  # the cells of this run have no short-orders.csv; the stored run has
        lines.append(f"note: ev_tape.load_cell cross-check not run ({type(ex).__name__}: {ex})")
    last_ms = max(r["ent"] for r in reff)
    lines.append(f"cut: entries up to day {LAST_DAY} and entry time <= {last_ms} ms ({dt.datetime.fromtimestamp(last_ms / 1000, UTC):%Y-%m-%d %H:%M:%S} UTC), the last entry of the stored TK-1024 base list")
    lines.append("windows (owned entry days of ev_tape.WINDOWS; trades of the base cell after the cut, engine | stored):")
    eng_all = load(eng_root, BASE)
    eng = cut_rows(eng_all, last_ms)
    for w, (t0, lo, hi) in T.WINDOWS.items():
        e = [r for r in eng if r["w"] == w]
        s = [r for r in reff if r["w"] == w]
        lines.append(f"  {w:3s} T0 {t0} owned {lo} .. {hi}: {len(e):3d} | {len(s):3d}  stops {sum(r['cl'] == 'stop' for r in e)} | {sum(r['cl'] == 'stop' for r in s)}")
    for name, rows in (("stored TK-1024 base", reff), ("engine base", eng)):
        n, st, tot = len(rows), sum(r["cl"] == "stop" for r in rows), sum(pct(r) for r in rows)
        chk(f"{name}: trades 615 / hard stops 42 / Σ +50.47", n == 615 and st == 42 and abs(tot - 50.47) < 0.006, f"{n} / {st} / {tot:+.3f}")
    ek, sk = {key(r): r for r in eng}, {key(r): r for r in reff}
    diff = [k for k in set(ek) | set(sk) if k not in ek or k not in sk or ek[k]["ext"] != sk[k]["ext"] or abs(ek[k]["pnl"] - sk[k]["pnl"]) > 1e-6 or ek[k]["kind"] != sk[k]["kind"]]
    chk("engine base rows = stored base rows (key, kind, exit time, pnl)", not diff, f"{len(diff)} differ")
    for name, rows in (("stored", reff), ("engine", eng)):
        ms = month_sums(rows)
        dm = [round(ms[m]["net"], 2) - b for m, b in zip(MONTHS16, BASE_MONTHS)]
        chk(f"{name} base month series = months.py base (each month +-0.01, Σ +50.46)", max(abs(x) for x in dm) <= 0.0101 and abs(sum(ms[m]["net"] for m in MONTHS16) - 50.46) <= 0.011,
            "max |diff| %.3f; " % max(abs(x) for x in dm) + " ".join(f"{ms[m]['net']:+.2f}" for m in MONTHS16))
        st = [ms[m]["stop"][0] for m in MONTHS16]
        chk(f"{name} hard stops by month = TK-1001 table", st == BASE_STOPS, " ".join(map(str, st)))
    return ok, last_ms, eng


# ───────────────────────────── metrics ─────────────────────────────
def day_of(ms: int) -> str:
    return T.day_str(ms)


def daily_series(rows: list[dict], d0: dt.date, d1: dt.date) -> np.ndarray:
    a = np.zeros((d1 - d0).days + 1)
    for r in rows:
        i = (dt.date.fromisoformat(day_of(r["ext"])) - d0).days
        a[i] += pct(r)
    return a


def longest(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def curve_stats(daily: np.ndarray) -> dict:
    """перехай (max days to a new P&L high, day axis = exit day), max drawdown % of the cumulative daily curve (start 0), Sharpe by day x sqrt(365)."""
    c = np.cumsum(daily)
    hi, last_hi, gap = 0.0, -1, 0
    for i, v in enumerate(c):
        if v > hi + 1e-12:
            gap, hi, last_hi = max(gap, i - last_hi), v, i
    rehigh = max(gap, len(c) - 1 - last_hi)
    dd = float(max(0.0, (np.maximum.accumulate(np.maximum(c, 0.0)) - c).max()))
    sd = daily.std(ddof=1) if len(daily) > 1 else 0.0
    return dict(rehigh=int(rehigh), dd_pct=dd, dd_usd=dd * 5.0, sharpe=float(daily.mean() / sd * math.sqrt(365)) if sd > 0 else None)


def cell_metrics(rows: list[dict], d0: dt.date, d1: dt.date) -> dict:
    ms = month_sums(rows)
    net = [ms[m]["net"] for m in MONTHS16]
    n = len(rows)
    wins = [pct(r) for r in rows if pct(r) > 0]
    loss = [pct(r) for r in rows if pct(r) <= 0]
    ordx = sorted(rows, key=lambda r: r["ext"])
    bycoin = collections.Counter()
    for r in rows:
        bycoin[r["sym"]] += pct(r)
    top_coin, top_coin_v = max(bycoin.items(), key=lambda kv: kv[1]) if bycoin else ("", 0.0)
    tot = sum(net)
    vs = {c: (sum(1 for r in rows if r["cl"] == c), sum(pct(r) for r in rows if r["cl"] == c)) for c in ("win", "small", "stop")}
    y = {p: sum(ms[m]["net"] for m in v[1]) for p, v in YEARS.items()}
    st = curve_stats(daily_series(rows, d0, d1))
    return dict(n=n, net=tot, months=ms, month_net=net, y=y, vessels=vs,
                m3=sum(v >= 3.0 for v in net), mneg=sum(round(v, 2) < 0 for v in net), worst=min(net), worst3=sorted(net)[:3],
                wr=100.0 * len(wins) / n if n else 0.0, avg_win=(float(np.mean(wins)), len(wins)) if wins else (0.0, 0), avg_loss=(float(np.mean(loss)), len(loss)) if loss else (0.0, 0),
                rr=float(np.mean(wins) / abs(np.mean(loss))) if wins and loss else None, max_stops_row=longest(r["cl"] == "stop" for r in ordx), max_minus_row=longest(pct(r) <= 0 for r in ordx),
                worst_trade=min((pct(r) for r in rows), default=0.0), best_month=max(net), net_wo_best_month=tot - max(net), top_coin=top_coin, net_wo_top_coin=tot - top_coin_v, **st)


def paired(cell: list[dict], base: list[dict]) -> dict:
    """setups matched on (window, symbol, level, signal); a setup in one cell only counts 0 in the other; changed = outcome differs (presence, exit time, pnl)."""
    c, b = {key(r): r for r in cell}, {key(r): r for r in base}
    d, ch = {}, []
    for k in set(c) | set(b):
        dv = (pct(c[k]) if k in c else 0.0) - (pct(b[k]) if k in b else 0.0)
        d[k] = dv
        if k not in c or k not in b or c[k]["ext"] != b[k]["ext"] or abs(c[k]["pnl"] - b[k]["pnl"]) > 1e-6:
            ch.append(dv)
    ch.sort(reverse=True)
    return dict(n_changed=len(ch), sum_delta=sum(ch), sum_wo_top3=sum(ch) - sum(ch[:3]), top3=ch[:3], share_top3=(sum(ch[:3]) / sum(ch) if sum(ch) else None))


def block_draws(d: np.ndarray, rng, block: int = 7, draws: int = 4000) -> np.ndarray:
    n = len(d)
    k = -(-n // block)
    st = rng.integers(0, n - block + 1, (draws, k))
    idx = (st[:, :, None] + np.arange(block)[None, None, :]).reshape(draws, -1)[:, :n]
    return d[idx].sum(1)


# ───────────────────────────── labels (§ 11) ─────────────────────────────
def readings(c: dict, base: dict, pr: dict) -> dict:
    """R1 - R4 of § 11 on one cell (R5 is a statement about the band, added by the caller)."""
    r = {}
    r["R1"] = c["m3"] >= 9
    r["R1_10"], r["R1_12"] = c["m3"] >= 10, c["m3"] >= 12
    r["R2"] = c["mneg"] <= 1 and c["worst"] >= -1.0
    nm = {m: c["month_net"][MONTHS16.index(m)] for m in NAMED}
    bm = {m: base["month_net"][MONTHS16.index(m)] for m in NAMED}
    r["R3"] = all(nm[m] > bm[m] for m in NAMED) and all(round(nm[m], 2) >= 0 for m in NAMED)
    r["R4"] = c["vessels"]["stop"][0] <= 21 and c["worst_trade"] >= -10.0 and pr["sum_wo_top3"] > 0
    r["R4_parts"] = dict(stops=c["vessels"]["stop"][0], worst_trade=c["worst_trade"], sum_wo_top3=pr["sum_wo_top3"])
    return r


def label(rd: dict, dy: dict, is_base: bool) -> str:
    if is_base:
        return "base (the reference)"
    if dy["2025"] <= 0 or dy["2026"] <= 0:
        return "no money at this definition"
    if all(rd[k] for k in ("R1", "R2", "R3", "R4", "R5")):
        return "candidate, found on these data (TP not claimable on seen data; FP not excluded)"
    return "plus, not distinguishable"


def f2(x, w=2):
    return "n/a" if x is None else f"{x:+.{w}f}"


# ───────────────────────────── main ─────────────────────────────
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("eng_root")
    ap.add_argument("ref_root")
    ap.add_argument("out")
    ap.add_argument("--sealed-out", default=None)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    lines: list[str] = []
    ok, last_ms, eng_base = reconcile(a.eng_root, a.ref_root, lines)
    open(os.path.join(a.out, "reconcile.txt"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))
    if not ok:
        print("RECONCILIATION FAILED - no lever number is computed (protocol § 5)")
        sys.exit(3)
    d0, d1 = dt.date(2025, 8, 1), dt.date(2026, 11, 13)
    rows: dict[str, list] = {}
    cut_info = {}
    for c in CELLS:
        allr = load(a.eng_root, c)
        rows[c] = cut_rows(allr, last_ms)
        cut_info[c] = dict(day_ok=sum(1 for r in allr if r["fc"] and r["day"] <= LAST_DAY), kept=len(rows[c]))
    # the daily series run to the latest exit day, so the sum of the series equals NET
    d1 = max(d1, max(dt.date.fromisoformat(day_of(r["ext"])) for c in CELLS for r in rows[c]))
    M = {c: cell_metrics(rows[c], d0, d1) for c in CELLS}
    base = M[BASE]
    P = {c: paired(rows[c], rows[BASE]) for c in CELLS}
    rng = np.random.default_rng(1123)
    dser = {c: daily_series(rows[c], d0, d1) - daily_series(rows[BASE], d0, d1) for c in CELLS}
    ndays = len(dser[BASE])
    # pooled 16 months and per year (2025 = 1.8.-31.12.2025, 2026 = 1.1.-13.11.2026): 7-day-block draws of the paired daily delta, 90 % interval = percentiles 5 / 95, pp a month
    i25 = (dt.date(2025, 12, 31) - d0).days + 1
    boot = {}
    for c in CELLS:
        s = block_draws(dser[c], np.random.default_rng(1123), draws=4000)
        s25 = block_draws(dser[c][:i25], np.random.default_rng(1124), draws=4000)
        s26 = block_draws(dser[c][i25:], np.random.default_rng(1125), draws=4000)
        boot[c] = dict(pool=(float(np.percentile(s, 5)) / 16.0, float(np.percentile(s, 95)) / 16.0), y25=(float(np.percentile(s25, 5)) / 5.0, float(np.percentile(s25, 95)) / 5.0),
                       y26=(float(np.percentile(s26, 5)) / 11.0, float(np.percentile(s26, 95)) / 11.0), p=float(max(np.mean(s <= 0), 1.0 / 4001)) if c != BASE else 1.0)
    # Holm (info) over the 22 non-base cells; deflated Sharpe of the paired daily delta (info), N = 23 trials
    ps = [(c, boot[c]["p"]) for c in CELLS if c != BASE]
    order = sorted(ps, key=lambda x: x[1])
    holm, run = {}, 0.0
    for rank, (c, p) in enumerate(order):
        run = max(run, min(1.0, (len(ps) - rank) * p))
        holm[c] = run
    dsr = {}
    for c in CELLS:
        x = dser[c]
        sd = x.std(ddof=1)
        sr = float(x.mean() / sd) if sd > 0 else 0.0
        se = 1.0 / math.sqrt(len(x))
        dsr[c] = dict(sr_day=sr, se=se, deflated=(SB.deflated_sharpe(sr, se, 23) if SB else None), t_raw=sr / se)
    # readings, band, labels
    RD, DY = {}, {}
    for c in CELLS:
        RD[c] = readings(M[c], base, P[c])
        DY[c] = {p: M[c]["y"][p] - base["y"][p] for p in YEARS}
    band_ok = [c for c in BAND if RD[c]["R1"] and RD[c]["R2"]]
    r5 = len(band_ok) >= 3
    r5_10 = len([c for c in BAND if RD[c]["R1_10"] and RD[c]["R2"]]) >= 3
    for c in CELLS:
        RD[c]["R5"] = r5
    LAB = {c: label(RD[c], DY[c], c == BASE) for c in CELLS}
    # saved / crossed from the ENGINE rows (arm A): the base's hard-stop setups
    bstops = {key(r): r for r in rows[BASE] if r["cl"] == "stop"}
    SC = {}
    for c in ARMS["A"][0] + ARMS["A'"][0]:
        if c == BASE:
            continue
        cm = {key(r): r for r in rows[c]}
        saved = [cm[k] for k in bstops if k in cm and cm[k]["cl"] != "stop"]
        crossed = [cm[k] for k in bstops if k in cm and cm[k]["cl"] == "stop"]
        absent = [k for k in bstops if k not in cm]
        net_on = sum(pct(cm[k]) - pct(bstops[k]) for k in bstops if k in cm) - sum(pct(bstops[k]) for k in absent)
        by_y = {p: sum(((pct(cm[k]) if k in cm else 0.0) - pct(bstops[k])) for k in bstops if (bstops[k]["mo"] < "2026") == (p == "2025")) for p in YEARS}
        n3 = [m for m in NAMED]
        sc3 = collections.Counter()
        for k in bstops:
            if bstops[k]["mo"] in n3:
                sc3["absent" if k not in cm else ("crossed" if cm[k]["cl"] == "stop" else "saved")] += 1
        SC[c] = dict(saved=len(saved), crossed=len(crossed), absent=len(absent), saved_end_mean=(float(np.mean([pct(r) for r in saved])) if saved else None),
                     saved_nonneg=sum(1 for r in saved if pct(r) >= 0), crossed_mean=(float(np.mean([pct(r) for r in crossed])) if crossed else None), net_on_42=net_on, by_year=by_y, aug_oct=dict(sc3),
                     worst_crossed=sorted(((pct(r), r["sym"], r["mo"]) for r in crossed))[:3])
    # the unseen-days monitor and the sealed row (14.11 - 10.12.2026): own file, never printed
    sealed_note = "not written"
    if a.sealed_out:
        seal = {}
        for c in CELLS:
            sr = [r for r in load(a.eng_root, c, hi_fwd=SEALED_TO, forced_after="2026-11-24") if r["fc"] and SEALED_FROM <= r["day"] <= SEALED_TO]
            seal[c] = dict(n=len(sr), net=sum(pct(r) for r in sr), stops=[sum(r["cl"] == "stop" for r in sr), sum(pct(r) for r in sr if r["cl"] == "stop")],
                           small=[sum(r["cl"] == "small" for r in sr), sum(pct(r) for r in sr if r["cl"] == "small")], wins=[sum(r["cl"] == "win" for r in sr), sum(pct(r) for r in sr if r["cl"] == "win")],
                           worst_trade=min((pct(r) for r in sr), default=0.0), trades=[(r["sym"], r["day"], round(pct(r), 3), r["kind"]) for r in sr])
        seal["_note"] = "SEALED (protocol § 5): entries 2026-11-14 .. 2026-12-10, first-come over all windows, `fwd forced` trades dropped; the days are seen (TK-1000 - 1002), the 6 / 8 % lines are not counted before; read only at § 9"
        seal["_base_equals_TK1001_-5.36"] = abs(seal[BASE]["net"] - (-5.36)) <= 0.011
        txt = json.dumps(seal, ensure_ascii=False, indent=1)
        open(a.sealed_out, "w", encoding="utf-8").write(txt)
        sealed_note = f"written {a.sealed_out}, md5 {hashlib.md5(txt.encode()).hexdigest()[:8]}, base 27-day row equals the TK-1001 figure: {seal['_base_equals_TK1001_-5.36']}"
    res = dict(last_ms=last_ms, cut=cut_info, cells={c: dict(arm=ARM_OF[c], s=S_OF[c], **{k: v for k, v in M[c].items()}, delta_year=DY[c], paired=P[c], boot=boot[c], holm=holm.get(c), dsr=dsr[c], R=RD[c], label=LAB[c]) for c in CELLS},
               band_ok=band_ok, R5=r5, R5_at_10=r5_10, saved_crossed=SC, ndays=ndays, sealed=sealed_note)
    json.dump(res, open(os.path.join(a.out, "results.json"), "w"), ensure_ascii=False, indent=1, default=float)
    # ── csv: the four vessels per cell and month ──
    with open(os.path.join(a.out, "vessels-by-month.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["cell", "arm", "s_pct", "month", "wins_n", "wins_avg_W", "wins_sum", "small_n", "small_avg_S", "small_sum", "stops_n", "stops_avg_L", "stops_sum", "N", "NET", "base_NET", "delta_NET"])
        for c in CELLS:
            for i, m in enumerate(MONTHS16):
                v = M[c]["months"][m]
                avg = lambda x: (x[1] / x[0]) if x[0] else 0.0
                w.writerow([c, ARM_OF[c], S_OF[c], m, v["win"][0], f"{avg(v['win']):.4f}", f"{v['win'][1]:.4f}", v["small"][0], f"{avg(v['small']):.4f}", f"{v['small'][1]:.4f}",
                            v["stop"][0], f"{avg(v['stop']):.4f}", f"{v['stop'][1]:.4f}", v["n"], f"{v['net']:.4f}", f"{base['months'][m]['net']:.4f}", f"{v['net'] - base['months'][m]['net']:.4f}"])
    write_tables(a.out, rows, M, P, boot, holm, dsr, RD, DY, LAB, SC, band_ok, r5, r5_10, last_ms, cut_info, sealed_note)


def write_tables(out, rows, M, P, boot, holm, dsr, RD, DY, LAB, SC, band_ok, r5, r5_10, last_ms, cut_info, sealed_note):
    base = M[BASE]
    L = []
    mk = lambda b: "met" if b else "not met"
    # T1 all cells
    L.append("### T1 · every cell, 16 months (money = % of the deposit, position = deposit; month = entry month UTC; base `x_e25_cn` first)\n")
    L.append("| cell | arm | s % | NET | Σ 2025 | Σ 2026 | ΔΣ 2025 | ΔΣ 2026 | months ≥ 3 % (of 16) | < 0 | worst | 2025-08 / 09 / 10 | hard stops | worst trade | R1 (≥ 9) | ≥ 10 | ≥ 12 | R2 | R3 | R4 | R5 | label |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        m, r = M[c], RD[c]
        nm = " / ".join(f"{m['month_net'][MONTHS16.index(x)]:+.2f}" for x in NAMED)
        L.append(f"| `{c}` | {ARM_OF[c]} | {S_OF[c]:g} | {m['net']:+.2f} | {m['y']['2025']:+.2f} | {m['y']['2026']:+.2f} | {DY[c]['2025']:+.2f} | {DY[c]['2026']:+.2f} | **{m['m3']}** | {m['mneg']} | {m['worst']:+.2f} | {nm} | {m['vessels']['stop'][0]} | {m['worst_trade']:+.2f} | "
                 f"{mk(r['R1'])} | {mk(r['R1_10'])} | {mk(r['R1_12'])} | {mk(r['R2'])} | {mk(r['R3'])} | {mk(r['R4'])} | {mk(r['R5'])} | {LAB[c]} |")
    L.append(f"\nR5 (≥ 3 of the 5 cells `s 4 … 8`, arm A, meet R1 ∧ R2): **{mk(r5)}** — {len(band_ok)} of 5 at the ≥ 9 bar ({', '.join(band_ok) or 'none'}), {'≥ 3' if r5_10 else '< 3'} at the ≥ 10 bar.\n")
    # T2 headline month by month
    L.append("### T2 · headline `cn_s6p0_m1` (s 6 %, return line ON) against the base, month by month — the four vessels (n × average, Σ %)\n")
    h = M[HEAD]
    L.append("| month | base wins | base small | base stops | base N | **base NET** | s 6 wins | s 6 small | s 6 stops | s 6 N | **s 6 NET** | Δ |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    fv = lambda v: f"{v[0]} × {v[1] / v[0]:+.2f} = {v[1]:+.2f}" if v[0] else "0"
    for m in MONTHS16:
        b, c = base["months"][m], h["months"][m]
        nm = " **(named)**" if m in NAMED else ""
        L.append(f"| {m}{nm} | {fv(b['win'])} | {fv(b['small'])} | {fv(b['stop'])} | {b['n']} | **{b['net']:+.2f}** | {fv(c['win'])} | {fv(c['small'])} | {fv(c['stop'])} | {c['n']} | **{c['net']:+.2f}** | {c['net'] - b['net']:+.2f} |")
    tb, tc = base["vessels"], h["vessels"]
    L.append(f"| **16 months** | {tb['win'][0]} × {tb['win'][1] / max(tb['win'][0], 1):+.2f} = {tb['win'][1]:+.2f} | {tb['small'][0]} × {tb['small'][1] / max(tb['small'][0], 1):+.2f} = {tb['small'][1]:+.2f} | {tb['stop'][0]} × {tb['stop'][1] / max(tb['stop'][0], 1):+.2f} = {tb['stop'][1]:+.2f} | {base['n']} | **{base['net']:+.2f}** | "
             f"{tc['win'][0]} × {tc['win'][1] / max(tc['win'][0], 1):+.2f} = {tc['win'][1]:+.2f} | {tc['small'][0]} × {tc['small'][1] / max(tc['small'][0], 1):+.2f} = {tc['small'][1]:+.2f} | {tc['stop'][0]} × {tc['stop'][1] / max(tc['stop'][0], 1):+.2f} = {tc['stop'][1]:+.2f} | {h['n']} | **{h['net']:+.2f}** | {h['net'] - base['net']:+.2f} |")
    # T3 monthly NET of all cells
    L.append("\n### T3 · NET by month of every cell (Δ vs the base in T4; per-cell four vessels per month: `vessels-by-month.csv`)\n")
    L.append("| cell | " + " | ".join(m[2:] for m in MONTHS16) + " |")
    L.append("|---|" + "---|" * 16)
    for c in CELLS:
        L.append(f"| `{c}` | " + " | ".join(f"{x:+.2f}" for x in M[c]["month_net"]) + " |")
    # T4 vessels totals per cell
    L.append("\n### T4 · the four vessels per cell over 16 months (n × average = Σ %) and the secondary metrics\n")
    L.append("| cell | wins | small minuses | hard stops | N | NET | WR % | avg win (n) | avg loss (n) | R:R | перехай (days, exit-day axis) | DD % ($ at 500 $) | Sharpe (day, secondary) | max stops in a row | max minuses in a row | NET without best month | NET without top coin |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        m = M[c]
        v = m["vessels"]
        t = lambda x: f"{x[0]} × {x[1] / x[0]:+.2f} = {x[1]:+.2f}" if x[0] else "0"
        rr_s = "n/a" if m["rr"] is None else "%.2f" % m["rr"]
        L.append(f"| `{c}` | {t(v['win'])} | {t(v['small'])} | {t(v['stop'])} | {m['n']} | {m['net']:+.2f} | {m['wr']:.1f} | {m['avg_win'][0]:+.2f} ({m['avg_win'][1]}) | {m['avg_loss'][0]:+.2f} ({m['avg_loss'][1]}) | "
                 f"{rr_s} | {m['rehigh']} | {m['dd_pct']:.2f} ({m['dd_usd']:.0f} $) | {f2(m['sharpe'])} | {m['max_stops_row']} | {m['max_minus_row']} | {m['net_wo_best_month']:+.2f} | {m['net_wo_top_coin']:+.2f} ({m['top_coin']}) |")
    # T5 paired
    L.append("\n### T5 · paired against the base: changed setups, tail, interval, Holm / deflated Sharpe (info columns, 23 trials)\n")
    L.append("| cell | changed setups | ΣΔ changed | ΣΔ without the 3 best | share of the 3 best | pp a month 16 mo (90 % 7-day-block interval) | 2025 pp a month (90 %) | 2026 pp a month (90 %) | one-sided p (Δ ≤ 0) | Holm p (22 cells) | deflated Sharpe of the Δ (daily; se) |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        if c == BASE:
            continue
        p, b = P[c], boot[c]
        sh = '' if p['share_top3'] is None else f"{100 * p['share_top3']:.0f} %"
        L.append(f"| `{c}` | {p['n_changed']} | {p['sum_delta']:+.2f} | {p['sum_wo_top3']:+.2f} | {sh} | {DY[c]['2025'] / 16 + DY[c]['2026'] / 16:+.2f} ({b['pool'][0]:+.2f} … {b['pool'][1]:+.2f}) | {DY[c]['2025'] / 5:+.2f} ({b['y25'][0]:+.2f} … {b['y25'][1]:+.2f}) | {DY[c]['2026'] / 11:+.2f} ({b['y26'][0]:+.2f} … {b['y26'][1]:+.2f}) | "
                 f"{b['p']:.3f} | {holm[c]:.3f} | {f2(dsr[c]['deflated'], 4)} (se {dsr[c]['se']:.4f}; t {dsr[c]['t_raw']:.2f}) |")
    # T6 saved / crossed
    L.append("\n### T6 · saved / crossed of the engine rows (the base's 42 hard-stop setups, first-come rows) against the pre-run table of § 1 (re-walk, no fees / slots / E fills)\n")
    L.append("| cell | S % | saved n (end mean, n ≥ 0) | crossed n (mean loss) | absent from the cell (first-come) | pre-run saved / crossed | diff saved / crossed | Δ on the 42, engine | pre-run net pp | ΔΣ 2025 / 2026 engine on the 42 | pre-run 2025 / 2026 | 2025-08 … 10 saved / crossed / absent |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c, v in SC.items():
        s = S_OF[c]
        pr = PRED.get(int(s)) if float(s).is_integer() else None
        e = lambda x: "n/a" if x is None else f"{x:+.2f}"
        pre = "—" if not pr else f"{pr[0]} / {pr[1]}"
        dif = "—" if not pr else "%+d / %+d" % (v["saved"] - pr[0], v["crossed"] - pr[1])
        prn = "—" if not pr else f"{pr[2]:+.2f}"
        pry = "—" if not pr else f"{pr[3]:+.2f} / {pr[4]:+.2f}"
        ao = v["aug_oct"]
        L.append(f"| `{c}` | {s:g} | {v['saved']} ({e(v['saved_end_mean'])}, {v['saved_nonneg']}) | {v['crossed']} ({e(v['crossed_mean'])}) | {v['absent']} | {pre} | {dif} | {v['net_on_42']:+.2f} | {prn} | "
                 f"{v['by_year']['2025']:+.2f} / {v['by_year']['2026']:+.2f} | {pry} | {ao.get('saved', 0)} / {ao.get('crossed', 0)} / {ao.get('absent', 0)} |")
    L.append("\n### T7 · worst crossed trades (engine rows) per cell of arm A\n")
    for c, v in SC.items():
        L.append(f"- `{c}`: " + ", ".join(f"{sym} {mo} {x:+.2f}" for x, sym, mo in v["worst_crossed"]))
    L.append("\n### T8 · the readings of § 11 by code (headline `cn_s6p0_m1`; the bars are not re-set after the look)\n")
    h, rh = M[HEAD], RD[HEAD]
    L.append(f"- **R1** months ≥ 3 %: **{h['m3']} of 16** (base {base['m3']}): ≥ 9 {mk(rh['R1'])}; ≥ 10 {mk(rh['R1_10'])}; ≥ 12 {mk(rh['R1_12'])}.")
    L.append(f"- **R2** months < 0: {h['mneg']} (base {base['mneg']}), worst month {h['worst']:+.2f} (base {base['worst']:+.2f}), worst three {', '.join(f'{x:+.2f}' for x in h['worst3'])}: {mk(rh['R2'])}.")
    nm = " / ".join(f"{h['month_net'][MONTHS16.index(x)]:+.2f}" for x in NAMED)
    bm = " / ".join(f"{base['month_net'][MONTHS16.index(x)]:+.2f}" for x in NAMED)
    L.append(f"- **R3** 2025-08 / 09 / 10: {nm} against base {bm}: {mk(rh['R3'])} (a pass by construction on seen data, not a test).")
    rp = rh["R4_parts"]
    L.append(f"- **R4** hard stops {rp['stops']} (base {base['vessels']['stop'][0]}; bar ≤ 21), worst trade {rp['worst_trade']:+.2f} (bar ≥ −10), ΣΔ without the 3 best changed trades {rp['sum_wo_top3']:+.2f} (bar > 0; the 3 best carry "
             f"{'n/a' if P[HEAD]['share_top3'] is None else format(100 * P[HEAD]['share_top3'], '.0f') + ' %'} of ΣΔ): {mk(rh['R4'])}.")
    L.append(f"- **R5** band `s 4 … 8`: {len(band_ok)} of 5 meet R1 ∧ R2 at ≥ 9 ({', '.join(band_ok) or 'none'}); at the ≥ 10 bar {'≥ 3' if r5_10 else '< 3'}: {mk(r5)}.")
    h1 = DY[HEAD]["2025"] > 0 and DY[HEAD]["2026"] > 0 and h["m3"] > 8
    L.append(f"- **Label of the headline:** {LAB[HEAD]} (ΣΔ 2025 {DY[HEAD]['2025']:+.2f}, 2026 {DY[HEAD]['2026']:+.2f}). H1 shown wrong at this definition (ΣΔ ≤ 0 in a year, or R1 not met with ≤ 8 of 16): **{'no' if h1 else 'yes'}**.")
    bars = [c for c in BAND if RD[c]["R1"] and RD[c]["R2"] and RD[c]["R3"] and M[c]["vessels"]["stop"][0] <= 21]
    L.append(f"- **H2** the H1 bars (R1, R2, R3, stops ≤ 21) hold in {len(bars)} of the 5 cells `s 4 … 8` ({', '.join(bars) or 'none'}): {'≥ 3 met' if len(bars) >= 3 else '< 3, not met'}.")
    for c in ("cn_s2p5_m2", "cn_s4p0_m2", "cn_s6p0_m2", "cn_s8p0_m2", "cn_s10p0_m2"):
        L.append(f"- **H3 arm B** `{c}`: ΔΣ 2025 {DY[c]['2025']:+.2f} ({DY[c]['2025'] / 5:+.2f} pp a month), 2026 {DY[c]['2026']:+.2f} ({DY[c]['2026'] / 11:+.2f} pp a month); months ≥ 3 % {M[c]['m3']}; label: {LAB[c]}.")
    cc = "l1c_s6p0_rf0"
    keeps = RD[cc]["R1"] and RD[cc]["R2"]
    L.append(f"- **Arm C** `{cc}` (`rf=0 rk=0`, s 6): months ≥ 3 % {M[cc]['m3']}, < 0 {M[cc]['mneg']}, worst {M[cc]['worst']:+.2f}; R1 {mk(RD[cc]['R1'])}, R2 {mk(RD[cc]['R2'])} → the claim «the wide stop pays only with the return line ON» is **{'shown wrong' if keeps else 'not shown wrong'} at this definition** (a label); "
             f"2025-10 {M[cc]['month_net'][2]:+.2f}, 2025-12 {M[cc]['month_net'][4]:+.2f} (RET walk of TK-1110: −25.87 / −10.55 on `s 6`).")
    best = max((c for c in CELLS if c != BASE), key=lambda c: M[c]["net"])
    L.append(f"- **Best NET of the 23:** `{best}` {M[best]['net']:+.2f} ({'the headline cell' if best == HEAD else 'a cell better than `s 6` is «best of 23, found after the look»: developed with its own prereg on days not yet seen, never the winner'}).")
    L.append("- **Unseen part:** «not distinguishable» (sees ≥ 78 base-stop setups at the selected `s 6` mean; ≥ 162 at the band mean, § 9); not read in this pass; each unseen setup would be named. Each reading: TP not claimable on seen data, FP not excluded.")
    L.append(f"- **Pre-run prediction (model, written in § 11) against the engine, `s 6`:** months ≥ 3 % 10 → {h['m3']}; R2 fails on 2026-06 (−1.32) → 2026-06 is {h['month_net'][MONTHS16.index('2026-06')]:+.2f}, months < 0 1 → {h['mneg']}; R3 passes → {mk(rh['R3'])}; "
             f"R5 1 of 3 at ≥ 9 on the re-walk (`s 4`) → engine {len(band_ok)} of 5; expected label «plus, not distinguishable» → {LAB[HEAD]}; ΣΔ +11.71 / +12.41 → {DY[HEAD]['2025']:+.2f} / {DY[HEAD]['2026']:+.2f}.")
    L.append(f"\nCut of the 16-month table: entry day ≤ {LAST_DAY} and entry time ≤ {last_ms} ms (the last entry of the stored TK-1024 base list); first-come rows kept per cell: " + ", ".join(f"`{c}` {v['kept']} (of {v['day_ok']} up to the day cut)" for c, v in cut_info.items() if v["kept"] != v["day_ok"]) + (" (every other cell: no row dropped by the ms cut)" if any(v["kept"] != v["day_ok"] for v in cut_info.values()) else "(no row dropped by the ms cut in any cell)"))
    L.append(f"\nSealed row (14.11 – 10.12.2026): {sealed_note}")
    open(os.path.join(out, "tables-lever1.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("tables written:", os.path.join(out, "tables-lever1.md"))


if __name__ == "__main__":
    main()
