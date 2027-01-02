"""Glue: TK-1125, unit case of `ctx_db.py` over the turn of the year. usage: python3 ctx_db_test.py"""
import contextlib
import io
import os
import tempfile

import ctx_db

with tempfile.TemporaryDirectory() as t:
    for month, text in [("2026-12", "A\t20818\t5\n"), ("2027-01", "A\t20819\t10\nB\t20819\t2\n")]:
        os.makedirs(f"{t}/src/{month}")
        with open(f"{t}/src/{month}/ticks.tsv", "w", newline="\n") as f:
            f.write(text)
    with contextlib.redirect_stdout(io.StringIO()):
        ctx_db.copy(f"{t}/src", f"{t}/dst")
    with open(f"{t}/dst/2027-01/ticks.tsv") as f:
        assert f.read() == "A\t20819\t5\nB\t20819\t2\n", "1.01 takes 31.12's step, a new coin its own"
print("ctx_db: ok")
