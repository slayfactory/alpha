#!/usr/bin/env python3
"""Synthetic unit test of tools/p42/affected.py (В-267).  python3 tools/p42/test_affected.py  (exit 0 = pass)"""
import os
import sys
import tempfile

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


def raw_of(d):
    """Trades with .raw summed row by row (what load_trades does from the csv rows)."""
    t = A.Trades(d)
    for r in d.values():
        t.raw[r["y"]] = t.raw.get(r["y"], 0.0) + r["pnl"]
    return t


def build():
    """base: 2 years × 5 months × 10 trades (a stop every 5th); action: removes every stop (skip), adds a knock-on trade on one month, shortens
    one win; two setups (2026-01, 2026-02) move entry only (same $) — still affected."""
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
    k = ("C3", A.ms("2026-02-04") + H)
    act[k] = dict(act[k], ent=act[k]["ent"] + 5)  # entry moved, same $
    return raw_of(base), raw_of(act)


def write_csv(path, t0, rows):
    """rows = (sym, sig offset ms, entry offset, exit offset, net, kind) relative to T0 (the engine's short-trades.csv)."""
    os.makedirs(path, exist_ok=True)
    with open(f"{path}/short-trades.csv", "w", encoding="utf-8") as f:
        f.write("sym,sig_ms,entry_ms,exit_ms,net,kind\n")
        for r in rows:
            f.write(",".join(str(x) for x in r) + "\n")


def check_load():
    """FIX 1: a duplicate setup key raises; the identity uses the raw csv sum, so a silently lost row is a mismatch."""
    with tempfile.TemporaryDirectory() as d:
        b, a = f"{d}/base", f"{d}/act"
        rows = [("X", i * H, i * H + 1000, i * H + 600_000, -6.0 if i % 4 == 0 else 2.0, "stop" if i % 4 == 0 else "tp") for i in range(40)]
        write_csv(b, "2025-03-01", rows)
        write_csv(a, "2025-03-01", [r for r in rows if r[5] != "stop"])
        ws = [("w1", "2025-03-01", "2025-03-01", "2025-03-31")]
        tb, ta = A.load_trades(lambda w: b, ws), A.load_trades(lambda w: a, ws)
        assert len(tb) == 40 and abs(tb.raw["2025"] - 5 * sum(r[4] for r in rows)) < 1e-9, tb.raw
        x, f = A.check_identity(tb, ta, "2025")
        assert abs(x - f) < 1e-9 and abs(x - 5 * 6.0 * 10) < 1e-9, (x, f)
        assert sum(1 for r in tb.values() if r["cl"] == "stop") == 10
        # a duplicate (same sym, sig) row → ValueError, never a silent overwrite
        write_csv(a, "2025-03-01", rows + [rows[3][:4] + (9.0, "tp")])
        try:
            A.load_trades(lambda w: a, ws)
            raise AssertionError("duplicate key not caught")
        except ValueError as e:
            assert "duplicate setup" in str(e), e
        # two windows owning overlapping days that hold the same setup → also a duplicate
        try:
            A.load_trades(lambda w: b, ws + [("w2", "2025-03-01", "2025-03-01", "2025-03-31")])
            raise AssertionError("cross-window duplicate not caught")
        except ValueError:
            pass
        # identity mismatch vs the raw csv: the dict lost a row the csv holds (the old silent overwrite) → affected Δ ≠ raw Δ
        lost = A.Trades({k: v for k, v in ta.items() if k != min(ta)}, raw=ta.raw)
        x, f = A.check_identity(tb, lost, "2025")
        assert abs(x - f) > 1.0, (x, f)
        # a plain dict has no raw sum → refused (the circular check is gone)
        try:
            A.check_identity(dict(tb), dict(ta), "2025")
            raise AssertionError("plain dict accepted")
        except ValueError:
            pass


def main():
    rng = np.random.default_rng(1)
    check_load()
    base, act = build()
    # affected set and the identity with the full-line Δ
    k25 = A.affected(base, act, "2025")
    k26 = A.affected(base, act, "2026")
    assert len(k25) == 10 + 1 + 1, len(k25)  # 10 stops removed + knock-on + shortened win
    assert len(k26) == 10 + 2, len(k26)  # 10 stops + 2 moved entries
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
    # FIX 3: strata by month × base state (traded / no-fill / held); a no-fill or held setup goes to its own stratum; counts kept per stratum
    setups = {k: r["day"] for k, r in base.items() if r["mo"] in ("2025-01", "2025-02")}
    nf = [(f"NF{i}", A.ms("2025-01-15") + i) for i in range(4)]
    hd = [(f"HD{i}", A.ms("2025-02-15") + i) for i in range(3)]
    setups.update({k: "2025-01-15" for k in nf})
    setups.update({k: dict(day="2025-02-15", state="held") for k in hd})
    assert A.base_state(nf[0], base, setups) == "nofill" and A.base_state(hd[0], base, setups) == "held"
    assert A.base_state(next(iter(base)), base) == "traded" and A.base_state(("ZZ", 1), base, setups) == "absent" and A.base_state(nf[0], base) == "absent"
    st = A.strata(setups, base, by_state=True)
    assert {s: len(v) for s, v in st.items()} == {("2025-01", "traded"): 10, ("2025-01", "nofill"): 4, ("2025-02", "traded"): 10,
                                                   ("2025-02", "held"): 3}, st.keys()
    assert set(A.strata(setups, base)) == {"2025-01", "2025-02"} and len(A.strata(setups, base)["2025-02"]) == 13
    cnt = {("2025-01", "nofill"): 2, ("2025-01", "traded"): 3, ("2025-02", "held"): 3, ("2025-02", "traded"): 1}
    for _ in range(20):
        got, short = A.stratified_draw(rng, st, cnt)
        per = {s: sum(1 for k in got if k in v) for s, v in st.items()}
        assert per == {("2025-01", "nofill"): 2, ("2025-01", "traded"): 3, ("2025-02", "held"): 3, ("2025-02", "traded"): 1} and not short, per
    got, short = A.stratified_draw(rng, st, {("2025-02", "held"): 5, ("2025-03", "traded"): 1})
    assert short == [(("2025-02", "held"), 5, 3), (("2025-03", "traded"), 1, 0)] and len(got) == 3, short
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
    # Fable D2: beating a negative null while losing money is no pass — affected Δ > 0 in both years is required
    rneg = dict(r26, delta=-40.0, p50=-46.0, p95=-60.0)
    assert A.year_pass(rneg)["p95"] and not A.year_pass(rneg)["pos"] and A.verdict(r25, rneg) == "не работает"
    assert A.verdict(rneg, r25) == "не работает" and A.verdict(r25, dict(r26c, delta=-1.0)) == "не работает"
    # Fable FIX 11: a losing action built end to end — skip 20 winners (+10 $) per year: Δ −200 $ both years vs a null N(−260, 20) → «не работает»
    # (before c30349968 this was «кандидат»: Δ > p95 one year, > p50 the other)
    bl, al = {}, {}
    for y in ("2025", "2026"):
        for m in range(1, 6):
            for i in range(8):
                k, r = mk(f"L{i}", f"{y}-{m:02d}-{i + 1:02d}", 3, 10.0 if i < 4 else -2.0)
                bl[k] = r
                if not (i < 4 and len([1 for x in bl.values() if x["y"] == y and x["pnl"] > 0]) <= 20):
                    al[k] = dict(r)
    bl, al = raw_of(bl), raw_of(al)
    nl = rng.normal(-260, 20, 400)
    rl = {y: A.year_read(bl, al, y, A.ms(f"{y}-01-01"), A.ms(f"{y}-06-01"), nl, rng) for y in ("2025", "2026")}
    assert all(abs(rl[y]["delta"] + 200) < 1e-9 and rl[y]["n"] == 20 and A.year_pass(rl[y])["p95"] for y in rl), {y: rl[y]["delta"] for y in rl}
    assert A.verdict(rl["2025"], rl["2026"]) == "не работает"
    # FIX 2: a short null or fewer than 400 draws → «нулевая неполная», never «работает» / «кандидат»
    r26s = A.year_read(base, act, "2026", A.ms("2026-01-01"), A.ms("2026-06-01"), nd, rng, short=1)
    assert not A.year_pass(r26s)["null_ok"] and A.verdict(r25, r26s) == "нулевая неполная"
    r26n = A.year_read(base, act, "2026", A.ms("2026-01-01"), A.ms("2026-06-01"), nd[:399], rng)
    assert r26n["null_n"] == 399 and A.verdict(r25, r26n) == "нулевая неполная" and A.verdict(r26n, r25) == "нулевая неполная"
    r26cs = A.year_read(base, act, "2026", A.ms("2026-01-01"), A.ms("2026-06-01"), np.r_[nd, nd, np.full(200, 1e4)], rng, short=2)
    assert A.verdict(r25, r26cs) == "нулевая неполная"  # would be «кандидат» with a full null
    # FIX 4: fewer than 2 months with ≥ 3 affected → the month check fails (no vacuous pass)
    b3, a3 = {}, {}
    for m in range(1, 13):
        for i in range(4):
            k, r = mk(f"V{i}", f"2025-{m:02d}-{i + 1:02d}", 1, -30.0 if i < 2 else 10.0, stop=i < 2)
            b3[k] = r
            if i >= 2:
                a3[k] = dict(r)
    b3, a3 = raw_of(b3), raw_of(a3)
    r3 = A.year_read(b3, a3, "2025", lo25, A.ms("2026-01-01"), nd, rng)
    assert r3["n"] == 24 and r3["n_months"] == 0 and not A.year_pass(r3)["months"], (r3["n"], r3["n_months"])
    assert A.verdict(r3, r3) != "работает"
    r1 = dict(r25, n_months=1, month_share=1.0)
    assert not A.year_pass(r1)["months"] and A.year_pass(r25)["months"] and r25["n_months"] == 2
    # guard: a line with a long stop run fails the guard
    act2 = dict(act)
    for i, (k, r) in enumerate(sorted(base.items(), key=lambda z: z[1]["ext"])):
        if r["y"] == "2025" and i < 6:
            act2[k] = dict(r, cl="stop", pnl=-1.0)
    r = A.year_read(base, act2, "2025", lo25, hi25, nd, rng)
    assert not r["guard_ss"]
    print("test_affected: all passed")


def test_affected_all():
    """pytest entry (TK-993): `main()` is the whole synthetic test; `check_load` is a helper, not collected."""
    main()


if __name__ == "__main__":
    main()
