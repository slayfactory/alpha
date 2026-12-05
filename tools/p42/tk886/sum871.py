#!/usr/bin/env python3
"""TK-886: one-block summary of the TK-871 re-run on K0N: python3 sum871.py <outA> <outB>  (H3 no-progress exit cells, H13 cooldown cells)."""
import sys
import pandas as pd

a = pd.read_csv(f"{sys.argv[1]}/exit_cells.csv")
b = pd.read_csv(f"{sys.argv[2]}/cooldown_cells.csv")
both = a[(a.d_A1 > 0) & (a.d_A2 > 0)]
print(f"H3 no-progress exit: {len(a)} cells, delta {a.delta.min():+.1f} … {a.delta.max():+.1f}; dA1 > 0: {(a.d_A1 > 0).sum()}, dA2 > 0: {(a.d_A2 > 0).sum()}, both: {len(both)}; delta > 0: {(a.delta > 0).sum()}")
r = a.loc[a.delta.idxmax()]
print(f"  best: {r.unit} x={r.x} y={r.y} T={r['T']} delta {r.delta:+.1f} (A1 {r.d_A1:+.1f} / A2 {r.d_A2:+.1f}); trig {r.n_trig}, stops {r.n_stop} d {r.d_stop:+.1f}, losses {r.n_loss} d {r.d_loss:+.1f}, wins {r.n_win} d {r.d_win:+.1f}")
if len(both):
    print(both[["unit", "x", "y", "T", "n_trig", "delta", "d_A1", "d_A2", "dd", "ci_lo", "ci_hi"]].to_string())
bb = b[(b.dA1 > 0) & (b.dA2 > 0)]
print(f"H13 cooldown: {len(b)} cells, delta {b.delta.min():+.1f} … {b.delta.max():+.1f}; delta > 0: {(b.delta > 0).sum()}; dA1 > 0 and dA2 > 0: {len(bb)}; base Sharpe {b.base_sharpe.iloc[0]:.2f}, dd {b.base_dd.iloc[0]:.1f}")
print(b[b.delta > -1e-9][["event", "N", "pause", "removed", "delta", "dA1", "dA2"]].to_string())
