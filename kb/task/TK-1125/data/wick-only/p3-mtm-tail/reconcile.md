# Reconciliation of the P3 run against the stored runs (per coin, one capital)

- E1 base (ungated, W10 / p15 / no gate): fills here 1998, stored 1998; coins here 56, stored 56; coins with a different trade count 0, net $ (> 0.02) 0, max dd % (> 0.02) 0
    fills with an entry outside 14.10 - 14.11 UTC dropped (the stored runs count the month's entries): 2; fills ended at the tape end (how = 3): 0
- R2 base (W60 / floor 2 % / share >= 0.33 on 5 / 30 s): fills here 1472, stored 1472; coins here 51, stored 51; coins with a different trade count 0, net $ (> 0.02) 0, max dd % (> 0.02) 0
    fills with an entry outside 14.10 - 14.11 UTC dropped (the stored runs count the month's entries): 2; fills ended at the tape end (how = 3): 0
- R0 gate cell (W10 / p15 / share >= 0.33 on 10 / 60 s): fills here 1357, stored 1357; coins here 54, stored 54; coins with a different trade count 0, net $ (> 0.02) 0, max dd % (> 0.02) 0
    fills with an entry outside 14.10 - 14.11 UTC dropped (the stored runs count the month's entries): 2; fills ended at the tape end (how = 3): 0

- E1 control of the R3 engine (cell nogate-capnone-reoff) against the E1 cell of the R2 engine: fills 1998 / 1998; the same (coin, entry time, side, rung, net bps) on both sides: 1998; only R2 engine 0; only R3 engine 0

Realised drawdown, the stored method (fills in exit order) against the same fills as a 1-s series (the exits of one second added before the drawdown is read):
- E1: coins where the two differ by more than 0.01 $: 10 of 56 [('AGT', 2.35, np.float64(2.21)), ('BLUAI', 0.07, np.float64(0.04)), ('BULLA', 3.94, np.float64(3.93)), ('CROSS', 0.15, np.float64(0.07)), ('FOLKS', 0.08, np.float64(0.03)), ('HOT', 0.01, np.float64(0.0))]
- R2: coins where the two differ by more than 0.01 $: 10 of 51 [('1000RATS', 0.31, np.float64(0.0)), ('BTR', 0.06, np.float64(0.02)), ('DUSK', 0.21, np.float64(0.09)), ('FOLKS', 0.05, np.float64(0.01)), ('GTC', 0.18, np.float64(0.15)), ('IDOL', 2.74, np.float64(2.72))]
- R0G: coins where the two differ by more than 0.01 $: 10 of 54 [('BLUAI', 0.07, np.float64(0.03)), ('BTR', 2.53, np.float64(2.53)), ('CROSS', 0.15, np.float64(0.07)), ('FOLKS', 0.08, np.float64(0.03)), ('HOT', 0.01, np.float64(0.0)), ('PTB', 13.62, np.float64(13.43))]
