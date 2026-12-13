"""TK-1049: `tools/p42/tk1047/funding_fill.py` with a stubbed endpoint: old bytes stay a prefix, a re-run adds nothing, a missing file is created from T0 and linked.
Without pytest: `python3 tools/p42/tests/test_tk1049_funding_fill.py`."""
import os
import sys
import tempfile
import types

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk1047"))
try:
    import fcntl  # noqa: F401
except ImportError:  # Windows: the lock is a no-op in the test
    sys.modules["fcntl"] = types.SimpleNamespace(LOCK_EX=2, flock=lambda *a: None)
import funding_fill as ff  # noqa: E402

D = 86400000
T0 = ff.day_ms("2026-11-05")


def rows(a, b):
    """Stub of the endpoint: 3 rows a day (00:00, 08:00, 16:00 + 1 ms jitter) in [a, b)."""
    out = []
    for d in range(a // D, b // D + 1):
        for h in (0, 8, 16):
            t = d * D + h * 3600000 + 1
            if a <= t < b:
                out.append((t, "0.00010000", "100.5", "Regular"))
    return out


def world(tmp):
    win = os.path.join(tmp, "win")
    for s in ("AAAUSDT", "NEWUSDT"):
        os.makedirs(os.path.join(win, "tree", "klines", s))
    os.makedirs(os.path.join(win, "universe"))
    open(os.path.join(win, "universe", "symbols-crypto.txt"), "w").write("AAAUSDT,NEWUSDT")
    store = os.path.join(tmp, "store", "AAAUSDT")
    os.makedirs(store)
    old = ff.HEADER + ff.fmt(rows(T0, ff.day_ms("2026-11-08")))
    open(os.path.join(store, "funding.csv"), "w", newline="").write(old)
    os.symlink(os.path.join(store, "funding.csv"), os.path.join(win, "tree", "klines", "AAAUSDT", "funding.csv"))
    return win, old.encode(), store


def test_extend_create_and_idempotent():
    ff.fetch = lambda sym, a, b: rows(a, b)
    with tempfile.TemporaryDirectory() as tmp:
        ff.LOCK = os.path.join(tmp, "x.lock")
        win, old, store = world(tmp)
        st = ff.fill(win, "2026-11-05", "2026-11-10", extra=os.path.join(tmp, "extra"))
        new = open(os.path.join(store, "funding.csv"), "rb").read()
        assert new.startswith(old) and len(new) > len(old)
        assert new.decode().count("\n") == 1 + len(rows(T0, ff.day_ms("2026-11-11")))
        c = os.path.join(tmp, "extra", "NEWUSDT", "funding.csv")
        assert open(c).read() == ff.HEADER + ff.fmt(rows(T0, ff.day_ms("2026-11-11")))
        assert os.path.realpath(os.path.join(win, "tree", "klines", "NEWUSDT", "funding.csv")) == os.path.realpath(c)
        assert st["extended"] == 1 and st["created"] == 1 and st["last_day_contracts"] == 2
        assert st["rows_added"] == len(rows(T0, ff.day_ms("2026-11-11"))) * 2 - len(rows(T0, ff.day_ms("2026-11-08")))
        again = ff.fill(win, "2026-11-10", "2026-11-10", extra=os.path.join(tmp, "extra"))
        assert again["rows_added"] == 0 and open(os.path.join(store, "funding.csv"), "rb").read() == new
        assert ff.last_time(new) == rows(T0, ff.day_ms("2026-11-11"))[-1][0]


if __name__ == "__main__":
    test_extend_create_and_idempotent()
    print("ok")
