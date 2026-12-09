"""TK-968 P-3 (amendment 11b): the two pure steps of the two-pass null of `q3c.py` — the pass-1 candidate count and the pass-2 selection of the first N_m effective candidates.
  python -m pytest tools/p42/tk968/test_q3c.py"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import q3c  # noqa: E402


def test_candidate_count_from_the_effective_share():
    # N = 5, p = 1 / 3: ceil((5 + 3 sqrt 5 + 2) / (1 / 3)) = ceil(41.12) = 42; the eligible pool caps it
    assert q3c.n_candidates(5, 1 / 3, 100) == 42
    assert q3c.n_candidates(5, 1 / 3, 20) == 20
    # a certain effect (p = 1): N + 3 sqrt N + 2 candidates
    assert q3c.n_candidates(4, 1.0, 100) == 12
    # a share of 0 (nothing was effective in the grid): the whole pool, never a division by zero
    assert q3c.n_candidates(3, 0.0, 17) == 17
    # nothing needed — nothing drawn
    assert q3c.n_candidates(0, 0.4, 50) == 0


def test_the_draw_is_the_first_effective_candidates_per_month_in_draw_order():
    cands = [(("A", 1), "m1", 10), (("B", 2), "m1", 11), (("C", 3), "m2", 12), (("D", 4), "m1", 13), (("E", 5), "m2", 14), (("F", 6), "m1", 15)]
    eff = {("B", 2): True, ("C", 3): False, ("D", 4): True, ("E", 5): True, ("F", 6): True}
    chosen, short = q3c.select_draw(cands, eff, {"m1": 2, "m2": 1})
    assert chosen == [(("B", 2), 11), (("D", 4), 13), (("E", 5), 14)]  # A is not effective; F comes after the two m1 draws; C is not effective, E is the first m2
    assert not short
    # a month with fewer effective candidates than needed → short
    chosen, short = q3c.select_draw(cands, eff, {"m1": 4, "m2": 1})
    assert [k for k, _ in chosen] == [("B", 2), ("D", 4), ("E", 5), ("F", 6)]
    assert short
    # nothing needed: nothing chosen, not short
    assert q3c.select_draw(cands, eff, {}) == ([], False)
