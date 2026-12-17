# TK-1125 wick-only H7 — order size and fill count as a share of the notional printed through the level (17.12.2026)

**Result (seen data, a description, not a registered trial; label: direction).** The recount removes money that exists only in the fill model: v2 recounted under the 10 % rule (`v2r`) is below v2 on **7 of 16** coins in 14.10–13.11.2026 (above on 3, equal on 6) and on 13 of 25 over 14.09–13.11.2026; **PTB −33 → −48 with 3 of 6 fills not counted** (median 520 $ printed through the limit in the second), EPIC +27 → +7, ESPORTS +13 → +3, XNY +10 → 0 (printed 16 $), BLESS +2 → 0, SOPH +6 → 0. Sizing the order from the coin's own past prints (`h7`) is above `v2r` on 5 coins in the month (IRYS +586 → **+2 110**, BULLA +96 → +270, AGT +50 → +147, ZEREBRO +24 → +80, PTB −48 → −39), below on 4 (**Q −5 → −345, UAI −284 → −704, AIN −23 → −70**, PROM −4 → −9), equal on 7; over two months above on 10 of 25, below on 3. Over two months BR +376 → +1 433 on 17 fills (median P 241 k$, size 2 000 $), AKE +186 → +738, LYN +82 → +99; in the month BR has no v2 fill.

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимиток может быть сколько угодно много» · «помнишь что главное турбо скорость везде всегда?»
Thesis (brief): the order size set as a share of the notional printed through the level improves the per-coin result over v2, and the same rule removes money that exists only in the fill model. Source: turbo-critic H7 / F7 (`docs/research/reviews/tk1125-turbo-critic-2026-12-17-hypotheses.md`).

## What was run

`tools/p42/tk1125/wick_h7.py` (run), `wick_h7_agg.py` (tables), `wick_h67_layer.py` (Trades layer), tests `test_wick_h67.py`. srv, 3 shards, **wall 270 s** for 830 fills of 66 coins (base: H1 263 s on 6 shards; the first start failed at once on a wrong kb path, no output).
- **Paired on the v2 headline fills** (setting 3 of the v3 kb: ladder A 40 / 55 / 80 σ, 1-s gate, maker exit at the live centre; 500 $, 1.4 / 3.5 bps, 4 ms): same touch, same exit, only the size changes; $ = net bps × counted size / 1e4 (no market impact).
- **P** = notional printed at or through the limit within 1 s of the touch (`wick_h3.through`, the touch print included). The queue is not modelled: a **share ALPHA = 10 %** of P stands for our place (25 % as a sensitivity, `a25` columns; both written before the run, not fitted).
- **v2r (the recount):** order 500 $; the fill counts min(500, 10 % × P); under 50 $ it does not count.
- **h7 (sized):** before the touch S = min(2 000 $, 10 % × the coin's median P of its OWN earlier fills closed by the window start) (< 50 $ → the coin is off in the window; < 5 earlier fills → 500 $, the v2 size); the fill counts min(S, 10 % × P of this touch). Sizes use tape data before the decision; P of the touch itself is only the fill model. Per coin, nothing pooled.
- **Reconcile:** the 830 fills = the stored v2 headline, net equal (|Δ| 0.0 bps, 0 unmatched; `reconcile.csv`); layer `wk-h7` = per-coin `h7_a10_usd` to the cent (207 of 207 fills, the order rows carry the counted size; page sum = stored $ on 207 of 207).

## Files

`per-coin-last-month.csv`, `per-coin-last-2-months.csv` (per coin: base, v2, `v2r_a10_*`, `h7_a10_*` fills / $ / worst fill / median counted size / fills cut, the `a25` twins, `P_med`); `tables.md`; `per-coin-compare-*.csv|md` (base, v2, H6, v2r, H7 side by side); `h7-fills.csv.gz` (every v2 fill with P, the order size and the counted sizes); `fills.csv.gz` + `windows.csv.gz` (the counted H7 positions in the run-dir format, column `pos` = the size, Trades tab `wk-h7`); `run.log`.

## Reading, and what it does not show

- **The size rule is two-sided:** it adds on the coins that print thick (IRYS median P 207 k$, BR 241 k$, AKE 32 k$ → size 2 000 $) and multiplies the losses there too (Q −5 → −345 on 31 fills at 2 000 $, UAI −284 → −704); a coin that wins in v2 only because of its size cannot be told from one that loses at size from this run.
- **Most coins do not move:** 12 of 25 coins in two months are equal (size 500 $ whole, or no fill counted); PTB, EPIC, ESPORTS, XNY, BLESS, SOPH are the coins the recount thins.
- Not checked: the base layer's PTB +216 (critic F7: 51 of 85 base fills under 500 $ printed) was **not** recounted here — this run recounts v2's fills, and PTB has 6; the critic's «PTB leaves the list» rests on the base fills. Share 10 % / cap 2 000 $ / floor 50 $ are fixed rules, not measured; one run, no null, no critic record; no impact of a 2 000 $ order on the print itself; queue position not modelled.

## Trades-tab layer `wk-h7`

207 fills (entries 14.09–13.11.2026, 10 % share) exported with `wick_trades_export.py --layers h7`; the exporter now takes a per-fill stake (`pos`, 500 $ by default; the order rows, fees carrier, MFE / MAE use it). Reconcile to `h7_usd` max |page − csv| = 0.000000000 $, $ to the cent 207 / 207, page sum = stored $ 207 / 207, tape print at the exact entry and exit ms 207 / 207. Published together with `wk-h6` into the live registry (14 live entries kept + the two; see the H6 README); `#trades/wk-h7/0` answers 200. The repo `App.tsx` carries master's 12 + h6, h7 (merged after the H1b landing); h4, h5 are in another branch — take the union when it lands.
