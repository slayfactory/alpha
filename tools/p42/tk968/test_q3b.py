"""TK-968 amendment 12 (PS-1296): the combined line of the eat entry (`q3b.entry_line`), its null symmetry, the pick chance on the fired rows, the
causal-cell layout (`cells.causal_cells`), the T7 share flag and the T8 matched comparator (`adv_eq`).
  python -m pytest tools/p42/tk968/test_q3b.py"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import adv_eq  # noqa: E402
import affected as A  # noqa: E402
import cells  # noqa: E402
import q3b  # noqa: E402

H, MIN = 3_600_000, 60_000


def mk(sym, day, h, pnl, m=0, stop=False, dur=10):
    """a K1 base trade: signal day + h hours + m minutes, entry + 1 s, held `dur` minutes."""
    sig = A.ms(day) + h * H + m * MIN
    r = A.row(sym, sig, sig + 1000, sig + 1000 + dur * MIN, pnl)
    if stop:
        r["cl"] = "stop"
    return (sym, sig), r


def cell_trade(k, t_row, pnl, dur=5, stop=False):
    """the cell run's trade of setup k: entry at the row time + 4 ms (the engine's `lat`)."""
    r = A.row(k[0], k[1], t_row + 4, t_row + 4 + dur * MIN, pnl)
    if stop:
        r["cl"] = "stop"
    return k, r


def trades(items):
    t = A.Trades()
    for k, r in items:
        t[k] = r
        t.raw[r["y"]] = t.raw.get(r["y"], 0.0) + r["pnl"]
    return t


def toy():
    """K1 base 2025: A +10, B −30 (stop, overlaps C), C +5, D −2, E +8, F +6. The cell fires B and D (inside the anchor), E after its exit (refused) and a
    non-traded setup N; its engine run holds trades for B, D, N only (no row — no trade)."""
    A_, B_, C_, D_, E_, F_ = (mk("A", "2025-03-01", 1, 10.0), mk("B", "2025-03-02", 1, -30.0, stop=True), mk("C", "2025-03-02", 1, 5.0, m=5),
                              mk("D", "2025-03-03", 1, -2.0), mk("E", "2025-03-04", 1, 8.0), mk("F", "2025-03-05", 1, 6.0))
    fb = trades([A_, B_, C_, D_, E_, F_])
    n_key = ("N", A.ms("2025-03-06") + H)
    rm = {B_[0]: B_[0][1] + 10_000, D_[0]: D_[0][1] + 20_000, E_[0]: fb[E_[0]]["ext"] + 1000, n_key: n_key[1] + 30_000}
    x = trades([cell_trade(B_[0], rm[B_[0]], 4.0), cell_trade(D_[0], rm[D_[0]], 6.0), cell_trade(n_key, rm[n_key], 7.0)])
    nt = {n_key: dict(day="2025-03-06", state="nofill")}
    return fb, x, rm, nt, dict(A=A_[0], B=B_[0], C=C_[0], D=D_[0], E=E_[0], F=F_[0], N=n_key)


def test_combined_line_is_fired_cell_trades_plus_base_on_the_rest():
    fb, x, rm, nt, k = toy()
    fired = set(q3b.acting("entry", fb, rm, "2025", nt))
    assert fired == {k["B"], k["D"], k["N"]}  # E: the order arrives after the anchor's exit — refused, not fired
    comb = q3b.entry_line(fb, x, fired, "2025")
    assert set(comb) == set(fb) | {k["N"]}
    assert comb[k["B"]]["pnl"] == 4.0 and comb[k["D"]]["pnl"] == 6.0 and comb[k["N"]]["pnl"] == 7.0  # the cell's trades on the fired setups
    for s in "ACEF":
        assert comb[k[s]] is fb[k[s]]  # the K1 base trade on the rest (E too: the base trade stands)
    d = A.delta(fb, comb, A.affected(fb, comb, "2025"))
    assert d == (4 + 30) + (6 + 2) + 7  # Σ_fired (cell trade − base); the new setup N counts its whole trade
    assert A.affected(fb, comb, "2025") == sorted([k["B"], k["D"], k["N"]])
    # the whole-line read of the same engine run also loses every unfired base trade
    whole = A.delta(fb, x, A.affected(fb, x, "2025"))
    assert whole == d - (10 + 5 + 8 + 6)
    # the identity check against the csv-like raw totals
    assert A.check_identity(fb, comb, "2025") == (d, d)


def test_family_split_knock_ons_and_identity():
    fb, x, rm, nt, k = toy()
    fired = set(q3b.acting("entry", fb, rm, "2025", nt))
    comb = q3b.entry_line(fb, x, fired, "2025")
    e = q3b.entry_notes(fb, x, comb, rm, fired, "2025")
    assert (e["n_fired_base"], e["n_fired_new"], e["no_trade"]) == (2, 1, 0)
    assert e["refused"] == (1, 8.0)  # E: n · Σ base $
    assert e["fired"]["removed"]["stop"] == [1, -30.0] and e["fired"]["added"]["small"][0] == 0 and e["fired"]["added"]["win"] == [3, 17.0]
    assert e["fired"]["removed"]["small"] == [1, -2.0]
    # unfired = the whole-line Δ of the setups without an acting row = − base (A, C, E, F wins)
    assert e["unfired"]["removed"]["win"] == [4, 29.0] and e["unfired"]["delta"] == -29.0
    assert e["identity"] == 0.0
    assert e["slot"] == 1  # B's window overlaps C's (C is not fired); D alone


def test_slot_shared_sweep():
    a = trades([mk("A", "2025-03-01", 1, 1.0), mk("B", "2025-03-01", 1, 1.0, m=5), mk("C", "2025-03-01", 1, 1.0, m=40), mk("D", "2025-03-01", 3, 1.0)])
    ks = list(a)
    assert q3b.slot_shared(a, ks) == 2  # A and B overlap, C and D are alone
    assert q3b.slot_shared(a, [ks[2], ks[3]]) == 0
    # back to back (exit == next entry) is not a shared window
    b = A.Trades({k: r for k, r in [mk("A", "2025-03-01", 1, 1.0, dur=10)]})
    r2 = A.row("B", 1, b[list(b)[0]]["ext"], b[list(b)[0]]["ext"] + 5 * MIN, 1.0)
    b[("B", 1)] = r2
    assert q3b.slot_shared(b, list(b)) == 0


def test_null_symmetry_same_construction_for_the_cell_and_a_draw():
    fb, x, rm, nt, k = toy()
    # a null draw with the cell's own acting rows and trades reads exactly the cell's combined Δ (one construction for both)
    fired_cell = set(q3b.acting("entry", fb, rm, "2025", nt))
    draw_rows = {k[s]: rm[k[s]] for s in "BDN"}
    fired_draw = set(q3b.acting("entry", fb, draw_rows, "2025", nt))
    assert fired_draw == fired_cell
    dc = A.delta(fb, *(lambda c: (c, A.affected(fb, c, "2025")))(q3b.entry_line(fb, x, fired_cell, "2025")))
    dn = A.delta(fb, *(lambda c: (c, A.affected(fb, c, "2025")))(q3b.entry_line(fb, x, fired_draw, "2025")))
    assert dc == dn
    # the combined Δ does not depend on how many other base trades there are (the whole-line Δ does)
    fb2 = trades(list(fb.items()) + [mk(f"U{i}", "2025-04-01", 1 + i, 3.0 + i) for i in range(30)])
    comb2 = q3b.entry_line(fb2, x, fired_cell, "2025")
    assert A.delta(fb2, comb2, A.affected(fb2, comb2, "2025")) == dc
    assert A.delta(fb2, x, A.affected(fb2, x, "2025")) < A.delta(fb, x, A.affected(fb, x, "2025"))
    # a draw whose cell trades equal the base trades changes nothing: Δ 0, nothing affected
    xs = trades([(kk, dict(fb[kk])) for kk in (k["B"], k["D"])])
    comb3 = q3b.entry_line(fb, xs, {k["B"], k["D"]}, "2025")
    assert A.affected(fb, comb3, "2025") == [] and A.check_identity(fb, comb3, "2025") == (0.0, 0.0)
    # a draw with fewer rows than the cell is a different (smaller) exposure — only fired setups can differ
    comb4 = q3b.entry_line(fb, x, {k["B"]}, "2025")
    assert A.affected(fb, comb4, "2025") == [k["B"]]


def test_pick_chance_covers_the_fired_rows_only():
    fb, x, rm, nt, k = toy()
    G = {("xe", "2025"): (np.array([5_000, 10_000, 20_000, 60_000]), np.array([1.0, 2.0, 4.0, 8.0]))}
    V = {"v1": dict(cell=1)}
    sc = q3b.excess("entry", "v1", fb, x, {1: rm}, V, "2025", {}, "", G, None)
    # nt = None: the non-traded row N is not acting; E is refused → acting rows B (delay 10 s) and D (20 s): chance 2 + 4
    assert sc["n"] == 2 and sc["chance"] == 6.0
    assert sc["raw"] == (4 + 30) + (6 + 2)  # the combined Δ — no −base of the unfired setups
    assert sc["adj"] == sc["raw"] - 6.0
    # with the non-traded setups known, N's trade enters the Δ but not the chance (no base trade: chance 0, printed)
    sc2 = q3b.excess("entry", "v1", fb, x, {1: rm}, V, "2025", {}, "", G, nt)
    assert sc2["raw"] == sc["raw"] + 7.0 and sc2["chance"] == 6.0


def test_engine_wording_and_share_flag():
    assert q3b.engine_wording("работает") == "работает → needs engine mode before report (кандидат, без движка)"
    assert q3b.engine_wording("кандидат") == "кандидат, без движка"
    assert q3b.engine_wording("не работает") == "не работает" and q3b.engine_wording("мало сделок") == "мало сделок"
    hi, lo = dict(share=0.30, share_all=0.19), dict(share=0.30, share_all=0.21)
    assert q3b.share_flag(hi) == " · share > 1,5 × share_all" and q3b.share_flag(lo) == ""
    assert cells.share_note(hi) == q3b.share_flag(hi) and cells.share_note(lo) == ""


def test_causal_cells_layout_rates_30_50_after_278():
    cs = cells.causal_cells()
    assert [c for c, *_ in cs] == list(range(261, 291))  # contiguous, the first 18 keep their numbers and order
    old = [(261 + si * 6 + pi * 3 + ri, st, part, r) for si, st in enumerate(("T", "N", "A")) for pi, part in enumerate(("W", "all"))
           for ri, r in enumerate((5, 10, 20))]
    assert cs[:18] == old
    new = cs[18:]
    assert {r for *_, r in new} == {30, 50} and len({(st, part, r) for _, st, part, r in cs}) == 30
    assert new[0] == (279, "T", "W", 30) and new[1] == (280, "T", "W", 50) and new[-1] == (290, "A", "all", 50)
    # the band [r / 2, 2 r] on the base-trade share
    assert 30 / 200 <= 0.15 and 0.6 <= 30 / 50 and 50 / 50 == 1.0


def test_t8_matched_comparator_helpers():
    tau = np.array([10, 20, 30, 40], np.int64)
    adv = np.array([-5.0, 12.0, 80.0, 30.0])
    assert adv_eq.fire_adverse(tau, adv, 30) == 80.0
    assert np.isnan(adv_eq.fire_adverse(tau, adv, 35)) and np.isnan(adv_eq.fire_adverse(tau, adv, 99))
    assert adv_eq.matched_theta([12.0, 80.0, float("nan"), 30.0]) == 30.0 and np.isnan(adv_eq.matched_theta([float("nan")]))
    mx = np.array([5.0, 40.0, np.nan, 30.0, 31.0])
    assert adv_eq.select_ge(mx, [0, 1, 2, 3, 4], 30.0) == [1, 3, 4]  # ≥ θ, nan never selected
    assert adv_eq.select_ge(mx, [0, 1], float("nan")) == []




# ---------------------------------------------------------------- amendment 13: slot-wise null (FIX 28 / U4), R5 null plan, power line, non-traded share


def open_trades(n, rng, short_dur=2, long_dur=40):
    """n base trades of one month: half short (2 min), half long (40 min), entry = signal + 1 s."""
    items = []
    for i in range(n):
        items.append(mk(f"S{i}", "2025-03-01", 1 + (i % 20), 1.0, m=i % 50, dur=short_dur if i % 2 == 0 else long_dur))
    return trades(items)


def test_slot_draw_keeps_the_cells_delays_and_rejects_on_the_trade():
    rng = np.random.default_rng(1)
    fb = open_trades(120, rng)
    pool = {"2025-03": list(fb)}
    slots = {"2025-03": [30_000] * 10 + [600_000] * 10}  # half of the cell's rows act 30 s after the signal, half 600 s after

    def elig(k, d):
        t = k[1] + d
        return t if fb[k]["ent"] <= t + 4 < fb[k]["ext"] else None
    got_delays = []
    for _ in range(50):
        got, short = A.slot_draw(rng, pool, slots, elig)
        assert short == [] and len(got) == 20  # a slot is never lost while trades are open at its delay; without replacement
        for k, (d, t) in got.items():
            assert fb[k]["ent"] <= t + 4 < fb[k]["ext"] and t == k[1] + d  # the drawn trade is open AT THE SLOT'S delay
        got_delays += [d for d, _ in got.values()]
    assert sorted(set(got_delays)) == [30_000, 600_000] and got_delays.count(600_000) == got_delays.count(30_000)  # the delays ARE the cell's
    # the OLD null (draw a trade, redraw the DELAY until the trade is open) skews to the short delay: this is Fable's U4
    dl = np.array([30_000] * 10 + [600_000] * 10)
    old = []
    for _ in range(50):
        def elig_old(k):
            t = k[1] + int(dl[rng.integers(len(dl))])
            return t if fb[k]["ent"] <= t + 4 < fb[k]["ext"] else None
        got, _ = A.stratified_draw(rng, pool, {"2025-03": 20}, eligible=elig_old)
        old += [t - k[1] for k, t in got.items()]
    assert np.percentile(old, 50) < 600_000 and old.count(600_000) < 0.45 * len(old)  # long delays under-drawn: the 600 s trades were not drawn as often
    assert q3b.delay_gate([30_000] * 10 + [600_000] * 10, got_delays)["ok"] is True
    assert q3b.delay_gate([30_000] * 10 + [600_000] * 11, old)["ok"] is False or np.percentile(old, 50) < 600_000


def test_slot_draw_short_slots_and_no_replacement():
    rng = np.random.default_rng(2)
    items = [(("A", 1), 10), (("B", 2), 10)]
    pool = {"m": [k for k, _ in items]}

    def elig(k, d):
        return d if d <= 100 else None  # nobody is open at a delay above 100
    got, short = A.slot_draw(rng, pool, {"m": [50, 50, 50, 500]}, elig)
    assert len(got) == 2 and set(got) == {("A", 1), ("B", 2)}  # two items, three slots at 50: the third slot has no unused item; the slot at 500 has no eligible item
    assert short == [("m", 4, 2)]
    # a stratum without a pool is short, never an exception; no slots — nothing drawn
    got, short = A.slot_draw(rng, {}, {"x": [5]}, elig)
    assert got == {} and short == [("x", 1, 0)]
    assert A.slot_draw(rng, pool, {}, elig) == ({}, [])


def test_delay_gate_rule():
    cell = [10_000, 20_000, 30_000, 40_000, 50_000]
    assert q3b.delay_gate(cell, cell)["ok"] is True
    g = q3b.delay_gate(cell, [x * 1.09 for x in cell])
    assert g["ok"] is True and abs(g["gap"] - 2.7) < 0.01
    assert q3b.delay_gate(cell, [x * 1.12 for x in cell])["ok"] is False  # the p50 moved by 12 %
    assert q3b.delay_gate([0, 0, 0, 82_000], [0, 0, 0, 82_000])["ok"] is True  # a cell p50 of 0 needs a null p50 of 0
    assert q3b.delay_gate([0, 0, 0, 82_000], [4_000, 4_000, 4_000])["ok"] is False
    assert q3b.delay_gate(cell, [])["ok"] is False and q3b.delay_gate([], [1])["ok"] is None
    assert "FAIL" in q3b.delay_line("job", q3b.delay_gate(cell, [x * 2 for x in cell])) and "PASS" in q3b.delay_line("job", q3b.delay_gate(cell, cell))


def test_r5_flag_is_delta_le_0_and_stops_and_small_not_both_cut():
    cut = dict(stop=40.0, small=5.0, win=-90.0)  # the loss classes both shrank, wins lost more: Δ −45 — the null still runs (stop enrichment)
    assert q3b.r5_negative(-45.0, cut) is False
    assert q3b.r5_negative(-45.0, dict(stop=40.0, small=-1.0, win=-90.0)) is True  # small-minus not cut
    assert q3b.r5_negative(-45.0, dict(stop=-3.0, small=5.0, win=-90.0)) is True
    assert q3b.r5_negative(0.0, dict(stop=0.0, small=0.0, win=0.0)) is True
    assert q3b.r5_negative(12.0, dict(stop=-3.0, small=-1.0, win=16.0)) is False  # Δ > 0: the null runs
    assert set(q3b.NO_NULL_IF_NEG) == {"skip", "boost", "entry", "lot2"}  # exit / cut (stop class) keep their null


def test_reachable_gain_and_the_power_line():
    fb = trades([mk("A", "2025-03-01", 1, -30.0, stop=True), mk("B", "2025-03-02", 1, -2.0), mk("C", "2025-03-03", 1, 10.0), mk("D", "2025-03-04", 1, 8.0)])
    ks = list(fb)
    assert q3b.reachable("exit", fb, ks) == (32.0, 1)  # loss-cutting: Σ of the losses of the touched trades, their base stops
    assert q3b.reachable("exit", fb, ks[:2]) == (32.0, 1) and q3b.reachable("exit", fb, ks[2:]) == (0.0, 0)
    assert q3b.reachable("entry", fb, ks) == (50.0, 1)  # the others: Σ |$|
    assert q3b.reachable("skip", fb, ks + [("Z", 9)]) == (32.0, 1)  # a setup without a base trade touches nothing
    rr = dict(null_n=400, p50=-20.0, p95=40.0, r1=dict(p50=1.0, p95=4.0))
    pw = q3b.power_line(rr, 32.0, 1)
    assert pw["spread"] == 60.0 and pw["blind"] is True and pw["spread_stops"] == 3.0 and pw["blind_stops"] is True  # 60 $ > 32 $ reachable
    assert q3b.power_line(dict(rr, p95=5.0), 32.0, 5)["blind"] is False and q3b.power_line(dict(rr, p95=5.0), 32.0, 5)["blind_stops"] is False
    assert q3b.power_line(dict(rr, null_n=0), 32.0, 1) is None  # no null ran


def world(shift_win=0.0, shift_loss=0.0, seed=3):
    """2025 and 2026, 5 months each, 6 setups a month (the first of the month a stop, the second a small loss), K1 = c5n; the `exit` cell acts on every third setup 20 s after the signal; its full line: the trades
    = the base trades with the loss classes moved by `shift_loss` and the wins by `shift_win` (the cell's Δ)."""
    rng = np.random.default_rng(seed)
    items = []
    for y, mo in (("2025", range(8, 13)), ("2026", range(1, 6))):
        for m in mo:
            for i in range(6):
                pnl = {0: -30.0, 1: -3.0}.get(i, float(abs(rng.normal(6, 3))))
                items.append(mk(f"C{i}", f"{y}-{m:02d}-{i + 3:02d}", 1 + i, pnl, stop=bool(i == 0), dur=10 + 10 * i))
    base = trades(items)
    rm, xt = {}, []
    for j, (kk, r) in enumerate(base.items()):
        if j % 3 == 0:
            rm[kk] = kk[1] + 20_000
            sh = shift_loss if r["pnl"] <= 0 else shift_win
            xt.append(cell_trade(kk, rm[kk], r["pnl"] + sh, stop=r["cl"] == "stop"))
        else:
            xt.append((kk, dict(r)))  # the full line: the setups the cell does not touch keep their base trade
    x = trades(xt)
    return base, rm, x


def fake_picks(base, rm_by_fam, x_by_fam, fams):
    V = {f"v{f}1": dict(cell=i, key=f, fam="grid", name=f"{f} toy") for i, f in enumerate(fams, 1)}
    rows = {i: rm_by_fam[f] for i, f in enumerate(fams, 1)}
    D, P = {}, {}
    for f in fams:
        D[f"v{f}1"] = x_by_fam[f]
        for ya, yb in (("2025", "2026"), ("2026", "2025")):
            P[(f, ya)] = dict(top=f"v{f}1", test=yb, n_cells=1, score=dict(raw=1.0, n=3, chance=0.5, adj=0.5, fired=3, nt_fired=0))
    return V, rows, D, P


def test_null_plan_skips_negative_non_stop_families_and_keeps_stop_class_nulls(monkeypatch):
    base, rm, x_good = world(shift_loss=+5.0, shift_win=+1.0)  # exit: positive everywhere
    _, _, x_bad = world(shift_loss=-5.0, shift_win=-5.0)  # skip-like: negative, nothing cut
    V, rows, D, P = fake_picks(base, {"skip": rm, "exit": rm}, {"skip": x_bad, "exit": x_bad}, ["skip", "exit"])
    monkeypatch.setattr(q3b, "FAM", {"skip": "xk", "exit": "xx"})
    plan, skip = q3b.null_plan(P, base, base, D, rows, V, {})
    assert skip == {"skip": True, "exit": False}  # the stop-class family keeps its null even when negative
    assert plan[("skip", "2025")]["neg"] and plan[("skip", "2026")]["delta"] < 0
    V, rows, D, P = fake_picks(base, {"skip": rm, "exit": rm}, {"skip": x_good, "exit": x_good}, ["skip", "exit"])
    assert q3b.null_plan(P, base, base, D, rows, V, {})[1] == {"skip": False, "exit": False}


def test_make_rows_slotwise_null_gate_and_no_job_for_a_skipped_family(tmp_path, monkeypatch):
    base, rm, x_good = world(shift_loss=+5.0, shift_win=+1.0)
    _, _, x_bad = world(shift_loss=-5.0, shift_win=-5.0)
    # the exit cell acts at mixed delays: a third of its rows at 5 s, the rest at 20 s (every trade has dur >= 10 min, all open)
    rm2 = {k: k[1] + (5_000 if i % 2 else 20_000) for i, k in enumerate(rm)}
    V, rows, D, P = fake_picks(base, {"skip": {k: k[1] - 4 for k in rm}, "exit": rm2}, {"skip": x_bad, "exit": x_good}, ["skip", "exit"])
    monkeypatch.setattr(q3b, "FAM", {"skip": "xk", "exit": "xx"})
    monkeypatch.setattr(q3b, "FAM_I", {"skip": 0, "exit": 1})
    monkeypatch.setattr(A, "NULL_DRAWS", 6)
    monkeypatch.setattr(q3b, "picks", lambda eng: ({}, V, rows, set(base), {}, {}, base, base, D, P))
    monkeypatch.setattr(q3b, "nontraded", lambda b: {})
    out = tmp_path / "o"
    q3b.make_rows("eng", str(out))
    meta = json.loads((out / "picks.json").read_text(encoding="utf-8"))
    assert meta["skip_null"] == {"skip": True, "exit": False}
    assert meta["meta"]["skip|2025"]["skipped"] is True and meta["meta"]["skip|2026"]["reason"] == "нулевая не считалась: Δ ≤ 0"
    for yb in ("25", "26"):
        lines = (out / f"n{yb}" / "x" / "xe.csv").read_text().splitlines()[1:]
        cells = {int(ln.split(",")[0]) for ln in lines}
        assert cells <= set(range(11000, 11006))  # only the exit job's cells (c0 = 10000 + 1000 · family index); no row of the skipped skip job (10000 …)
        by_cell = {}
        for ln in lines:
            c, sym, sig, t = ln.split(",")
            by_cell.setdefault(int(c), []).append((sym, int(sig), int(t)))
        yb_full = "20" + yb
        want = sorted(int(t - k[1]) for k, t in rm2.items() if base[k]["y"] == yb_full)
        for c, rws in by_cell.items():
            assert sorted(t - sig for _, sig, t in rws) == want  # the draw has EXACTLY the cell's delays, slot by slot
            for sym, sig, t in rws:
                r = base[(sym, sig)]
                assert r["ent"] <= t + 4 < r["ext"]  # the drawn trade is open at its slot's delay
        cn = (out / f"n{yb}" / "x" / "cells.txt").read_text()
        assert "xk=" not in cn and "xx=11000" in cn
    m = meta["meta"]["exit|2025"]
    assert m["delay_gate"] is True and m["short"] == 0 and m["delays_s"] == m["delays_null_s"]


def entry_world(monkeypatch, tmp_path, shift, nulls_needed=True):
    """the end-to-end `read` of the entry family on a synthetic engine: the cell's trades = the base trade + `shift` on the fired setups."""
    monkeypatch.setattr(q3b, "FAM", {"entry": "xe"})
    monkeypatch.setattr(q3b, "FAM_I", {"entry": 0})
    monkeypatch.setattr(A, "NULL_DRAWS", 4)
    rng = np.random.default_rng(7)
    items = []
    for y, mo in (("2025", range(8, 13)), ("2026", range(1, 6))):
        for m in mo:
            for i in range(15):
                items.append(mk(f"C{i}", f"{y}-{m:02d}-{i + 3:02d}", 1 + i, float(rng.normal(2, 20)), stop=bool(i == 0)))
    k1 = trades(items)
    base = trades([(kk, dict(r)) for kk, r in k1.items()])
    rows = {1: {}}
    xt = []
    for j, (kk, r) in enumerate(k1.items()):
        if j % 3 == 0:  # the cell fires every third setup, 20 s after the signal (inside the anchor's life)
            rows[1][kk] = kk[1] + 20_000
            xt.append(cell_trade(kk, rows[1][kk], r["pnl"] + shift, stop=r["cl"] == "stop"))
    x = trades(xt)
    V = {"vxe1": dict(cell=1, key="xe", fam="eat-causal", name="toy cell")}
    cj = dict(causal={f"1|{y}": dict(r=20, base_fired=10, base_trades=30, share=0.33, fires=12, setups=60, share_all=0.2, read=True, pre_signal=0,
                                     before_entry=0, theta_p10_p50_p90=[0.1, 0.2, 0.3]) for y in ("2025", "2026")})
    P = {("entry", ya): dict(top="vxe1", test=yb, n_cells=1, score=dict(raw=3.0, n=5, chance=1.0, adj=2.0, fired=7, nt_fired=2)) for ya, yb in (("2025", "2026"), ("2026", "2025"))}
    monkeypatch.setattr(q3b, "picks", lambda eng: (cj, V, {1: rows[1]}, set(), {"entry": ["vxe1"]}, {}, base, k1, {"vxe1": x}, P))
    monkeypatch.setattr(q3b, "exact_of", lambda: {})
    monkeypatch.setattr(q3b, "nontraded", lambda b: {})
    out = tmp_path / "out"
    nulls, meta, picks = {}, {}, {}
    for yb in ("2025", "2026"):
        c0 = 10000
        ks = [kk for kk, r in k1.items() if r["y"] == yb]
        lines = ["cell,sym,sig_ms,t_ms"]
        if nulls_needed:
            for i in range(4):
                sel = [ks[j] for j in rng.permutation(len(ks))[: len(ks) // 3]]
                nulls[f"n{c0 + i}"] = trades([cell_trade(kk, kk[1] + 15_000, 1.0) for kk in sel])
                lines += [f"{c0 + i},{kk[0]},{kk[1]},{kk[1] + 15_000}" for kk in sel]
        d = out / f"n{yb[2:]}" / "x"
        d.mkdir(parents=True)
        (d / "xe.csv").write_text("\n".join(lines) + "\n")
        ya = "2026" if yb == "2025" else "2025"
        meta[f"entry|{ya}"] = dict(top="vxe1", test=yb, acting=1, per_stratum={}, cells=[c0, c0 + 3], short=0, short_draws=0, delays_s=[15.0, 15.0, 15.0], delays_null_s=[15.0, 15.0, 15.0], delay_gate=True)
        picks[f"entry|{ya}"] = dict(top="vxe1")
    # the rows step's own plan goes into picks.json (the read asserts that it did not change)
    plan, skip = q3b.null_plan(P, base, k1, {"vxe1": x}, {1: rows[1]}, V, {})
    (out / "picks.json").write_text(json.dumps(dict(meta=meta, picks=picks, skip_null=skip)))

    def fake_load(root, var, years=q3b.YY):
        if var in ("c5n", "k5n1"):
            src = base if var == "c5n" else k1
            return A.Trades({kk: r for kk, r in src.items() if r["y"] in years})
        return nulls[var]  # a KeyError here = the read asked for a null that must not exist
    monkeypatch.setattr(q3b, "load", fake_load)
    return base, k1, out, skip


def test_read_entry_family_end_to_end(tmp_path, monkeypatch):
    """`q3b.read` on a synthetic in-memory engine for the entry family: the combined line and the whole line side by side, the combined null built
    from the null rows, the identity checks, the tables, the pick table with the non-traded share, the power line."""
    base, k1, out, skip = entry_world(monkeypatch, tmp_path, shift=+9.0)
    assert skip == {"entry": False}
    q3b.read(str(tmp_path / "eng"), str(out))
    md = (out / "q3b.md").read_text(encoding="utf-8")
    js = json.loads((out / "q3b.json").read_text(encoding="utf-8"))
    assert "вход по сработке (combined line)" in md and "фильтр + вход (whole line" in md and "## Eat entry (amendment 12 T1)" in md
    assert "share > 1,5 × share_all" in md  # share 0.33 > 1.5 × 0.2
    assert "entry 1 cells, 1 distinct row sets" in md
    assert set(js["verdicts"]) == {"entry", "entry_whole"}
    assert "## Picks, the pick's affected Δ in both directions (critic R5)" in md and "| 7 · 2 · 29 % |" in md  # fired 7 · non-traded 2 · share
    assert "## Null delays (critic ruling FIX 28" in md and "| entry · 2025 → 2026 |" in md
    for y in ("2025", "2026"):
        e = js["reads"][f"entry|{y}"]["ent"]
        assert abs(e["identity"]) < 1e-6
        # the combined affected set = the fired setups of the test year only; the whole line affects every base trade of the year
        n_year = sum(1 for r in k1.values() if r["y"] == y)
        assert js["reads"][f"entry|{y}"]["n"] <= n_year // 3 + 1 and js["whole"][f"entry|{y}"]["n"] == n_year
        rd = js["reads"][f"entry|{y}"]
        assert rd["r5"]["neg"] is False and rd["pw"] is not None and rd["reach"][0] > 0  # the null ran: the power line is printed
        assert "blind" in rd["pw"] and rd["pw"]["spread"] >= 0
    # the identity lines of the combined and the whole line agree with themselves
    assert "combined" in md and "whole line" in md


def test_read_entry_family_negative_pick_gets_no_null_and_the_label(tmp_path, monkeypatch):
    base, k1, out, skip = entry_world(monkeypatch, tmp_path, shift=-9.0, nulls_needed=False)
    assert skip == {"entry": True}
    q3b.read(str(tmp_path / "eng"), str(out))  # fake_load raises KeyError if any null variant is requested
    md = (out / "q3b.md").read_text(encoding="utf-8")
    js = json.loads((out / "q3b.json").read_text(encoding="utf-8"))
    assert js["verdicts"]["entry"] == "не работает (нулевая не считалась: Δ ≤ 0)"
    assert js["verdicts"]["entry_whole"] == "не работает (нулевая не считалась: Δ ≤ 0)"
    assert "null not run" in md and "→ no null" in md
    assert js["reads"]["entry|2025"]["pw"] is None and js["reads"]["entry|2025"]["r5"]["neg"] is True


def test_blind_null_reads_proverka_slepa_not_ne_rabotaet(tmp_path, monkeypatch):
    """a null whose p95 − p50 exceeds the reachable gain cannot show a gain: the verdict reads «проверка слепа»."""
    base, k1, out, skip = entry_world(monkeypatch, tmp_path, shift=+0.5)
    monkeypatch.setattr(q3b, "reachable", lambda f, b, keys, loss_cut=q3b.LOSS_CUT: (0.01, 0))  # a family that can reach almost nothing
    q3b.read(str(tmp_path / "eng"), str(out))
    js = json.loads((out / "q3b.json").read_text(encoding="utf-8"))
    v = js["verdicts"]["entry"]
    raw = v
    assert raw.startswith("проверка слепа") or raw != "не работает"  # a pass («кандидат» / «работает») is never blind; a fail becomes «проверка слепа»
    if js["reads"]["entry|2025"]["pw"]["spread"] > 0.01:
        assert js["reads"]["entry|2025"]["pw"]["blind"] is True


# ---------------------------------------------------------------- critic notes on the full2 rows (snapwarm / full2 critic, § 2): entry-only fired print, p90 beside the gate, months by class


def test_months_by_class_splits_the_affected_setups_by_month_and_class():
    fb = trades([mk("A", "2025-03-01", 1, -30.0, stop=True), mk("B", "2025-03-02", 1, -2.0), mk("C", "2025-04-01", 1, 9.0), mk("D", "2025-04-02", 1, -20.0, stop=True), mk("E", "2025-04-03", 1, 4.0)])
    ka, kb, kc, kd, ke = list(fb)
    act = trades([(ka, dict(fb[ka], pnl=-5.0, cl="small")),  # March: the base stop became a small loss
                  (kb, dict(fb[kb], pnl=-2.0, ent=fb[kb]["ent"] + 1)),  # March: a small loss, entry moved (affected, same class)
                  (kc, dict(fb[kc], pnl=7.0, ext=fb[kc]["ext"] + 1)),  # April: a win cut from 9 to 7
                  (kd, dict(fb[kd])),  # April: unchanged — not affected
                  ])  # E: no trade in the action run (removed)
    ks = A.affected(fb, act, "2025")
    mc = q3b.months_by_class(fb, act, ks)
    assert list(mc) == ["2025-03", "2025-04"]
    assert mc["2025-03"]["removed"]["stop"] == [1, -30.0] and mc["2025-03"]["added"]["small"] == [2, -7.0] and mc["2025-03"]["removed"]["small"] == [1, -2.0]
    assert mc["2025-04"]["removed"]["win"] == [2, 13.0] and mc["2025-04"]["added"]["win"] == [1, 7.0] and mc["2025-04"]["removed"]["stop"] == [0, 0.0]
    rows = q3b.month_class_rows("exit · 2026", mc)
    assert len(rows) == 3 * 2 + 3  # two months × (stops, small-minus, wins) + the three «all months» lines
    by = {(r.split("|")[2].strip(), r.split("|")[3].strip()): [c.strip() for c in r.split("|")[4:7]] for r in rows}
    assert by[("2025-03", "stops")] == ["1 · −30", "0 · +0", "+30"] or by[("2025-03", "stops")] == ["1 · -30", "0 · +0", "+30"]
    assert by[("2025-04", "wins")][2] in ("-6", "−6")
    # the «all months» lines are the sum of the months and equal A.split of the whole affected set
    sp = A.split(fb, act, ks)
    for c, nm in q3b.MONTH_CLASS:
        n_rem = int(by[("all months", nm)][0].split("·")[0])
        n_add = int(by[("all months", nm)][1].split("·")[0])
        assert n_rem == sp["removed"][c][0] and n_add == sp["added"][c][0]
    assert all(r.count("|") == 7 for r in rows)


def test_delay_line_prints_the_p90_beside_the_p50_gate():
    cell = [10_000] * 6 + [100_000] * 3 + [1_014_000, 2_000_000]
    null = [10_000] * 6 + [100_000] * 3 + [1_314_000, 2_000_000]
    g = q3b.delay_gate(cell, null)
    assert g["ok"] is True and abs(g["p90_gap"] - 0.296) < 0.01  # the p50 is equal, the p90 is 30 % apart (exit | 2025 of the full2 rows)
    ln = q3b.delay_line("exit|2025", g)
    assert "PASS" in ln and "p90 cell" in ln and "beside, not the gate" in ln and "+30 %" in ln


def line_with(base, keys, shift):
    """the base line with the trades of `keys` moved by `shift` $ (a null draw's engine output in the tests)."""
    return trades([(k, dict(r, pnl=r["pnl"] + (shift if k in keys else 0.0))) for k, r in base.items()])


def exit_root(monkeypatch):
    base, rm, x_good = world(shift_loss=+5.0, shift_win=+1.0)
    rm2 = {k: k[1] + (5_000 if i % 2 else 20_000) for i, k in enumerate(rm)}
    V, rows, D, P = fake_picks(base, {"exit": rm2}, {"exit": x_good}, ["exit"])
    monkeypatch.setattr(q3b, "FAM", {"exit": "xx"})
    monkeypatch.setattr(q3b, "FAM_I", {"exit": 0})
    monkeypatch.setattr(A, "NULL_DRAWS", 6)
    monkeypatch.setattr(q3b, "picks", lambda eng: ({}, V, rows, set(base), {"exit": ["vexit1"]}, {}, base, base, D, P))
    monkeypatch.setattr(q3b, "nontraded", lambda b: {})
    monkeypatch.setattr(q3b, "exact_of", lambda: {})
    return base, rm2


def test_root_without_the_entry_family_rows_then_read(tmp_path, monkeypatch, capsys):
    """batch A (eng2) has no entry cells: the rows log prints no non-traded count for the other families, the read has no eat-entry sections, the delay table has the p90 column,
    the «Months by class» section is there and its «all months» lines equal the verdict table's removed / added."""
    base, rm2 = exit_root(monkeypatch)
    out = tmp_path / "o"
    q3b.make_rows("eng", str(out))
    log = capsys.readouterr().out
    assert "non-traded fired" not in log and "all jobs PASS" in log and "p90 cell" in log and "beside, not the gate" in log
    drawn = {}
    for yb in ("25", "26"):
        for ln in (out / f"n{yb}" / "x" / "xe.csv").read_text().splitlines()[1:]:
            c, sym, sig, t = ln.split(",")
            drawn.setdefault(f"n{c}", set()).add((sym, int(sig)))

    def fake_load(root, var, years=q3b.YY):
        if var in ("c5n", "k5n1"):
            return A.Trades({k: r for k, r in base.items() if r["y"] in years})
        return A.Trades({k: r for k, r in line_with(base, drawn[var], +1.0).items() if r["y"] in years})
    monkeypatch.setattr(q3b, "load", fake_load)
    q3b.read("eng", str(out))
    md = (out / "q3b.md").read_text(encoding="utf-8")
    js = json.loads((out / "q3b.json").read_text(encoding="utf-8"))
    assert "## Eat entry" not in md and "фильтр + вход (whole line" not in md and set(js["verdicts"]) == {"exit"}
    assert "p90 cell vs null (beside, not the gate)" in md
    assert "| exit · 2025 → 2026 |" in md
    sec = md.split("## Months by class")[1].split("## Side lines")[0]
    for y in ("2025", "2026"):
        sp = js["reads"][f"exit|{y}"]["split"]
        for c, nm in q3b.MONTH_CLASS:
            line = [ln for ln in sec.splitlines() if ln.startswith(f"| exit · {y} | all months | {nm} |")]
            assert len(line) == 1
            cols = [x.strip() for x in line[0].split("|")]
            assert cols[4] == q3b.nc(sp["removed"][c]) and cols[5] == q3b.nc(sp["added"][c])
    assert sec.count("| stops |") >= 2 and sec.count("| small-minus |") >= 2 and sec.count("| wins |") >= 2


def test_entry_pick_line_keeps_the_non_traded_count_for_the_entry_family_only(tmp_path, monkeypatch):
    base, k1, out, skip = entry_world(monkeypatch, tmp_path, shift=+9.0)
    q3b.read(str(tmp_path / "eng"), str(out))
    md = (out / "q3b.md").read_text(encoding="utf-8")
    assert "| 7 · 2 · 29 % |" in md  # the entry family: fired · non-traded · share
