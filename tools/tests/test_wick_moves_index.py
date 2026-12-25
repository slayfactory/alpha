"""TK-1125: the older runs' index takes new `mfe` / `mae` and a new version, and nothing else of it moves."""
import json
import pathlib
import sys

import pytest

pytest.importorskip("numpy")
TK = pathlib.Path(__file__).resolve().parents[1] / "p42" / "tk1125"
sys.path[:0] = [str(TK), str(TK / "one-clock")]
from moves_books import dump, only_moves, patched  # noqa: E402

INDEX = {"v": 7, "note": "фитили", "cols": ["i", "sym", "pnl", "mfe", "mae"], "trades": [[1, "A", -0.1, 3.5, -2.0], [2, "B", 1e-7, 4.0, -1.0]],
         "episodes": {"cols": ["ep", "pnl"], "rows": [[0, -0.1]]}}


def test_only_the_two_moves_and_the_version_move():
    new = patched(INDEX, {2: (2.5, -1.5)}, 8)
    assert (new["v"], new["trades"]) == (8, [[1, "A", -0.1, 3.5, -2.0], [2, "B", 1e-7, 2.5, -1.5]])
    assert {k: v for k, v in new.items() if k not in ("v", "trades")} == {k: v for k, v in INDEX.items() if k not in ("v", "trades")}
    assert INDEX["trades"][1][3] == 4.0
    assert only_moves(dump(INDEX), dump(new))


def test_any_other_change_is_seen():
    other = json.loads(dump(patched(INDEX, {2: (2.5, -1.5)}, 8)))
    other["trades"][0][2] = -0.2
    assert not only_moves(dump(INDEX), dump(other))
