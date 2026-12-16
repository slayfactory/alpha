"""TK-1115 part RS: `cmp_bynames.py` — two table sets that differ only by the coin index are EQUAL by name, anything else is not."""
import hashlib
import json
import os
import struct
import subprocess
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cmp_bynames as C  # noqa: E402

FULL = ["AAA", "BTCUSDT", "CCC", "DDD", "ZZZ"]
REST = ["BTCUSDT", "CCC", "ZZZ"]


def table(syms, rows, lot=b"\x01" * 68):
    """xtable.bin of the layout of table.rs v1: header 24 bytes (magic, then ver, n_sig, n_lot, n_tick, n_fund), SIG 72 B, LOT 68 B; `rows` = [(name, sig_ms)]."""
    n_sig, n_lot = len(rows), 1
    b = bytearray(b"XTB1" + struct.pack("<5I", 1, n_sig, n_lot, 0, 0))
    for name, ms in rows:
        r = bytearray(72)
        struct.pack_into("<q", r, 0, ms)
        struct.pack_into("<H", r, 64, syms.index(name))
        b += r
    return bytes(b + lot)


def write_set(root, syms, rows, lot=b"\x01" * 68, mask=b"mask", cols=b"cols"):
    d = os.path.join(root, "w1", "batch")
    os.makedirs(os.path.join(d, "super"))
    meta = {"format": 1, "tmpl": {"window": "w1", "syms": syms}, "n_rows": len(rows)}
    with open(os.path.join(d, "xbatch.json"), "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=2)
    with open(os.path.join(d, "super", "xtable.json"), "w", encoding="utf-8") as f:
        json.dump({"window": "w1", "syms": syms, "n_sig": len(rows)}, f, indent=2)
    with open(os.path.join(d, "super", "xtable.bin"), "wb") as f:
        f.write(table(syms, rows, lot))
    for name, data in (("xmask.bin", mask), (os.path.join("super", "xcols.bin"), cols), (os.path.join("super", "xcols.json"), b"{}")):
        with open(os.path.join(d, name), "wb") as f:
            f.write(data)


ROWS = [("CCC", 10), ("ZZZ", 20), ("BTCUSDT", 30)]


def test_sets_that_differ_only_by_the_coin_index_are_equal_by_name(tmp_path):
    write_set(str(tmp_path / "f"), FULL, ROWS)
    write_set(str(tmp_path / "r"), REST, ROWS)
    res, ok, mp = C.window(str(tmp_path / "f"), str(tmp_path / "r"), "w1")
    assert ok and mp == [1, 2, 4], res
    assert C.main(["x", str(tmp_path / "f"), str(tmp_path / "r")]) == 0


def test_a_changed_lot_byte_a_changed_row_or_a_foreign_coin_is_a_difference(tmp_path):
    write_set(str(tmp_path / "f"), FULL, ROWS)
    write_set(str(tmp_path / "lot"), REST, ROWS, lot=b"\x02" * 68)
    assert C.window(str(tmp_path / "f"), str(tmp_path / "lot"), "w1")[1] is False
    write_set(str(tmp_path / "ms"), REST, [("CCC", 10), ("ZZZ", 21), ("BTCUSDT", 30)])
    assert C.window(str(tmp_path / "f"), str(tmp_path / "ms"), "w1")[1] is False
    write_set(str(tmp_path / "swap"), REST, [("ZZZ", 10), ("CCC", 20), ("BTCUSDT", 30)])   # the same indices of two coins swapped: a row of another coin
    assert C.window(str(tmp_path / "f"), str(tmp_path / "swap"), "w1")[1] is False
    write_set(str(tmp_path / "ord"), ["ZZZ", "CCC"], [("CCC", 10), ("ZZZ", 20)])   # not a subsequence of the full list: another order of the coins
    res, ok, mp = C.window(str(tmp_path / "f"), str(tmp_path / "ord"), "w1")
    assert not ok and mp is None
    write_set(str(tmp_path / "mask"), REST, ROWS, mask=b"MASK")
    assert C.window(str(tmp_path / "f"), str(tmp_path / "mask"), "w1")[1] is False


def test_canon_writes_the_files_the_full_run_would_have_written(tmp_path):
    f, r, out = str(tmp_path / "f"), str(tmp_path / "r"), str(tmp_path / "canon")
    write_set(f, FULL, ROWS)
    write_set(r, REST, ROWS)
    assert subprocess.run([sys.executable, "-I", os.path.join(HERE, "cmp_bynames.py"), f, r, "--canon", out], capture_output=True).returncode == 0
    for name in ("xbatch.json", os.path.join("super", "xtable.json"), os.path.join("super", "xtable.bin")):
        a = hashlib.md5(open(os.path.join(f, "w1", "batch", name), "rb").read()).hexdigest()
        b = hashlib.md5(open(os.path.join(out, "w1", "batch", name), "rb").read()).hexdigest()
        assert a == b, name


def test_a_missing_file_is_exit_2(tmp_path):
    write_set(str(tmp_path / "f"), FULL, ROWS)
    write_set(str(tmp_path / "r"), REST, ROWS)
    os.remove(str(tmp_path / "r" / "w1" / "batch" / "xmask.bin"))
    assert C.main(["x", str(tmp_path / "f"), str(tmp_path / "r")]) == 2


def test_manifests_say_the_same_as_the_files_and_catch_the_same_differences(tmp_path):
    f, r, bad = str(tmp_path / "f"), str(tmp_path / "r"), str(tmp_path / "bad")
    write_set(f, FULL, ROWS)
    write_set(r, REST, ROWS)
    write_set(bad, REST, [("ZZZ", 10), ("CCC", 20), ("BTCUSDT", 30)])
    mf, mr, mb = C.manifest(f), C.manifest(r), C.manifest(bad)
    lines, n_ok, n = C.compare_manifests(mf, mr)
    assert (n_ok, n) == (1, 1), lines
    assert C.compare_manifests(mf, mb)[1] == 0   # two coins swapped between rows: the row names differ
    out = str(tmp_path / "m.json")
    assert C.main(["x", "manifest", f, out]) == 0 and C.main(["x", "manifest", r, str(tmp_path / "m2.json")]) == 0
    assert C.main(["x", "compare-manifests", out, str(tmp_path / "m2.json")]) == 0
