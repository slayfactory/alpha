#!/usr/bin/env python3
"""Synthetic unit test of tools/p42/affected.py (В-267).  python3 tools/p42/test_affected.py  (exit 0 = pass)"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import affected as A  # noqa: E402

H = 3_600_000


def mk(sym, day, h, pnl, stop=False, dur=10):
    sig = A.ms(day) + h * H
    r = A.row(sym, sig, sig + 1000, sig + 1000 + dur * 60_000, pnl)
    if stop:
        r["cl"] = "stop"
    return (sym, sig), r


def build():
    """base: 2 years × 5 months × 10 trades (a stop every 5th); action: removes every stop (skip), adds a knock-on trade on one month, shortens
    one win; one setup moves entry only (same $) — still affected."""
    base, act = {}, {}
    for y in ("2025", "2026"):
        for m in range(1, 6):
            for i in range(10):
                k, r = mk(f"C{i}", f"{y}-{m:02d}-{i + 1:02d}", 1, -30.0 if i % 5 == 0 else 10.0, stop=i % 5 == 0)
                base[k] = r
                if not r["cl"] == "stop":
                    act[k] = dict(r)
    k, r = mk("NEW", "2025-03-20", 2, -5.0)  # knock-on trade in a freed slot
    act[k] = r
    k = ("C1", A.ms("2025-02-02") + H)
    act[k] = dict(act[k], ext=act[k]["ext"] - 60_000, pnl=4.0)  # shortened win
    k = ("C2", A.ms("2026-01-03") + H)
    act[k] = dict(act[k], ent=act[k]["ent"] + 5)  # entry moved, same $
    return base, act


def main():
    rng = np.random.default_rng(1)
    base, act = build()
    # affected set and the identity with the full-line Δ
    k25 = A.affected(base, act, "2025")
    k26 = A.affected(base, act, "2026")
    assert len(k25) == 10 + 1 + 1, len(k25)  # 10 stops removed + knock-on + shortened win
    assert len(k26) == 10 + 1, len(k26)  # 10 stops + moved entry
    for y in ("2025", "2026"):
        a, f = A.check_identity(base, act, y)
        assert abs(a - f) < 1e-9, (y, a, f)
    s = A.split(base, act, k25)
    assert s["removed"]["stop"] == [10, -300.0] and s["added"]["stop"] == [0, 0.0], s
    assert s["added"]["small"] == [1, -5.0] and s["removed"]["win"] == [1, 10.0] and s["added"]["win"] == [1, 4.0], s
    assert abs(s["delta"] - (300 - 5 - 6)) < 1e-9 and abs(sum(s["by_cls"].values()) - s["delta"]) < 1e-9
    # months / coins
    mon = A.by_group(base, act, k25, A.month_key)
    assert mon["2025-03"] == [3, 55.0] and mon["2025-02"] == [3, 54.0], mon
    # stratified draw keeps the per-month count and the eligibility
    pool = {"2025-01": list(range(10)), "2025-02": list(range(10, 20))}
    got, short = A.stratified_draw(rng, pool, {"2025-01": 3, "2025-02": 12}, eligible=lambda it: it if it % 2 == 0 else None)
    assert sum(1 for x in got if x < 10) == 3 and all(x % 2 == 0 for x in got), got
    assert short == [("2025-02", 12, 5)], short
    # strata by month × base state: a no-fill setup (no base trade) goes to its own stratum; counts kept per stratum
    setups = {k: r["day"] for k, r in base.items() if r["mo"] in ("2025-01", "2025-02")}
    nf = [(f"NF{i}", A.ms("2025-01-15") + i) for i in range(4)]
    setups.update({k: "2025-01-15" for k in nf})
    st = A.strata(setups, base, by_state=True)
    assert len(st[("2025-01", "traded")]) == 10 and len(st[("2025-01", "nofill")]) == 4 and len(st[("2025-02", "traded")]) == 10, st.keys()
    assert set(A.strata(setups, base)) == {"2025-01", "2025-02"}
    got, short = A.stratified_draw(rng, st, {("2025-01", "nofill"): 2, ("2025-01", "traded"): 3})
    assert sum(1 for k in got if k in nf) == 2 and sum(1 for k in got if k in base) == 3 and not short
    # bootstrap CI covers the point sum on a constant series and is ordered
    lo, hi = A.boot_ci(np.ones(70), rng)
    assert lo == hi == 70.0
    # line metrics: перехай / stops in a row on a planted line
    lo25, hi25 = A.ms("2025-01-01"), A.ms("2025-06-01")
    bl = A.line(base, "2025", lo25, hi25)
    assert bl["ss"] == 1 and bl["n"] == 50 and abs(bl["tot"] - (40 * 10 - 10 * 30)) < 1e-9, bl
    # verdict: the planted skip beats a null of zero-mean draws in both years
    nd = rng.normal(0, 20, 400)
    r25 = A.year_read(base, act, "2025", lo25, hi25, nd, rng)
    r26 = A.year_read(base, act, "2026", A.ms("2026-01-01"), A.ms("2026-06-01"), nd, rng)
    assert r25["n"] == 12 and A.year_pass(r25)["few"]  # 12 < 20 affected
    assert A.verdict(r25, r26) == "мало сделок"
    A.MIN_AFFECTED = 5
    assert A.verdict(r25, r26) == "работает", (A.year_pass(r25), A.year_pass(r26))
    r26b = A.year_read(base, act, "2026", A.ms("2026-01-01"), A.ms("2026-06-01"), nd + 1e4, rng)  # null above the action in 2026
    assert A.verdict(r25, r26b) == "не работает"
    r26c = A.year_read(base, act, "2026", A.ms("2026-01-01"), A.ms("2026-06-01"), np.r_[nd, nd, np.full(200, 1e4)], rng)  # 2026: > p50, < p95
    assert A.verdict(r25, r26c) == "кандидат", A.year_pass(r26c)
    # guard: a line with a long stop run fails the guard
    act2 = dict(act)
    for i, (k, r) in enumerate(sorted(base.items(), key=lambda z: z[1]["ext"])):
        if r["y"] == "2025" and i < 6:
            act2[k] = dict(r, cl="stop", pnl=-1.0)
    r = A.year_read(base, act2, "2025", lo25, hi25, nd, rng)
    assert not r["guard_ss"]
    print("test_affected: all passed")


if __name__ == "__main__":
    main()
