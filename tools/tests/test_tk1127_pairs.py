"""TK-1127 H-569: the alias of a contract in the pairs' name rule (`kb/task/TK-1127/upbit-past/pairs.py`)."""
import importlib.util
from pathlib import Path

PATH = Path(__file__).resolve().parents[2] / "kb" / "task" / "TK-1127" / "upbit-past" / "pairs.py"
spec = importlib.util.spec_from_file_location("tk1127_pairs", PATH)
pairs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pairs)


def test_alias_is_asked_after_the_plain_name():
    known = {"RAYUSDT", "RAYSOLUSDT", "1000PEPEUSDT", "BEAMUSDT", "BEAMXUSDT"}
    assert pairs.candidates("RAY", known) == ["RAYUSDT", "RAYSOLUSDT"]
    assert pairs.candidates("PEPE", known) == ["1000PEPEUSDT"]
    # a renamed coin never falls back on the look-alike
    assert pairs.candidates("BEAM", known) == ["BEAMXUSDT"]
    assert pairs.candidates("NONE", known) == []
