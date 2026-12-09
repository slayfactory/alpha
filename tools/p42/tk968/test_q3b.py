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


def test_read_entry_family_end_to_end(tmp_path, monkeypatch):
    """`q3b.read` on a synthetic in-memory engine for the entry family: the combined line and the whole line side by side, the combined null built
    from the null rows, the identity checks, the tables."""
    monkeypatch.setattr(q3b, "FAM", {"entry": "xe"})
    monkeypatch.setattr(q3b, "FAM_I", {"entry": 0})
    monkeypatch.setattr(A, "NULL_DRAWS", 4)
    rng = np.random.default_rng(7)
    items = []
    for y, mo in (("2025", range(8, 13)), ("2026", range(1, 6))):
        for m in mo:
            for i in range(6):
                items.append(mk(f"C{i}", f"{y}-{m:02d}-{i + 3:02d}", 1 + i, float(rng.normal(2, 20)), stop=bool(i == 0)))
    k1 = trades(items)
    base = trades([(kk, dict(r)) for kk, r in k1.items()])
    rows = {1: {}}
    xt = []
    for j, (kk, r) in enumerate(k1.items()):
        if j % 3 == 0:  # the cell fires every third setup, 20 s after the signal (inside the anchor's life)
            rows[1][kk] = kk[1] + 20_000
            xt.append(cell_trade(kk, rows[1][kk], float(rng.normal(3, 15))))
    x = trades(xt)
    V = {"vxe1": dict(cell=1, key="xe", fam="eat-causal", name="toy cell")}
    cj = dict(causal={f"1|{y}": dict(r=20, base_fired=10, base_trades=30, share=0.33, fires=12, setups=60, share_all=0.2, read=True, pre_signal=0,
                                     before_entry=0, theta_p10_p50_p90=[0.1, 0.2, 0.3]) for y in ("2025", "2026")})
    P = {("entry", "2025"): dict(top="vxe1", test="2026"), ("entry", "2026"): dict(top="vxe1", test="2025")}
    monkeypatch.setattr(q3b, "picks", lambda eng: (cj, V, {1: rows[1]}, set(), {"entry": ["vxe1"]}, {}, base, k1, {"vxe1": x}, P))
    monkeypatch.setattr(q3b, "exact_of", lambda: {})
    monkeypatch.setattr(q3b, "nontraded", lambda b: {})
    # the null: 4 draws per test year, each = a random third of the year's base trades, 15 s after the signal; engine outputs = a +1 $ trade each
    out = tmp_path / "out"
    nulls = {}
    meta, picks = {}, {}
    for yb in ("2025", "2026"):
        c0 = 10000
        ks = [kk for kk, r in k1.items() if r["y"] == yb]
        lines = ["cell,sym,sig_ms,t_ms"]
        for i in range(4):
            sel = [ks[j] for j in rng.permutation(len(ks))[: len(ks) // 3]]
            nulls[f"n{c0 + i}"] = trades([cell_trade(kk, kk[1] + 15_000, 1.0) for kk in sel])
            lines += [f"{c0 + i},{kk[0]},{kk[1]},{kk[1] + 15_000}" for kk in sel]
        d = out / f"n{yb[2:]}" / "x"
        d.mkdir(parents=True)
        (d / "xe.csv").write_text("\n".join(lines) + "\n")
        ya = "2026" if yb == "2025" else "2025"
        meta[f"entry|{ya}"] = dict(top="vxe1", test=yb, acting=1, per_stratum={}, cells=[c0, c0 + 3], short=0, short_draws=0, delays_s=[])
        picks[f"entry|{ya}"] = dict(top="vxe1")
    (out / "picks.json").write_text(json.dumps(dict(meta=meta, picks=picks)))

    def fake_load(root, var, years=q3b.YY):
        if var in ("c5n", "k5n1"):
            src = base if var == "c5n" else k1
            return A.Trades({kk: r for kk, r in src.items() if r["y"] in years})
        return nulls[var]
    monkeypatch.setattr(q3b, "load", fake_load)
    monkeypatch.setattr(A, "NULL_DRAWS", 4)
    q3b.read(str(tmp_path / "eng"), str(out))
    md = (out / "q3b.md").read_text(encoding="utf-8")
    js = json.loads((out / "q3b.json").read_text(encoding="utf-8"))
    assert "вход по сработке (combined line)" in md and "фильтр + вход (whole line" in md and "## Eat entry (amendment 12 T1)" in md
    assert "share > 1,5 × share_all" in md  # share 0.33 > 1.5 × 0.2
    assert "entry 1 cells, 1 distinct row sets" in md
    assert set(js["verdicts"]) == {"entry", "entry_whole"}
    for y in ("2025", "2026"):
        e = js["reads"][f"entry|{y}"]["ent"]
        assert abs(e["identity"]) < 1e-6
        # the combined affected set = the fired setups of the test year only; the whole line affects every base trade of the year
        n_year = sum(1 for r in k1.values() if r["y"] == y)
        assert js["reads"][f"entry|{y}"]["n"] <= n_year // 3 + 1 and js["whole"][f"entry|{y}"]["n"] == n_year
    # the identity lines of the combined and the whole line agree with themselves
    assert "combined" in md and "whole line" in md
