# TK-956 step 1 — eat model on all approached big walls (no money), 2026-12-09

Source: `/data/tk956/s1/read.md` + `read.json` (srv), `read_s1.py read` @ 601dcfe06 on `fit.json` merged 09.12 16:33 UTC (forward 2025-09 … 2026-07, backward 2026-08 … 2026-11; 2026-08 w2 refitted alone at 4 threads, 2026-09 rebuilt from fitm.log — PS-1300). Protocol: PS-1240 step 1, amendments PS-1269 / PS-1278 / PS-1284 / PS-1294 / PS-1298 / PS-1299 / PS-1300. Label w2 = the wall is eaten within 2 s; frames ≤ 30 bps from the wall; 15 test months (2025: Sep–Dec, 2026: Jan–Nov), 23,8 M test frames.

## Verdict (PS-1240 step 1, w2)

**«работает»** on the full set and on the gap-clean subset: ΔAUC vs the simple rule CI > 0 in both years, model > rule in 15 / 15 months, precision at θ above the rule in both years (each at its own θ, at different recall). The rule has no partial-eat term, so beating it is close to construction — the informative comparisons are the two below.

| set | year | AUC model | AUC rule | AUC best single (−dist_N, train-picked) | model − best single, day-block CI | model > tk950 (logged, per month) |
|---|---|---|---|---|---|---|
| full | 2025 | 0,965 | 0,641 | 0,908 | +0,053 … +0,063 | 4 / 4, median Δ +0,006 |
| full | 2026 | 0,953 | 0,559 | 0,873 | +0,077 … +0,084 | 11 / 11, median Δ +0,006 |
| clean | 2025 | 0,968 | 0,668 | 0,912 | +0,050 … +0,063 | — |
| clean | 2026 | 0,952 | 0,559 | 0,871 | +0,077 … +0,085 | — |
| Jun–Nov 2026 | 2026 | 0,949 | 0,566 | 0,869 | +0,076 … +0,084 | — |

- Best single feature picked on train: −dist_N in all 15 months (U1); +tow10_P 0,858 / 0,871, −dist_bps 0,834 / 0,792, −ZL_P 0,31–0,33 beside.
- model vs tk950 family: higher in every month (15 / 15), median Δ +0,006; the per-frame CI and the clean tk950 line are deferred (PS-1299, critic review 21: no size wording).
- Per distance bin the model AUC stays 0,92–0,97; base rate falls from 2,4 % / 5,1 % (0–5 bps) to 0,04 % / 0,14 % (25–30 bps) in 2025 / 2026.
- **At 25–30 bps (where step 2 acts) the base rate is 0,04 % / 0,14 % and the AUC 0,968 / 0,956 (2025 / 2026): the model ranks very rare events there.**
- 2025 vs 2026: base rate 1,1 % vs 2,6 %; AUC similar. Data note (U2): clean = «no chain gap yet», not «book verified»; a 2025-vs-2026 difference stays «не ясно: данные».

## 4-cell check (В-264)

Cell: **true+** for «the model ranks which approached wall is eaten within 2 s», on the frame level.
- 2026-only? No — both years, every month, full and clean.
- By construction? Against the rule — partly; against the train-picked best single feature +0,05 … +0,08 AUC with a day-block CI clear of 0 — not by construction.
- Best of how many? 1 main look (w2) of 4 (2 secondary labels, 1 family reference); no selection among families (PS-1269).
- Few observations? The sample size is ≈ 135 / 212 effective coin-days (2025 / 2026; critic review 23) with day-block CIs — not the 23,8 M frames; the Kish n_eff column of read.md is frame-level (weights only, no within-day correlation).
- No money: step 1 is a frame-ranking result; whether it helps a trade is steps 2 / 3 (step 3 «не работает», `tk956-step3-outcome-2026-12-09.md`).

## Not computed / not fitted

- tk950 per-frame CI, clean tk950 lines, T7 refit check — deferred (PS-1299; refit only after the step-2 batch, if asked).
- Secondary labels not fitted (speed, owner 09.12): pt2 2026-08; w2b 2026-08, 2026-09 (2026-12 is listed too: no test data that month).
