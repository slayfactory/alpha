"""TK-1125 coin_mode.py: the trailing column at a fill and the fast first-come cap (run on srv: PYTHONPATH=<code dir> pytest -q test_coin_mode.py)."""
import numpy as np

import coin_mode as cm
import critic_pass5 as cr


def test_trail_count_and_exposure():
    d0 = cm.day_start_ms(0)
    Fsym = np.array(["A", "A", "A", "B"])
    Fti = np.array([d0 + 3.6e6, d0 + cm.DAY + 7.2e6, d0 + 2 * cm.DAY + 1.08e7, d0 + 2 * cm.DAY + 2e6])
    o = np.argsort(Fti)
    Fsym, Fti = Fsym[o], Fti[o]
    CDsym = np.array(["A", "A", "A", "B"])
    CDday = np.array([0, 1, 2, 2])
    cnt, exp = cm.trail(Fsym, Fti, CDsym, CDday, Fsym, Fti, 30)
    a = Fsym == "A"
    assert cnt[a].tolist() == [0, 1, 2]                                   # the fills of the coin before the fill, itself excluded
    assert abs(exp[a][2] - (2 + 3 / 24)) < 1e-9                           # two whole coin-days and 3 h of the day of the fill
    assert cnt[Fsym == "B"].tolist() == [0] and abs(exp[Fsym == "B"][0] - 2e6 / cm.DAY) < 1e-9
    cnt2, _ = cm.trail(Fsym, Fti, CDsym, CDday, Fsym, Fti, 2)             # L = 2 days: the third fill of A sees the second one (a day and 1 h earlier) but not the first (2 days and 2 h earlier)
    assert cnt2[a].tolist() == [0, 1, 1]


def test_trail_cuts_the_fill_8_ms_before():
    d0 = cm.day_start_ms(0)
    Fsym = np.array(["A", "A"])
    Fti = np.array([d0 + 1000.0, d0 + 1005.0])                            # 5 ms apart: the earlier fill is not yet known
    cnt, _ = cm.trail(Fsym, Fti, np.array(["A"]), np.array([0]), Fsym, Fti, 30)
    assert cnt.tolist() == [0, 0]


def test_cap_fast_equals_cap_admit():
    rnd = np.random.default_rng(5)
    ti = np.sort(rnd.uniform(0, 1e7, 800))
    xt = ti + rnd.uniform(1e3, 3e6, 800)
    for K in (1, 3, 10, 25):
        assert (cm.cap_fast(ti, xt, K, 8.0) == cr.cap_admit(ti, xt, K, 8.0)).all()
