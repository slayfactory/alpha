# Critic — TK-953 add-on lot at the w2 fire (branch bb/tk-953-eat-addon-lot-v1-thr_ejk2egs52b @ 7156241f6)

**Verdict: RETURN (blocking).** The headline «best working = add-on 1× at the w2 fire, 2025 +346 vs +122, 2026 +1 487 vs +991» is
**false positive in part, by construction**. The fires come from frames that exist after the first 59.5 s of a setup only if the price later reached L.
Under a causal rule (the add-on only on a fire inside the first 59.5 s), 2025 gives +237 and 2026 gives +1 370. After the book fill correction,
the add-on equals the same-margin base ×1.5 in 2025 (+17…+54) and loses to it in 2026 (−152…−117).

Critic tools: `tools/p42/tk953c/` (my branch `crit/tk953`); srv `/data/tk953c` (one engine batch, 6 variants × 17 windows; gates passed).

## 1. Code (keys x2 / x2m / x2f / x2q)

- Sofia `vps-check all`: rc 0; tests **1 910 passed, 0 failed** (10 ignored); clippy −D warnings clean; fmt clean; lint-gate 815 / 836.
- Off → byte-equal: the fingerprint field is only written when `x2 > 0`; params reject x2m / x2f / x2q without x2. My batch reproduced `c5n` and `a100c3`
  byte for byte against `/data/tk953` in all 17 windows. `a100c10` is the masked fires I re-derived from scratch, and it equals `a100c3` in all 17 windows.
- No look-ahead in entry or exit: the order arrives at the row t + lat; it is dropped if that is before lot 1's entry or at or after lot 1's exit (both known at t2).
  The add-on takes the lot-3 slot with its own exits. m1 is look-ahead, and the card labels it so.
- Hot path: per-signal lookup and fill only (`xe::at`, `fill_next` once per setup), not per event. This is a backtest engine branch, not `lob::strategy`. No issue.
- **Fill x2q 0 («first entry-side print at or after arrival») is optimistic vs the CHFT book replay at the fire + 4 ms.** I compared the add-on lots against
  `/data/tk951/x/chft-fill.csv` (cell 3). The engine sells higher than the book by:

  | lots | 2025 median | 2025 mean | 2025 p90 | 2025 $ | 2026 median | 2026 mean | 2026 p90 | 2026 $ |
  |---|---|---|---|---|---|---|---|---|
  | a100c3, all lots | +0.4 bps | +2.2 bps | +9.1 bps | **+41 $** | +0.1 bps | +2.4 bps | +8.5 bps | **+50 $** |
  | a100c8, covered subset | +1.2 bps | +2.8 bps | +9.4 bps | **+37 $** | +0.1 bps | +2.5 bps | +9.0 bps | **+35 $** |

  The old rule x2q 1 is −0.8 bps mean (−16 / −17 $). At 4 ms the median is reachable. The tail is not: when no seller prints right after arrival,
  the fill waits up to 1 s for a later print that is higher in a bounce. The book reference takes min(bid, the last seller print ≤ 100 ms), which leans pessimistic,
  so the true optimism lies between 0 and the amounts in the table.

## 2. Recount (out/trades-*.csv, to the cent)

All year lines in the card table match, and so do the months:

- **a100c3, 2025:** stops 28 · −1 151.00, small 83 · −369.60, wins 118 · +1 866.78, Σ +346.18, highs 22, gap 37.1 d, dd 217.29.
- **a100c3, 2026:** Σ +1 486.65, highs 95, gap 35.0 d, dd 135.31.
- **Add-on lot:** 5 · −158.93 / 73 · −171.76 / 75 · +555.09 (Σ +224.40, +140.23 without the top 3) and 1 · −37.67 / 86 · −212.74 / 79 · +745.90 (Σ +495.49, +384.35 without the top 3).
- **m0c3:** +144.35 / +1 128.18.
- **Months:** add-on positive in 4 of 5 (2025) and 10 of 12 (2026).
- **Base from c5n:** +121.84 / +991.19.

## 3. False-positive attack

### (b) The post-eat test mask: small, and it does not inflate

I re-scored the TK-950 a·w2 W q2 models on the test rows without `use`; training and thresholds are unchanged. The masked replication equals `m3b/fires.pkl` exactly (336 / 336 rows).

- Without the mask there are 344 fires: the same 336 first fires plus 8 new ones (2025: 2, 2026: 6). All 8 fall between the 10 % eat and the 1 % eat;
  frames3 stops writing frames at the 1 % eat or the break through L, so nothing later exists.
- Engine cell 7 (no mask): add-on +246.00 / +496.94 vs +224.37 / +495.47. **100 % survives** (+22 / +1 $).
- Fires after the 1 % eat cannot be scored without regenerating frames. This is a residual gap, but it cannot add stops to the covered result below.

### (b′) BLOCKING — a coverage look-ahead that the card does not list

The TK-950 frames exist only inside two kinds of windows:

- the base-trade window, signal ±60 s, which every setup has;
- the touch-fill window, touch ±60 s, which exists only when the price later reached L.

So after signal + 59.5 s the model can fire only in setups that will touch L.

- **Where the stops are:** all base stops are in no-touch setups (28 of 28 in 2025, 19 of 19 in 2026), and 26 / 19 of them are still open after signal + 59.5 s.
  The live model would look there; the test has no frames there.
- **Fires outside the common window:** 104 of 336 fires lie after signal + 59.5 s, and all 104 are in touch setups.
- **Add-on split by window:**

  | add-on lots | year | stops | small | wins | Σ |
  |---|---|---|---|---|---|
  | inside the common window | 2025 | 5 · −159 | 50 · −117 | 53 · +390 | +115 |
  | touch window only | 2025 | 0 | 23 · −55 | 22 · +165 | +110 |
  | inside the common window | 2026 | 1 · −38 | 53 · −135 | 58 · +552 | +379 |
  | touch window only | 2026 | 0 | 33 · −78 | 21 · +194 | +116 |

  Half of the 2025 gain and a quarter of the 2026 gain need the future touch. «The add-on rarely meets a stop (5 / 1)» holds by construction.
  The same bias sits under TK-951's «whole stake at the fire: stops 28 → 5 / 19 → 1».
- **Causal rule, engine cell 8:** «the add-on only on a fire ≤ signal + 59.5 s»; the rule depends only on the clock and the model, so it is the same for every setup.

  | line | year | stops n · $ | small n · $ | wins n · $ | Σ $ | highs | gap d | dd $ (% margin) |
  |---|---|---|---|---|---|---|---|---|
  | base c5n | 2025 Aug–Dec | 28 · −992 | 78 · −227 | 123 · +1 341 | +122 | 13 | 41 | 228 (46 % of 500) |
  | add-on at fire, card (c3) | 2025 | 28 · −1 151 | 83 · −370 | 118 · +1 867 | +346 | 22 | 37 | 217 (29 % of 750) |
  | add-on at fire, causal coverage (c8) | 2025 | 28 · −1 151 | 79 · −323 | 122 · +1 711 | **+237** | 18 | 36 | 214 (29 % of 750) |
  | add-on at fire, no mask (c7) | 2025 | 28 · −1 151 | 83 · −374 | 118 · +1 892 | +368 | 24 | 36 | 217 |
  | base c5n | 2026 | 19 · −733 | 108 · −297 | 193 · +2 021 | +991 | 88 | 39 | 121 (24 % of 500) |
  | add-on at fire, card (c3) | 2026 | 19 · −771 | 115 · −466 | 186 · +2 723 | +1 487 | 95 | 35 | 135 (18 % of 750) |
  | add-on at fire, causal coverage (c8) | 2026 | 19 · −771 | 112 · −399 | 189 · +2 540 | **+1 370** | 92 | 39 | 131 (17 % of 750) |
  | add-on at fire, no mask (c7) | 2026 | 19 · −771 | 115 · −475 | 186 · +2 734 | +1 488 | 94 | 35 | 135 |

- **c8 add-on lot by month** (stops n · $ / small n · $ / wins n · $ / Σ):
  - **2025:** Aug 2 · −63 / 9 · −24 / 6 · +59 / −29; Sep 0 / 9 · −19 / 9 · +35 / +16; Oct 3 · −96 / 11 · −23 / 12 · +84 / −34;
    Nov 0 / 14 · −37 / 15 · +131 / +94; Dec 0 / 7 · −14 / 11 · +80 / +67. **3 of 5 months positive.**
  - **2026:** Jan +77, Feb +12 (stop 1 · −38), Mar +5, Apr −6, May +58, Jun +9, Jul +45, Aug +59, Sep +68, Oct +1, Nov +42, Dec +11. **11 of 12 positive.**
    Small minuses per month are 1…8 lots, −2…−21 $.
- **Book-fill corrected c8** (−37 / −35 $): add-on +78 / +344, total +200 / +1 335.

### (a) Same margin

- Base ×1.5 = +183 / +1 487.

  | per % of margin | 2025 | 2026 |
  |---|---|---|
  | base | 24 % | 198 % |
  | card c3 | 46 % | 198 % |
  | c8 | 32 % | 183 % |
  | c8, book-corrected | 27 % | 178 % |

- **Against base ×1.5:**

  | variant | 2025 Δ | 2026 Δ |
  |---|---|---|
  | c8 | +54 | −117 |
  | c8, book-corrected | +17 | −152 |

- 2026 was already only equal to base ×1.5 in the card. After the corrections the model adds nothing over «bigger size» in 2026,
  and +17…+54 $ in 2025 (5 months, 108 lots) is noise.

### (c) Best of 24 and the comparators

- c3 a100 is #1 of 24 in both pick directions, but the trial counter is 517 and N1 gives pct 6 / 53. The N1 mean in the same setups is +433, above the fire's own +346:
  the moment adds nothing, and the setup selection is exactly what the coverage bias inflates.
- **The unconditional add-on at the base moment (d 0)** gives +186 / +1 715:
  - c8 beats it in 2025 (+237 vs +186);
  - c8 loses to it in 2026 (+1 370 vs +1 715, −345).

### (d) 2025 = 5 months

2025 covers Aug–Dec only (the walk-forward test months), 108 covered lots and 5 stops, all in Aug and Oct. That is too thin to carry a «both years» claim.

## 4. False-negative attack on the «не работает» parts

- **Lot 2 only at the fire (m0 w2, +23 / +137 over base):** the same coverage bias applies — lot 2 is skipped in no-touch setups after 59.5 s, where every stop lives.
  The covered version was not run (it needs one m0 run on cell 8). The bias works in the variant's favour, so correcting it cannot turn the negative into a positive.
- **Untested variants that could flip the negatives** (none of them were run):
  - the DYN model fires (TK-950 `m3dyn` a·w2 / pt2; the pt2 W q1 2025 look was +420 vs +215 without DYN);
  - thresholds q1 / q5 (only q2 was used);
  - frozen-F fires;
  - lot 2 sizes other than 50 %;
  - for eat triggers: lot 2 as a limit at L after the trigger instead of a market order below L;
  - the opposite direction: an eat trigger cancels the e2 limit (skip lot 2 when the wall is being eaten);
  - frames past the eat / through L, to let a live model fire after them.
- **Eat triggers, true negative:** 8 of 10 cells lose at lot level in both years. They use the same frame windows, and the coverage bias also favours them,
  so the negative stands.

## 5. Four-cell verdicts (В-264)

| claim | cell | checks behind it |
|---|---|---|
| «Add-on 1× at the w2 fire beats base both years, +224 / +495» | **False positive in part, by construction.** What is left (covered, book-corrected: +78 / +344 over base) is not above the same-margin base ×1.5 in 2026 (−152 / −117) and is +17…+54 in 2025 (noise; 5 months) | 104 of 336 fires need the future touch; 0 stops in that part; c8 engine run; CHFT fill check; base ×1.5; d 0 add-on; N1 pct 6 / 53; best of 24 (517 trials) |
| «The post-eat mask is a look-ahead of unknown direction» | **True negative for inflation** | +8 fires, +22 / +1 $ without the mask (c7); fires after the 1 % eat are unscorable |
| «Gain = which setups, not timing» | **Partly false positive.** Which setups = largely «setups that will touch L» (coverage), not a model skill | cover split; c8 |
| «Fill x2q 0 fixes the stale fill» | **Partly true.** Median ≈ book; mean +2.2…2.8 bps optimistic, p90 +9 bps; −35…−50 $ a year on the add-on | chft-fill.csv vs entry3_px |
| «Lot 2 at the fire (A): true negative, small +Δ» | **Not settled.** The +Δ is coverage-biased too; covered m0 not run; DYN / q1 / q5 / size untested | — |
| «Eat triggers as lot-2 time: true negative» | **True negative stands.** Biases favour them and they still lose in 8 of 10 cells both years | card + coverage reasoning |

### Blocking list

1. Replace the headline with the causal coverage numbers: +237 / +1 370 over base +122 / +991 (add-on lot +115 / +379; stops 5 · −159 / 1 · −38;
   small 50 · −117 / 53 · −135; wins 53 · +390 / 58 · +552). State the book-fill correction (−37 / −35 $) and the same-margin result: 2025 +17…+54, 2026 −152…−117.
2. Add the coverage look-ahead to the weak points: frames after signal + 59.5 s exist only in setups that later touch L, and every base stop is in a no-touch setup.
   Flag that it also affects TK-951 (stops 28 → 5 / 19 → 1) and TK-950 (fires).
3. Change the cell from «open, candidate false negative» to «false positive in part; the rest equals bigger size». The «Next» forward prereg should compare the covered rule
   (≤ 59.5 s, or a live model scanning the whole trade) against base ×1.5 and the d 0 add-on.
4. Wording: «the model fires mostly where the price reaches L, so the add-on rarely meets a stop» → «by construction: no frames in no-touch setups after 59.5 s».
