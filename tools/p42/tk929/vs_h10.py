#!/usr/bin/env python3
"""TK-929: remedy cells vs H10 (descriptive, not in the rule): ΔΣ cell − H10 with the day-block 95 % interval and dd, per base × year (money × 5).

  python3 vs_h10.py <engine run root> <cell>…
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk918"))
import stats as S  # noqa: E402

S.K = 5.0
S.RNG = np.random.default_rng(929)
run, cells = sys.argv[1], sys.argv[2:]
print("| base | cell | 2025 Δ vs H10 $ [95 %] · dd cell / H10 | 2026 Δ vs H10 $ [95 %] · dd cell / H10 |\n|---|---|---|---|")
for b, cb in (("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n")):
    H = S.load(run, cb + "h10")
    for c in cells:
        C = S.load(run, cb + c)
        out = []
        for y in ("2025", "2026"):
            d0, d1 = S.span(y, [list(H[y].values()), list(C[y].values())])
            vh, vc = S.daily(H[y].values(), d0, d1), S.daily(C[y].values(), d0, d1)
            ci = S.boot(vc - vh, [2.5, 97.5])
            out.append(f"{vc.sum() - vh.sum():+.0f} [{ci[0]:+.0f}; {ci[1]:+.0f}] · {S.curve(vc)['dd']:.0f} / {S.curve(vh)['dd']:.0f}")
        print(f"| {b} | {c} | " + " | ".join(out) + " |")
