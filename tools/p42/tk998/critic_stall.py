#!/usr/bin/env python3
"""TK-998 critic: the stalled-trade rule beyond the 18 cells (critic's count on SEEN data — sizes, not proofs) + checks of the executor's own cells.

  TK991_TICKFIX=/data/tk991/entry_sec.json python3 critic_stall.py /data/tk985/p3/run /data/tk991/tape75  ->  stdout     (srv; /data/tk998/code/grid.py on the path; reads only)

1  cross-check: generalized rule at N = 300 s, MFE < 10 bps == the executor's cell A (grid.apply)
2  ages 120 .. 1200 s x MFE threshold 5 / 10 / 20 bps x action {exit, move the stop to 4 % of the lot-1 entry}, under 10 % + far take and 4 % + far take; delta vs the same cell without the rule
3  mechanism: the fired trades of cell A (10 % + far) by their stored class — held vs exited, where the price stands at the fire
4  the unique tail trades (< -2,5 %) of 10 % + far: fired or why not
5  where the largest 1-s rises of the stored tape sit relative to our trade
"""
from __future__ import annotations

import collections
import sys

import numpy as np

sys.path.insert(0, "/data/tk998/code")
import grid as G  # noqa: E402  (brings ev_cf, ev_tape, lib)

K, T = G.K, G.T
LINES, PERS = ("K0N", "K5N"), ("2025", "2026")
AGES = (120, 180, 300, 450, 600, 900, 1200)
MFES = (5.0, 10.0, 20.0)
SLIP4 = 1.0003                       # stop fill at the moved 4 % level: level x (1 + 0,03 %), the engine's median stop slip (D3)


def per_of(r) -> str:
    return "2025" if r["mo"] < "2026" else "2026"


def fire_gen(t, r, age: int, mfe_max: float):
    """(bar or None, reason): open >= age s, never >= mfe_max bps our way (1-s low), level untouched, alive in the cell."""
    ent = r["ent_px"] / 1e8
    lo = t.px["lo"]
    n = len(lo)
    i0, ke = t.i0, t.ke
    if i0 >= n - 1:
        return None, "notape"
    b = ke + age
    if (t.b0 + b + 1) * 1000 >= r["ext"]:
        return None, "dead"
    tch = np.flatnonzero(lo[i0:] <= t.L)
    if len(tch) and i0 + int(tch[0]) <= b:
        return None, "touched"
    if b >= n - 1:
        return None, "cens"
    mfe = (ent - float(lo[i0:b + 1].min())) / ent * 1e4
    return (b, "fire") if mfe < mfe_max else (None, "moved")


def exit_pnl(t, r, b: int, px_e8: float | None = None, ms: int | None = None):
    """lot-1 market exit at the boundary after bar b (as grid.apply), or at a given price / time."""
    size, e = G.lot1(r)
    xp, xt = t.z["xp"], t.z["xt"]
    if px_e8 is None:
        if b + 1 < len(xp) and xp[b + 1] > 0:
            px_e8, ms = float(xp[b + 1]), int(xt[b + 1])
        else:
            px_e8, ms = float(t.z["last"][-1]), int(t.b0 * 1000 + len(t.z["last"]) * 1000)
    cash = 5.0 * G.lot_cash(e, px_e8, size)
    frac = min(1.0, max(0.0, (ms - r["ent"]) / max(1, r["ext"] - r["ent"])))
    return (cash + r["fund"] * frac) / 25.0 - 0.01 * G.CBPS * (size / G.TOT), px_e8 / e - 1.0


def stop4(t, r, b: int):
    """after the fire the hard stop sits at lot-1 entry x 1,04. returns (pnl, tag)."""
    size, e = G.lot1(r)
    lvl = e * 1.04
    hi, last = t.z["hi"].astype(np.float64), t.z["last"].astype(np.float64)
    n = len(hi)
    if last[b] >= lvl:
        return exit_pnl(t, r, b)[0], "already"
    e2 = [o[3] for o in r["orders"] if o[1] == "e2" and o[2] == "fill"]
    xe = min(n - 1, int(r["ext"] // 1000 - t.b0))
    idx = np.flatnonzero(hi[b + 1:xe + 1] >= lvl)
    if len(idx):
        j = b + 1 + int(idx[0])
        ms = (t.b0 + j) * 1000
        if e2 and e2[0] < ms:
            return r["pnl"] / 25.0, "two-lots"
        return exit_pnl(t, r, j, lvl * SLIP4, ms)[0], "hit4"
    covered = (t.b0 + n) * 1000 >= r["ext"]
    if not covered and r["kind"] == "stop" and r["pnl"] / 25.0 < -2.5:
        if e2:
            return r["pnl"] / 25.0, "two-lots"
        return exit_pnl(t, r, b, lvl * SLIP4, r["ext"])[0], "hit4-past-tape"
    return r["pnl"] / 25.0, "kept" if covered else "kept-uncovered"


def fire_roll(t, r, age: int, mfe_max: float, adv_bps: float, rolling: bool):
    """(bar or None, reason): stalled (never >= mfe_max bps our way, level untouched, alive) AND the 1-s close >= adv_bps against the trade entry;
    checked once at `age` (rolling = False) or at every second from `age` on (rolling = True)."""
    ent = r["ent_px"] / 1e8
    lo, last = t.px["lo"], t.px["last"]
    n = len(lo)
    i0, ke = t.i0, t.ke
    if i0 >= n - 1:
        return None, "notape"
    tch = np.flatnonzero(lo[i0:] <= t.L)
    touch = i0 + int(tch[0]) if len(tch) else n
    mv = np.flatnonzero(lo[i0:] <= ent * (1.0 - mfe_max / 1e4))
    moved = i0 + int(mv[0]) if len(mv) else n
    xe = int(r["ext"] // 1000 - t.b0) - 1                  # last bar whose end is before the stored exit
    end = min(touch - 1, moved - 1, xe, n - 2)
    b0 = max(ke + age, i0)
    if b0 > end:
        return None, "cens" if (min(touch - 1, moved - 1, xe) >= b0 and n - 2 < b0) else "no"
    rng = range(b0, end + 1) if rolling else (b0,)
    for b in rng:
        if last[b] >= ent * (1.0 + adv_bps / 1e4):
            return b, "fire"
    unc = rolling and end == n - 2 and min(touch - 1, moved - 1, xe) > n - 2
    return None, "uncovered" if unc else "no"


def stop4_engine(t, r, b: int, row4):
    """«at the stalled state the hard stop moves to 4 %», outcome from the ENGINE's 4 % + far take cell of the same setup when it exists."""
    if row4 is None:
        return stop4(t, r, b)[0], "tape-model"
    fire_ms = (t.b0 + b + 1) * 1000
    if row4["kind"] != "stop":
        return r["pnl"] / 25.0, "kept"
    if row4["ext"] <= fire_ms:
        return exit_pnl(t, r, b)[0], "already"
    return row4["pnl"] / 25.0, "hit4"


def main(root: str, tape: str):
    trades = {}
    for t in K.load_trades(root, tape):
        trades.setdefault(t.id, t)
    cells = {}
    for line in LINES:
        for s in ("4p0", "10p0"):
            cells[(line, s)] = [r for r in T.load_cell(root, G.cell_name(line, s, "2")) if r["day"] <= G.LAST_DAY and r["fc"]]

    def tr(r):
        return trades.get(f"{r['sym']}-{r['sig']}")

    # ---- 1
    print("## 1. cross-check: executor's cell A (grid.apply) vs the generalized rule at 300 s / 10 bps, 10 % + far take, delta pp a month vs off")
    for line in LINES:
        rows = cells[(line, "10p0")]
        for per in PERS:
            sel = [r for r in rows if per_of(r) == per]
            off = sum(r["pnl"] / 25.0 for r in sel)
            a = sum(G.apply(tr(r), r, "A", G.CBPS)["pnl"] for r in sel)
            mine = 0.0
            for r in sel:
                t = tr(r)
                fb = fire_gen(t, r, 300, 10.0) if t is not None and G.lot1(r) else (None, "")
                mine += exit_pnl(t, r, fb[0])[0] if fb[0] is not None else r["pnl"] / 25.0
            print(f"{line} {per}: off {off / G.MONTHS[per]:+.2f}  A(executor) {(a - off) / G.MONTHS[per]:+.2f}  A(critic) {(mine - off) / G.MONTHS[per]:+.2f}")
    # ---- 2
    print("\n## 2. age x MFE threshold x action: delta pp a month vs the same cell without the rule (K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026) | fires on stop·small·win (4 periods summed) | censored by the tape end | unique tail setups left")
    best = []
    for s in ("10p0", "4p0"):
        for act in ("exit", "stop4"):
            if s == "4p0" and act == "stop4":
                continue
            for age in AGES:
                for mm in MFES:
                    dl, fires, cens, tags = [], collections.Counter(), 0, collections.Counter()
                    tail_left = set()
                    for line in LINES:
                        rows = cells[(line, s)]
                        for per in PERS:
                            d = 0.0
                            for r in rows:
                                if per_of(r) != per:
                                    continue
                                base = r["pnl"] / 25.0
                                t = tr(r)
                                new = base
                                if t is not None and G.lot1(r):
                                    b, why = fire_gen(t, r, age, mm)
                                    cens += why == "cens"
                                    if b is not None:
                                        fires[r["cl"]] += 1
                                        if act == "exit":
                                            new = exit_pnl(t, r, b)[0]
                                        else:
                                            new, tag = stop4(t, r, b)
                                            tags[tag] += 1
                                if new < -2.5:
                                    tail_left.add((r["sym"], r["sig"]))
                                d += new - base
                            dl.append(d / G.MONTHS[per])
                    best.append((min(dl), sum(dl) / 4, s, act, age, mm, dl))
                    print(f"{s} far | {act} | {age:>4} s | MFE < {mm:>4.0f} bps | " + " / ".join(f"{x:+.2f}" for x in dl) + f" | {fires['stop']}·{fires['small']}·{fires['win']} | cens {cens} | tail left {len(tail_left)}" + (f" | {dict(tags)}" if tags else ""))
    pos = [x for x in best if x[0] > 0]
    print(f"\ncells counted {len(best)}; > 0 in 4 of 4: {len(pos)}: " + "; ".join(f"{x[2]} {x[3]} {x[4]} s MFE<{x[5]:.0f} [{' / '.join(format(v, '+.2f') for v in x[6])}]" for x in sorted(pos, reverse=True)))
    print("top 5 by the worst period: " + "; ".join(f"{x[2]} {x[3]} {x[4]} s MFE<{x[5]:.0f} [{' / '.join(format(v, '+.2f') for v in x[6])}]" for x in sorted(best, reverse=True)[:5]))
    # ---- 2b
    print("\n## 2b. «stalled -> the stop moves to 4 %» with the ENGINE outcome of the 4 % + far take cell (same setup); 10 % + far take; delta vs off, 4 periods | fires stop·small·win | tags | unique tail left")
    all4 = {}
    for line in LINES:
        all4[line] = {(r["sym"], r["level"], r["sig"]): r for r in T.load_cell(root, G.cell_name(line, "4p0", "2")) if r["day"] <= G.LAST_DAY}
    for age in (120, 300, 600, 1200):
        for mm in MFES:
            dl, fires, tags, tail_left, lines3 = [], collections.Counter(), collections.Counter(), set(), collections.Counter()
            for line in LINES:
                for per in PERS:
                    d = 0.0
                    for r in cells[(line, "10p0")]:
                        if per_of(r) != per:
                            continue
                        base = new = r["pnl"] / 25.0
                        t = tr(r)
                        if t is not None and G.lot1(r):
                            b, _ = fire_gen(t, r, age, mm)
                            if b is not None:
                                fires[r["cl"]] += 1
                                new, tag = stop4_engine(t, r, b, all4[line].get((r["sym"], r["level"], r["sig"])))
                                tags[tag] += 1
                                lines3[r["cl"]] += new - base
                        if new < -2.5:
                            tail_left.add((r["sym"], r["sig"], round(new, 1)))
                        d += new - base
                    dl.append(d / G.MONTHS[per])
            print(f"stop->4 % (engine) | {age:>4} s | MFE < {mm:>4.0f} | " + " / ".join(f"{x:+.2f}" for x in dl) + f" | {fires['stop']}·{fires['small']}·{fires['win']} | {dict(tags)} | by stored class, sum of 4 periods %: stop {lines3['stop']:+.1f} small {lines3['small']:+.1f} win {lines3['win']:+.1f} | tail left {sorted(tail_left)}")
    # ---- 2c
    print("\n## 2c. stalled (MFE < 10 bps, level untouched) AND the close >= X bps against -> market exit; once at the age / rolling from the age on; 10 % + far take; delta vs off, 4 periods | fires stop·small·win | uncovered | pessimistic delta (every uncovered trade exits at X) | unique tail left")
    for rolling in (False, True):
        for age in (300, 600):
            for adv in (0.0, 50.0, 100.0, 150.0, 200.0, 300.0):
                dl, dlp, fires, unc, tail_left = [], [], collections.Counter(), 0, set()
                for line in LINES:
                    for per in PERS:
                        d = dp = 0.0
                        for r in cells[(line, "10p0")]:
                            if per_of(r) != per:
                                continue
                            base = new = newp = r["pnl"] / 25.0
                            t = tr(r)
                            if t is not None and G.lot1(r):
                                b, why = fire_roll(t, r, age, 10.0, adv, rolling)
                                if b is not None:
                                    fires[r["cl"]] += 1
                                    new = newp = exit_pnl(t, r, b)[0]
                                elif why == "uncovered":
                                    unc += 1
                                    size, e = G.lot1(r)
                                    newp = min(base, exit_pnl(t, r, 0, e * (1.0 + adv / 1e4), r["ext"])[0])
                            if new < -2.5:
                                tail_left.add((r["sym"], r["sig"]))
                            d += new - base
                            dp += newp - base
                        dl.append(d / G.MONTHS[per])
                        dlp.append(dp / G.MONTHS[per])
                print(f"{'rolling' if rolling else 'once   '} | {age} s | >= {adv:>3.0f} bps | " + " / ".join(f"{x:+.2f}" for x in dl) + f" | {fires['stop']}·{fires['small']}·{fires['win']} | unc {unc} | " + " / ".join(f"{x:+.2f}" for x in dlp) + f" | tail left {len(tail_left)}")
    # ---- 3
    print("\n## 3. mechanism, cell A (300 s, MFE < 10 bps) under 10 % + far take: the fired trades by their stored class — n, sum % held, sum % exited, mean price at the exit vs the lot-1 entry (bps, + = against us)")
    uniq = {}
    for line in LINES:
        for per in PERS:
            agg = collections.defaultdict(lambda: [0, 0.0, 0.0, 0.0])
            for r in cells[(line, "10p0")]:
                t = tr(r)
                if per_of(r) != per or t is None or not G.lot1(r):
                    continue
                b, _ = fire_gen(t, r, 300, 10.0)
                if b is None:
                    continue
                p, adv = exit_pnl(t, r, b)
                a = agg[r["cl"]]
                a[0] += 1
                a[1] += r["pnl"] / 25.0
                a[2] += p
                a[3] += adv * 1e4
                uniq[(r["sym"], r["sig"])] = (r["cl"], r["pnl"] / 25.0, p, adv * 1e4)
            print(f"{line} {per}: " + " | ".join(f"{c} {a[0]}: held {a[1]:+.1f}, exited {a[2]:+.1f}, at {a[3] / max(1, a[0]):+.0f} bps" for c, a in sorted(agg.items())))
    print(f"unique fired setups (both lines): {len(uniq)}")
    for c in ("stop", "small", "win"):
        v = [x for x in uniq.values() if x[0] == c]
        if v:
            print(f"  {c}: n {len(v)}, held {sum(x[1] for x in v):+.1f} ({sum(x[1] for x in v) / len(v):+.2f} each), exited {sum(x[2] for x in v):+.1f} ({sum(x[2] for x in v) / len(v):+.2f} each), price at the exit {np.mean([x[3] for x in v]):+.0f} bps (median {np.median([x[3] for x in v]):+.0f})")
    advs = sorted(x[3] for x in uniq.values())
    print("  price at the exit, all fired, bps: " + " ".join(f"p{q}:{np.percentile(advs, q):+.0f}" for q in (10, 25, 50, 75, 90)))
    for lo_, hi_ in ((-1e9, 25), (25, 50), (50, 100), (100, 1e9)):
        v = [x for x in uniq.values() if lo_ <= x[3] < hi_]
        if v:
            print(f"  against us [{lo_ if lo_ > -1e8 else '-inf'}; {hi_ if hi_ < 1e8 else 'inf'}) bps: n {len(v)} (stop {sum(1 for x in v if x[0] == 'stop')}), held {sum(x[1] for x in v):+.1f}, exited {sum(x[2] for x in v):+.1f}")
    # ---- 4
    print("\n## 4. unique tail trades of 10 % + far take: seconds open, lots, rule A state at 300 s")
    seen = set()
    for line in LINES:
        for r in cells[(line, "10p0")]:
            k = (r["sym"], r["sig"])
            if r["pnl"] / 25.0 >= -2.5 or k in seen:
                continue
            seen.add(k)
            t = tr(r)
            if t is None:
                print(f"  {r['sym']} {r['day']} {r['pnl'] / 25.0:+.2f}: no tape")
                continue
            ent = r["ent_px"] / 1e8
            lo, last, hi = t.px["lo"], t.px["last"], t.px["hi"]
            b = t.ke + 300
            res = {a: fire_gen(t, r, a, 10.0)[1] for a in (300, 600, 900, 1200)}
            p = exit_pnl(t, r, b)[0] if res[300] == "fire" else None
            seg = lo[t.i0:min(len(lo), b + 1)]
            print(f"  {r['sym']} {r['day']} {r['pnl'] / 25.0:+.2f} open {(r['ext'] - r['ent']) // 1000} s lots {sum(1 for o in r['orders'] if o[1] in ('e1', 'e2') and o[2] == 'fill')} tape after entry {len(lo) - t.ke} s | "
                  f"best our way to 300 s {(ent - float(seg.min())) / ent * 1e4:+.1f} bps, low vs level {(float(seg.min()) / t.L - 1) * 1e4:+.1f} bps, close at 300 s {(float(last[min(b, len(last) - 1)]) / ent - 1) * 1e4:+.0f} bps, max against on tape {(float(hi[t.i0:].max()) / ent - 1) * 100:+.2f} % | "
                  f"rule {res} exit pnl {p if p is None else round(p, 2)}")
    # ---- 5
    print("\n## 5. largest 1-s rises of the stored tape: where they sit relative to our trade")
    r1 = []
    for t in trades.values():
        hi, lo = t.px["hi"], t.px["lo"]
        occ = hi / np.maximum(lo, 1e-30) - 1.0
        k = int(np.argmax(occ))
        r1.append((float(occ[k]) * 100, t, k))
    r1.sort(key=lambda x: -x[0])
    for v, t, k in r1[:6]:
        z = t.z
        a, b = max(0, k - 2), min(len(z["hi"]), k + 4)
        bars = " ".join(f"[{(z['first'][i] / t.ent_px - 1) * 100:+.1f} {(z['hi'][i] / t.ent_px - 1) * 100:+.1f} {(z['lo'][i] / t.ent_px - 1) * 100:+.1f} {(z['last'][i] / t.ent_px - 1) * 100:+.1f} n{int(z['cnt'][i])}]" for i in range(a, b))
        print(f"  {v:.2f} % {t.sym} {G.day_of((t.b0 + k) * 1000)} line {t.line} class {t.cl} pnl {t.pnl / 25.0:+.2f}: bar {k - t.ke:+d} s from the entry, {k - t.xe:+d} s from the base exit; bars k-2..k+3 (first hi lo last, % of our entry, n prints): {bars}")
    inside = [(v, t.sym) for v, t, k in r1 if t.ke <= k <= t.xe]
    inside.sort(reverse=True)
    print(f"  largest 1-s rise INSIDE a base trade (entry .. exit): {[(round(v, 2), s) for v, s in inside[:5]]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
