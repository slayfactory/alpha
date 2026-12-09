# TK-968 Q1 price baseline — the trade's own price at + 60 s and + 3 min against the Q1c e60 / e180 models (critic of the Q1 D9 read)

Score = the adverse move in bps at the last good frame at or before signal + dt against the signal-frame mid (mid ÷ L as Q1d; a short loses when the mid rises, so a trade's own P&L is the negative) — the price row of amendment 14b. Single variable, no model. The models are Q1c's: cross-year LightGBM (PS-1267, no wu_min, one thread) on the plain feature values at that moment, the open trades only; the trades are those with a model row (value finite) AND a price. AUC of the test year with the setup-level bootstrap CI (2 000 draws) · trades (positives); Δ = the paired CI of AUC(model) − AUC(price) on the same trades.


## + 60 s (the open trades: 131 in 2025 / 148 in 2026; with a price 131 / 148)

| label | test year | price baseline | set T model | set N model | set A model | Δ set T − price [CI] | Δ set N − price [CI] | Δ set A − price [CI] |
|---|---|---|---|---|---|---|---|---|
| stop | 2025 | 0,700 [0,582; 0,811] · 131 (26) | 0,664 [0,544; 0,778] · 131 (26) | 0,667 [0,538; 0,785] · 131 (26) | 0,650 [0,514; 0,773] · 131 (26) | −0,036 [−0,135; 0,068] | −0,033 [−0,122; 0,060] | −0,051 [−0,133; 0,038] |
| stop | 2026 | 0,762 [0,653; 0,858] · 148 (20) | 0,665 [0,537; 0,780] · 148 (20) | 0,670 [0,553; 0,782] · 148 (20) | 0,685 [0,550; 0,806] · 148 (20) | −0,096 [−0,209; 0,030] | −0,091 [−0,234; 0,044] | −0,077 [−0,234; 0,072] |
| loss | 2025 | 0,613 [0,516; 0,704] · 131 (62) | 0,665 [0,575; 0,751] · 131 (62) | 0,640 [0,541; 0,727] · 131 (62) | 0,683 [0,587; 0,767] · 131 (62) | 0,052 [−0,040; 0,149] | 0,027 [−0,069; 0,124] | 0,070 [−0,039; 0,185] |
| loss | 2026 | 0,569 [0,475; 0,661] · 148 (71) | 0,599 [0,508; 0,691] · 148 (71) | 0,576 [0,482; 0,670] · 148 (71) | 0,590 [0,497; 0,683] · 148 (71) | 0,030 [−0,076; 0,140] | 0,007 [−0,098; 0,123] | 0,021 [−0,097; 0,144] |

## + 3 min (the open trades: 96 in 2025 / 100 in 2026; with a price 96 / 100)

| label | test year | price baseline | set T model | set N model | set A model | Δ set T − price [CI] | Δ set N − price [CI] | Δ set A − price [CI] |
|---|---|---|---|---|---|---|---|---|
| stop | 2025 | 0,716 [0,590; 0,827] · 96 (25) | 0,647 [0,523; 0,768] · 96 (25) | 0,643 [0,506; 0,776] · 96 (25) | 0,659 [0,532; 0,776] · 96 (25) | −0,069 [−0,199; 0,069] | −0,073 [−0,215; 0,078] | −0,057 [−0,189; 0,077] |
| stop | 2026 | 0,694 [0,567; 0,821] · 100 (19) | 0,550 [0,397; 0,704] · 100 (19) | 0,677 [0,531; 0,813] · 100 (19) | 0,683 [0,547; 0,810] · 100 (19) | −0,144 [−0,329; 0,034] | −0,017 [−0,195; 0,165] | −0,011 [−0,169; 0,164] |
| loss | 2025 | 0,655 [0,539; 0,760] · 96 (51) | 0,664 [0,555; 0,770] · 96 (51) | 0,657 [0,545; 0,761] · 96 (51) | 0,647 [0,534; 0,758] · 96 (51) | 0,009 [−0,082; 0,113] | 0,002 [−0,098; 0,111] | −0,007 [−0,104; 0,099] |
| loss | 2026 | 0,722 [0,623; 0,820] · 100 (51) | 0,655 [0,550; 0,764] · 100 (51) | 0,664 [0,554; 0,768] · 100 (51) | 0,584 [0,472; 0,691] · 100 (51) | −0,067 [−0,191; 0,052] | −0,058 [−0,189; 0,067] | −0,138 [−0,270; −0,018] |

Reading rule: none (a print). The question it answers: how much of the e60 / e180 separation of Q1c is the price the trade has already made.
