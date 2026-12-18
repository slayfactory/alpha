# Re-entry, both readings side by side (the owner: «повторный вход - не знаю»), against the same rule with no re-entry

Model: a re-entry is the next fill of the same rung (same window, target guard on); the one-price ledger and the cap are NOT applied to re-entries. Coins above / below counted over the coins with a base fill.

| rule | re-entry reading | re-entry fills | coins with one | net $ above no-re-entry | equal | below | dd lower | dd higher | worst better | worst worse |
|---|---|---|---|---|---|---|---|---|---|---|
| base | a: after a centre exit | 715 | 27 | 23 | 30 | 3 | 7 | 7 | 0 | 6 |
| base | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
| stop0.25d | a: after a centre exit | 138 | 21 | 10 | 36 | 10 | 8 | 6 | 0 | 0 |
| stop0.25d | b: after a take / stop / trail exit | 985 | 39 | 25 | 17 | 14 | 11 | 19 | 0 | 12 |
| stop0.5d | a: after a centre exit | 231 | 25 | 15 | 32 | 9 | 6 | 8 | 0 | 2 |
| stop0.5d | b: after a take / stop / trail exit | 631 | 33 | 21 | 24 | 11 | 10 | 16 | 0 | 8 |
| stop1d | a: after a centre exit | 382 | 26 | 17 | 31 | 8 | 6 | 9 | 0 | 2 |
| stop1d | b: after a take / stop / trail exit | 319 | 27 | 19 | 29 | 8 | 7 | 12 | 0 | 5 |
| stop2d | a: after a centre exit | 528 | 27 | 19 | 30 | 7 | 6 | 7 | 0 | 4 |
| stop2d | b: after a take / stop / trail exit | 136 | 23 | 15 | 34 | 7 | 9 | 6 | 0 | 1 |
| stop4d | a: after a centre exit | 657 | 27 | 22 | 30 | 4 | 7 | 6 | 0 | 4 |
| stop4d | b: after a take / stop / trail exit | 37 | 10 | 5 | 46 | 5 | 4 | 4 | 0 | 0 |
| take0.25d | a: after a centre exit | 95 | 18 | 12 | 38 | 6 | 4 | 5 | 0 | 2 |
| take0.25d | b: after a take / stop / trail exit | 728 | 34 | 26 | 23 | 7 | 6 | 8 | 0 | 4 |
| take0.5d | a: after a centre exit | 279 | 22 | 15 | 34 | 7 | 5 | 8 | 0 | 3 |
| take0.5d | b: after a take / stop / trail exit | 345 | 25 | 18 | 32 | 6 | 7 | 7 | 0 | 2 |
| take0.75d | a: after a centre exit | 537 | 26 | 19 | 31 | 6 | 6 | 8 | 0 | 6 |
| take0.75d | b: after a take / stop / trail exit | 88 | 16 | 12 | 42 | 2 | 3 | 1 | 0 | 1 |
| take1d | a: after a centre exit | 715 | 27 | 23 | 30 | 3 | 7 | 7 | 0 | 6 |
| take1d | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
| take1V | a: after a centre exit | 186 | 20 | 18 | 36 | 2 | 2 | 5 | 0 | 2 |
| take1V | b: after a take / stop / trail exit | 625 | 37 | 29 | 20 | 7 | 6 | 11 | 0 | 6 |
| take2V | a: after a centre exit | 474 | 25 | 21 | 32 | 3 | 5 | 8 | 0 | 5 |
| take2V | b: after a take / stop / trail exit | 241 | 23 | 17 | 34 | 5 | 7 | 9 | 0 | 2 |
| take4V | a: after a centre exit | 683 | 26 | 20 | 31 | 5 | 6 | 9 | 0 | 6 |
| take4V | b: after a take / stop / trail exit | 40 | 13 | 11 | 43 | 2 | 4 | 2 | 0 | 0 |
| tstop_a0_b0.25 | a: after a centre exit | 7 | 2 | 0 | 54 | 2 | 0 | 1 | 0 | 0 |
| tstop_a0_b0.25 | b: after a take / stop / trail exit | 1793 | 40 | 19 | 17 | 20 | 5 | 25 | 0 | 14 |
| tstop_a0_b0.5 | a: after a centre exit | 92 | 17 | 9 | 39 | 8 | 3 | 5 | 0 | 1 |
| tstop_a0_b0.5 | b: after a take / stop / trail exit | 1053 | 34 | 19 | 23 | 14 | 10 | 17 | 0 | 12 |
| tstop_a0_b1 | a: after a centre exit | 293 | 25 | 17 | 32 | 7 | 8 | 8 | 0 | 2 |
| tstop_a0_b1 | b: after a take / stop / trail exit | 443 | 31 | 22 | 25 | 9 | 9 | 11 | 0 | 8 |
| tstop_a0.25_b0.25 | a: after a centre exit | 110 | 19 | 10 | 40 | 6 | 5 | 6 | 0 | 2 |
| tstop_a0.25_b0.25 | b: after a take / stop / trail exit | 802 | 36 | 26 | 21 | 9 | 6 | 11 | 0 | 5 |
| tstop_a0.25_b0.5 | a: after a centre exit | 206 | 22 | 13 | 36 | 7 | 5 | 9 | 0 | 3 |
| tstop_a0.25_b0.5 | b: after a take / stop / trail exit | 554 | 32 | 20 | 26 | 10 | 10 | 11 | 0 | 4 |
| tstop_a0.25_b1 | a: after a centre exit | 387 | 26 | 17 | 31 | 8 | 7 | 9 | 0 | 2 |
| tstop_a0.25_b1 | b: after a take / stop / trail exit | 255 | 27 | 19 | 29 | 8 | 10 | 9 | 0 | 1 |
| tstop_a0.5_b0.25 | a: after a centre exit | 365 | 23 | 16 | 34 | 6 | 4 | 9 | 0 | 4 |
| tstop_a0.5_b0.25 | b: after a take / stop / trail exit | 270 | 25 | 18 | 32 | 6 | 6 | 4 | 0 | 1 |
| tstop_a0.5_b0.5 | a: after a centre exit | 448 | 25 | 18 | 32 | 6 | 6 | 9 | 0 | 5 |
| tstop_a0.5_b0.5 | b: after a take / stop / trail exit | 194 | 22 | 17 | 35 | 4 | 6 | 3 | 0 | 0 |
| tstop_a0.5_b1 | a: after a centre exit | 565 | 26 | 19 | 31 | 6 | 8 | 7 | 0 | 5 |
| tstop_a0.5_b1 | b: after a take / stop / trail exit | 91 | 15 | 7 | 41 | 8 | 6 | 4 | 0 | 0 |
| ttakeI1V | a: after a centre exit | 5 | 3 | 2 | 54 | 0 | 1 | 0 | 0 | 0 |
| ttakeI1V | b: after a take / stop / trail exit | 1746 | 39 | 22 | 20 | 14 | 9 | 21 | 0 | 15 |
| ttakeI2V | a: after a centre exit | 123 | 17 | 14 | 39 | 3 | 3 | 3 | 0 | 0 |
| ttakeI2V | b: after a take / stop / trail exit | 1085 | 37 | 23 | 20 | 13 | 11 | 13 | 0 | 11 |
| ttakeI4V | a: after a centre exit | 424 | 22 | 15 | 35 | 6 | 5 | 8 | 0 | 4 |
| ttakeI4V | b: after a take / stop / trail exit | 400 | 29 | 17 | 28 | 11 | 5 | 14 | 0 | 7 |
| ttakeII_f0.5_k1V | a: after a centre exit | 426 | 24 | 16 | 33 | 7 | 4 | 10 | 0 | 5 |
| ttakeII_f0.5_k1V | b: after a take / stop / trail exit | 216 | 24 | 18 | 33 | 5 | 6 | 5 | 0 | 1 |
| ttakeII_f0.5_k2V | a: after a centre exit | 520 | 26 | 20 | 31 | 5 | 5 | 8 | 0 | 6 |
| ttakeII_f0.5_k2V | b: after a take / stop / trail exit | 153 | 21 | 14 | 38 | 4 | 5 | 4 | 0 | 0 |
| ttakeII_f0.5_k4V | a: after a centre exit | 607 | 26 | 19 | 31 | 6 | 7 | 7 | 0 | 8 |
| ttakeII_f0.5_k4V | b: after a take / stop / trail exit | 73 | 16 | 7 | 41 | 8 | 3 | 6 | 0 | 0 |
| ttakeII_f0.75_k1V | a: after a centre exit | 658 | 26 | 22 | 31 | 3 | 7 | 7 | 0 | 6 |
| ttakeII_f0.75_k1V | b: after a take / stop / trail exit | 34 | 10 | 6 | 47 | 3 | 2 | 2 | 0 | 1 |
| ttakeII_f0.75_k2V | a: after a centre exit | 684 | 26 | 21 | 31 | 4 | 7 | 7 | 0 | 6 |
| ttakeII_f0.75_k2V | b: after a take / stop / trail exit | 25 | 9 | 6 | 48 | 2 | 2 | 1 | 0 | 0 |
| ttakeII_f0.75_k4V | a: after a centre exit | 702 | 26 | 21 | 32 | 3 | 7 | 7 | 0 | 6 |
| ttakeII_f0.75_k4V | b: after a take / stop / trail exit | 6 | 5 | 2 | 52 | 2 | 0 | 1 | 0 | 0 |
| ttakeII_f1_k1V | a: after a centre exit | 708 | 26 | 22 | 31 | 3 | 7 | 7 | 0 | 6 |
| ttakeII_f1_k1V | b: after a take / stop / trail exit | 8 | 4 | 2 | 52 | 2 | 0 | 2 | 0 | 0 |
| ttakeII_f1_k2V | a: after a centre exit | 709 | 26 | 22 | 31 | 3 | 7 | 7 | 0 | 6 |
| ttakeII_f1_k2V | b: after a take / stop / trail exit | 7 | 4 | 3 | 52 | 1 | 0 | 1 | 0 | 0 |
| ttakeII_f1_k4V | a: after a centre exit | 713 | 26 | 22 | 31 | 3 | 7 | 7 | 0 | 6 |
| ttakeII_f1_k4V | b: after a take / stop / trail exit | 3 | 2 | 1 | 54 | 1 | 0 | 1 | 0 | 0 |
| be0.25d | a: after a centre exit | 162 | 21 | 9 | 38 | 9 | 4 | 9 | 0 | 4 |
| be0.25d | b: after a take / stop / trail exit | 643 | 35 | 23 | 24 | 9 | 6 | 12 | 0 | 6 |
| be0.5d | a: after a centre exit | 477 | 25 | 18 | 32 | 6 | 7 | 8 | 0 | 6 |
| be0.5d | b: after a take / stop / trail exit | 163 | 20 | 14 | 39 | 3 | 6 | 3 | 0 | 0 |
| cut0.5d | a: after a centre exit | 715 | 27 | 20 | 31 | 5 | 9 | 8 | 0 | 4 |
| cut0.5d | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
| cut1d | a: after a centre exit | 715 | 27 | 19 | 30 | 7 | 7 | 8 | 0 | 6 |
| cut1d | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
| cut2d | a: after a centre exit | 715 | 27 | 19 | 30 | 7 | 6 | 7 | 0 | 5 |
| cut2d | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
