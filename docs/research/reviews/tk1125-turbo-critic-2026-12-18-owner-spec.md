# TK-1125 — turbo-critic: the wick spec and the owner's review of it, point by point (18.12.2026)

**Verdict: FIX.** The spec the owner reviewed is not one strategy and hides the numbers that decide the result. (1) It is a mosaic of four layers that were never run together: K1 runs on 1 831 month windows with maker entries, K8 and N1 on the 706 stored windows where 146 of 697 fills are taker entries after a turn. (2) About 30 fixed numbers are in the code, 12 were shown to him. (3) Three of the hidden ones carry the result: the 1-s grid is the entry rule itself, the centre's 20-s memory is both the take and the stop, the 24 h is the memory of a 2 % wick and not a fix of the coin. (4) His two ideas are measurable before the entry from the tape, and one of them (the sharp approach) separates the month's worst episodes on UAI, SIREN, Q — a count on stored fills, not a run.

Owner words (brief): «передавай все это супер критику и проси чтобы разъебал и доебался до каждого пункта». His review is quoted point by point below.

Scope vs owner words: inside. Every point of his review and of the spec: code with file:line, the evidence of the month 14.10–13.11.2026 per coin, the alternative and the deciding number. No pooled $ and no 9-month figure is used as evidence; counts of coins and of fills are counts. No engine run, no page, no layer. One thing beyond the brief: probe scripts and their outputs are committed beside the record so every number can be re-made.
Speed first: no engine run. Stored fills read locally in seconds; one read-only feature pass on the srv tick store, 2 721 fills of 56 coins, 6 processes at nice 19, wall 538 s (srv load 0.1 before the start, no other run on it).
False positive: the two entry gates look good because of one coin. Gate 10 V: UAI is 45 of the 211 refused fills and −2 279 of the −2 745 $ refused on the 8 losing coins (83 %); the refused fills earn on 16 of 24 coins. The sharp-approach gate (share below 0.33): UAI −2 112, Q −774, SIREN −574 are 3 of 13 losing coins and 86 % of their refused $ (−3 460 of −4 007); UAI 08.11 alone is −1 459. It is one of 8 splits and 18 rank tests looked at here.
False negative: the 3-hour arm earns less and is steadier: AIN +281 against +1 014, AGT +430 against +1 179, BULLA +100 against +747, and UAI −23 against −2 554, SIREN +79 against −435, PTB +111 against −299, LYN +3 against −391; the older half of a coin's episodes earns less on 15 of 21 coins. Cap 1 is steadier on 10 coins and refuses fills that earn on 36.

Times are GMT+4 (his page) unless UTC is written. «Measured» = read from stored fills or from the tape. «Model» = a split of stored fills: a refused fill is not re-armed, nothing is re-run. Month = entries 14.10–13.11.2026 UTC. Data sets: **stored h6c** = 706 windows, 697 fills, 26 coins (`h6-leg-depth/h6-fills.csv.gz`); **h6c-all** = every armed window, maker only, 1 831 windows, 2 717 fills, 56 coins; **K1** = h6c-all minus the windows the coin's own book stood aside from, 1 433 windows, 2 180 fills, 47 coins (`k1-own-book/fills.csv.gz`). Episode = entries of one coin and side chained within 60 s: 1 311 in h6c-all.

## 0. What was read and counted

Code `tools/p42/tk1125/`: `wick_h6c.py`, `wick_h6.py`, `wick_burst.py`, `wick_burst_kernel.py`, `wick_kernel.py`, `wick_only.py`, `coin_fit.py`, `levers.py`, `setups.py`, `wick_k1_agg.py`, `wick_k8_kernel.py`, `wick_n1_kernel.py`. Data: the READMEs and fills of `h6-leg-depth`, `h6c-own-floor`, `k1-own-book`, `k2k3-floor-entry`, `k8-leg-take`, `n1-nonsense`, `a9-order-flow`, `v3-rungs-burst`, `h5-fast-centre`. My two earlier records (`…-2026-12-18-h6c.md`, `…-2026-12-18-n1.md`). New counts: `kb/task/TK-1125/data/wick-only/owner-spec-critic/` (scripts `tools/p42/tk1125/critic_owner_spec/`).

Rigid part, checked: the rung level of a second uses prints before that second only (`wick_burst.py:79–95`, `wick_burst_kernel.py:42–62`); the order is live 4 ms later (`wick_burst_kernel.py:42`); a maker fills on a print strictly through the level (`wick_burst_kernel.py:82–83`). Not checked: the queue, the printed size against 500 $ per rung (layer h7), the venue message limit (A9: 1 373 messages in the peak minute against 1 200).

## 1. FIX-0 — the spec is four layers, not one strategy

| part of the spec | where it was measured | windows of the month | entries |
|---|---|---|---|
| h6c core | stored h6c | 706 (the base ladder's money chose them) | 551 maker + 146 taker after a turn |
| K1 | h6c-all | 1 831, K1 trades 1 433 | maker only |
| K8 (one price, re-entry next second, exit choice) | stored h6c | 706 | mixed |
| N1 (cap 2, target guard, stack stop) | stored h6c | 706 | mixed |

No run holds K1 + K8 + N1 together, so no per-coin number exists for «the spec». The spec says «maker limits»; in the stored month 146 fills on 10 coins are taker entries (AIN 63 fills +388 $, EPIC 28 / +68, BULLA 18 / +57, PTB 11 / +32, UAI 7 / +44, AKE 5 / +30, ESPORTS 5 / −14, LIGHT 4 / −61, ICNT 3 / +15, XNY 2 / +1; `owner-spec-critic/entry-mode.txt`). The window choice is inherited from another strategy (`wick_only.py:330–345`, `levers_agg.decide`).

**FIX:** one composed base before anything else — h6c on every armed window, maker only, one order per price, no rule taken from another layer's money — and every later variant as a column on it.

## 2. His points, one by one

### 2.1 Selector — «почему фиксация на сутки монет? почему не на те же 3 часа?»

**Code.** The coin is not fixed for a day. A second is armed when two things hold (`levers.py:748–759`, selector row 1 at `levers.py:574–586`): the coin is in the top 20 by 3-h NATR **of that hour** (re-ranked every hour, 24-h volume ≥ 1 M$, `levers.py:43`, `716–739`), **and** the coin had at least one catalogue wick known in the last 24 h. A catalogue wick = depth ≥ 2 %, ≥ 5 candle ranges, NATR rank ≥ 90 % (`setups.py:41`). Further hidden rules: the coin needs ≥ 5 earlier known wicks or the window is skipped (`coin_fit.py:66`, `wick_burst.py:166–170`); a wick counts 20 min after its last event (`coin_fit.py:61`); the armed time is cut into windows of at most 2 h (`levers.py:45`).
**Why 24 h.** It was written before any money as «armed 24 h after a wick»; the 60-min and 72-h rows exist only for the old 600-s ladder over 9 months, which is not evidence here. For h6c in the month it was never counted.
**Evidence, month, h6c-all, measured** (the age of the newest known wick at the entry; exact for a shorter arm, since a shorter arm only removes seconds):

| coin | wick ≤ 3 h old: episodes / $ | wick 3–24 h old: episodes / $ |
|---|---|---|
| AIN | 25 / +281 | 73 / +733 |
| AGT | 10 / +430 | 43 / +749 |
| BULLA | 13 / +100 | 48 / +647 |
| IDOL | 78 / −20 | 252 / +80 |
| Q | 22 / −52 | 108 / −190 |
| UAI | 3 / −23 | 26 / −2 531 |
| SIREN | 8 / +79 | 21 / −514 |
| PTB | 5 / +111 | 20 / −409 |
| LYN | 5 / +3 | 18 / −394 |

Coins: the ≤ 3 h part is above zero on 30 and below on 13; the 3–24 h part above on 37, below on 8. Per coin the older half of its episodes earns less on 15 of 21 coins; the rank link of age with the episode's $ is negative on 17 of 20 coins. Every large loss of the month sits in the 3–24 h part.
**Reading.** His doubt has a direction behind it: the old arm holds most of the good coins' money and all of the month's damage. It is not a free cut.
**Alternative and the deciding number.** Arm 3 / 6 / 12 / 24 h as four columns of the composed base, plus «armed while the coin is in the hourly top 20, no wick memory». Decides: per coin net, worst fill, drawdown; whether the count of coins below zero falls faster than the count above. Free once the fill carries its wick age.

### 2.2 Centre — «по калману и шагу сказать нечего кроме того что не великоват ли шаг. усилление вообще хз что это» · «от секунды до секунды это что значит? почему не по ивентам?»

**Code** (`coin_fit.py:57`, `74–103`). Once a second the last print is taken; centre = previous centre + 0.05 × (last print − previous centre). That is an exponential average with a memory of about 20 s (half-life 13.5 s). «Gain 0.05» and «step 1 s» are one number said twice: the memory. Three more numbers were not shown to him: the step of the centre is clipped at 4 σ, so the centre moves at most 0.2 σ a second; σ = 1.4826 × the median of the last 1 800 one-second steps, recomputed every 10 s, not below 2 bps of the price, unknown for the first 300 s.
**Why these numbers.** All five come from the first model (`coin_fit.py`); none was titrated on h6c in the month. H5 (a faster centre for the rung levels only, other ladder) was not better; the target stayed on the 20-s centre.
**Evidence, month, h6c-all, measured** (`capture.txt`): how much of the distance «entry → centre at the entry» a fill gets at its exit.

| coin | median share captured | fills that got ≥ 90 % | fills closed beyond the entry (loss): n / $ / median hold |
|---|---|---|---|
| AIN | 0.36 | 7 % | 63 / −505 / 201 s |
| AGT | 0.37 | 4 % | 27 / −348 / 228 s |
| BULLA | 0.42 | 3 % | 28 / −285 / 188 s |
| Q | 0.48 | 12 % | 90 / −2 590 / 218 s |
| IDOL | 0.31 | 5 % | 198 / −1 689 / 81 s |
| UAI | −0.14 | 1 % | 49 / −2 998 / 568 s |
| SIREN | 0.09 | 0 % | 27 / −660 / 130 s |

On 29 of 32 coins with ≥ 10 fills the median fill gets less than half of the distance. The price does not come back to the centre; the centre walks to the price. So the 20-s memory is the real take, and it is the real stop too (2.5).
**«От секунды до секунды»** means two things. The centre and the rung levels are recomputed once a second and held for that second (`wick_burst_kernel.py:42–62`); fills are by ticks. And this is not a detail: a rung sits beyond the 10-s extreme, so it fills only if the price extends that extreme by j × V₁₀ **inside the one second the level is held**. With levels moved on every event the rung would retreat with the price and fill only on a gap. The 1-s step is the entry rule: «this second runs past the 10-s extreme by at least half of the fastest second of the last 10». The phase of the grid (seconds aligned to the wall clock) is arbitrary and was never varied.
**Alternatives and the deciding numbers.**
- Phase: the same base with the grid shifted by 250 / 500 / 750 ms. Decides the noise band of every per-coin number: the spread of a coin's net over 4 phases. A difference between variants inside that band is not a difference.
- Memory: 5 / 10 / 20 / 40 / 80 / 160 s and «frozen at the leg start», for the exit target alone (the floor keeps its centre), clip on and off, as time-based memory updated on events. Decides: the median captured share per coin and what happens to the fills closed beyond the entry.
- Step: 250 ms / 500 ms / 1 s / 2 s with V measured on the same step. Decides whether fills vanish as the step shrinks (my claim) and so whether «по ивентам» needs the acceleration written as an explicit threshold.

### 2.3 Gate — «норм»

Code: `wick_burst.py:45`, `wick_only.py:258–262`: the range of the last full second ≥ 1.5 σ. One fact for the record: the gate is on for a second or two at a time; a rung rests 2.0 s on average and 97.8–99.7 % of cancels are the gate going off (A9, measured, month). No change asked; nothing to run.

### 2.4 Rungs — «по 10 ок» · «глубина ступени - ни слова не понял» · «почему 10 секунд? что за магические числа?» · «почему 15 процентиль? почему именно 15 и вообще процентиль?»

**Depth, in plain words** (`wick_burst.py:79–109`, `wick_burst_kernel.py:56–83`). Every second: take the lowest price of the last 10 s and the biggest one-second move of the last 10 s (V). Buy limits go below that low at 0.5 V, 1 V, 1.5 V … 16 V; sells mirror above the high. His own example, AKE 30.09 13:12:04: centre 0.03717, 10-s low 0.03613, V = 0.00052 (140 bps); rungs at 0.035874 / 0.035615 / 0.035356; all three filled within 8 ms, sold at 0.037048 after 14.1 s: +16 / +20 / +24 $.
**Why 10 s.** Two values were ever run, 10 and 60, chosen as round numbers. Month, stored windows, pooled floor (`w10-w60.txt`, measured): 10 s is above 60 s on 15 coins, below on 6, equal on 6 — and the two coins that matter go the other way: UAI −1 427 against −515, AGT −50 against +122 (AIN +1 002 against +612, BULLA +170 against −31). 10 s is not shown to be right; it was never compared with 3, 5, 20, 30.
**Why p15, why a percentile** (`wick_burst.py:142–145`). It is a leftover: the first model built a 5-rung ladder from the quantiles 15 / 30 / 50 / 70 / 85 % of the coin's earlier wick depths (`coin_fit.py:62`), and the lowest one was kept as «nothing shallower than the coin's shallowest wicks». 15 was never chosen for h6c. Evidence, month, measured:
- the floor decides the entry more than the rungs do: the median fill sits at 1.2–1.7 × the floor, and on the coins with a floor above 5 σ 18–65 % of the fills sit within 1.25 × of it (AIN 39 % / +266 $, AGT 40 % / +432, BULLA 34 % / +145, Q 37 % / −380, IDOL 23 % / −171; `floor-rungs-loss.txt`);
- K2: half the floor is above h6c on 16 of 26 coins and below on 10; double is above on 9, below on 16; no floor is below on 20 of 37 (IRYS −5 393);
- the spec said 5.5–36 σ; in the month it is 1.0 σ (CYBER) to 31.5 σ (LAB), and it moved by more than 20 % inside the month on 24 of 71 coins (IDOL 3.6 → 9.2). IDOL at that floor makes 666 of the 2 717 fills for +61 $.
**Rungs by j, month, h6c-all** (coins above / below zero on that rung): 0.5 — 36 / 17 (1 058 fills); 1 — 34 / 12; 1.5 — 31 / 9; 2 — 28 / 9; 3 — 25 / 4; 4 — 22 / 5; 6 — 15 / 3; 8 — 14 / 3; 12 — 5 / 4 (16 fills); 16 — 2 / 3 (10 fills). UAI is below zero on all 10 rungs, SIREN on 9; AIN and BULLA above on every rung filled. The list was extended to 10 after a look at realized depths of a 4-coin smoke run.
**Alternatives and the deciding numbers.** Window 3 / 5 / 10 / 20 / 30 / 60 s with the coin's own floor: per coin net and the UAI / AGT pair. Floor: quantile 0 / 5 / 15 / 30 / 50 and a floor in V instead of σ (the coin's own leg unit, no history): per coin net, fill count, and whether the low-floor coins (IDOL, CYBER, THE) still churn. The floor's jumps: freeze it for the day against recompute each window.

### 2.5 Exit — «лимитом по живому центру - класс» · «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?» · «стопа и таймаута нет - что стопа нет это прикол конечно»

**Code** (`wick_kernel.py:23–89`). A maker limit at the centre, re-pegged each second (`:63–64`). If, 4 ms after the fill, the price is already beyond the target, the exit is a taker order (`:37–41`).
**«Маразм».** The line describes a branch that does not happen in what he was shown: 0 of 697 stored fills of the month, 2 of 2 717 in h6c-all (16 of 13 296 over the whole sample). It mattered only in the no-floor layer (IRYS 23.10). The spec should not carry it; the N1 target guard (refuse the fill) covers the two cases.
**«Стопа нет».** A stop exists, unnamed: every losing fill of the month is closed by the same maker limit after the centre has crawled past the entry (2 715 of 2 717 exits are that limit; the losing fills are held 2–6 times longer than the winning ones, table in 2.2). The size of a loss is set by the 20-s memory and the 4-σ clip, two numbers nobody chose for that job. UAI 08.11 05:20: ten longs, the centre reaches them 13.5 min later, −1 569 $.
**Evidence on explicit stops, month, measured (K8) and model (my N1 record).** Stop at 2 × the entry-to-centre distance: above h6c on 2 coins, below on 8, equal on 16. No stop in any price unit separates UAI from AIN (N1 record §3). Time: fills still open after 120 s lose on 28 coins and earn on 9; fills out within 120 s earn on 48 of 50 (`cap-gate-hold.txt`); at 60 s it is 25 / 25, at 300 s 12 / 3.
**Reading.** «Класс» is fair for the idea, but what trades is «exit on a 20-s average that the wick itself drags». His exit list (section 3) is the right next step; the centre's memory belongs in the same grid.

### 2.6 Model — «позиция ок» · «задержку я сказал титровать до 2 мс» · «комса ок»

Code: 500 $ `coin_fit.py:55`; fees 1.4 / 3.5 bps `coin_fit.py:54`; latency 4 ms `wick_only.py:50`, used at `wick_burst.py:117` and `wick_burst_kernel.py:42`. His order stands since 02.12 (В-245: «а почему ты кстати не сделал тест на уменьшение задержки. до 3-2 мс?») and no wick run has a latency other than 4 ms. Not counted: per coin net at 2 and 3 ms. My guess, written before the run: near zero for maker entries on a 1-s grid, visible for stops and trailing exits. Deciding number: per coin net at 4 / 3 / 2 ms and the count of fills that change.

### 2.7 K1 — «пропускает окно если сумма 10 сделок в минусе. как будто туповато»

**Code** (`wick_k1_agg.py:26`, `41–52`). Not the last 10 trades: the sum of **all** the coin's earlier closed fills since 12.2025, once there are at least 10. Below zero → the window is not traded.
**Evidence, month, measured** (K1 README): against h6c-all the rule is above on 6 coins, below on 7, equal on 43. It acts only after the loss (UAI −575 before the book turned), bans a coin on old history (Q: all 118 month windows) and does not see LYN −391 or SIREN −435.
**Reading.** He is right, and the wording made it look milder than it is. A lifetime sum is a memory of the coin, not a reading of the moment.
**Alternative.** A state known before the entry instead of past money: the wick's age (2.1), the approach (section 4), the entry distance in V. Deciding number: coins above / below h6c-all, and the first loss of UAI, SIREN, LYN, which K1 always pays.

### 2.8 K8 — «одна заявка на цену - это про дубли чтоли? ну да» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «выбор выхода - ок»

**One per price** (`wick_k8_kernel.py:206–238`): agreed by him. For the record: the doubles were the taker entries (35 groups, 89 fills in the stored month); with maker entries only there are 3 groups, 6 fills (ICNT 2, IDOL 1). On the composed base the rule costs nothing.
**Re-entry.** Code: after a centre exit the rung re-arms at the next print (`wick_burst_kernel.py:102`); after a take or a stop, at the next second (`wick_k8_kernel.py:322`). Month, measured, a rung filled again on the same side in the same window (≤ 2 h; `reentry.txt`, `reentry-after.txt`):

| set | coins with re-entries | re-entry $ above zero | below | examples (fills / $) |
|---|---|---|---|---|
| stored h6c | 11 | 10 | 1 | AIN 42 / +343, Q 21 / +234, ARIA 53 / +75, AGT 6 / −55 |
| h6c-all | 27 | 23 | 3 | AIN 52 / +383, BULLA 15 / +142, BTR 37 / +124, PARTI 12 / +78, AKE 8 / −51 |

16 of the 719 re-entries of h6c-all come within 10 s of the rung's exit; the rest later. After a winning fill the re-entry earns on 20 coins and loses on 4; after a losing fill 20 and 3.
**The hypothesis he asks for.** Under the centre exit a position closes only when the price has printed through the centre. A later fill of the same rung is a new wick, not a second bite of the same leg. The count agrees per coin. The re-entry his ban should hit is the one after a take or a stop inside a leg that is still running — K8 found it (UAI take 1 V: +96 what-if → −249 real).
**Question to the owner (through the coordinator), exact:** «Повторный вход — это вход той же ступенью после выхода по центру (цена вернулась, новый шпиль) или только вход в ту же ногу после тейка или стопа?» Until he answers: both columns side by side, never one.
**Exit choice — «ок».** He approved a part that measured worse: switch-all is above h6c on 1 coin, below on 7, equal on 18; switch-20 on 2 / 7 / 17 (K8 `counts-month.md`). The spec did not say so. FIX in the spec text.

### 2.9 Broken — «что сломано надо допиливать»

UAI 08.11 05:20 (−1 569 $) in the features of this review: the wick was 9.6 h old; the hour before was flat (drift −0.11, efficiency 0.06); the last 10 s made 20 % of the last minute's range and that minute made 95 % of the 10-min range — a slide a minute long, not a spike; the first rung 14.5 V from the centre. IRYS 23.10 23:10 is the no-floor layer, not h6c (N1 record).

## 3. His exit list — «стоп, тейк, трейл стоп, трейл тейк, безубыток, снижение объёма при уходе в минус … по отдельности и вместе»

**Units, so that no number is magic.** Every threshold is a multiple of what the wick itself gives at the fill: d = the distance from the entry to the centre, V = the fastest second of the leg. Each rule is run as a curve over its multiple, per coin; a plateau is read, a single best point is not.

| family | rule | curve | engine |
|---|---|---|---|
| base | the centre exit; memory 5 … 160 s, frozen at the leg start | 7 | have: `exit_trade3` (live flag, fraction f); memory = a second centre array |
| stop | taker at k × d beyond the entry | k 0.25, 0.5, 1, 2, 4 | have: `wick_k8_kernel.exit_k8` (`rstop × dist`, `:278`) |
| take | maker at f × d (frozen) or at k × V | f 0.25, 0.5, 0.75, 1; k 1, 2, 4 | have: fraction `f`; `rtake × unit` |
| trail stop | after the best price is a × d in profit, a taker stop b × d behind the best price | a 0, 0.25, 0.5; b 0.25, 0.5, 1 | new: the best price since the entry |
| trail take | the maker target = the worst price since the entry + k × V: out on the first bounce | k 1, 2, 4 | new: the worst price since the entry |
| breakeven | after a × d in profit, a taker stop at the entry + fees | a 0.25, 0.5 | new, a case of the trail stop |
| less size | at k × d against, close half by taker; the rest keeps the base exit | k 0.5, 1, 2 | none: half of «stop at k × d» + half of the base, per fill |
| time | the coin's own time to the centre, the quantile of its earlier winning fills | p75, p90 | have: `wick_only.own_timeout` |

**«Трейл тейк»** is my reading; his may differ. **Question, exact:** «Трейл тейк — это лимит на выход, который тянется за ценой против нас (выйти на первом отскоке), или тейк, который отодвигается по мере прибыли?»
**One pass, not 40 runs.** The entry does not depend on the exit when a rung enters once per leg and there is no cap; then every exit rule is a function of one fill's own path. Engine: one kernel that, for each candidate fill, walks its path once and keeps the state of every rule (E states in one loop), output per fill × rule: exit time, price, kind, the best and worst price on the way. The cap, if kept, is applied afterwards in time order. «По отдельности» = 38 curve points; «вместе» = the pairs of families (about 300 cells) in the same pass, the full cross only around what the pairs show.
**How it is read.** Per coin: net, worst fill, drawdown, losses in a row, the fills closed beyond the entry. A fixed rule: coins above / below the base outside the phase band (2.2). A per-coin choice: only walk-forward (the coin's earlier fills pick, the next window trades) against a shuffle of the picks — with about 50 fills a coin, the best of 300 cells is luck by construction. Deciding number: on how many coins a rule beats the centre exit outside the band, and UAI 08.11, SIREN 16.10, Q 27.10 under it.

## 4. His observations — measurable before the entry?

«я заметил что самые стабильные сделки это те у которые график идет под легким углом с легким трендом или без тренда вообще и там где нет каскада уровней, то есть заряженного пробоя» · «либо … в случае резкого долёта до уровня с возвратом - это тоже заебись» · «возможно если стакан прожигается тейкерской ликвидностью на таких вбросах, то это наш кандидат на возврат»

**His two examples (both outside the month, both in h6c; `owner-examples.txt`).**

| trade | h6c fills | before the entry (tape, measured) |
|---|---|---|
| AKE 30.09 13:12 | 3 longs, j 0.5 / 1 / 1.5, 350–490 bps under the centre, 2.5–3.5 V; out in 14.1 s; +16 / +20 / +24 $ | the hour drifted up in a fairly straight line (drift +0.74 against the wick, efficiency 0.58); the fill level was traded 5–7 min earlier; 0 hourly levels pierced; 52–59 % of the minute's range in the last 10 s; one taker order swept 94 price levels in 1 ms, 25.7 k$; taker flow 28–48 × the usual second |
| ONE 29.09 13:30 | 1 short, j 0.5, 142 bps above the centre, 1.6 V; out in 40.6 s; +4.4 $ | the hour drifted up (the spike went with it); the level was last seen 8 h earlier, 2 hourly levels pierced; 99 % of the minute's range in the last 10 s; a 30-level sweep, 3.3 k$ |

So his first picture is «a wick against an orderly drift, inside the range»; his second is «the whole move came in the last seconds». Both are computed from prints before the decision second — no look-ahead (`features_srv.py`). The return itself is after the entry and cannot be a gate.

**Counts per coin, month, h6c-all, episodes (model; `episodes.txt`, `episodes-splits.txt`).**

| measure (known before the entry) | split | coins above / below zero | named coins, episodes / $ |
|---|---|---|---|
| approach: share of the last 60 s' range made in the last 10 s | ≥ 0.5 «sharp» | 41 / 9 | UAI 15 / −106, SIREN 18 / +56, Q 97 / +454, IDOL 248 / +302, AKE 25 / +279, BULLA 44 / +722, AGT 33 / +842, AIN 71 / +707; LYN 14 / −422, PTB 14 / −336 |
| | < 0.5 «slide» | 31 / 12 | UAI 14 / −2 448, SIREN 11 / −491, Q 33 / −696, IDOL 82 / −241, AKE 11 / −78, LIGHT 1 / −240; AGT 20 / +337, AIN 27 / +308; LYN 9 / +31, PTB 11 / +37 |
| the same, neighbours | < 0.33 | 19 / 13 | UAI 9 / −2 112, Q 14 / −774, SIREN 6 / −574; costs AGT 12 / +189, AIN 10 / +33 |
| | ≥ 0.9 | 32 / 11 | no separation (UAI 7 / −294) |
| drift of the hour before | wick against it | 31 / 11 | UAI 3 / +19, SIREN 11 / +97, Q 53 / +302; AIN 43 / +290 |
| | wick with it | 38 / 14 | UAI 26 / −2 574, SIREN 18 / −532, Q 77 / −544; AIN 55 / +724, AGT 39 / +784, BULLA 37 / +539 |
| levels: hourly extremes of the last 24 h the leg pierced | none | 32 / 13 | Q 63 / −976, SIREN 15 / −470, UAI 9 / −370 |
| | one or more | 39 / 11 | UAI 20 / −2 184; AGT 32 / +914, AIN 61 / +796, Q 67 / +734 |
| new 24-h extreme at the fill level | yes | 21 / 6 | UAI 6 / −38 |
| | no | 42 / 12 | UAI 23 / −2 516, Q 114 / −506 |
| his example 1 as a type (against the drift, no level pierced) | type | 26 / 11 | AIN 23 / +150, AGT 7 / +206, UAI 1 / −1 |
| | other | 41 / 11 | the rest |

Rank link of the episode's $ with the measure, per coin (20 coins with ≥ 15 episodes; above / below zero): approach 10 / 10; efficiency of the hour 13 / 7; drift 10 / 10; levels 11 / 9. By the coin's own median: the sharper half earns more on 14 of 21 coins.

**Reading (my reasoning; a direction on seen data, not a verdict).**
- «Резкий долёт» has support where it matters: the minute-long slide holds the worst episodes of UAI, SIREN, Q, IDOL, and the good coins keep most of their money on the sharp side. It fails on LYN and PTB, whose losses are sharp. It is one coin heavy (see False positive).
- «Лёгкий угол» and «нет каскада уровней», as I measured them, do not separate per coin. The big losses go with the drift of the hour (UAI, SIREN, Q) — but so does most of the money of AIN, AGT, BULLA. The losses are not at new extremes and not where levels are pierced. Either the measure is not his picture, or the picture does not hold in this month. **Question, exact:** «Каскад уровней — это прошлые локальные минимумы и максимумы сразу за ценой входа? На каком отрезке графика вы их видите — часы, сутки?» Then the level count is rebuilt from swing points instead of hourly extremes.

**The book — «стакан прожигается тейкерской ликвидностью».**
- What we have: the tick store keeps the taker side and the size of every print (`tools/p42/tk985/ev_tape.py:226`). From it, per fill second: taker $ in the leg's direction against the coin's usual second, the levels one taker order swept in 1 ms and its $, and bps moved per 1 000 $ of taker flow.
- What we do not have for the month: the resting book. `/data/collect/binance` holds 08–09.12 only (collectors stopped 09.12); `/data/book-keep` starts 05.12 and keeps ±60 s around paper-bot signals; of the Binance public depth files of 14.09–14.10 only the coverage list is left (raw deleted 06.12), and they are coarse snapshots, not a 1-s book. So «the book was burned» is seen from the taker side only; «how much stood there and whether it came back» is not measurable.
- Month, per coin, model: the half of a coin's episodes with the larger 1-ms sweep earns more on 15 of 21 coins (AGT +927 / +252, BULLA +634 / +114, AIN +636 / +379, Q +236 / −478, AKE +221 / −20); it is the other way on UAI (−2 288 / −267) and SIREN (−522 / +87). The half with more bps moved per taker $ (a thin move on little flow) earns less on 15 of 21. Rank links: sweep $ above zero on 15 of 20 coins (8 beyond 2 / √n, none beyond on the minus side); price per taker $ below zero on 15 of 20.
- Reading: his idea has a direction — a wick made by heavy taker flow through many levels returns better than a move on little flow. A caveat that changes the use: a bigger sweep is also a bigger wick, so part of the link is the size of the trade, not its quality. The test is a gate in the run, not this split.
- A true book needs the collector on for the top-20 coins. That is his decision (stopped on his word 09.12); not asked for here.

## 5. The live N2 run (entry gate 10 V, cap 1) — what his points change

1. **Base.** If N2 runs on the 706 stored windows it inherits the taker entries and the foreign window choice. It should run on the composed base (FIX-0) or carry both.
2. **Cap 1 against «по 10 ок».** He accepted 10 rungs a side; with cap 1 one rung fills and nine never can. Month, h6c-all, model (`cap-gate-hold.txt`): the fills cap 1 refuses earn on 36 coins and lose on 10 — AGT +849, AIN +727, BULLA +612, AKE +236, PARTI +221 against UAI −2 234, SIREN −427, LYN −247, Q −210, LIGHT −172, PTB −169. Cap 1 beside no cap, not as the base.
3. **«10 V» is a number of the kind he rejects.** It comes from one event. Month, h6c-all, model, fills refused at k V: at 10 V 24 coins are touched, the refused fills lose on 8 and earn on 16; UAI −2 279 and SIREN −308 are the gain, AIN +81, PARTI +91, IDOL +83 the cost. The curve 4 / 6 / 8 / 10 / 12 / 15 / 20 V for UAI is −2 551 / −2 553 / −2 464 / −2 279 / −2 234 / −1 816 / −1 129, for AGT +820 / +373 / +134 / −14 / −47 / −4 / −22: below 8 V the gate eats AGT. Report the curve, not the point.
4. **Re-entry** — his ban is new to N2; both readings as columns (2.8).
5. **Latency** — 4, 3, 2 ms as three columns (2.6).
6. **Target guard** in, the «target passed → taker» line out (2.5).
7. **Free columns that settle his questions without new runs:** the age of the arming wick, the approach share, the sweep, the depth in V and in floors on every N2 fill; and the per-fill exit paths of section 3.
None of this stops N2. Items 1, 2, 3 change how its result may be read; 4–7 are additions.

## 6. Framing — his and ours

| condition | whose |
|---|---|
| top 20 by volatility, volume from 1 M$, 500 $, fees, 4 ms, limits follow the price, per coin, one month, one order per price, no re-entry without a hypothesis, the exit list, 2 ms titration | his |
| armed by a 2 % / 5-range / rank-90 % wick for 24 h; ≥ 5 known wicks; 20 min to «known»; windows ≤ 2 h | ours — the spec's «взведена на 24 ч» read to him as a fix of the coin: FIX the wording |
| 20-s memory, 4-σ clip, σ from 1 800 s, 2-bps floor of σ | ours (his: «свобода выбора индикатора. калман или что угодно») |
| 1-s grid as the entry rule; 10-s window; the j list; p15 | ours |
| taker entry after a turn in 146 stored fills | ours, from his «реакцию на возврат», not in the spec |
| window choice by the base ladder's money; K1 lifetime book | ours |
| centre exit with no named stop | ours; the hidden stop is the centre |
| cap 2, cap 1, 10 V, stop 2 × d, take 1–2 V | ours |

None of the «ours» changes the object of his words; three change what he believed he approved (the arm, the taker entries, the exit switch). They go to him as corrections of the spec text, not as questions.

## 7. Ranked plan of runs

| # | run | why | the deciding number |
|---|---|---|---|
| 1 | Composed base, month: every armed window, maker, one per price, target guard, no cap, no stand-aside; each fill carries wick age, approach share, sweep, depth in V and floors | FIX-0: without it nothing below has a base | reconcile to the 2 717 h6c-all fills; fills that differ, per coin |
| 2 | Phase of the 1-s grid: +250 / +500 / +750 ms | the noise band of every per-coin figure; costs 3 passes | per coin max − min net over 4 phases |
| 3 | Exit grid in one pass on run 1 (section 3), singles then pairs | his list; the centre's memory is in it | coins where a rule beats the centre exit outside the band; UAI 08.11, SIREN 16.10, Q 27.10 |
| 4 | Entry gates as flags on run 1: wick age 3 / 6 / 12 / 24 h; approach share curve; depth in V curve; sweep by the coin's own earlier median; cap 1 / 2 / none; re-entry both readings | his selector doubt, his two ideas, N2's gate and cap, his ban — one table | per coin refused $; coins losing / earning on the refused part; plateau or edge |
| 5 | Latency 4 / 3 / 2 ms on run 1 and on the two best exits of run 3 | his standing order | per coin net, fills changed |
| 6 | Leg window 3 / 5 / 10 / 20 / 30 / 60 s; floor quantile 0 / 5 / 15 / 30 / 50 and a floor in V | «почему 10 секунд», «почему 15» | per coin net and fill count; UAI and AGT; IDOL, CYBER, THE churn |
| 7 | Step 250 ms / 500 ms / 1 s / 2 s | «почему не по ивентам» | fills per coin against the step |
| — | The book: collector on for the top 20 | his decision, not a run | — |

Runs 3 and 4 share the pass of run 1. Runs 2 and 5 are parameter changes of it. Trials so far in this review: 8 splits and 18 rank tests on seen data; nothing registered.

## 8. Development

- **What works and why (my reasoning).** The money is the first two minutes after a sharp one-second extension of a 10-s extreme: fills out within 120 s earn on 48 of 50 coins. The entry is an acceleration detector; that part is sound and is the 1-s grid, not the rung list.
- **What breaks it.** The same detector fires inside a slide that has run for a minute, hours after the wick that armed the coin, and the exit then waits for a 20-s average. Three levers follow, all from his own review: a shorter arm, the approach, exits that do not wait for the average.
- **Next variants, outsiders included.** Arm 3 h and «top 20 only» · the approach share as a gate and as a size rule (half size in a slide) · the centre frozen at the leg start as the target with a trail take as the way out · the coin's own time to the centre as the reasoned time-out · the floor in V · the sweep as a gate once the size effect is taken out (net per unit of d) · the 60-s window, which is below on 15 coins but halves UAI — a candidate for a slow-leg mode, not trash · cap 1 as the mode of a coin in a slide rather than a global rule · a faster centre for the target with the slow one for the floor.
- **What not to conclude.** That «лёгкий угол» is refuted: the measure may not be his picture. That the sharp gate is found: one month, one heavy coin, picked among 8 splits.

## 9. Attacked in my own reading, and not checked

- The episode splits use the first fill's features and stored fills: a real gate changes cap and re-arm states. Exact only for the wick-age split.
- The approach share uses two round windows (10 s, 60 s) — the same kind of number I criticise; the neighbours 0.33 / 0.9 are shown, the windows were not varied.
- «The centre walks to the price» is read from the captured share; the split between the centre's move and the price's move over the hold was not decomposed second by second.
- The claim that event-driven levels would leave only gap fills is from the code, not from a run (run 7).
- The public depth files as «coarse snapshots» is from memory of the format; the raw is deleted, not re-read.
- The N2 executor's actual base and settings were not read (its branch had no commit); section 5 goes by the brief.
- Card `kb/task/TK-1125.md` not edited (the N2 executor writes to it); `kb.py check` ran in the commit hook: 0 errors.
