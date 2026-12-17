# TK-1125 trailing stops and exits at the live Kalman centre - reading (executor, 17.12.2026; NOT read by a critic, my own reasoning, not a verdict)

Seen data 12.12.2025 - 13.11.2026, same 8 533 fills as `breaks.py`. Owner words: «трейлы надо сделать и какие нибудь выходы по возврату к калману или под него» · «раньше центра и позже центра» · «10% тоже сделай» ·
«мы в рамках одной монеты смотрим стратегию» / «не приводить средние числа». The headline is PER COIN (`exits-trail-report.md`, `casebook.md`); the rule-level sums over all coins are detail (`rules-detail.md`, `rules-h600.csv`, `rules-hend.csv`).

## Per coin (the coin's own setting, chosen at each episode start from its earlier closed fills only, 1 519 options, margin 0 $)
- Coins where the own choice beat the 600-s base on the later episodes: 34 of 59 (24 lost, 1 equal); coins with >= 5 armed episodes: 24 of 42 (18 lost). Later episodes: 183 up / 132 down / 20 same (of 335).
- Blind check, a random setting per episode from the same options (200 draws): 22 / 26 / 31 coins beat the base (5th / 50th / 95th percentile); the observed 34 is above all 200 draws, but this is the WEAKER null. The verifier's blind check, the chosen settings SHUFFLED across the episodes (1 000 draws): 30 / 35 / 39 coins beat the base (p5 / p50 / p95), so 34 of 59 sits at the median: the per-coin choice shows no signal over a shuffle. With the 600-s options only: choice 31 of 59, random 18 / 22 / 27.
- Margin 100 $: 29 of 59 (19 lost). 600-s options only, margin 0: 31 of 59 (26 lost); >= 5 episodes 20 of 42 (21 lost).
- The risk sits in the no-time-out settings: the choice picks a `noTO` setting in 267 of 335 later episodes. 7 coins have a later episode below -500 $ under their own choice, 0 under the 600-s base. Worst: AINUSDT 26.10.2026 (`noTO T125`, 105 fills) +286 $ base -> -6 990 $;
  NFPUSDT 30.06.2026 (`noTO hold`) -180 -> -5 745 $; ESPORTSUSDT 16.06.2026 -266 -> -2 357 $. With the 600-s options only: no later episode below -500 $.
- Best later episodes: BULLAUSDT 06.04.2026 +93 -> +1 454 $ (`noTO T200`), UAIUSDT 07.11.2026 -389 -> +254 $, AKEUSDT 26.08.2026 +263 -> +823 $.

## Rule level (sums over all coins and fills, not a result for a coin; reference = the 600-s base 16 766 $)
- Targets at the live centre (replaced each second, taker when already marketable): 10 % / 25 % of the way -8 638 / -4 431 $; 50 % +20 $; 75 % +1 858 $ (54 coins up / 44 down, episodes 267 / 285); at the centre +130 $; past it by 10 / 25 / 50 / 100 %: -1 029 / -1 470 / -1 556 / -2 437 $.
  The 75 % target: saves 986 of the 1 805 «in plus then minus» fills (+15 144 $), cuts 4 035 base wins (-19 496 $); resting fills +2 245 $, virtual fills -387 $ (a virtual fill is entered after a 25 % retrace: the short targets are already passed).
- Trails in the fill's own units (x = share of the way to the live centre, Y = share of the best profit given back): the age is the lever. fix x0.10 Y0.25: -10 639 $ at age 0, -8 782 at 1 s, -7 872 at 3 s, -6 046 at 10 s, -2 442 at 30 s (the turbo-critic's «first second»: reproduced).
  x0.50 Y0.75: +118 / +579 / +810 / +1 434 / +1 754 $ at age 0 / 1 / 3 / 10 / 30 s (age 30: 34 coins up / 55 down, episodes 126 / 202; saves 605 of the 1 805, +9 681 $, cuts 1 076 wins -7 594 $). centre Z1: +886 .. +979 $; cross Y0.5: +184 .. +244 $.
  38 of 75 trails are above the base, the best +1 754 $: the trails give back almost all they save in cut wins.
- Combos (half at a target, rest on a trail): best +1 656 $ (T75 + fix x0.5 Y0.75 A30), below the target alone (+1 858 $) and the trail alone (+1 754 $); 98 of 675 above the base.
- No time-out (reference 8 932 $, 682 positions marked at the episode end): every rule stays below the 600-s base 16 766 $ (best trail 13 747 $, best combo 13 847 $, best target 10 824 $ = T200); peak open positions up to 31 (base 15); the no-time-out per-coin choice is what produced the -6 990 / -5 745 $ episodes.
- Wick split of the rule rows (`by-wick-*.csv`, `rules-*.csv` columns `wick0..3`): the T75 gain is +304 $ within 2 s of a wick and +1 591 $ farther than 10 min.

## What works, what not, next
- Per coin, no setting is up on most coins: the 75 % target (resting fills only) is up on 54 coins, down on 44, equal on 1 (of 99; `per-coin-h600.csv.gz`, option 4); the trail armed at half the way after 30 s is up on 34, down on 55, equal on 10 (option 78). Detail line only, not the headline: the totals over all coins are +1.9 k$ (target) and +1.8 k$ (trail) of 16.8 k$.
- Does not work: any stop armed in the first seconds or at 10 / 25 % of the way (-2 k$ .. -10 k$); targets past the centre; no time-out in any form as a rule for all coins.
- The coin's own choice shows no signal over a shuffle of the chosen settings (34 of 59 at the median of 30 / 35 / 39; the 200-draw random-setting null, 22 / 26 / 31, is the weaker one), and the 1 519-option choice puts a few coins into a deep no-time-out episode: next count = the choice among the 600-s options with a hard cap on the open loss per episode, and the same choice over >= 40 earlier closed fills.
- Not checked: re-fills of freed rungs (frozen variant, no later fill is simulated), liquidation / margin of positions held for days, queue position of the limit that is re-placed each second, a critic read.

## Reconcile (all from the stored data, `reconcile.csv`)
8 533 fills, tape read for all; base net recomputed 0.0 bps diff; my 600-s print equals the stored time-out exit 3 127 of 3 127; the 1 805 fills / -31 571.70 $ and the 8 222 that reached +10 bps reproduced; the live centre of the fill second equals the stored centre for 5 840 of 5 840 resting fills;
117 paths end at a missing day and 20 at the tape end (marked there). Earliest target exit 4.0 ms after the fill (the first print at or after fill + 4 ms; 3 841 maker fills and 3 416 marketable takers within 20 ms of the fill over all 9 targets; the base has 382 + 175).
