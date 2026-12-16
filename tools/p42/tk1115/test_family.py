"""TK-1117 part W: the family ledger and the family-wide null (`family.py`) on synthetic draws with a known truth. The engine's draws are checked on srv by `family_proof.sh`."""
import json
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402

D = 400


def rec(col, code, real_z, null_z, *, family="fam", set_key="s1", seed=1112, mode="mask", run_key=None, scale=1.0, shift=100.0, cells=1, ts="t"):
    """A run record with `cells` judged cells of one column. The draws of the cell are `null_z` (z units, [cells, D]) scaled and shifted into scores, the real score from `real_z`."""
    null_z = np.asarray(null_z, dtype=np.float64).reshape(cells, -1)
    # z is defined by the cell's own draws: build the score so that the real is exactly `real_z` standard deviations above the mean of the draws
    sd = null_z.std(axis=1, ddof=1)
    mu = null_z.mean(axis=1)
    scores = shift + scale * null_z
    real = shift + scale * (mu + np.atleast_1d(real_z) * sd)
    meta = [{"col": col, "op": "lo", "q": 25, "entry": f"{col}_ge25", "id": i, "label": "ok", "need": 5, "pool": 50} for i in range(cells)]
    return F.make_run_record(
        family=family, ts=ts, tag=f"{col}_{code}", set_name="u16", set_key=set_key, code_sha256=code, feature_file=f"{col}.py", mode=mode, run_key=run_key or F.sha_text(col, code, set_key)[:16],
        windows=["y08"], held=["fwd"], columns=[col], screened={"columns": 1, "entries": 6, "variants": 6 * 10368}, null={"kind": "sample", "taken": cells}, seed=seed, draws=D,
        cells=meta, real=real, draw_scores=scores)


def noise_family(k, seed=7, rho=0.0):
    """K features whose draws share a component of weight `rho` (rho = 0: independent streams per feature, as the engine draws since the TK-1117 fix; rho > 0: ONE stream shared by all features, as it drew before) and
    whose real value is one more draw of the same law: the global null. The real values of two features are independent in both cases (two features' real data do not move together)."""
    g = np.random.default_rng(seed)
    common = g.standard_normal(D)
    recs = []
    for i in range(k):
        z = np.sqrt(rho) * common + np.sqrt(1 - rho) * g.standard_normal(D)
        real = np.sqrt(rho) * g.standard_normal() + np.sqrt(1 - rho) * g.standard_normal()
        recs.append(rec(f"n{i:03d}", f"{i:08x}", real, z))
    return recs


def test_set_key_ignores_the_native_columns_and_the_order():
    a = "y08 rk1 86 pre_atr1m_bps,pre_flow15_kusd\ny09 rk2 90 pre_atr1m_bps\n"
    b = "y09 rk2 90 other\ny08 rk1 86 x,y,z\n"
    assert F.set_key_of(a) == F.set_key_of(b)
    assert F.set_key_of(a) != F.set_key_of("y08 rk1 87 a\ny09 rk2 90 a\n")


def test_float32_round_trip_and_the_record_is_byte_stable():
    a = np.random.default_rng(1).standard_normal((3, 400)) * 7 + 100
    s = F.enc_f32(a)
    b = F.dec_f32(s, (3, 400))
    assert np.array_equal(b, a.astype(np.float32).astype(np.float64))
    r1, r2 = noise_family(3)[0], noise_family(3)[0]
    assert F.line_of(r1) == F.line_of(r2)
    assert F.line_of(r1).startswith('{"family":"fam",')


def test_ledger_append_read_skips_other_families_without_parsing_them(tmp_path):
    p = str(tmp_path / "led.jsonl")
    F.append_record(p, rec("a", "1", 1.0, np.random.default_rng(1).standard_normal(D), family="one"))
    with open(p, "a", encoding="utf-8") as f:
        f.write('{"family":"two",THIS IS NOT JSON\n')  # a broken line of another family must not stop the reader of `one`
    F.append_record(p, rec("b", "2", 1.0, np.random.default_rng(2).standard_normal(D), family="one"))
    got = F.read_records(p, "one")
    assert [r["columns"] for r in got] == [["a"], ["b"]]
    assert F.read_records(p, "none") == [] and F.read_records(str(tmp_path / "absent"), "one") == []
    with pytest.raises(json.JSONDecodeError):
        F.read_records(p, "two")  # its own family is read, and its own breakage is loud


def test_judged_cells_map_the_engine_file_to_columns():
    dj = {"draws": 3, "cells": [{"variant_id": 7, "action": "mask en=x_ge25", "real_score": 111.5, "label": "ok", "need": 4, "pool": 30, "draw_scores": [1.0, 2.0, 3.0]}]}
    meta, real, d = F.judged_cells(dj, {"x_ge25": {"col": "x", "op": "lo", "q": 25}})
    assert meta[0]["col"] == "x" and meta[0]["op"] == "lo" and real.tolist() == [111.5] and d.shape == (1, 3)
    with pytest.raises(F.FamilyError):
        F.judged_cells(dj, {})  # an entry the plan does not know
    dj["cells"][0]["action"] = "rule r ← timer t"
    with pytest.raises(F.FamilyError):
        F.judged_cells(dj, {"x_ge25": {"col": "x"}})
    dj["cells"][0]["action"] = "mask en=x_ge25"
    dj["cells"][0]["draw_scores"] = [1.0]
    with pytest.raises(F.FamilyError):
        F.judged_cells(dj, {"x_ge25": {"col": "x"}})


def test_one_feature_family_p_equals_feature_p():
    z = np.random.default_rng(3).standard_normal(D)
    r = F.family_null([rec("a", "1", 2.0, z)])
    f = r["features"][0]
    assert r["K"] == 1 and r["ok"] and f["p_family"] == f["p_feature"]
    assert f["p_feature"] == pytest.approx((1 + int((z >= z.mean() + 2.0 * z.std(ddof=1)).sum())) / (D + 1))


def test_the_family_p_is_never_below_the_feature_p_and_grows_with_k():
    recs = noise_family(60)
    rep = F.family_null(recs)
    assert rep["K"] == 60 and rep["K_in_max"] == 60 and rep["draws"] == D and rep["seed"] == 1112
    for f in rep["features"]:
        assert f["p_family"] >= f["p_feature"]
    pf = np.array([f["p_feature"] for f in rep["features"]])
    pg = np.array([f["p_family"] for f in rep["features"]])
    assert np.median(pg) > np.median(pf)
    small = F.family_null(recs[:5])
    # the same feature in a bigger family is judged against a larger maximum
    a = {f["col"]: f["p_family"] for f in small["features"]}
    b = {f["col"]: f["p_family"] for f in rep["features"]}
    assert all(b[c] >= a[c] - 1e-12 for c in a)


def test_noise_features_p_feature_is_uniform_and_the_family_min_p_is_calibrated():
    """Global null: every real value is one more draw of its own law. p_feature is uniform; the family-adjusted p is a max-T p: it controls the chance that ANY feature of the family looks good, which is checked
    by taking each draw in turn as the 'real' vector and asking how often the smallest adjusted p is <= alpha (it is ~alpha by exchangeability)."""
    ps = []
    for fam in range(8):
        rep = F.family_null(noise_family(60, seed=100 + fam))
        ps += [f["p_feature"] for f in rep["features"]]
    ps = np.array(ps)
    assert len(ps) == 480
    hist = np.histogram(ps, bins=5, range=(0, 1))[0]
    assert hist.min() > 480 / 5 * 0.7 and hist.max() < 480 / 5 * 1.3, hist
    assert 0.44 < ps.mean() < 0.56
    # pseudo-real: draw j of the 60 features as the real vector, the others as the null (leave one out). This compares the null with ITSELF: it holds for a shared stream too and is no proof of calibration
    # (see the two tests below for the check against independent real values)
    rep = F.family_null(noise_family(60, seed=300), matrix=True)
    share = F.fwer_leave_one_out(rep["T_matrix"], 0.05, step=2)
    assert 0.02 < share < 0.09, share
    assert rep["T_matrix"].shape == (60, D) and rep["T_real"].shape == (60,)


def min_p_share(k, n_fam, rho, seed0):
    """The share of pure-noise families (real values independent of the null draws and of each other) whose smallest family p is <= 0.05, and the family reports."""
    hits, reps = 0, []
    for i in range(n_fam):
        rep = F.family_null(noise_family(k, seed=seed0 + i, rho=rho))
        reps.append(rep)
        hits += int(min(f["p_family"] for f in rep["features"]) <= 0.05)
    return hits / n_fam, reps


def test_independent_draws_give_a_false_family_p_near_five_percent_and_no_warning():
    """The calibration against independent real values, not the null against itself: with a stream per feature, 5 % of the noise families (K = 20) have a feature at p family <= 0.05 (a 95 % band for 240
    families is 2.6–8.2 %, here 1.5–10 %) and the dependence check stays quiet."""
    share, reps = min_p_share(20, 240, 0.0, 5000)
    assert 0.015 < share < 0.10, share
    assert all(r["dependence"]["ok"] for r in reps), [round(r["dependence"]["mean_corr"], 3) for r in reps if not r["dependence"]["ok"]]
    assert max(abs(r["dependence"]["mean_corr"]) for r in reps) < 0.1
    assert not any("WARNING calibration" in ln for ln in F.render(reps[0], None, "fam"))


def test_one_shared_stream_makes_the_family_null_too_low_and_the_check_warns():
    """The finding of the verifier: draws shared by the features (correlation ~0.88, K = 40: the verifier measured 42 %) lower the max-T null, the real values are independent, the false family p <= 0.05 is several times 5 %, and the answer says so."""
    share, reps = min_p_share(40, 120, 0.88, 7000)
    assert share > 0.25, share
    assert all(not r["dependence"]["ok"] for r in reps)
    assert 0.75 < np.mean([r["dependence"]["mean_corr"] for r in reps]) < 0.95
    ind = F.family_null(noise_family(40, seed=7000, rho=0.0))
    sh = F.family_null(noise_family(40, seed=7000, rho=0.88))
    assert np.quantile(sh["max_null"], 0.95) < np.quantile(ind["max_null"], 0.95) - 0.3
    lines = F.render(sh, None, "fam")
    assert sum("WARNING calibration" in ln for ln in lines) == 1 and "too LOW" in " ".join(lines)


def test_a_planted_signal_survives_the_family():
    recs = noise_family(60, seed=21)
    g = np.random.default_rng(5)
    recs.append(rec("planted", "ffffffff", 7.5, np.sqrt(0.3) * np.random.default_rng(21).standard_normal(D) + np.sqrt(0.7) * g.standard_normal(D)))
    rep = F.family_null(recs)
    by = {f["col"]: f for f in rep["features"]}
    assert rep["K"] == 61
    assert by["planted"]["p_family"] == pytest.approx(1 / (D + 1)) and by["planted"]["p_feature"] == pytest.approx(1 / (D + 1))
    # the noise features keep what chance gives them (the smallest adjusted p of 60 noise features is below 0.05 one family in twenty), never the planted signal's place
    assert min(f["p_family"] for c, f in by.items() if c != "planted") > by["planted"]["p_family"]
    assert sum(f["p_family"] <= 0.05 for c, f in by.items() if c != "planted") <= 2


def test_order_of_the_lines_and_a_rerun_do_not_change_the_report():
    recs = noise_family(20, seed=2)
    a = F.family_null(recs)
    b = F.family_null(list(reversed(recs)))
    c = F.family_null(recs + [dict(recs[3], ts="later")])  # the same run key twice: one run
    for x in (b, c):
        assert x["K"] == 20 and x["K_runs"] == 20
        assert [(f["col"], f["p_feature"], f["p_family"], f["T"]) for f in x["features"]] == [(f["col"], f["p_feature"], f["p_family"], f["T"]) for f in a["features"]]
    assert "\n".join(F.render(a, None, "fam")) == "\n".join(F.render(b, None, "fam"))


def test_a_saved_edit_is_a_new_feature_and_another_set_counts():
    z = np.random.default_rng(4).standard_normal(D)
    r1 = rec("a", "code1", 1.0, z, run_key="k1")
    r2 = rec("a", "code2", 1.0, z, run_key="k2")  # the same column, edited code
    r3 = rec("a", "code1", 1.0, z, run_key="k3", set_key="s2")  # the same code on another signal set
    r4 = rec("a", "code1", 2.0, z, run_key="k4")  # the same feature, another threshold plan: the feature's cells grow, K does not
    rep = F.family_null([r1, r2, r3, r4])
    assert (rep["K"], rep["K_sets"], rep["K_runs"]) == (3, 2, 4)
    f = next(x for x in rep["features"] if x["code"] == "code1" and x["set_key"] == "s1")
    assert f["cells"] == 2 and len(f["runs"]) == 2


def test_different_seeds_are_refused_not_mixed():
    z = np.random.default_rng(4).standard_normal(D)
    rep = F.family_null([rec("a", "1", 1.0, z, seed=1112), rec("b", "2", 1.0, z, seed=7)])
    assert not rep["ok"] and "seeds" in rep["why"] and rep["K"] == 2
    assert all(f["p_family"] is None for f in rep["features"]) if rep["features"] and "p_family" in rep["features"][0] else True
    txt = "\n".join(F.render(rep, None, "fam"))
    assert "не посчитано" in txt and "K = 2" in txt


def test_a_cell_with_no_spread_is_counted_but_not_in_the_max():
    z = np.random.default_rng(4).standard_normal(D)
    flat = rec("flat", "2", 0.0, np.zeros(D))
    flat["real"] = [100.0]
    rep = F.family_null([rec("a", "1", 1.0, z), flat])
    assert rep["K"] == 2 and rep["K_in_max"] == 1
    f = next(x for x in rep["features"] if x["col"] == "flat")
    assert f["usable"] == 0 and f["p_feature"] is None and f["T"] is None
    assert "counted but not judged" in "\n".join(F.render(rep, None, "fam"))


def test_fewer_draws_in_one_run_shorten_the_family_to_the_common_prefix():
    z = np.random.default_rng(4).standard_normal(D)
    short = rec("b", "2", 1.0, z)
    short["draws"] = 100
    short_a = np.asarray(F.dec_f32(short["draws_b64"], tuple(short["draws_shape"])))[:, :100]
    short["draws_shape"] = [1, 100]
    short["draws_b64"] = F.enc_f32(short_a)
    rep = F.family_null([rec("a", "1", 1.0, z), short])
    assert rep["draws"] == 100


def test_raw_statistic_is_available_and_the_p_of_a_single_feature_is_the_same():
    z = np.random.default_rng(4).standard_normal(D)
    r = rec("a", "1", 1.5, z, scale=3.0)
    assert F.family_null([r], "raw")["features"][0]["p_feature"] == F.family_null([r], "z")["features"][0]["p_feature"]


def test_weight_features_are_counted_and_carry_the_bonferroni_bound_only():
    z = np.random.default_rng(4).standard_normal(D)
    w = F.make_run_record(family="fam", ts="t", tag="w", set_name="u16", set_key="s1", code_sha256="w1", feature_file="w.py", mode="wt", run_key="wk", windows=["y08"], held=[], columns=["wt_calm"],
                          screened={"columns": 1, "entries": 21, "variants": 5}, null={"kind": "controls", "k": 19}, seed=None, draws=0, wt={"features": [{"col": "wt_calm", "p_ctrl": 0.05, "k": 19}]})
    rep = F.family_null([rec("a", "1", 1.0, z), w])
    f = next(x for x in rep["features"] if x["col"] == "wt_calm")
    assert rep["K"] == 2 and f["p_feature"] == 0.05 and f["p_family"] is None and f["bonferroni"] == pytest.approx(0.10)
    assert "Bonferroni only" in "\n".join(F.render(rep, None, "fam"))


def test_the_extra_wall_of_a_family_of_100_runs_is_under_a_second(tmp_path):
    import time
    p = str(tmp_path / "led.jsonl")
    for r in noise_family(100, seed=9):
        r2 = dict(r)
        # 24 judged cells per run as the lane writes them
        n = 24
        r2["cells"] = [dict(r["cells"][0], id=i) for i in range(n)]
        r2["real"] = r["real"] * n
        a = np.tile(F.dec_f32(r["draws_b64"], tuple(r["draws_shape"])), (n, 1)) + np.random.default_rng(1).standard_normal((n, D))
        r2["draws_shape"] = [n, D]
        r2["draws_b64"] = F.enc_f32(a)
        F.append_record(p, r2)
    t = time.perf_counter()
    recs = F.read_records(p, "fam")
    rep = F.family_null(recs)
    F.render(rep, None, "fam")
    wall = time.perf_counter() - t
    assert rep["K"] == 100 and wall < 1.0, wall


def test_best_rows_runs_are_flagged_lean():
    z = np.random.default_rng(4).standard_normal(D)
    r = rec("a", "1", 1.0, z)
    r["null"] = {"kind": "best_rows", "cells": 8}
    rep = F.family_null([r])
    assert rep["lean_runs"] == 1 and "LEAN" in "\n".join(F.render(rep, None, "fam"))
    assert F.family_null([rec("a", "1", 1.0, z)])["lean_runs"] == 0
