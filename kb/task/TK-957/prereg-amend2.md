### TK-957 amendment 2 — regime switch for «skip young < 30 d» (written before any regime number)

Coordinator 07.12 (owner focus: new highs + stops / small-loss counts, not $). Known before: the coordinator's quick K5N table (2025 skip < 30 d: new highs 29 = 29, stops 44 → 24, small 167 → 113, longest gap 100 → 162 d; 2026 every A loses highs 92 → 87…69, 0 stops on coins < 50 d). Main candidate = skip at entry if coin age A1 < 30 d. Its attack: best of 14 A (grid of PS-1233) — reported; random-skip null; months; engine re-run vs removal.

**Regime flags** (causal: only entries / exits / tapes before the entry), skip young (A1 < 30 d) only when the flag is on:
- G1a / G1b: share of the base's own entries in the last 30 d on coins with A1 < 30 d ≥ 0,30 / ≥ 0,45.
- G2a / G2b: among the base's last 20 closed trades on coins with A1 < 90 d (exit before the entry), stops ≥ 3 / ≥ 4.
- G3a / G3b: crypto USDT perpetuals with a tape-run start in the last 30 d (listing flow, data.binance.vision list) ≥ 10 / ≥ 15.
- G4a: falling alt market (median coin 30-d return ≤ 0, TK-946 R6 negated); G4b: BTC below its 30-d mean (TK-946 R3 negated). TK-946 features joined by (coin, entry ms); rows without a join (TK-947 survivorship trades) take the previous trade's market value.
8 flags × K0 / K5N × 2 years, trade-list removal (freed slots not refilled). Per row: on-share of trades, fired n, stops cut (expected), small cut (expected), wins cut (expected), new highs, longest gap, ΔΣ, dd % margin, months.
**Rule:** a flag PASSES on a base if in each year where it fires on ≥ 10 trades: stops cut ≥ the expected count, new highs ≥ base, longest gap ≤ base + 7 d; a year with < 10 fired trades is «blind» for that flag. «candidate» = PASS on K0 and K5N with ≥ 1 non-blind year each; «holds» = PASS with both years non-blind. Best of 8 flagged; no Holm.
