# TK-1125: PS-1461, amendment 1 - long and short read apart (22.12.2026, before the run)

Owner: «мне кажется лонги надо отделить от шортов и пустить двумя стратегиями. ка кдумаешь?»

The cells do not change: a position is already one coin and one side, so the engine's lots split without a new run. Every table of § 4 is printed for all, long, short: $ and bps by month and phase, the pairs A2 - A1, the signal against its mix, the money of waiting in minus, МПП / МПУ. The 500 $ reading is added for a long-only and a short-only account.
Seen before this was written (stored cells of PS-1460, `two-set/side.py`, $ a phase, Oct / Nov / Dec): cell 4030 long +1 711 (572 / 576 / 563), short +534 (-141 / -171 / +846), difference +12.8 bps [-5.2 .. 29.9]. Part A: P long +1 211, short +493; 12/104/42 alone long +2 207, short +1 881.
Decision rule: separate settings for the sides are proposed only if the difference between the sides of (cell - A1) has a 95 % band without 0 (3-day blocks). Otherwise one setting, two ledgers. No setting is picked per side on these days.
