#!/usr/bin/env python3
"""TK-917: per-trade rows of the bases K0 / K0N / K5N (cells none, p = 1, w2 30, l2s 2 %) — the TK-912 dumper (tools/p42/tk912/dump.py) with another base list.

  python3 dump.py 2026 <gate root> <tables dir> <oi.csv> <prem.csv> <out.csv>
  python3 dump.py 2025 <run root> <oi.csv> <prem.csv> <out.csv>
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk912"))
import dump as D  # noqa: E402

D.BASES = [("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n")]
D.SUF = ["", "p", "w", "l"]

if __name__ == "__main__":
    D.main()
