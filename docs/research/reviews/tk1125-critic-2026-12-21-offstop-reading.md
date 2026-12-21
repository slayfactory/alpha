# TK-1125 critic: the offstop reading (PS-1448 + amendments 1 – 7, PS-1459), 21.12.2026

Object: branch `t3/tk1125-offstop-run` @ 83a9c96de, `kb/task/TK-1125/offstop/` (README, `readings-{main,nolyn}.md`, `labels-{main,nolyn}.tsv`, the view and pair tables), the label glue `tools/p42/tk1125/offstop_read.py`. Registration: Chronicle PS-1448 § 6 (reading rule), PS-1450 C (= `offstop-amend-1.md` item «False positive», the H-J trial correction), PS-1452 (sensitivity rows), PS-1459 § 3 (routing guard), L-1073 «P-BAR: 250».

Owner words (relayed by the coordinator): «лин не может быть в выборке. это неторгуемо»; «лин убираем не потому что он плохой. а потому что там так мало объёма что видишь движения большие а денег нет. это свойственно пустым монетам».

**Verdict: FIX** (F1 one label rule gap, 6 label lines, one of them primary; F2 – F3 README text). No rerun, no code change in Rust.

Scope vs owner words: LYN-out primary follows «лин не может быть в выборке. это неторгуемо»; his reason «это свойственно пустым монетам» is a class, the primary removes 1 coin of it (F2).
Speed first: the LYN-out set took 23 min srv wall (measured), passes 74 – 145 s under the 341 s stop rule; this review needs no rerun; S-coin costs about one more 23-min set (R1).
False positive: S* is best of 15 on H-J; the trial correction holds C2P / C4P best at «partly» (counts 2 / 1 of 15 without LYN, 7 / 4 with); C2P default «stop above» stands against a weak reference (calmar 0.37 / 1.78); under no effect 1.2 of 24 tails are expected «stop above»; the routing carries no S-coin veto yet (не посчитано).
False negative: F1 reads 6 «selected only» lines as «undecided» where the written rule gives «partly, toward the stop» (1 primary, C4P best c1 without LYN); the day bootstrap cannot see the thin-coin objection (coins and lots are not resampled).
Drop basis: 6 conditions (5 of PS-1448 § 7: stop level, G, cost rows, equal-drawdown scale, the row without 23 Oct; + LYN out on the owner's order), 0 checked as detectors, 6 only label.

## Scope vs owner words

The owner's order removes LYNUSDT from the sample because it is untradeable. The run makes LYN-out the primary and keeps the registered sample (LYN in) as the second line, marked «registered sample, includes LYN (owner: untradeable)». That matches his first sentence. His second sentence gives the reason as a class («это свойственно пустым монетам»): LYN-out removes one member of that class, the rest (AKEUSDT, the registered S-coin partner; the thin lots of S-part) is still in the primary. See F2.

## Speed first

The LYN-out set took 23 min of srv wall (measured, README § 5), passes 74 – 145 s against the 341 s stop rule; the lock waits (181 s) came from other executors. Nothing in this review asks for a rerun. The one missing registered row that blocks routing (S-coin) costs about one more such set (R1).

## Checks done (recomputed from the tables, not from the readings)

1. **Two labels recomputed from `nolyn/tables/c1-<C>-default/combos-cells-<host>.tsv` (row `stop`, `ihs=0.1;sg=10`) and `nolyn/offstop-tables/offstop-pairs-<host>.tsv` (`cell_name` «OFF + stop ihs=0.1;sg=10», `ref_kind` macd, cost c1):**
   - C2P default c1: E band H-J 31.75 … 156.50, H-H 4.75 … 52.79 (both 5 % ends > 0: «stop above»); trial count 15 of 15 (≥ 8); M 3/0/0 and 3/0/0 (≥ 2); X «cell» on both; new highs «agree» on both → «tight stop above MACD at equal drawdown». **Matches.**
   - C4P default c1: H-J 24.91 … 142.82 («stop above», count 15 of 15), H-H −0.21 … 43.17 («inside») → «partly, toward the stop». **Matches.**
2. **Trial counts** (the 15 PS-1442 tails X 0.1 / 0.3 / 0.5 / 0.7 / 1 % × G 10 / 30 / 60 s with `off_eq_lo` > 0 against C at c1, H-J): nolyn C2P best 2, C4P best 1, both defaults 15; main C2P best 7, C4P best 4, defaults 15. **All six match the README.**
3. **S* books:** c1 ret 70.2185 % / 44.9463 %, `dd_usd` 1 002.755 $ / 756.31 $ (H-J / H-H, nolyn); main 78.8651 % / 52.1305 % at the same drawdowns to the cent. The scaled return checks: 70.2185 × 1 196 / 1 002.755 = 83.77, the view's `off_eq_ret_pct` 83.78 (C4P default H-J). **Matches.**
4. **Days:** blocks 2026-10, 2026-11, 2026-12 (1 – 18) = 31 + 30 + 18 = 79 UTC days. **Matches.** Drop-day check outside the window: max |x_calmar − calmar_days| = 0 on 148 cells a host, both sets (printed).
5. **The LYN-out rerun is a fair stand-in for a post-hoc filter:** `nolyn/gate-fills.txt` 8 of 8 «fills equal (ep dropped)», the comparison is `awk '$5 != "LYNUSDT"'` on the main fills (entry and exit of every lot) against the LYN-out fills. The other coins' books are the same books; only sums, marks and drawdown move. Disclosed in README § 1 as a deviation on the owner's order, with the registered set kept as the second line. **Fair and said.**
6. **S-coin / S-part are not required before a label stands.** PS-1452: «The main label stays the reading. A sensitivity label does not replace it.» They enter only the routing guard of PS-1459 § 3. There S-part has its own fallback («S-part: не посчитано», vetoes nothing); S-coin has none, so the guard cannot be read and routing is «не посчитано» for every C, as the README writes. **No FIX on the labels for this; the routing stays open until S-coin is run (R1).**

## FIX items

**F1. The «selected only» H-J leg is turned into «inside the band»; the registered text does not say that, and it changes 6 label lines, one primary.** `offstop_read.py` line 150 sets the H-J E of S* to «inside» when the trial count is below 8. The registered rule (PS-1450 C): «On H-J the S* leg counts as «stop above» … only if … ≥ 8 of the 15 … Otherwise the H-J leg is printed as «selected only», **and the label for that C cannot be above «partly»**.» The consequence written is a cap at «partly». PS-1448 § 6 gives «undecided on 79 days» only when «E inside the band on both hosts, or on opposite sides»: an H-J band of 3.26 … 75.54 is neither. «Partly, toward the stop» needs «E on that side on at least one host and on the other side on neither»: the H-J E is on the stop side. So the written rule gives «partly, toward the stop» for these lines:

| set | C | setting | cost | printed | by the written rule |
|---|---|---|---|---|---|
| nolyn | C4P | best | **c1 (primary)** | undecided on 79 days | partly, toward the stop (H-J leg selected only) |
| nolyn | C4P | best | c2, c3 | undecided on 79 days | partly, toward the stop (H-J leg selected only) |
| nolyn | C4 (old reading) | default | c1, c2 | undecided on 79 days | partly, toward the stop (H-J leg selected only) |
| main | C4 (old reading) | best | c3 | undecided on 79 days | partly, toward the stop (H-J leg selected only) |

Fix: relabel these 6 lines to «partly, toward the stop» with the note «H-J leg selected only (n of 15)», regenerate `readings-*.md`, `labels-*.tsv` and the README § 3 table. Consequences in the README: C4P best reads «partly, toward the stop» in both sets at c1, so «the label moves without LYN» for C4P best becomes «no» on every cost row (both sets then read «partly» on c0 – c3); the «moves» column of the old-reading C4 rows must be recomputed the same way (C4 best c3 then moves, since main reads «partly» and nolyn stays «undecided»); the README's own explanation («P at `best` stops at «partly» through the H-J correction») then holds for C4P best too. No routing changes: «partly» routes nothing. If the coordinator prefers the executor's reading, it is a change of the rule after the run and needs an amendment, not an edit (PS-1448 § 6, last line).

**F2. README § 1 quotes only the first owner sentence.** Add the second one verbatim («лин убираем не потому что он плохой. а потому что там так мало объёма что видишь движения большие а денег нет. это свойственно пустым монетам») and one line under § 4 «What the bar could see»: the owner's reason names a class (thin coins); the primary removes LYN only, AKEUSDT and the thin lots stay in, so the primary numbers can still carry fills «где денег нет».

**F3. README § 7 item 2 says the registered S-coin row «needs the lot filter in the risk step; … AKE not» — not so for S-coin.** The LYN-out set shows the `--only` coin-out mechanism reproduces the other coins' books exactly (8 of 8 fills equal), so S-coin (LYN and AKE out) is the same script with one more `grep -v`, no new code. Only S-part needs the lot filter. Correct the sentence.

## Recommendations (not blocking)

- R1. Run S-coin now by `offstop_nolyn_srv.sh` with AKEUSDT also out (about 23 min srv, the measured cost of the LYN-out set), with the same fills-equal gate. With S-part printed «не посчитано» (its registered fallback, vetoes nothing), that makes the routing guard of PS-1459 § 3 readable. The only primary «above» label is C2P default («tight stop above») in both sets, so that is the one routing it would decide.
- R2. The README § 3 «E point» is `e_pt_pct` (per phase first, then the median). The view's `off_eq_ret_pct − off_ref_ret_pct` (medians first) differs by up to 15 pp (C2P default H-J nolyn c1: 75.88 against 91.07). Say which one is printed; the labels use only the band, so no label moves.
- R3. The P `default` «tight stop above» rests on a weak reference (C2P default c1 calmar 0.37 / 1.78 without LYN): the README says so in § 4; keep that line next to the label wherever it is quoted to the owner.

## Seven moves (short)

- Speaker off: the labels were recomputed from the Rust tables, not taken from `readings-*.md` (checks 1 – 3).
- The question the number answers vs the question asked: the label answers «at equal max drawdown, with priced taker exits, which line is ahead on 79 days»; it does not answer «is MACD P worse as an exit» beyond this window and these two hosts.
- Object vs data: the bootstrap resamples days, not coins; the thin-coin objection is about coins and lots, so the day band does not see it (F2, R1).
- Whose words: X 0.1 % and G 10 s are inside the owner's grid; the equal-drawdown scale, the cost rows and the trial threshold 8 of 15 are ours.
- What the bar could see: one market phase, 79 days; S* selected on H-J; `best` is T-selected and carried to P.
- Open the sum: LYN out removes 11.5 pp of OFF's H-J return (134.17 → 122.64) and 8.65 pp of S*'s (78.87 → 70.22); the drawdowns in $ of OFF and S* do not move; C2P default's drawdown does (1 472 → 1 373 $ H-J).
- Push the other way: the executor's reading of F1 leans against the stop (a weaker label), the written rule gives the stop «partly»; the LYN-out set lowers every S* E point (e.g. C2P default H-J 94.00 → 75.88), so LYN favoured the stop, and the primary is the less favourable set for it.

No «works» or «dead end» is stated here: a label per reference, as registered.
