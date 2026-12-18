# TK-1125 P5b: every cell of R5 per exit family, the means over the 8 base-phases (W10s10 and R0's gate cell x grid phases +0 / +250 / +500 / +750 ms), sorted by the money kept

% of the coin's one capital. «MTM dd» = the largest drawdown of the worst coin at 1-s marks (mean / worst of the 8); «real dd» = the largest realised drawdown; «ten worst» = the ten worst episodes ex-UAI, loss pp; «eps < -2 %» = episodes worse than -2 % ex-UAI;
«money» = ex-UAI money in % of the same base without the exit (mean, min - max) and in % of the same-phase ungated reference (mean). «cuts» = the base-phases (of 8) where the MTM dd is below the base's; «dom» = the base-phases where the cell cuts the MTM dd at least as far AND keeps at least as much money
as the stack stop at 2 % (weak / strict, strict adds the ten worst); «selective» = below the money-matched random refusal's p5 on episodes < -2 % or the ten worst (of 8); «lower» = below the critic's §1.2 null's p5 (of 8); «money < p5» = the money below that null's p5 (of 8).
Cells equal to `ctrl-live` at every base-phase are inert in this run (the NATR and centre-memory cells: `wick_p5.py` gives the walker no NATR and no centre memory); they are listed once.

## together

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| tog-stopcap5+takepx2 | 17.0 | 20.8 | 16.3 | 50.1 | 17.8 | 58.6 (42.1 - 83.0) | 55.6 | 6 | 1 / 0 | 0 | 4 | 3 |
| tog-stopcap2+takepx2 | 11.1 | 15.2 | 10.5 | 24.8 | 26.5 | 42.2 (20.2 - 68.2) | 40.9 | 8 | 3 / 3 | 2 | 8 | 4 |
| tog-stopcap2+takepx1 | 8.7 | 10.7 | 8.4 | 23.0 | 18.2 | 41.8 (34.7 - 57.3) | 40.0 | 8 | 5 / 5 | 2 | 8 | 5 |
| tog-cut3+stopcap5 | 20.9 | 25.6 | 19.4 | 49.3 | 16.4 | 41.4 (29.0 - 49.6) | 38.8 | 3 | 1 / 0 | 0 | 5 | 6 |
| tog-stopcap5+takepx1 | 16.1 | 18.4 | 16.0 | 47.4 | 13.0 | 40.8 (32.2 - 49.2) | 38.6 | 8 | 2 / 0 | 0 | 8 | 5 |
| tog-stopcap2+tti1 | 4.7 | 5.3 | 4.6 | 16.0 | 2.2 | 34.5 (30.8 - 38.7) | 32.9 | 8 | 3 / 3 | 5 | 8 | 7 |
| tog-takepx1+ts1-0.5 | 10.5 | 14.1 | 9.5 | 27.3 | 5.4 | 33.5 (22.8 - 43.6) | 31.6 | 8 | 3 / 2 | 1 | 8 | 7 |
| tog-stopcap2+takepx0.5 | 8.2 | 9.8 | 8.1 | 22.1 | 11.0 | 33.0 (25.9 - 47.5) | 31.7 | 8 | 3 / 3 | 2 | 8 | 5 |
| tog-stopcap5+takepx2+tti1 | 7.0 | 7.5 | 6.9 | 18.6 | 2.0 | 32.2 (28.8 - 37.4) | 30.7 | 8 | 3 / 3 | 4 | 8 | 7 |
| tog-stopcap5+tti1 | 7.0 | 7.5 | 6.9 | 18.6 | 2.0 | 32.1 (28.4 - 37.4) | 30.5 | 8 | 3 / 3 | 4 | 8 | 7 |
| tog-takepx1+tti1 | 8.7 | 10.0 | 8.6 | 20.1 | 2.0 | 31.6 (28.3 - 36.0) | 30.0 | 8 | 2 / 2 | 4 | 8 | 7 |
| tog-stopcap5+takepx1+ts1-0.5 | 10.0 | 15.2 | 9.7 | 30.6 | 5.9 | 30.0 (19.7 - 40.7) | 28.2 | 8 | 3 / 2 | 0 | 8 | 8 |
| tog-stopcap5+takepx0.5 | 13.4 | 17.8 | 12.6 | 38.3 | 7.8 | 28.9 (24.5 - 34.8) | 27.4 | 8 | 2 / 0 | 0 | 8 | 8 |
| tog-stopcap2+takepx1+ts1-0.5 | 7.9 | 9.3 | 7.6 | 22.0 | 9.8 | 27.7 (23.2 - 39.3) | 26.4 | 8 | 2 / 2 | 0 | 8 | 8 |
| tog-takepx2+ts1-0.5 | 10.5 | 13.5 | 9.5 | 28.5 | 5.9 | 23.7 (8.3 - 35.6) | 22.5 | 8 | 2 / 2 | 0 | 8 | 8 |
| tog-be0.5+takepx1 | 8.3 | 11.3 | 6.8 | 17.9 | 2.4 | 23.3 (15.3 - 30.3) | 21.9 | 8 | 0 / 0 | 1 | 8 | 8 |
| tog-stopcap5+ts1-0.5 | 10.0 | 14.5 | 9.7 | 31.8 | 6.4 | 12.1 (-1.3 - 26.5) | 11.4 | 8 | 1 / 1 | 0 | 8 | 8 |
| tog-all | 7.8 | 12.1 | 7.4 | 19.9 | 2.6 | 11.9 (1.6 - 19.7) | 11.1 | 8 | 0 / 0 | 0 | 8 | 8 |
| tog-stopcap2+ts1-0.5 | 7.8 | 9.2 | 7.5 | 22.8 | 10.2 | 9.8 (1.2 - 17.3) | 9.6 | 8 | 0 / 0 | 0 | 8 | 8 |
| tog-cut3+be0.5 | 8.3 | 11.3 | 6.8 | 18.9 | 2.9 | 4.8 (-2.6 - 9.7) | 4.6 | 8 | 0 / 0 | 0 | 8 | 8 |
| tog-be0.5+stopcap5 | 7.9 | 12.3 | 7.5 | 21.4 | 3.1 | 3.9 (-3.0 - 11.1) | 3.6 | 8 | 0 / 0 | 0 | 8 | 8 |

## stop

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-stopnat2 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-stopnat4 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-stopnat8 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-stopcap8 | 25.4 | 29.8 | 23.7 | 64.3 | 19.0 | 67.2 (55.8 - 86.6) | 63.0 | 0 | 0 / 0 | 0 | 0 | 0 |
| stk-stopcap5 | 22.6 | 25.4 | 21.4 | 51.3 | 21.6 | 63.8 (44.6 - 70.2) | 61.1 | 3 | 0 / 0 | 0 | 3 | 1 |
| stk-stopcap3 | 19.8 | 21.9 | 18.7 | 33.2 | 30.5 | 61.3 (48.1 - 80.0) | 58.7 | 5 | 0 / 0 | 1 | 8 | 1 |
| stk-stoppx8 | 30.8 | 33.7 | 29.4 | 54.5 | 22.2 | 53.0 (46.3 - 57.4) | 50.5 | 0 | 0 / 0 | 0 | 2 | 3 |
| stk-stoppx4 | 18.3 | 23.0 | 16.9 | 30.2 | 13.5 | 52.7 (45.4 - 61.8) | 50.6 | 7 | 1 / 0 | 0 | 8 | 3 |
| stk-stopcap2 | 15.4 | 17.8 | 14.5 | 25.4 | 29.4 | 38.1 (22.9 - 54.4) | 37.2 | 8 | 8 / 8 | 0 | 8 | 5 |
| stk-stopcap1 | 11.1 | 13.9 | 10.8 | 18.8 | 2.2 | 26.0 (12.4 - 45.1) | 25.6 | 8 | 0 / 0 | 2 | 8 | 7 |
| stk-stoppx2 | 9.2 | 10.8 | 9.2 | 22.9 | 7.0 | 25.5 (18.4 - 39.1) | 25.0 | 8 | 0 / 0 | 0 | 8 | 7 |
| stk-stopcap0.5 | 5.2 | 6.6 | 5.0 | 15.1 | 1.8 | 15.3 (10.3 - 24.4) | 15.0 | 8 | 0 / 0 | 0 | 8 | 8 |
| stk-stoppx1 | 4.5 | 5.2 | 4.1 | 16.3 | 1.5 | 11.6 (8.0 - 19.5) | 11.3 | 8 | 0 / 0 | 0 | 8 | 8 |

## take

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-takenat0.5 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-takenat1 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-takenat2 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-takepx4 | 20.3 | 24.2 | 15.2 | 42.8 | 14.9 | 98.8 (91.9 - 107.6) | 93.7 | 1 | 0 / 0 | 4 | 8 | 0 |
| stk-takepx2 | 19.9 | 24.2 | 14.4 | 39.8 | 13.1 | 88.8 (69.6 - 111.6) | 84.1 | 2 | 0 / 0 | 3 | 8 | 0 |
| stk-takepx1 | 16.2 | 19.2 | 12.8 | 37.8 | 10.0 | 61.4 (49.4 - 72.8) | 57.8 | 8 | 4 / 0 | 0 | 8 | 0 |
| stk-takepx0.5 | 14.8 | 17.1 | 12.2 | 29.2 | 5.5 | 43.0 (33.8 - 51.6) | 40.5 | 8 | 4 / 2 | 0 | 8 | 5 |
| stk-takepx0.25 | 14.9 | 17.1 | 12.3 | 24.2 | 4.0 | 27.1 (19.9 - 33.4) | 25.5 | 8 | 1 / 1 | 0 | 8 | 8 |

## trail stop

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-ts2-0.25 | 13.9 | 15.6 | 12.6 | 38.1 | 13.0 | 43.8 (28.1 - 50.0) | 41.0 | 8 | 4 / 0 | 0 | 8 | 6 |
| stk-ts2-1 | 13.8 | 15.6 | 12.6 | 38.1 | 13.0 | 42.2 (27.8 - 48.6) | 39.6 | 8 | 4 / 0 | 0 | 8 | 6 |
| stk-ts2-0.5 | 13.8 | 15.6 | 12.6 | 38.1 | 13.0 | 42.0 (26.6 - 48.9) | 39.4 | 8 | 4 / 0 | 0 | 8 | 6 |
| stk-ts1-1 | 10.5 | 13.3 | 9.5 | 28.4 | 5.9 | 17.4 (5.8 - 26.7) | 16.5 | 8 | 1 / 1 | 0 | 8 | 8 |
| stk-ts1-0.25 | 10.4 | 13.2 | 9.4 | 28.5 | 5.9 | 16.8 (2.7 - 27.6) | 15.9 | 8 | 1 / 1 | 0 | 8 | 8 |
| stk-ts1-0.5 | 10.5 | 13.6 | 9.5 | 28.5 | 5.9 | 15.7 (0.8 - 27.8) | 14.9 | 8 | 1 / 1 | 0 | 8 | 8 |
| stk-ts0.5-1 | 8.3 | 11.3 | 6.7 | 20.1 | 2.9 | 7.4 (1.5 - 11.3) | 7.0 | 8 | 0 / 0 | 0 | 8 | 8 |
| stk-ts0.5-0.5 | 8.2 | 11.3 | 6.7 | 19.9 | 2.9 | 5.7 (-1.0 - 11.9) | 5.4 | 8 | 0 / 0 | 0 | 8 | 8 |
| stk-ts0.5-0.25 | 8.1 | 11.3 | 6.6 | 19.9 | 2.9 | 5.6 (-0.9 - 11.8) | 5.2 | 8 | 0 / 0 | 0 | 8 | 8 |

## trail take

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-tti2 | 11.3 | 13.5 | 10.7 | 29.4 | 7.0 | 48.4 (40.8 - 56.3) | 46.6 | 8 | 7 / 0 | 0 | 8 | 4 |
| stk-tti1 | 8.7 | 10.0 | 8.6 | 20.3 | 2.0 | 30.7 (27.4 - 35.1) | 29.2 | 8 | 2 / 2 | 3 | 8 | 8 |
| stk-tti0.5 | 4.3 | 4.9 | 4.4 | 11.7 | 0.2 | 18.6 (13.9 - 25.5) | 17.7 | 8 | 0 / 0 | 4 | 8 | 8 |
| stk-tti0.25 | 2.2 | 2.6 | 2.2 | 8.0 | 0.0 | 15.0 (11.1 - 22.2) | 14.3 | 8 | 0 / 0 | 2 | 8 | 8 |

## breakeven

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-be2 | 13.7 | 15.6 | 12.5 | 38.1 | 13.0 | 40.6 (28.7 - 45.8) | 37.9 | 8 | 4 / 0 | 0 | 8 | 6 |
| stk-be1 | 10.8 | 13.4 | 9.6 | 28.4 | 5.9 | 14.7 (0.9 - 25.0) | 14.1 | 8 | 1 / 1 | 0 | 8 | 8 |
| stk-be0.5 | 8.3 | 11.3 | 6.8 | 19.8 | 2.9 | 5.5 (-2.3 - 12.7) | 5.2 | 8 | 0 / 0 | 0 | 8 | 8 |
| stk-be0.25 | 6.2 | 9.4 | 6.0 | 17.9 | 3.1 | -2.0 (-15.5 - 5.7) | -1.6 | 8 | 0 / 0 | 0 | 8 | 8 |

## size cut

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-cut6 | 20.4 | 24.2 | 15.8 | 42.6 | 16.2 | 89.7 (82.1 - 96.0) | 85.6 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-cut4 | 19.8 | 24.2 | 13.4 | 40.3 | 14.5 | 73.6 (66.1 - 82.4) | 70.0 | 3 | 0 / 0 | 0 | 8 | 1 |
| stk-cut3 | 19.8 | 24.2 | 11.6 | 33.4 | 12.6 | 70.4 (65.2 - 80.5) | 66.8 | 3 | 0 / 0 | 3 | 8 | 0 |
| stk-cut2 | 19.6 | 24.2 | 11.2 | 30.6 | 9.9 | 68.7 (62.1 - 72.5) | 65.4 | 4 | 1 / 0 | 5 | 8 | 1 |

## other

| cell | MTM dd % mean | MTM dd % worst | real dd % mean | ten worst pp mean | eps < -2 % mean | money % of the base without the exit, mean (min - max) | money % of the reference, mean | cuts (of 8) | dom weak / strict (of 8) | selective (of 8) | «lower» (of 8) | money < p5 (of 8) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-frozen | 98.7 | 140.5 | 56.8 | 169.2 | 38.6 | 130.0 (51.4 - 200.4) | 125.3 | 0 | 0 / 0 | 0 | 0 | 1 |
| stk-far2 | 98.8 | 128.5 | 29.0 | 93.4 | 27.6 | 121.1 (80.3 - 160.1) | 116.5 | 0 | 0 / 0 | 0 | 1 | 0 |
| stk-far1.5 | 98.5 | 127.8 | 29.1 | 92.8 | 27.1 | 121.0 (78.8 - 160.3) | 116.5 | 0 | 0 / 0 | 0 | 1 | 0 |
| stk-far3 | 98.8 | 128.5 | 29.5 | 102.3 | 28.0 | 111.1 (64.0 - 150.4) | 107.4 | 0 | 0 / 0 | 0 | 0 | 0 |
| stk-rr-nat2-1 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-rr-nat2-2 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-rr-nat4-1 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-rr-nat4-2 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-mem5 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-mem20 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-mem80 | 20.1 | 24.2 | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 | 0 / 0 | 0 | 8 | 0 |
| stk-frozen-stopcap5 | 23.3 | 29.6 | 22.5 | 59.1 | 61.5 | 82.1 (50.5 - 123.9) | 77.9 | 1 | 0 / 0 | 0 | 2 | 1 |
| stk-avg4-off0.028 | 19.9 | 24.2 | 14.7 | 41.9 | 14.1 | 58.0 (44.8 - 68.0) | 55.0 | 2 | 0 / 0 | 0 | 8 | 2 |
| stk-avg4-off0 | 19.9 | 24.2 | 14.7 | 41.9 | 14.1 | 57.3 (45.0 - 67.2) | 54.3 | 2 | 0 / 0 | 0 | 8 | 3 |
| stk-rr-px4-1 | 16.0 | 20.8 | 14.9 | 30.0 | 13.5 | 52.3 (43.1 - 57.7) | 50.0 | 8 | 3 / 0 | 0 | 8 | 3 |
| stk-rr-px4-2 | 18.3 | 23.0 | 16.9 | 30.2 | 13.5 | 52.2 (42.2 - 61.3) | 50.1 | 7 | 1 / 0 | 0 | 8 | 3 |
| stk-avg3-off0.028 | 18.0 | 19.9 | 14.5 | 37.7 | 10.4 | 51.2 (41.0 - 64.4) | 48.6 | 6 | 0 / 0 | 0 | 8 | 3 |
| stk-avg3-off0 | 18.0 | 19.9 | 14.5 | 37.7 | 10.4 | 49.7 (38.6 - 62.7) | 47.2 | 6 | 0 / 0 | 0 | 8 | 3 |
| stk-avg2-off0.028 | 14.6 | 17.0 | 11.5 | 29.8 | 6.0 | 38.7 (33.7 - 46.0) | 36.7 | 7 | 4 / 0 | 0 | 8 | 6 |
| stk-avg2-off0 | 14.6 | 17.0 | 11.5 | 29.8 | 6.0 | 36.2 (30.7 - 44.3) | 34.4 | 7 | 4 / 0 | 0 | 8 | 6 |
| stk-frozen-stopcap2 | 20.1 | 26.8 | 19.4 | 27.6 | 67.5 | 31.5 (9.4 - 51.4) | 30.8 | 5 | 0 / 0 | 0 | 8 | 6 |
| stk-rr-px1-1 | 3.9 | 4.7 | 3.8 | 13.0 | 0.5 | 29.4 (25.8 - 34.0) | 27.9 | 8 | 1 / 1 | 6 | 8 | 8 |
| stk-rr-px2-1 | 7.0 | 9.0 | 6.9 | 22.7 | 6.5 | 29.4 (21.4 - 37.7) | 28.5 | 8 | 1 / 1 | 0 | 8 | 7 |
| stk-rr-px1-2 | 4.1 | 5.0 | 3.9 | 16.2 | 1.5 | 26.5 (21.9 - 31.4) | 25.4 | 8 | 1 / 1 | 2 | 8 | 8 |
| stk-rr-px2-2 | 9.0 | 11.0 | 9.0 | 22.9 | 7.0 | 23.6 (16.8 - 35.8) | 23.1 | 8 | 0 / 0 | 0 | 8 | 7 |

