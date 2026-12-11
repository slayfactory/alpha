# TK-992 step 2 — entry at the second break on the stabbed stratum: the barrier count loses money and does not beat its twin (11.12.2026)

Definitions: `kb/task/TK-992/defs-v3.md` + `defs-v4.md` (critic round 3 FIX G1–G6 taken, committed before the count, @ e3aa99d15). Code `tools/p42/tk992/second_break.py` (selftest ok; first-passage on ticks), raw `kb/task/TK-992/second_break.txt`, srv `/data/tk992/out/second_break.json`. Population: S2 return exits of step 1 with ticks and `natr` (K0N 395, K5N 330; 3 + 3 without natr, counted apart). Entry = first print below our stab's low E after our exit (≤ 60 min), fill = first print ≥ trigger + 4 ms × (1 − 1 bp); barriers from the fill: take = 1 NATR, return line = E × 1,002, stop = 2,5 %; money = **lower bound** (take = 0,5 NATR − fees − slips; central not printed); fees 6,3 bps a round trip + 1 bp a market leg; E + Δ = 2 bps a leg (range 1–5 in `second_break.txt`). Twin = the mirror at the SAME moment (long above X + D, same barriers mirrored).

## Answer

**Of 100 second-break entries (K0N): 33–36 reach the take, 64–67 close by the return line, 0 hit the stop; the line loses 3,1 pp a month on E and 3,9–4,1 on E + Δ in both years. The mirror twin takes 31–36 of 100 and loses 2,2–4,7: no edge over volatility, no money claim.**

| K0N + e, S2 return exits | 2025 | 2026 |
|---|---|---|
| cases · filled · no trigger in 60 min | 148 · 124 · 24 | 247 · 217 · 30 |
| **of 100: take / return / stop** | **35,5 / 64,5 / 0** | **33,2 / 66,8 / 0** |
| wins n · mean bps (lower bound) | 44 · +18,3 | 72 · +19,9 |
| small minuses (return) n · mean bps | 80 · −29,2 | 145 · −33,2 |
| stops n | 0 | 0 |
| pp a month on E (lower) / E + Δ (2 bps a leg) | −3,09 / −4,09 | −3,14 / −3,95 |
| twin (mirror, same moment): take of 100 · pp on E | 30,8 · −4,74 | 35,6 · −2,60 |
| triggers inside the 5-min cooldown | 85 of 124 | 167 of 217 |

K5N + e: take 33,3 / 35,2 of 100, pp on E −2,76 / −2,49 (E + Δ −3,61 / −3,15), twin 33,3 / 36,2 take, −3,53 / −2,16 pp. Row verdict (rule G1: net on E + Δ ≥ the gap in both years AND take rate above the twin, twin net > 0 = free money): **does not clear — net negative in every line-year, take rate above the twin only in 2025 (+4,7 pp K0N), below it in 2026; the twin nets negative, so the model prints no free money. No engine cell proposed.**

## Gates and facts

- **G2 model gate** (same barrier model on the original first entries, engine counts take ≥ 1 / return / stop): K0N 2025 148·112·22 vs model 145·115·22, 2026 191·150·22 vs 175·165·23, K5N 2025 131·97·19 vs 129·99·19 — all within 10 %; **K5N 2026 FAILS on the return count (115 vs 131, +14 %), so that cell is counts only.** The tie of the fee formula (model Σ net vs engine Σ net) was NOT done.
- **Break-even:** a loss mean of −29…−33 bps against +18…+20 (lower bound) needs ≥ 60 of 100 takes on the lower bound; the observed 33–36 is far below; the central value (engine mean net of first entries with takes ≥ 1, not printed) would need about 40 of 100 by hand arithmetic (model, not measured) — still above the 33–36 observed.
- **Stops 0 of 124 / 217:** the return line (E × 1,002, about 20–35 bps above the fill) is always hit first; every failed re-entry is a small minus.
- **Cooldown:** 69 % (K0N 2025) / 77 % (2026) of the triggers fall inside the engine's 5-min coin cooldown (`cool_min 5`); lifting it is a named key change; displaced first entries (G6) NOT counted.
- **Fat K0N (TK-990, 43 with a filled case):** 15 reach the take, 28 close by the return line, Σ −422 bps (lower bound): the second break catches the move in 15 of 43 (35 of 100, the same rate as all S2 cases), `second_break.json` lists them.
- Prior art named: TK-832 (entry at the break of E, return line 0,2 % above, 50,3 of 100 against 50,0, 528 trades Σ −1 113 … −1 330 $, 79,5 % closed by the return line, «refuted, that implementation»): same object, same sign here.

## Weak points (В-264, п. 45)

- **False− (the «no»):** one barrier set (engine distances), W = 60 min, no ladder (wins UNDERSTATED: lower bound 0,5 NATR; the central value would still need ≈ 40 of 100 takes), no filter on the entry (coin activity E3 ∧ K2 not applied), short side only, entry rule «first print below E» only; the ±24 h twins and the ratio twin / original range (G5 secondary) were NOT computed; G6 displaced first entries NOT counted; the fee tie NOT done; K5N 2026 gate failed.
- **False+ checks:** none needed — no «works»; hindsight: the trigger and the barriers use only prints after our exit / fill (selftest checks the first-passage order, stop first).
- **Cost lines:** small minuses are the whole loss line (stops 0); per month and by coin / day splits not printed (the row stopped at the sign of the net in both years and both lines).
