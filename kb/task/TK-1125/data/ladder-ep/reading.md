# TK-1125 the ladder inside an armed episode: result and reading (seen data 12.12.2025 – 13.11.2026, measured; nothing registered, no critic record: my reading, not a verdict)

Owner words: «лимиток может быть сколько угодно много» · «лимитки следуют за ценой» · «это не должно быть переносимым это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете свои рисунки».
Thesis: inside an armed episode a ladder refitted on the episode's own first wicks catches more of the coin's own drawing than the ladder fitted before the episode.

## What was run
- Code `tools/p42/tk1125/ladder_ep.py` (imports `levers.py`, not edited), `ladder_ep_agg.py`, `ladder_ep_reading.py`, 10 tests passed on srv. 13 settings, one at a time against the levers base, on the same decoded tape; top 20, armed 24 h, 500 $ a rung, fees 1.4 / 3.5 bps, exits as the base (target at / half way to the pre-wick centre, 600-s time-out).
- **The variant (resting / virtual, f 1 / 0.5) of each of the 5 713 trading windows is FROZEN at the base's choice** (turbo-critic point 1); the 5 841 stand-aside windows stay aside. So only the ladder differs from the base.
- Base replay = the levers casebook: 8 533 fills, +16 765.91 $, 8 533 of 8 533 fills matched, max |difference| 0.000000 $; 1 412 armed episodes and 283 bursts in the armed time (103 with a fill) as in the levers selector row.
- Settings: a1 refit on the episode's own wicks so far (≥ 2, else the base ladder); a1c the same with a wick known at its candle close; a2 earlier bursts + own wicks; a3 one rung at each own wick depth (count = wicks, ≤ 20); b10 / b20 10 / 20 rungs a side at the 15 – 85 % depth quantiles of the earlier bursts; a1b10, a1b20, a2b10, a2b20 combined; c exit target follows the live centre (the entry rungs follow the Kalman centre every second already in the base); a1b10c.
- A wick = a burst of `coin_fit` (events of one coin and side within 10 min), its depth = `depth_sig`; it counts from the first 1-s decision after its extreme print (decision at u uses prints < u, active from u + 4 ms).
- Checks: 357 of 357 episodes with one burst (no refit) have fills identical to the base under a1; of the 11 203 fills that differ between a1 and the base none is earlier than the instant the 2nd own wick is known (a3: 10 885, none).
- Wall: vf ≈ 1 min, run 242 s (8 niced shards, 13 settings; base levers pass 16 min), agg 58 s.

## Result (money in $, fills; vessels win / small minus (loss ≤ 5 $) / tail (loss > 5 $))
| setting | fills | $ | tails n / $ | at a wick (≤ 2 s) fills / $ | far (> 10 min) fills / $ | max $ open on one coin | bursts caught of 283 |
|---|---|---|---|---|---|---|---|
| base | 8 533 | +16 766 | 1 347 / −34 019 | 272 / +3 533 | 7 501 / +11 846 | 5 000 | 103 |
| a1 refit, own wicks | 14 072 | +12 646 | 1 963 / −50 978 | 281 / +4 264 | 13 036 / +7 254 | 6 000 | 101 |
| a1c (candle close) | 14 068 | +12 154 | 1 966 / −51 040 | 269 / +3 861 | 13 036 / +7 254 | 6 000 | 98 |
| a2 earlier + own | 8 500 | +16 465 | 1 344 / −34 217 | 275 / +3 513 | 7 496 / +11 972 | 5 000 | 104 |
| a3 rung at each own depth | 13 678 | +12 764 | 1 740 / −41 576 | 232 / +3 135 | 12 688 / +8 629 | 8 000 | 102 |
| b10 | 14 460 | +34 208 | 2 362 / −61 204 | 578 / +7 836 | 12 415 / +22 569 | 10 000 | 109 |
| b20 | 27 229 | +69 586 | 4 475 / −116 886 | 1 143 / +15 436 | 23 184 / +45 818 | 20 000 | 109 |
| a1b10 | 25 665 | +24 230 | 3 616 / −96 641 | 575 / +8 707 | 23 622 / +12 185 | 12 000 | 105 |
| a1b20 | 49 849 | +48 632 | 7 049 / −189 486 | 1 143 / +17 334 | 45 829 / +24 212 | 23 500 | 105 |
| a2b10 | 14 382 | +33 818 | 2 355 / −61 314 | 575 / +7 652 | 12 402 / +22 727 | 10 000 | 111 |
| a2b20 | 27 067 | +68 826 | 4 464 / −117 057 | 1 144 / +15 362 | 23 144 / +46 100 | 20 000 | 111 |
| c live exit | 9 422 | +17 385 | 985 / −22 982 | 279 / +3 510 | 8 281 / +12 235 | 5 000 | 108 |
| a1b10c | 32 062 | +29 053 | 2 735 / −63 265 | 591 / +8 232 | 29 827 / +18 573 | 10 000 | 107 |

Resting orders a ladder holds on a coin while armed = 2 × rungs × 500 $: 5 000 (5 a side) / 10 000 / 20 000; positions open at once on one coin: base never above 5 000 $ (0 coins over 5 000); b10 17 coins over 5 000; b20 80 coins over 5 000 and 20 over 10 000; a1b20 82 and 25.

## Reading (my reasoning, not a verdict)
1. **The thesis does not hold as money: a1 −4 120 $ against the base** (episodes 86 better +5 201 / 93 worse −9 321 / 1 233 equal; coins 27 better +3 577 / 39 worse −7 697). Three episodes hold −5 105 $ of it (PTBUSDT 21.10 −2 419, AINUSDT 03.10 −1 788, AGTUSDT 22.10 −898); without them a1 would be +985 $, without its 3 best episodes (EVAA 12.07 +903, ESPORTS 07.06 +308, EPIC 09.08 +277) −5 608 $. The refit is the same at every rung count: a1b10 − b10 = −9 978 $, a1b20 − b20 = −20 954 $; the pooled refit a2 is neutral (−301 $, −390 $, −760 $).
2. **"Catches more of the coin's own drawing": only a small part, and not in bursts.** At a wick (fill within 2 s of a catalogue wick extreme, the owner's object) a1 has 281 fills +4 264 $ against 272 fills +3 533 $: +731 $, episodes 17 better +1 071 / 15 worse −340, coins 12 better / 9 worse; losing fills 11 against 15. Bursts caught (a fill in [first event − 1 s, last event + 600 s]): 101 of 283 against 103 (2nd burst 60 of 159 against 54, 3rd and later 41 of 124 against 49); a1c 98. The first burst of an episode is never in the armed time (arming starts at its candle close), so the refit only ever serves the later bursts.
3. **The loss is the grid away from a wick**: a1 has 13 036 far fills (> 10 min from any catalogue wick) against 7 501, +7 254 $ against +11 846 $, tails −45 638 $ against −29 097 $. By rung the refit puts fills deeper: rung 5 holds 1 054 fills against 231 (rung 1 6 221 against 5 128); after two own wicks a1 has 8 899 fills +1 577 $ against the base's 3 360 fills +5 697 $ in the same part. Cause (my reading): the five rungs at the 15 – 85 % quantiles of two or three own depths sit in a narrow band at depths the coin has just reached, so they fill again and again between the wicks; the middle rung of the own ladder is shallower than the base's in 146 of 362 episodes and deeper in 216.
4. **More rungs (b10, b20) is size, not shape.** Money ×2.04 and ×4.15 for ×2 and ×4 rungs; fills at a wick ×2.1 and ×4.2 (578, 1 143); bursts caught 103 → 109 → 109 (the same wicks, more positions on each); max open $ 10 000 and 20 000 on one coin; tails −61 204 $ and −116 886 $ (×1.8, ×3.4). Money per $ at once is 3.4 / 3.4 / 3.5 (base / b10 / b20), the same. The wick part scales the same (73 and 77 coins better of 99). It buys nothing the 500-$ base does not, and the 20-rung ladder holds up to 20 000 $ on one coin.
5. **Limits following the price on the exit (c) is a different thing: +619 $, time-outs 405 against 3 127, tail fills 985 against 1 347 (−22 982 $ against −34 019 $), but wins 42 758 $ against 52 439 $ and small minuses 1 381 (−2 390 $) against 734 (−1 654 $).** Episodes 223 better +9 357 / 319 worse −8 737, coins 52 / 46; at the wick 279 fills +3 510 $ against +3 533 $ (episodes at the wick 13 better +347 / 53 worse −370, coins 8 / 29). The live target turns a time-out into an earlier small exit; the money stays where it was, the tail count falls by 27 %.
6. What works, what does not: the wick fills of every setting stay positive (5-rung settings: coins up / down a1 35 / 2, a2 37 / 2, c 39 / 0; losing fills 10 – 16 of 232 – 281) and the base's 272-fill part is unchanged by the pooled refit (a2 275 / +3 513 $); what a refit on the coin's own wicks adds is a grid far from the wick. Next to try, as a lead and not a result: the refit ladder only for the fills at a wick (a rung count and depth from the episode's own wicks, switched off 60 s after the extreme), the live exit target only after the first 10 s, and a minimum spread of the own rungs (not narrower than the base's) so two similar wicks do not pile five rungs at one depth.

## Not checked / limits
- 13 settings on seen data, one pass, nothing registered, no critic record; the money figures are a description, the split by wick distance is the turbo-critic's (base: 272 / 222 / 538 / 7 501 fills reproduced).
- The variant of each window is frozen at the base's choice; a re-choice under each ladder (the levers' way) was not run, so a setting that would flip the choice is not shown.
- A wick is a coin_fit burst (3 574 bursts, 3 391 with a depth) known at the first 1-s decision after its extreme print (≤ 1 s later than the instant); the extreme of a burst still running is counted only when the burst's final extreme is past (conservative). Not tested: wicks the catalogue does not list.
- No queue, no impact, a fill = a print strictly through the level by a tick; the 4 ms is counted on every order; a rung holds one position at a time (the base rule), so a refit that moves a rung leaves its old position open.
- Capital: 500 $ a rung as asked; the open-at-once figures are from the fills' entry and exit instants, the resting-order figure is the ladder size.

Files: `settings.csv`, `by-wick-distance.csv`, `by-own-wicks.csv`, `bursts-caught.csv`, `bursts.csv`, `episodes.csv` (per episode, every setting: $, fills, tails, at-wick $), `coins.csv` (per coin: $, vessels, at-wick $, max open $), `fills.csv.gz` (every fill of every setting), `exits.csv`, `months.csv`, `check-identical.csv`, `reading-*.csv` / `reading-tables.md`, `ladder-ep-report.md` (the aggregation's own tables).
