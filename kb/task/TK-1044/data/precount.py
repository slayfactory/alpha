#!/usr/bin/env python3
"""TK-1044 pre-run counts (no engine run, no feature built, no strategy rule): ceilings, the random-set bar and the stop-state sizes, all on the STORED rows of
the base cell `x_e25_cn` (K0N + e, stop 2.5 %), `kb/task/TK-1003/data/rows.csv` (first-come rows, entries 2025-08-01 .. 2026-11-13 = 615 trades, 16 months).
Money = `pct` = % of the deposit at position = deposit, no leverage; pp a month = sum % / 16 (the TK-1024 reader's pooled convention).
Stage 1 (default) prints A-D: nothing here reads an outcome of any trade inside a stop state (sizes only).
Stage 2 (`stage2`) prints E: the premise count of the ONE stop state frozen in the protocol (do stops cluster?), after the definition was fixed from the sizes of stage 1.
Stage 3 (`stage3`, protocol v2, the critic's FIX 2 and FIX 8) prints G: the sizes of the losing-streak state (his «луз стрик» = losses in a row; sizes only) and H: the month-matched random null of the x1.5-after-cluster lead.
  python kb/task/TK-1044/data/precount.py            > precount.md        (stage 1)
  python kb/task/TK-1044/data/precount.py stage2     >> precount.md       (stage 2)
  python kb/task/TK-1044/data/precount.py stage3     >> precount.md       (stage 3)
"""
import collections
import csv
import sys

import numpy as np

SRC = "kb/task/TK-1003/data/rows.csv"
LAST = "2026-11-13"
M = 16.0
SEED, DRAWS = 1044, 4000
H = 3_600_000
rows = [r for r in csv.DictReader(open(SRC)) if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= LAST]
for r in rows:
    r["p"] = float(r["pct"])
    r["mo"] = r["day"][:7]
    r["yr"] = r["day"][:4]
    r["stop"] = r["cl"] == "stop"
    r["ent_i"], r["ext_i"], r["sig_i"] = int(r["ent"]), int(r["ext"]), int(r["sig"])
rows.sort(key=lambda r: (r["ent_i"], r["sym"]))
N = len(rows)
months = sorted({r["mo"] for r in rows})
P = np.array([r["p"] for r in rows])
STOP = np.array([r["stop"] for r in rows])
YR = np.array([r["yr"] for r in rows])
MO = np.array([r["mo"] for r in rows])
tot = P.sum()


def head():
    stops = [r for r in rows if r["stop"]]
    sm = [r for r in rows if not r["stop"] and r["p"] <= 0]
    wn = [r for r in rows if not r["stop"] and r["p"] > 0]
    print(f"# TK-1044 pre-run counts (stored rows, no run): K0N + e `x_e25_cn`, {N} trades, {len(months)} months, {len({r['sym'] for r in rows})} coins\n")
    print(f"Base (reconciles with TK-1040 / TK-1036: NET +50.47 %, stops 42 · -65.31, small minuses 239 · -29.51, wins 334 · +145.29): NET {tot:+.2f} % = {tot / M:+.2f} pp a month · "
          f"stops {len(stops)} · {sum(r['p'] for r in stops):+.2f} % · small minuses {len(sm)} · {sum(r['p'] for r in sm):+.2f} % · wins {len(wn)} · {sum(r['p'] for r in wn):+.2f} %\n")


def part_a():
    print("## A. By entry month: n, stops, small minuses, P&L %\n\n| month | n | stops | small minuses | P&L % |\n|---|---|---|---|---|")
    for m in months:
        x = [r for r in rows if r["mo"] == m]
        print(f"| {m} | {len(x)} | {sum(r['stop'] for r in x)} | {sum(1 for r in x if not r['stop'] and r['p'] <= 0)} | {sum(r['p'] for r in x):+.1f} |")
    for y in ("2025", "2026"):
        x = [r for r in rows if r["yr"] == y]
        print(f"\n{y}: {len(x)} trades · {sum(r['stop'] for r in x)} stops · P&L {sum(r['p'] for r in x):+.2f} % ({sum(r['p'] for r in x) / (5 if y == '2025' else 11):+.2f} pp a month)")


def part_b():
    g = np.array([r["ent_i"] - r["sig_i"] for r in rows])
    print("\n## B. Decision time: entry minus signal (ms)\n")
    print(f"min {g.min()} · median {int(np.median(g))} · p95 {int(np.percentile(g, 95))} · max {g.max()} · share exactly 4 ms {100 * (g == 4).mean():.1f} % ({int((g == 4).sum())} of {N}), > 10 ms {int((g > 10).sum())} trades. "
          "The sensors of the protocol end at the signal time `sig` (before the entry), so a late fill sees nothing after `sig`.")


def null_sets(q_list):
    print("\n## C. What the bar sees: a RANDOM set of q % of the trades skipped (month-stratified draws, 4000, seed 1044); Δ = -Σ p of the set, pp a month\n")
    print("| q | n skipped | pooled Δ p5 / p50 / p95 | 2025 Δ p95 (÷5 months) | 2026 Δ p95 (÷11 months) | stops cut p50 / p95 pooled | stops cut 2025 p95 / 2026 p95 |\n|---|---|---|---|---|---|---|")
    rng = np.random.default_rng(SEED)
    idx_m = {m: np.where(MO == m)[0] for m in months}
    for q in q_list:
        d, d25, d26, sc, sc25, sc26 = [], [], [], [], [], []
        for _ in range(DRAWS):
            pick = np.concatenate([rng.choice(ix, size=int(round(q * len(ix))), replace=False) for ix in idx_m.values()])
            s = P[pick].sum()
            d.append(-s / M)
            m25 = YR[pick] == "2025"
            d25.append(-P[pick][m25].sum() / 5)
            d26.append(-P[pick][~m25].sum() / 11)
            sc.append(int(STOP[pick].sum()))
            sc25.append(int(STOP[pick][m25].sum()))
            sc26.append(int(STOP[pick][~m25].sum()))
        n = int(sum(int(round(q * len(ix))) for ix in idx_m.values()))
        a = np.percentile(d, [5, 50, 95])
        print(f"| {int(q * 100)} % | {n} | {a[0]:+.2f} / {a[1]:+.2f} / {a[2]:+.2f} | {np.percentile(d25, 95):+.2f} | {np.percentile(d26, 95):+.2f} | "
              f"{int(np.percentile(sc, 50))} / {int(np.percentile(sc, 95))} | {int(np.percentile(sc25, 95))} / {int(np.percentile(sc26, 95))} |")
    print("\n(base stops: 42 = 20 in 2025 + 22 in 2026; the expected cut of a random q % set is q × 42.) Size-up reads (×1.5 on a set) are +0.5 × Σ p of the set: a leverage row, never a headline (В-274).")


def hindsight(q_list):
    """Hindsight bounds of a set of q % of the trades (never-errs): skip the worst q %, size-up (x1.5) the best q %; the random-set p50 of the same size beside (null of part C)."""
    order = np.argsort(P)
    print("\n## C2. Hindsight bounds of a q % set (the plain always-fires / random number of the same rule is in part C)\n")
    print("| q | n | skip the WORST q %: Δ pp a month (stops inside) | ×0.5 on them | ×1.5 on the BEST q %: Δ pp a month (leverage) | random-set skip p50 |\n|---|---|---|---|---|---|")
    for q in q_list:
        n = int(round(q * N))
        w, b = order[:n], order[::-1][:n]
        print(f"| {int(q * 100)} % | {n} | {-P[w].sum() / M:+.2f} ({int(STOP[w].sum())} of 42) | {-0.5 * P[w].sum() / M:+.2f} | {0.5 * P[b].sum() / M:+.2f} | {-q * tot / M:+.2f} |")


def base_metrics():
    """Base metric set (RULEBOOK §5): перехай = the longest run of days without a new equity high on the daily series by EXIT day 2025-08-01 .. 2026-11-13 (TK-1036 `robust36.rehigh_and_dd` convention)."""
    import datetime as dt
    d0 = dt.date(2025, 8, 1)
    nday = (dt.date(2026, 11, 13) - d0).days + 1
    a = np.zeros(nday)
    for r in rows:
        i = (dt.datetime.fromtimestamp(r["ext_i"] / 1000, dt.timezone.utc).date() - d0).days
        if 0 <= i < nday:
            a[i] += r["p"]
    eq = np.cumsum(a)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    gap = max(gap, nday - 1 - last)
    peak, dd = 0.0, 0.0
    for v in eq:
        peak = max(peak, v)
        dd = max(dd, peak - v)
    mo = np.array([P[MO == m].sum() for m in months])
    byx = sorted(rows, key=lambda r: r["ext_i"])
    run = best = 0
    for r in byx:
        run = run + 1 if r["p"] <= 0 else 0
        best = max(best, run)
    print("\n## F. Base metric set (measured on the stored rows; % of the deposit at position = deposit, no leverage; $ at $500 = % × 5)\n")
    print(f"перехай {gap} days (exit-day axis, 470 days) · max DD {dd:.2f} % ($ {5 * dd:.1f}) · WR {100 * sum(1 for r in rows if r['p'] > 0) / N:.1f} % ({sum(1 for r in rows if r['p'] > 0)} of {N}) · monthly Sharpe (entry-month %, 16 months, × √12) "
          f"{mo.mean() / mo.std(ddof=1) * np.sqrt(12):.2f} · months ≥ 0: {int((mo >= 0).sum())} of 16, worst month {mo.min():+.1f} % · max stops in a row {max_run(byx)} · max minuses in a row (stop or small) {best}.")


def states():
    """Stop-state sizes: for each trade i, the number of base STOP trades whose exit lies in (ent_i - W, ent_i) (closed before the entry). Sizes only, no outcome of the entered trades."""
    ent = np.array([r["ent_i"] for r in rows])
    stop_ext = np.array(sorted(r["ext_i"] for r in rows if r["stop"]))
    print("\n## D. Stop-state sizes (entries made while the state is ON; counts only, no outcome of the entered trades is read here)\n")
    print("| state (stops closed before the entry, any coin) | trades entering ON | share | 2025 / 2026 | months with ≥ 1 ON entry |\n|---|---|---|---|---|")
    defs = [("≥ 1 stop in the last 24 h", 1, 24), ("≥ 1 stop in the last 72 h", 1, 72), ("≥ 2 stops in the last 72 h", 2, 72), ("≥ 2 stops in the last 7 d", 2, 168), ("≥ 3 stops in the last 7 d", 3, 168), ("≥ 3 stops in the last 14 d", 3, 336)]
    for name, k, hh in defs:
        cnt = np.array([int(np.searchsorted(stop_ext, e, "left") - np.searchsorted(stop_ext, e - hh * H, "left")) for e in ent])
        on = cnt >= k
        yy = (int((on & (YR == "2025")).sum()), int((on & (YR == "2026")).sum()))
        mo = len({MO[i] for i in np.where(on)[0]})
        print(f"| {name} | {int(on.sum())} | {100 * on.mean():.0f} % | {yy[0]} / {yy[1]} | {mo} of 16 |")
    # two stops in a row in trade order (by exit time)
    byx = sorted(rows, key=lambda r: r["ext_i"])
    run2 = sum(1 for a, b in zip(byx, byx[1:]) if a["stop"] and b["stop"])
    run3 = sum(1 for a, b, c in zip(byx, byx[1:], byx[2:]) if a["stop"] and b["stop"] and c["stop"])
    exp2 = (len(byx) - 1) * (42 / N) ** 2
    print(f"\nTwo stops in a row by exit order: {run2} pairs (expected under independence {exp2:.1f}); three in a row: {run3}. The longest run of stops in a row = {max_run(byx)}.")


def max_run(byx):
    best = cur = 0
    for r in byx:
        cur = cur + 1 if r["stop"] else 0
        best = max(best, cur)
    return best


def stage2(k=2, hh=168):
    """Premise count of the frozen state `≥ 2 stops in the last 7 d`: do stops cluster in time beyond month-stratified random placement of the 42 stop labels?"""
    ent = np.array([r["ent_i"] for r in rows])
    ext = np.array([r["ext_i"] for r in rows])
    rng = np.random.default_rng(SEED + 1)
    idx_m = {m: np.where(MO == m)[0] for m in months}
    n_stop_m = {m: int(STOP[ix].sum()) for m, ix in idx_m.items()}

    def stat(stop_mask):
        se = np.sort(ext[stop_mask])
        cnt = np.array([int(np.searchsorted(se, e, "left") - np.searchsorted(se, e - hh * H, "left")) for e in ent])
        on = cnt >= k
        return int(on.sum()), int((on & stop_mask).sum()), float(P[on].sum()), int((on & ~stop_mask & (P <= 0)).sum())
    obs = stat(STOP)
    sims = []
    for _ in range(1000):
        mk = np.zeros(N, bool)
        for m, ix in idx_m.items():
            mk[rng.choice(ix, size=n_stop_m[m], replace=False)] = True
        sims.append(stat(mk))
    sims = np.array(sims)
    print(f"\n## E. Premise count of the frozen state ON = ≥ {k} base stops closed in the last {hh} h (stage 2; label-bearing; one definition, looked at once)\n")
    print(f"Observed: {obs[0]} trades enter ON, {obs[1]} of them are stops ({100 * obs[1] / max(obs[0], 1):.1f} % against the base 6.8 %), Σ of the ON trades {obs[2]:+.2f} %.")
    print(f"Random placement of the 42 stop labels inside each month (1000 draws, the stop's own exit time kept with the trade): entries in ON p5 / p50 / p95 = "
          f"{int(np.percentile(sims[:, 0], 5))} / {int(np.percentile(sims[:, 0], 50))} / {int(np.percentile(sims[:, 0], 95))}; stops among ON p50 / p95 = {int(np.percentile(sims[:, 1], 50))} / {int(np.percentile(sims[:, 1], 95))}; "
          f"P(entries in ON ≥ observed) = {np.mean(sims[:, 0] >= obs[0]):.3f}, P(stops among ON ≥ observed) = {np.mean(sims[:, 1] >= obs[1]):.3f}.")
    print(f"Never-errs ceiling of H-389 as a SKIP of every ON entry: the {obs[1]} stops among ON entries (table below) and the other {obs[0] - obs[1]} ON trades go with them.")


def stage2_table(k=2, hh=168):
    ent = np.array([r["ent_i"] for r in rows])
    se = np.sort(np.array([r["ext_i"] for r in rows if r["stop"]]))
    cnt = np.array([int(np.searchsorted(se, e, "left") - np.searchsorted(se, e - hh * H, "left")) for e in ent])
    on = cnt >= k
    print("\n| ON entries | n | stops n · % | small minuses n · % | wins n · % | NET % | 2025 n / stops | 2026 n / stops |\n|---|---|---|---|---|---|---|---|")
    for lab, mk in (("ON", on), ("OFF", ~on)):
        s, sm, w = mk & STOP, mk & ~STOP & (P <= 0), mk & ~STOP & (P > 0)
        a, b = mk & (YR == "2025"), mk & (YR == "2026")
        print(f"| {lab} | {int(mk.sum())} | {int(s.sum())} · {P[s].sum():+.2f} | {int(sm.sum())} · {P[sm].sum():+.2f} | {int(w.sum())} · {P[w].sum():+.2f} | {P[mk].sum():+.2f} | {int(a.sum())} / {int((a & STOP).sum())} | {int(b.sum())} / {int((b & STOP).sum())} |")


def trail_losses():
    """For each trade i (rows order = entry order): the number of consecutive losses (pct <= 0: a stop or a small minus) at the tail of the base trades CLOSED before the entry (exit < entry), by exit order."""
    byx = sorted(range(N), key=lambda i: rows[i]["ext_i"])
    ext_s = np.array([rows[i]["ext_i"] for i in byx])
    loss = np.array([P[i] <= 0 for i in byx])
    out = np.zeros(N, int)
    for i, r in enumerate(rows):
        k = int(np.searchsorted(ext_s, r["ent_i"], "left"))
        t = 0
        while t < k and loss[k - 1 - t]:
            t += 1
        out[i] = t
    return out


def stage3():
    """G: sizes of the losing-streak state (the last L closed base trades before the entry are all losses); H: the null of the x1.5-after-cluster lead (the C1 set, month-matched random sets)."""
    tr = trail_losses()
    print("\n## G. Losing-streak state sizes (v2, FIX 2: his «луз стрик» = losses in a row; the last L base trades CLOSED before the entry are all losses = a stop or a small minus; STATIC on the base path; "
          "sizes only: the entered trades' outcomes are not read here; the state itself is built from earlier trades' outcomes, so the sizes are label-adjacent)\n")
    print("| state | trades entering ON | share | 2025 / 2026 | months with ≥ 1 ON entry |\n|---|---|---|---|---|")
    for L in (2, 3, 4, 5):
        on = tr >= L
        yy = (int((on & (YR == "2025")).sum()), int((on & (YR == "2026")).sum()))
        print(f"| ≥ {L} losses in a row | {int(on.sum())} | {100 * on.mean():.0f} % | {yy[0]} / {yy[1]} | {len({MO[i] for i in np.where(on)[0]})} of 16 |")
    print(f"\nLongest tail of losses before any entry: {int(tr.max())} (the base's max minuses in a row is 9, measured in F). C5 = ON-L3 ∧ Q ≤ median has ≈ half of the ON-L3 entries by construction (Q is built in R1, not counted here).")
    # H: the x1.5 lead on the C1 set: dp = +0.5 * sum(p of the set) / 16, null = month-matched random sets of the same per-month counts
    ent = np.array([r["ent_i"] for r in rows])
    se = np.sort(np.array([r["ext_i"] for r in rows if r["stop"]]))
    cnt = np.array([int(np.searchsorted(se, e, "left") - np.searchsorted(se, e - 168 * H, "left")) for e in ent])
    on = cnt >= 2
    obs = 0.5 * P[on].sum() / M
    idx_m = {m: np.where(MO == m)[0] for m in months}
    k_m = {m: int(on[ix].sum()) for m, ix in idx_m.items()}
    rng = np.random.default_rng(SEED + 2)
    sims = np.array([0.5 * sum(P[rng.choice(ix, size=k_m[m], replace=False)].sum() for m, ix in idx_m.items() if k_m[m]) / M for _ in range(DRAWS)])
    print("\n## H. The ×1.5-after-cluster lead (the C1 set: ≥ 2 stops in the last 7 d, 101 entries) against month-matched random sets of the same per-month counts (v2, FIX 8; found after the look, leverage 1.5, seen only)\n")
    print(f"Observed ×1.5 on the set: {obs:+.2f} pp a month (leverage 1.5); random same-count month-matched sets ({DRAWS} draws, seed {SEED + 2}): p5 / p50 / p95 = "
          f"{np.percentile(sims, 5):+.2f} / {np.percentile(sims, 50):+.2f} / {np.percentile(sims, 95):+.2f}; P(random ≥ observed) = {np.mean(sims >= obs):.3f}. "
          f"By year: 2025 {0.5 * P[on & (YR == '2025')].sum() / 5:+.2f} pp a month (76 entries), 2026 {0.5 * P[on & (YR == '2026')].sum() / 11:+.2f} (25 entries).")


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "stage3":
        stage3()
    elif len(sys.argv) > 1 and sys.argv[1] == "stage2":
        stage2()
        stage2_table()
    else:
        head()
        part_a()
        part_b()
        null_sets([0.10, 0.20, 0.30])
        hindsight([0.10, 0.20, 0.30])
        states()
        base_metrics()
