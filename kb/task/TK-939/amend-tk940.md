TK-939 amendment to PS-1212 (coordinator scope add 07.12.2026, after TK-940 / L-806) — written BEFORE any forward trade's flags are computed. Adds two TK-940 variants, frozen, counted side by side with the TK-938 flag; nothing of PS-1212 changes.

Numbers (tools/p42/tk938/combos.py `numbers`, the same TK-935 measures row, R = the signal): W = Wb_r_t (the single biggest bid level between L + 3 ticks and the best bid ÷ its distance-matched normal), D = Wb_bps_t (its distance under the best bid, bps), B = blink_bids (bid blink cycles ÷ update rows, [R − 30 s, R)), SB = sell_burst (taker sells [R − 10 s, R) ÷ the mean 10-s sells of [R − 60 s, R − 10 s); base 0 → 10 if sells > 0 else 0), PC = bid_cancel_add (bid cancels ÷ adds near + at L, 30 s).

Variant A (TK-940 money.py rule A, F1 pick): W ≥ 5 AND D ≤ 5 AND B ≥ 0.01911192813958497 (= p60 of B over TK-940's 575 trades, frozen) AND SB < 5; a missing number = no match.

Variant C (TK-940 prereg score pick S on 2025): score = min of four ranks — wall_near = W / (1 + D / 15), B, quiet = −SB, PC; rank(v) = the share of TK-940's 575 historical values ≤ v (reference arrays frozen in tools/p42/tk939/tk940_frozen.json; a missing number → rank 0); C = score ≥ 0.4487804878048781 (= TK-940's top-10 % cut, frozen). On the 575 historical trades this frozen rank gives exactly TK-940's C set (58 of 58, 0 mismatches) and A's 32.

Stored per trade beside S2 / S7 / S9 / combo: A, C, score, W, D, B, SB, PC and all 26 TK-938 numbers (JSON), so later variants can be scored forward without re-pulling (the compact L2 window of each trade is kept too).

Verdict for A and C: the same PS-1212 rule, each on its own hits (≥ 8 hits; V > 0 and hit stop share ≥ 2 × non-hit → «работает»; V ≤ 0 → «не работает»; else «не ясно»). Three filters are read side by side; none is chosen over another before its own verdict.
