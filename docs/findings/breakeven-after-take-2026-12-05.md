# P-42: breakeven stop after the move is confirmed (H7) — base «База 2,5 % · плечо 5», 05.12.2026

Task TK-873, card `kb/task/TK-873.md`, prereg PS-1163, verdict in the Chronicle (see the card). Base: В-254 keys + `s=2.5` (В-255), lev 5 (2 500 $ position, % of the 500 $ margin), 431 archive trades 01.01–03.12 (+ 5 live bot trades = the page's 436), Σ +768,9 $ (archive), Sharpe 2,40, max drawdown 111,7 $. All numbers «найдено на этих данных»; engine $ × 5.

## 1. Already run (В-213)

No `be` / `bm` cell was ever run on this base. Older cells sit on other bases: TK-674 `bm=3` on h775 (L-319: relabelling only), §13.21 grid `s × rr × bm` (L-82, L-83, L-137, 18.11), TK-713 E2 / E3 (another entry, 30 days, L-440 / L-441), TK-826 У5 (L-606: lots at the stop had +0,83 $ of move in profit in total). Nothing reused (other binary and base). The base graph has `be=1 bm=1` = breakeven off.

## 2. Causes — the 35 stops (static, base rows + tick store)

| | |
|---|---|
| stop trades / lots | 35 / 39 of 680 lots, Σ −1 276,7 $ (avg −36,5 $ per trade) |
| lot 1 took before the stop | **0 of 39 lots** (take 1 sits ≥ 1 NATR away; the farthest MPP is 0,41 NATR) |
| in profit first (trades, MPP ≥ 0 / 0,05 / 0,1 / 0,2 %) | 24 / 14 / 10 / 2 of 35 |
| MPP before the stop | median 0,039 %, mean 0,058 %, max 0,242 % of price = 0,06 NATR median, 0,41 NATR max = 0,10 of the 2,5 % stop distance |
| MPP in $ (lev 5) | Σ 29,5 $ over 35 trades, median 0,48 $, max 6,06 $ against −36,5 $ average stop |
| time entry → stop | median 838 s, min 7 s, max 12 347 s |

Mechanism: the stops are trades that never moved. Lot 1 enters 0,26 % above the level (median; 99 % of lots enter above it), lot 2 0,03 % above. The base return exit (`rk=1`) after take 1 sits at the level itself, i.e. 0,26 % below the lot-1 entry: it is already a stop tighter than breakeven. A stop with takes = 0 has not even touched the level (MPP ≤ 0,24 % < 0,26 %), so a breakeven after a take has nothing to protect.

Static first-order bound (`tools/p42/tk873/be_static.py`, lot level, no portfolio effect) — **did not reproduce in the engine**: `t1` (= `bm=0`) −112,0 $ (42 lots cut), `t2` (= `bm=2`) −20,2 $; hypothetical «MPP ≥ x %» (no key) −1 036,7 $ (0,1 %) … −19,3 $ (1 %), saving up to 10 stops (+316,1 $ at 0,1 %). The engine gives Δ = 0,0 for `bm=0 / 2 / 3` (below): the static fill (first tape trade ≥ entry, no 4 ms latency, any side) differs from the engine's exit (buyer-side trade after the latency, order already triggered at the level), so the static Δ on take-armed lots is an artefact of the fill model.

## 3. Engine batch (prereg PS-1163; `tools/p42/tk873/`, srv `/data/tk873/batch`)

Binary `alpha-tk865` (md5 44fc6e7f…), 10 windows + forward D = 03.12, p = 3, lev 5. Gate: C0 `b25` byte-equal to `/data/tk861/b25` in 11 / 11 windows (431 archive trades; 436 = + 5 live bot trades, not engine-run).

| cell | keys | n | Σ $ | Sharpe | max dd $ | wins n · avg | losses n · avg | stops n · Σ | `be` exits n · Σ | A1 Σ / Δ | A2 Σ / Δ | F Σ / Δ | Σ w/o best | p=1 Σ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| C0 `b25` | base | 431 | +768,9 | 2,40 | 111,7 | 244 · +10,02 | 153 · −2,82 | 34 · −1 245,3 | 0 | +436,3 / — | +407,3 / — | −74,7 / — | +686,3 | +754,9 |
| `bm0` | `be=1 bm=0` | 431 | +768,9 | 2,40 | 111,7 | 244 · +10,02 | 153 · −2,82 | 34 · −1 245,3 | 12 · +59,8 | +436,3 / +0,0 | +407,3 / +0,0 | −74,7 / +0,0 | +686,3 | +754,9 |
| `bm2` | `be=1 bm=2` | 431 | +768,9 | 2,40 | 111,7 | same | same | same | 4 · +21,0 | +436,3 / +0,0 | +407,3 / +0,0 | −74,7 / +0,0 | +686,3 | +754,9 |
| `bm3` | `be=1 bm=3` | 431 | +768,9 | 2,40 | 111,7 | same | same | same | 1 · +0,5 | +436,3 / +0,0 | +407,3 / +0,0 | −74,7 / +0,0 | +686,3 | +754,9 |

Row by row (hist + forward, 431 trades): `bm0` changes the `kind` of 16 trade rows from `rt` to `be` (12 on owned entry days), `bm2` 6 (4), `bm3` 1 (1); **no other column differs** (entry, exit time, price, net identical). The trades keep the same exit: when the price crosses the level and the entry on one print, the return order and the breakeven stop fire on the same trade and the same fill, and the label switches. Re-high 66 / 10,5 / 9 d, rejected signals, monthly Σ — identical to the base in every cell. Verdict by the rule: ΔΣ A1 = ΔΣ A2 = 0,0, not > 0 — **no** for all three cells (full report: `/data/tk873/eval.md`, `/data/tk873/static/static.md`).

## 4. Weak points

- The engine cells are label-only: the check saw the effect size (0,0), the check is not blind for a rule that binds, but nothing here tests a breakeven that binds before the return exit.
- Not checked: a breakeven before take 1 after a fixed MPP (no key; static says it kills hundreds of winners, but the static fill model is unreliable here, see §2); a stop at entry minus costs; breakeven after a new 30-minute candle (the video's «after a timeframe transition», no key); lot 2 only; leverage other than 5; the 5 live bot trades.
- Static bound vs engine disagree (−112 $ vs 0,0 $): the static was disclosed in the prereg as an expectation, not as a result; the engine is the number.
- One window set, 431 trades, 39 stop lots: the stop sample is small, but the zero is structural (takes = 0 on all 39).
- Trial counter 10 (7 static rule sets + 3 engine cells), all on the same data.
