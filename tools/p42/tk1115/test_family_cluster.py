"""TK-1117 proof v3: the clustered noise feature of `family_calib.sh NOISE=cluster` (one value per coin-day) and the numbers of `family_cluster_stats.py` on synthetic ledgers."""
import math
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402
import family_cluster_stats as S  # noqa: E402
import idea_lib as L  # noqa: E402
from test_family import D, rec  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
DAY = 86400000


def cluster_feature(name="noise_cc1n001", seed=1501):
    """The feature code exactly as `family_calib.sh` writes it (the heredoc of the cluster branch, its two shell fields filled in)."""
    sh = open(os.path.join(HERE, "family_calib.sh"), encoding="utf-8").read().replace("\r\n", "\n")
    m = re.search(r'if \[ "\$NOISE" = cluster \]; then\n\s+cat > "\$OUT/noise/\$n\.py" <<PY\n(.*?)\nPY\n', sh, re.S)
    assert m, "the cluster heredoc is not in family_calib.sh"
    code = m.group(1).replace("$((f * 1000 + i + 500))", str(seed)).replace("$n", name)
    ns: dict = {}
    exec(compile(code, "feature_cluster.py", "exec"), ns)
    return ns["feature"], name


def window(n_days=6, coins=("AAAUSDT", "BBBUSDT", "CCCUSDT"), per=7, window="w1", t0=1_700_000_000_000):
    """Signals: every coin has `per` signals on every day, at different times of the day."""
    sym, sig = [], []
    for d in range(n_days):
        for c in coins:
            for j in range(per):
                sym.append(c)
                sig.append(d * DAY + j * 3_000_000 + 12345)
    order = np.argsort(np.array(sig), kind="stable")
    sym = np.array(sym)[order]
    sig = np.array(sig, dtype=np.int64)[order]
    return L.Win(window, t0 - t0 % DAY, sym, sig, {})


def test_the_value_is_constant_per_coin_and_day_and_differs_between_them():
    feat, name = cluster_feature()
    w = window()
    v = feat(w)[name]
    day = w.sig_epoch_ms // DAY
    keys = {}
    for s, d, x in zip(w.sym, day, v):
        keys.setdefault((s, int(d)), set()).add(float(x))
    assert all(len(vals) == 1 for vals in keys.values()), "a coin-day must carry one value"
    per_key = [next(iter(x)) for x in keys.values()]
    assert len(set(per_key)) == len(per_key), "two coin-days drew the same value"
    assert all(0.0 <= x < 1.0 for x in per_key)
    assert w.n == 6 * 3 * 7 and len(keys) == 18


def test_a_row_value_does_not_read_other_rows():
    feat, name = cluster_feature()
    w = window()
    full = feat(w)[name]
    k = w.n // 2
    part = feat(w.take(np.arange(k)))[name]
    assert np.array_equal(full[:k], part), "the value of a row changed when the later rows were cut away"


def test_two_features_are_independent_and_uniform():
    f1, n1 = cluster_feature("noise_cc1n001", 1501)
    f2, n2 = cluster_feature("noise_cc1n002", 1502)
    w = window(n_days=200, coins=tuple(f"C{i:03d}USDT" for i in range(40)), per=1)
    a, b = f1(w)[n1], f2(w)[n2]
    assert abs(np.corrcoef(a, b)[0, 1]) < 0.05
    assert abs(a.mean() - 0.5) < 0.02 and abs(b.mean() - 0.5) < 0.02
    assert abs(a.std() - math.sqrt(1 / 12)) < 0.02


def test_the_same_coin_day_in_two_windows_has_the_same_value():
    feat, name = cluster_feature()
    a, b = window(window="w1"), window(window="w2")
    assert np.array_equal(feat(a)[name], feat(b)[name])


def test_clopper_pearson_known_values():
    lo, hi = S.cp_ci(0, 57)
    assert lo == 0.0 and abs(hi - (1 - 0.025 ** (1 / 57))) < 1e-6
    lo, hi = S.cp_ci(5, 100)
    assert abs(lo - 0.0164) < 5e-4 and abs(hi - 0.1128) < 5e-4
    lo, hi = S.cp_ci(57, 57)
    assert hi == 1.0 and abs(lo - 0.025 ** (1 / 57)) < 1e-6


def family(n, real_scale, seed=3, family_name="calib-c1"):
    """n noise features of 6 judged cells each (the real best z is the max of 6): independent null draws (z units), the real value `real_scale` times a standard normal (1 = the null is right; 2 = the real statistic clusters and is twice as wide)."""
    g = np.random.default_rng(seed)
    out = []
    for i in range(n):
        out.append(rec(f"noise_cc1n{i:03d}", f"{i + 1:08x}", real_scale * g.standard_normal(6), g.standard_normal((6, D)), family=family_name, cells=6))
    return out


def stats_of(recs, ks=(5, 20, 57)):
    names, tr, tm, rep = S.pool(recs, "noise_")
    return S.describe_pool("t", rep, tr, tm, "noise_", list(ks))


def test_a_right_null_gives_about_five_percent_and_a_wide_real_statistic_gives_far_more():
    ok = stats_of(family(57, 1.0))
    bad = stats_of(family(57, 2.0))
    assert abs(ok["mean_pairwise_corr_of_T_draws"]) < 0.05
    # the per-feature tail: 5 % expected; the CI of 57 features is wide, so the right null must contain 5 % and the doubled one must not
    lo, hi = ok["p_feature_le_0.05"]["ci95"]
    assert lo <= 0.05 <= hi
    assert bad["p_feature_le_0.05"]["share"] > 0.15
    assert bad["p_feature_le_0.05"]["ci95"][0] > 0.05
    # the false family rate by the tail of all 57 real values: the doubled real statistic is far above 5 % at every K, the right null is not
    for k in ("5", "20", "57"):
        assert bad["K"][k]["tail"]["false_family_rate_ci95"][0] > 0.05
        assert bad["K"][k]["tail"]["false_family_rate"] > ok["K"][k]["tail"]["false_family_rate"]
    assert ok["K"]["5"]["tail"]["false_family_rate_ci95"][0] <= 0.05
    # the disjoint families: 57 // 5 = 11, 57 // 20 = 2, 57 // 57 = 1
    assert [ok["K"][k]["disjoint"]["families"] for k in ("5", "20", "57")] == [11, 2, 1]
    assert bad["K"]["5"]["disjoint"]["share_mean_over_500_cuts"] > 0.4


def test_the_tail_cutoff_is_the_95th_percentile_of_the_null_max():
    rng = np.random.default_rng(0)
    t_mat = np.random.default_rng(5).standard_normal((57, 400))
    c = S.null_max_cutoff(t_mat, 20, rng)
    # the 95th percentile of the max of 20 standard normals: Phi^-1(0.95^(1/20)) = 2.8 (0.05 over 20)
    assert 2.6 < c < 3.1


def test_the_scale_model_sees_a_doubled_real_statistic_and_stays_near_one_for_a_right_null():
    ok = stats_of(family(57, 1.0))
    bad = stats_of(family(57, 2.0))
    assert ok["K"]["20"]["scale_model"]["spread_matched"]["lambda_ci95"][0] < 1.0 < ok["K"]["20"]["scale_model"]["spread_matched"]["lambda_ci95"][1] + 0.1
    assert 1.5 < bad["K"]["20"]["scale_model"]["spread_matched"]["lambda"]
    assert bad["K"]["57"]["scale_model"]["spread_matched"]["false_family_rate"] > 0.3 > ok["K"]["57"]["scale_model"]["spread_matched"]["false_family_rate"]

