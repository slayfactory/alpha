# TK-1125 per-lot fill cap (the turbo-critic's P / S1): Rust, tests, one pass, tables

> **Fix in progress (21.12, branch `t3/tk1125-fill-cap-fix`, В-356).** Critic FIX `docs/research/reviews/tk1125-critic-2026-12-21-fill-cap-reading.md`: (a) the rest of a split exit is capped every following second (taker pieces, `how` 1) — code, tests, CI green on d20532afc; (b) / (c) the false negatives / positives are one effect (the stored-book measure counts neighbours at 500 $, the engine cuts the later one; on the capped book 0 whole lots above 100 %, every cut lot sits in a full window): `fill_cap_check.py` B2; (c) owner «лин не может быть в выборке. это неторгуемо» (В-356): the primary pass is without LYNUSDT, the full pass is the reference. Binary `alpha-wickentry.5137042f`; passes on srv `/data/tk1125/fill-cap/dump-nolyn`, `dump-full`. Below: the numbers of the FIRST pass (92bec7d1d, uncapped rest, with LYN) until this section is replaced.

Branch `t3/tk1125-fill-cap` (master e1d0d37ae + `t3/tk1125-liquidity-coin-ban-rust-2` 3d6630198 merged; design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md`). The main task card [[TK-1125]] is untouched. Binary of the pass: `alpha-wickentry.a84bc363` (tree a7d49bb17), pass and tables on srv `/data/tk1125/fill-cap/`.

Owner words (21.12): «щас делай» (after: the coin ban does not catch the impossible lots, the per-lot cap does) · «ненене. есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо» · «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин».

## State

Compiled and green: GitHub CI on the head `a7d49bb17` — GC (ubuntu, windows, one worker; clippy `-D warnings`, the hand-tape tests of `fillcap_tests.rs` incl. the new keys-off bit test) and Quality (strict lints, lint budget 8) all success. One engine pass (4 MACD books x 5 rows = 20 cells, wall 62 s, base 58 s for 72 cells of the coin-ban pass), tables, cross-check, checks below. `tools/p42/tk1125/fill_cap.sh build | cells | run | tables | equal | fetch`; glue `fill_cap_cross.py`, `fill_cap_check.py`.

Rows (cell id = k x 100000 + book cell): none · `fs=1` (the side rules alone: side-aware touch and taker exits, no cap) · `fc=100` (each resting fill capped at 100 % of the $ traded on our side at our price or better in its second; a partial fill: the unfilled entry is cancelled, the unfilled maker exit is walked on from the next second) · `fc=25` · `fc=100;cb=1` (cap + coin ban P, **a label**: the ban is not a bar of this pass). Nothing is dropped: a refused or part-filled lot is a partial fill (Drop basis: the turbo-critic's § 5).

## Result (measured; the engine's own money, `tables.md`, `books.tsv`)

Net $ per book, whole window Oct 1 – Dec 18 (lots in brackets):

| book | none | fs (side rules) | cap 100 % | cap 25 % | cap 100 % + P (label) | P alone (coin-ban run) |
|---|---|---|---|---|---|---|
| off | 15 338 (4006) | 15 059 (4005) | **13 562** (3941) | 12 146 (3830) | 8 300 (2248) | 8 620 (2272) |
| stop | 9 800 (3797) | 9 937 (3797) | **8 717** (3754) | 7 675 (3683) | 5 167 (2149) | 5 220 (2160) |
| c2 | 5 964 (4935) | 5 881 (4930) | **5 068** (4901) | 4 721 (4853) | 2 906 (2788) | 2 980 (2788) |
| c4 | 5 608 (4919) | 5 518 (4917) | **4 879** (4882) | 4 590 (4823) | 2 884 (2781) | 3 007 (2784) |

- Filled $ (sum of share x 500 $) against none: cap 100 % 97.0 / 97.5 / 97.9 / 97.8 % (off / stop / c2 / c4), cap 25 % 91.6 – 94.0 %. Lots part-filled at entry (share < 1): cap 100 % 95 / 89 / 125 / 128; lots with a split maker exit 767 / 340 / 0 / 24.
- DD $ (worst month; real = the book's `dd`, mtm = `dd_mtm_close_usd`): off 2094 / 5170 → cap 100 % 2108 / 5184; stop 661 / 838 → 667 / 839; c2 691 / 741 → 714 / 767; c4 637 / 712 → 640 / 719. The cap does not lower the drawdown (marks keep the full size open until the last piece: conservative).
- By month, net $ Oct / Nov / Dec, none → cap 100 %: off 6 928 / 4 581 / 3 829 → 6 662 / 4 466 / **2 434**; stop 3 953 / 2 738 / 3 110 → 3 807 / 2 724 / **2 185**; c2 2 132 / 2 029 / 1 803 → 1 990 / 2 018 / **1 060**; c4 2 741 / 1 247 / 1 620 → 2 565 / 1 210 / **1 105**. The cut sits in December (−36 % / −30 % / −41 % / −32 %), October −4 … −7 %, November −0.5 … −3 %. Lots by month in `tables.md`.
- LYNUSDT (net $ whole window, lots), none → cap 100 % → cap 25 %: off +1 399 (113) → +181 (93) → +13 (83); stop +918 (108) → +85 (89) → +9 (79); c2 +443 (151) → −162 (131) → −138 (121); c4 +230 (151) → −123 (131) → −105 (121). December alone, off: +1 475 (58 lots) → +254 (38) → +105 (28). With the ban P the coin has 0 December lots.
- AKEUSDT: off +200 (189) → +159 (189) → +134 (186); stop +426 → +439 → +461; c2 −129 → −95 → −95; c4 −469 → −451 → −418. The cap hardly touches it (99 % of its $ filled at cap 100 %, 95 – 97 % at cap 25 %); its measured result is not an artefact of the cap.
- Top 10 coins by net $ cut, cap 100 %: LYN alone is 1 218 of 1 777 $ cut (off, 69 %), 833 of 1 084 (stop, 77 %), 604 of 896 (c2, 67 %), 353 of 728 (c4, 48 %); the next coins cut 20 – 77 $ each (EVAA, PTB, EDEN, SKYAI, AGT in off; EVAA, PTB, POWER in stop; AIOT, TAKE, PORTAL in c2; AIOT, POWER, UAI in c4). Every row in `cut.tsv`, the top 10 of all 16 (book, row) pairs in `tables.md`.
- The cap against the coin ban (the owner's «монеты в которые в целом нельзя заливаться»): the cap leaves 88 / 89 / 85 / 87 % of each book's net and 97 – 98 % of its filled $; the ban P leaves 56 / 53 / 50 / 54 % of the net and 56 % of the lots. On top of P the cap changes little (off 8 620 → 8 300, stop 5 220 → 5 167, c2 2 980 → 2 906, c4 3 007 → 2 884). After the cap, P still removes 43 / 42 / 43 / 43 % of the filled $ (off 829 k of 1 942 k$): that money traded at our price in the second of the fill. What the cap cannot see — slippage and depth of taker exits / stops («огромные проскальзывания», «незакрытия»), the queue ahead of a resting order — is exactly what only a coin-level rule could stand for. This pass does not measure that part (see Not measured).

## Checks (A – C in `check.txt`, `fill_cap_check.py`; `Wall: 62 s`)

- **Keys off = stored, byte for byte** (`fill_cap.sh equal`): the no-key cells 0 / 1001 / 26 / 52 of the new dump against the stored site dump `/data/tk1125/retune-site-macd/dump` — `fills.tsv` (4006 + 3797 + 4935 + 4919 = 17 657 lots), `book.tsv`, `marks.tsv`, `positions-all.tsv`: 16 of 16 md5 EQUAL. Unit test `the_keys_off_give_the_stored_bits` (w = 1.0 to the bit, no matching $, no pieces, weighted $ = stored $ to the bit). A second pass with another binary (`ef35de9d`) gave the same md5 for `fills.tsv`, `fills-cap.tsv`, `book.tsv`, `marks.tsv` (deterministic).
- **A. Hall's condition on the entries, 0 violations**: for every one of the 17 478 cap-100 entries, the granted $ of the same side, as deep or deeper, in its second, is <= the matching $ the engine measured (worst excess 0.0000 $). The exit pieces of a blended maker-exit row are not in the dump: the check is by entries, a necessary condition, not the whole of Hall's with exits.
- **B. The matching $ is the fill-realism measure's**: of the 17 380 entries that both the capped and the stored book hold (same book, coin, side, entry ms and price), `m_in_usd` equals `mkt_in_fill` (the Rust measure that the aggTrades recount confirmed) in all 17 380 (worst relative difference 0). Where the measure says «ours / market > 100 %» the engine granted less than the whole lot in 87 of 95 (off), 81 of 89 (stop), 118 of 130 (c2), 121 of 134 (c4) lots; the two disagree on 12 – 17 lots per book (8 – 13 whole although the measure says > 100 %, 4 part-filled although it says <= 100 %): the pool of neighbouring fills differs in the capped book (they are part-filled or refused), not traced lot by lot.
- **Tests**: the hand-tape tests (predicate, matching $ half-open / other aggressor / zero volume, 500 $ against 45.2 $ = 0.0904, seven lots on one print, Hall's later fill, side-only, side-aware touch, zero-volume touch, exit in two pieces with the blended net, stop exit side, rest-walk start) all pass on GitHub CI.

## Cross-check: cap 100 % against the fill-realism `scaled net` model (`cross.md`, `check.txt` C)

| book | model: scaled net (fill second) | engine cap 100 % | engine - model | engine fs | engine cap 25 % |
|---|---|---|---|---|---|
| off | 12 306 | 13 562 | +1 255 | 15 059 | 12 146 |
| stop | 5 027 | 8 717 | **+3 689** | 9 937 | 7 675 |
| c2 | 5 193 | 5 068 | −125 | 5 881 | 4 721 |
| c4 | 4 878 | 4 879 | +2 | 5 518 | 4 590 |

Why they part, by group of lots (net $ stored / engine / model, `check.txt` C; lots joined by book, coin, side, entry ms and price):
- **Entry capped (share < 1)**: model and engine agree (off 582 / 240 / 239; stop 410 / 125 / 70; c2 607 / 112 / 148; c4 507 / 120 / 141). **Refused lots** (a touch with no matching print: not in the capped book): the engine gives 0, the model about 0 (off 1 196 stored → model 17; stop 706 → −138). **Untouched lots**: 10 806 → 10 794 vs model 10 920 (off).
- **Exit split only (entry whole, maker exit part-filled)**: the whole gap. off 744 lots, stored +2 754, engine +2 515, **model +1 130**; stop 330 lots, stored +4 574, engine +4 563, **model +1 288**; c4 21 lots 190 / 188 / 83; c2 has none (its exits are MACD taker exits). The model values the unfilled part of the exit at 0; the engine walks the rest on from the next second and sells it a second or more later at the then live centre — it keeps 91 – 100 % of the stored net of these lots.
- Lots only the engine holds (the rung re-armed after a refusal): 20 – 38 per book, −127 … +12 $. Fs effect (side rules without the cap): off −279, stop +137, c2 −83, c4 −90 $, i.e. 1 – 2 % of the net: the F1 / F2 realism is small beside the cap.
- Reading (label **model**, not a verdict): the engine's cap-100 net is the optimistic end of the exit side (a delayed fill with no queue ahead and no impact, the position stays open longer) and the scaled net is the pessimistic end (the unfilled exit is lost); on the entry side the two agree. The book is therefore **off 12.3 – 13.6 k, stop 5.0 – 8.7 k, c2 5.1 – 5.2 k, c4 4.9 k** (cap 100 %); at cap 25 % (S1) the engine gives 12.1 / 7.7 / 4.7 / 4.6 k. The `stop` book carries the most exit-side uncertainty (maker exits split in 340 lots with +4.6 k of net).

## Not measured / not done

- `retune fill-real` on the capped dump (the notes' acceptance item 5): fillreal does not read `fills-cap.tsv`; the entry-side check B / A above stands in for it. Exit pieces are not in the dump.
- Taker-exit slippage and the depth of a stop: not capped (resting depth is not in the prints) — the part of the owner's «риски огромных проскальзываний … незакрытий» that this pass cannot see.
- The queue ahead of a resting order is not counted at cap 100 % (cap 25 % is a stand-in, S1); our own price impact on the next prints is not counted. Both flatter the engine's number.
- Extra row `P` alone was not re-run: the P-alone column is the coin-ban run's stored dump.

## Deviations from the design (stated)

- A maker exit split is ONE row with a blended net, not a Fill row per part (realised $ of the early piece is booked at the lot's last exit; the marks keep the full size open until then, so the marked DD is conservative). `Fill.parts` = the number of splits (0 = whole exit), so «lots with a split exit» = parts > 0.
- Hall's pool = entries and maker exits of one side together (as `fillreal` groups them: book, coin, side, role); the stop-restart re-walk of an earlier lot (`scfg.restart`) is not capped; `how` 33 (maker target) is not capped; netting (`how` 21) counts rows; `endlots.tsv` and the margin labels are not weighted.
- The refusal counters `fill_zero` / `fill_part` / `exit_part` of the design § 6 item 6 are not in `Drops`; `fills-cap.tsv` carries `w`, `m_in_usd`, `parts` per lot instead.
- An extra row `fs=1` beside the four asked, to tell the cap from the F1 / F2 effect.
- The branch was checked out under the local name `t3/tk1125-per-lot-fill-cap` (the other worktree holds `t3/tk1125-fill-cap`) and pushed to `origin t3/tk1125-fill-cap`.

## Next

1. Critic on the reading (design § 7): the capped / uncapped label (cap 100 % is the engine's optimistic exit end, the model the pessimistic end: which one stands in the book), the LYN December rule (LYN is 48 – 77 % of the cut, December −30 … −41 %), the S1 sign (cap 25 % lowers every book, by 6 – 12 % of the cap-100 net), and whether the coin ban P is still wanted as a bar once the cap exists (P removes 39 – 43 % of the net that the cap leaves; the part the cap cannot see is the taker side).
2. If the exit-side range matters for a decision: a row with the maker exits uncapped (entry-only cap) and one with the whole remainder of a split exit dropped, one more pass of the same driver (60 s).
3. `fill-real` on the capped dump (read `fills-cap.tsv`) if the critic wants the check by exits too.
