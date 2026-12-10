"""TK-985 stage 1b (a): false-minus attack on the read (coordinator 11.12 item 1). Nothing new is defined; the (a) trades of `s1b.py abuild` are re-read.

  python3 s1b_attack.py <a dir with tr-*.pkl> <out.md> [--json out.json]

(i)   the 2026 period split at the exchange's liquidation-feed regime switch (14.04.2026 00:00 UTC; critic record tk986-critic-2026-12-11 round 1 items 1-3):
      2025 | 2026 up to 13.04 | 2026 from 14.04 — matched trades are taken inside the same part;
(ii)  coverage: per stop and per matched moment «liquidation hour file present now or not» (a missing hour is NO DATA, never 0), the 7-day-history clause, the missing hours against
      the vendor download plan (/data/liq-vendor/plan.csv, chronological);
(iii) the counts behind the percentages (stops n, sum x, sum of matched shares, the exact test and its power, per stop);
(iv)  S (stop-hunt burst) unconditional rate: share of readable seconds and of 290-s windows that hold a firing.
"""
from __future__ import annotations

import datetime as dt
import json
import math
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import s1b  # noqa: E402
from s1b import Trade, a_stats, liq_dirs, run_a  # noqa: E402

UTC = dt.timezone.utc
SWITCH = dt.datetime(2026, 4, 14, 3, 32, tzinfo=UTC)      # regime switch of the liquidation feed (TK-986 audit §1.2)
SW_MS = int(SWITCH.timestamp() * 1000)
PARTS = ("2025", "2026<=13.04", "2026>=14.04")
HIST_D = 7
PLAN = os.environ.get("S1B_VENDOR_PLAN", "/data/liq-vendor/plan.csv")
VDIR = os.environ.get("S1B_LIQ3", "/data/liq-vendor/all")


def load(a_dir: str) -> list[Trade]:
    ds = []
    for f in sorted(os.listdir(a_dir)):
        if f.startswith("tr-") and f.endswith(".pkl"):
            ds += pickle.load(open(f"{a_dir}/{f}", "rb"))
    seen, out = set(), []
    for d in ds:
        k = (d["id"], d["line"])
        if k in seen:
            continue
        seen.add(k)
        out.append(d)
    return out


def part_of(d: dict) -> str:
    return d["period"] if d["period"] == "2025" else (PARTS[1] if d["ent"] < SW_MS else PARTS[2])


def present_hours(dirs: list[str]) -> tuple[set, dict]:
    """epoch hours with a readable file (>= 1 row) in the directories now; by directory count."""
    import pyarrow.parquet as pq
    hours, per = set(), {}
    for d in dirs:
        n = 0
        if os.path.isdir(d):
            for f in os.listdir(d):
                if not f.endswith(".parquet"):
                    continue
                h = int(dt.datetime.strptime(f[:13], "%Y-%m-%d_%H").replace(tzinfo=UTC).timestamp()) // 3600
                if h in hours:
                    continue
                try:
                    if pq.ParquetFile(f"{d}/{f}").metadata.num_rows == 0:
                        continue
                except Exception:
                    continue
                hours.add(h)
                n += 1
        per[d] = n
    return hours, per


def hr(h: int) -> str:
    return dt.datetime.fromtimestamp(h * 3600, UTC).strftime("%d.%m.%y %Hh")


def needed_hours(t: Trade, k: int, w: int = 10) -> range:
    a, b = t.b0 + k - 300 - 59, t.b0 + k - w
    return range(a // 3600, (b - 1) // 3600 + 1)


def vendor_eta(missing: set) -> tuple[int, int, int]:
    """(plan hours total, fetched, rows of plan that cover the missing set) — plan.csv is chronological."""
    if not os.path.exists(PLAN):
        return 0, 0, 0
    order = []
    for line in open(PLAN).read().splitlines()[1:]:
        p = line.split(",")
        if len(p) >= 2 and p[0] == "all":
            order.append(int(dt.datetime.strptime(p[1], "%Y-%m-%d %H").replace(tzinfo=UTC).timestamp()) // 3600)
    pos = {h: i for i, h in enumerate(order)}
    done = sum(1 for f in os.listdir(VDIR) if f.endswith(".parquet")) if os.path.isdir(VDIR) else 0
    last = max((pos[h] for h in missing if h in pos), default=-1)
    return len(order), done, last + 1


def main(a_dir: str, out_md: str, out_json: str | None):
    ds = load(a_dir)
    pool = [Trade(dict(d)) for d in ds if d["period"] == "2026"]      # 2026 pooled across the switch = what the first read did
    for d in ds:
        d["period"] = part_of(d)
    trades = [Trade(d) for d in ds]
    rows = run_a(trades) + run_a(pool)
    by = {t.id + "|" + t.line: t for t in trades}
    present, per_dir = present_hours(liq_dirs())
    md, js = [], {}

    md.append(f"## (a) false-minus attack — {len(trades)} trades, split at the feed regime switch {SWITCH:%d.%m.%Y} 00:00 UTC\n")
    md.append("Directories (readable hour files now): " + "; ".join(f"`{k}` {v}" for k, v in per_dir.items()) + f"; union {len(present)} hours. A missing hour = no data (never 0 prints).\n")

    # ---- (i) split + (iii) counts
    md.append("### 1. L (short-liquidation cluster), window −10 s, set 2 (primary) and set 1 — by part\n")
    md.append("| part | trades | stops (trigger) | set | stops evaluated n | stops with the cluster Σx | matched moments (evaluated · not evaluable) | Σ matched shares E[x] | of 100 stops | of 100 matched | ratio | p (kind) | P(X ≤ Σx) under no association |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    js["L"] = {}
    for per in PARTS + ("2026",):
        T = [t for t in (pool if per == "2026" else trades) if t.period == per]
        S = [t for t in T if t.cl == "stop" and t.trig]
        for setno in (2, 1):
            R = [r for r in rows if r["event"] == "L" and r["period"] == per and r["set"] == setno and r["w"] == 10]
            allr = len(R)
            RR = [r for r in R if r["x"] is not None and r["m"] is not None and (setno == 1 or r["m_n"] >= 5)]
            xs, ms = [r["x"] for r in RR], [r["m"] for r in RR]
            st = a_stats(rows, "L", per, setno, 10)
            pairs, nd = sum(r["m_n"] for r in R), sum(r["m_nd"] for r in R)
            if xs:
                # P(X <= Σx) under independence with the matched shares (the power: how often 'no worse than observed' happens by chance)
                pm = np.array([1.0])
                for m in ms:
                    pm = np.convolve(pm, [1.0 - m, m])
                p_le = float(pm[: int(sum(xs)) + 1].sum())
            else:
                p_le = float("nan")
            md.append(f"| {per if per != '2026' else '2026 pooled (first read)'} | {len(T)} | {len(S)} | {setno} | {len(xs)} (of {allr}) | {int(sum(xs))} | {pairs} · {nd} | {sum(ms):.3f} | {st.get('x', float('nan')):.0f} | {st.get('m', float('nan')):.1f} | "
                      f"{st.get('ratio', float('nan')):.2f} | {st.get('p', float('nan')):.3g} ({st.get('kind', '-')}) | {p_le:.3f} |")
            js["L"][f"{per}|{setno}"] = dict(stops=len(xs), of=allr, sum_x=int(sum(xs)), sum_m=sum(ms), pairs=pairs, nd=nd, p=st.get("p"), p_le=p_le)
    md.append("")
    md.append("Test: one-sided exact Poisson-binomial P(X ≥ Σx), X = Σ Bernoulli(m_i); m_i = share of the stop's matched moments with the cluster (same part, same trade age, set 2: adverse excursion at the window start within ±25 bps, ≥ 5 matched; the stop's own trade excluded; trade still open). Normal z when Σm ≥ 5. Last column = chance of an outcome as low as observed with no association: ≈ 1 means the cell cannot show a minus.\n")

    # per stop list (set 2, L, w = 10)
    md.append("### 2. L per stop (set 2, −10 s): who is preceded, who is not evaluable (and why)\n")
    md.append("| part | stop id | day | x | matched share m | matched n · nd | set 2 kept (≥ 5 matched) | adverse excursion at window start, bps | lead s | 7-day history flag | history hours readable of 168 | missing liquidation hours (now) |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    exc_kept: dict = {}
    miss_all: dict = {}
    for per in PARTS:
        for t in sorted((t for t in trades if t.period == per and t.cl == "stop" and t.trig), key=lambda t: t.trig):
            k = t.trig // 1000 - t.b0
            r2 = next((r for r in rows if r["id"] == t.id and r["line"] == t.line and r["event"] == "L" and r["set"] == 2 and r["w"] == 10), None)
            r1 = next((r for r in rows if r["id"] == t.id and r["line"] == t.line and r["event"] == "L" and r["set"] == 1 and r["w"] == 10), None)
            need = [h for h in needed_hours(t, k) if h not in present]
            ev = r2["x"] if r2 else None
            why = "" if ev is not None else ("no hour file: " + ", ".join(hr(h) for h in need[:3]) + (" …" if len(need) > 3 else "") if need else "other (window < excess / start)")
            if ev is None and need:
                miss_all.setdefault(per, set()).update(need)
            m_txt = "—" if not r2 or r2["m"] is None else "%.3f" % r2["m"]
            nn_txt = "" if not r2 else "%d · %d" % (r2["m_n"], r2["m_nd"])
            lead_txt = "" if not r2 or r2["lead"] is None else str(r2["lead"])
            hist_txt = "notional + print" if t.hist_ok else "print clause only"
            kept = bool(r2 and r2["x"] is not None and r2["m"] is not None and r2["m_n"] >= 5)
            ex = t.exc(k)
            exc_kept.setdefault(per, {True: [], False: []})[kept].append(ex)
            hh = sum(1 for h in range((t.sig // 1000 - 7 * 86400) // 3600, t.sig // 3600000) if h in present)
            md.append("| %s | %s | %s | %s | %s | %s | %s | %.0f | %s | %s | %d | %s |" % (per, t.id, t.day, "—" if ev is None else ev, m_txt, nn_txt, "yes" if kept else "no", ex, lead_txt, hist_txt, hh, why or "—"))
    md.append("")
    md.append("Selection by set 2 (stops kept vs dropped; adverse excursion at the window start, bps, + = price above the short entry):\n")
    md.append("| part | kept n · median · max | dropped n · median · max |")
    md.append("|---|---|---|")
    for per in PARTS:
        kk, dd = exc_kept.get(per, {}).get(True, []), exc_kept.get(per, {}).get(False, [])
        f = lambda v: "%d · %.0f · %.0f" % (len(v), np.median(v), max(v)) if v else "0"
        md.append(f"| {per} | {f(kk)} | {f(dd)} |")
    md.append("")

    # ---- (ii) coverage summary
    md.append("### 3. Coverage of the liquidation data (L) per part\n")
    md.append("| part | trades | with ≥ 1 readable liquidation second | 7-day history ok (notional clause) | stops with trigger | stops evaluable, set 1 | stops evaluable, set 2 (≥ 5 matched) | stops without hour file (now) | matched moments set 1: evaluated · not evaluable | stops within 7 days after 14.04 (threshold history spans the switch) |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    js["cov"] = {}
    for per in PARTS:
        T = [t for t in trades if t.period == per]
        S = [t for t in T if t.cl == "stop" and t.trig]
        R1 = [r for r in rows if r["event"] == "L" and r["period"] == per and r["set"] == 1 and r["w"] == 10]
        R2 = [r for r in rows if r["event"] == "L" and r["period"] == per and r["set"] == 2 and r["w"] == 10]
        e1 = sum(1 for r in R1 if r["x"] is not None and r["m"] is not None)
        e2 = sum(1 for r in R2 if r["x"] is not None and r["m"] is not None and r["m_n"] >= 5)
        anyok = sum(1 for t in T if t.ok["L"].any())
        nomiss = sum(1 for t in S if any(h not in present for h in needed_hours(t, t.trig // 1000 - t.b0)))
        wk = sum(1 for t in S if per == PARTS[2] and t.ent < SW_MS + 7 * 86400_000)
        md.append(f"| {per} | {len(T)} | {anyok} | {sum(1 for t in T if t.hist_ok)} | {len(S)} | {e1} | {e2} | {nomiss} | {sum(r['m_n'] for r in R1)} · {sum(r['m_nd'] for r in R1)} | {wk if per == PARTS[2] else '—'} |")
        js["cov"][per] = dict(trades=len(T), anyok=anyok, hist_ok=sum(1 for t in T if t.hist_ok), stops=len(S), e1=e1, e2=e2, nomiss=nomiss)
    md.append("")
    # history completeness (hours of the 7 days before the signal that are readable now) + the real wait list
    def hist_hours(t: Trade) -> list[int]:
        sg = t.sig // 1000
        return list(range((sg - HIST_D * 86400) // 3600, sg // 3600))

    md.append("### 3b. 7-day history of the notional clause: how many of the 168 hours are readable now\n")
    md.append("The 95th percentile of non-zero minute notional is taken from the readable hours only (a day counts as readable with one hour file): a history of a few hours around old trades is a biased sample of the coin's flow.\n")
    md.append("| part | all trades: median share of 168 h · share of trades with ≥ 95 % | stops: median share · with ≥ 95 % | stops with the −10 s window hours present and the history ≥ 95 % (fully evaluable now) |")
    md.append("|---|---|---|---|")
    wait_h: set = set()
    wait_p: dict = {}
    n_wait = 0
    for per in PARTS:
        T = [t for t in trades if t.period == per]
        S = [t for t in T if t.cl == "stop" and t.trig]
        sh = [sum(1 for h in hist_hours(t) if h in present) / 168.0 for t in T]
        shs = [sum(1 for h in hist_hours(t) if h in present) / 168.0 for t in S]
        full = 0
        for t in S:
            need = [h for h in needed_hours(t, t.trig // 1000 - t.b0) if h not in present] + [h for h in hist_hours(t) if h not in present]
            if len(need) <= 0.05 * 168 and all(h in present for h in needed_hours(t, t.trig // 1000 - t.b0)):
                full += 1
            else:
                n_wait += 1
                wait_h.update(need)
                wait_p.setdefault(per, set()).update(need)
        md.append(f"| {per} | {100 * np.median(sh):.0f} % · {sum(1 for v in sh if v >= 0.95)} of {len(T)} | {100 * np.median(shs):.0f} % · {sum(1 for v in shs if v >= 0.95)} of {len(S)} | {full} of {len(S)} |")
        js["cov"][per]["hist_median_all"] = float(np.median(sh))
        js["cov"][per]["stops_full_now"] = full
    md.append("")
    tot, done, upto = vendor_eta(wait_h)
    md.append(f"Stops that wait for the vendor download (window hour missing or history < 95 %): {n_wait} of {sum(1 for t in trades if t.cl == 'stop' and t.trig)}; {len(wait_h)} distinct hours missing; vendor plan {tot} hours chronological from 28.06.2025, fetched {done}; "
              f"the last hour they need is plan row {upto} → {max(0, upto - done)} hours still to fetch. A stop or matched trade with `no hour file` is not a negative. Matched trades have the same history gap (share above).\n")
    per_rows = {per: vendor_eta(hs)[2] for per, hs in wait_p.items()}
    md.append("Last vendor plan row needed per part: " + "; ".join(f"{k} {v}" for k, v in per_rows.items()) + f" (rows fetched so far {done}; ≈ 660 hours per hour).")
    js["vendor"] = dict(plan=tot, done=done, last_needed_row=upto, missing_hours=len(wait_h), stops_waiting=n_wait, rows_per_part=per_rows)

    # ---- (iv) S unconditional rate
    md.append("### 4. S (stop-hunt burst) — unconditional rate of the definition\n")
    md.append("Definition (PS-1353): 5-s taker-buy volume ≥ 3 × the median of rolling 5-s sums over the 30 min before the SIGNAL; fixed reference per trade. Rates over every readable second / every 290-s window (stride 10 s) of the trades' own tapes, no stop involved.\n")
    md.append("| part | trades with a reference | readable seconds | share of seconds with a firing | 290-s windows | share of windows with ≥ 1 firing | mean firings per window | trades where every window fires |")
    md.append("|---|---|---|---|---|---|---|---|")
    js["S"] = {}
    for per in PARTS:
        T = [t for t in trades if t.period == per]
        sec = fire = win = wfire = 0
        firings = 0
        nt = allw = 0
        for t in T:
            okS, evS = t.ok["S"], t.ev["S"]
            if not okS.any():
                continue
            nt += 1
            sec += int(okS.sum())
            fire += int(evS.sum())
            w_n = w_f = 0
            cs = np.concatenate(([0], np.cumsum(evS)))
            qb = t.Q["S"]
            for b in range(300, t.n + 1, 10):
                a = b - 290
                if qb[b] - qb[a] > 0:
                    continue
                w_n += 1
                c = int(cs[b] - cs[a])
                w_f += c > 0
                firings += c
            win += w_n
            wfire += w_f
            allw += (w_n > 0 and w_f == w_n)
        md.append(f"| {per} | {nt} | {sec} | {100 * fire / max(sec, 1):.1f} % | {win} | {100 * wfire / max(win, 1):.1f} % | {firings / max(win, 1):.1f} | {allw} of {nt} |")
        js["S"][per] = dict(trades=nt, sec=sec, fire=fire, win=win, wfire=wfire)
    md.append("")

    # ---- parts for S and B (split read)
    md.append("### 5. S and B by part (window −10 s)\n")
    md.append("| event | part | set | stops n | of 100 stops | of 100 matched | ratio | p (kind) |")
    md.append("|---|---|---|---|---|---|---|---|")
    for e in ("S", "B"):
        for per in PARTS:
            for setno in (2, 1):
                st = a_stats(rows, e, per, setno, 10)
                if st["n"] == 0:
                    md.append(f"| {e} | {per} | {setno} | 0 (of {st['all']}) | | | | |")
                    continue
                md.append(f"| {e} | {per} | {setno} | {st['n']} (of {st['all']}) | {st['x']:.0f} | {st['m']:.1f} | {st['ratio']:.2f} | {st['p']:.3g} ({st['kind']}) |")
    md.append("")
    open(out_md, "w", encoding="utf-8").write("\n".join(md))
    if out_json:
        json.dump(js, open(out_json, "w"), indent=1, default=str)
    print("\n".join(md))


if __name__ == "__main__":
    a = sys.argv[1]
    o = sys.argv[2]
    j = sys.argv[sys.argv.index("--json") + 1] if "--json" in sys.argv else None
    main(a, o, j)
