# Regression of the kernel change (carry off = the first N2 run)

`N2_XW=0` (every window alone, the carry not read) on AINUSDT and ICNTUSDT, all 24 variants, latency 4 ms, srv `/data/tk1125/wick-n2x-reg` against the first N2 run `/data/tk1125/wick-n2` (stored fills of the same two coins, sorted by coin, variant, window, entry ms, side, rung):
5 005 rows against 5 005 rows, every one of the 22 columns equal (`np.array_equal`: identical = True). The carried run (`N2_XW=1`, `/data/tk1125/wick-n2x`) has 4 994 rows on the same two coins (−11 over the year: the cap variants and the clock arm).
h6c (variant 0, no guard) = the stored K8 variant 180 fill by fill in the carried run too: 3 907 / 3 907, max |Δnet| 0.0 bps, max |Δt_out| 0 ms (`reconcile.csv`).
