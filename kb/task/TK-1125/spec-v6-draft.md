> **Old page. The spec is now `spec-v10.md` (29.12.2026), built from the code.**

# TK-1125 wick strategy: spec v6, DRAFT (22.12.2026)

The bare spec: what is left when every rule without a reason is gone. Not registered, not run. Basis: `docs/research/reviews/tk1125-critic-2026-12-22-spec-synthetics.md` (row ids in brackets). $: 1 Oct – 18 Dec 2026, seen days, model price, sum of four bar grids / 4; […] = band of 3-day blocks; L / S = longs / shorts.

**Idea.** A volatile coin shoots, the price comes back. We stand where the shot ends and leave when the return breaks. Two entries, everything else shared.

| # | rule | whose | basis |
|---|---|---|---|
| 1 | **Coins:** the 20 most volatile, from 1 M$ a day, no LYN; for 24 h after a known wick (72 h for these 20) | his: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «объём вообще любой мне кажется от ляма» · «лин не может быть в выборке. это неторгуемо» | the hours are measured: 2.19 $ a trade inside, 0.48 outside (K2, K5) |
| 2 | **Entry B, the blow:** 4 % within a second, then a bounce of 2 %, a limit at the extreme | his: «можно на этой заходить когда откат пошел»; 4 %, 1 s and 2 % ours | 3 % −186, 4 % +181, 5 % +130; within 10 s −140 (stop 1 %, exit 6/52/21) (B1 – B5) |
| 3 | **Entry A, the ladder:** limits from 2.5 % off the live centre, one order a price | his: «одна заявка на цену»; the distances ours | +5 110 $ [2 713..7 440], L +2 727 S +2 382, exit of rule 5, no working stop (A1 – A4) |
| 4 | **Again only on a new impulse** | his: «да если был новый импульс мы пока такое рассматриваем» | removes 937 lots, +29 [−958..827] (A7) |
| 5 | **Exit:** when the MACD colour on 0.25-s bars breaks, in plus and in minus alike; periods 12/104/42 | his: «выход должжен был быть как только тренд зеленых прервется» · «давай внедрять выход по макди с периодом макди 0.25»; periods ours | against 6/52/21: A +2 865 [1 517..4 337], B +248 [89..425], every month, both sides (K15 – K17) |
| 6 | **Stop:** 1 % beyond the extreme the order stands at, awake at once | his: «за импульсный хай от которого лимитки» · «0.1 - 0.3 - 0.5 - 0.7 - 1%» | B +429 [28..873], L +126 S +302, 35 % wins, win / loss 2.40; his shorter levels lose or stand at zero; A: not run; stored fills put a 1 % stop at −703 $ [−1 553..112], 3 % at +2 338 (B9, B11) |
| 7 | **The unfilled order leaves** when the same MACD breaks; no clock | his: «таймер мне совсем не нравится» | a separate set was not told apart from a clock, +181 / +201 (B8) |
| 8 | **Size:** 1 % of 500 $ at the stop, never above 500 $ | his: «чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «500 одна лимитка» | arithmetic (B20) |
| 9 | **Costs:** taker and maker fees, the real book, a fill never above what traded | fact | A 85 of 3 976 lots shrink, B 7 of 397 (K8) |
| 10 | **Reading:** longs and shorts apart, every month, mean win against mean loss at least 1 to 1, wanted 1.5 – 3 | his: «лонги надо отделить от шортов» · «желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» | today A 0.88, B 2.40 (R3) |

**Out of the spec:** the sleeping 10-s stop, range gate 1.75 σ, step tables of 8 numbers, half out at +1 R, the held break below +1 R, a second MACD for the order, one blow a minute, same-side cap, netting, «without its best 3 coins».
**Kept in the engine as frozen settings, not as rules:** the filter's gain, clip and window, burst 120 s, share gate, ladder step 0.25, ten rungs.

## Open questions to him

1. The stop: awake at once (as B now), or with your «очень короткий» pause, and how many seconds? A sleeps 10 s and its stop closes 7 of 3 976 lots.
2. The MACD: 12/104/42 is ours. Your 2/39/15 on 0.1 s gave +462 $ [−983..1 813] where 12/104/42 gave +4 088 (first lots of A). Do we take ours?
3. The ladder has no working stop: 145 lots lost 3 % and more, −4 013 $. A 1 % stop would turn its +5 110 $ into about −700, 3 % into about +2 300 (estimate on stored fills). Which risk do we give it?

## Twelve cells, one change each (X12 is all of A at once)

Beside the present main cells: B = `167` (`blow-b2-s1`), A = `4350`. Grid 0 is written; on the grids 250 / 500 / 750 only `mo` changes: 187 / 0 / 62. All keys exist today; the strings were checked against the refusals in `src/wickentry/run.rs` by reading, **not parsed by the engine, not run**.

| cell | entry | the change |
|---|---|---|
| X1 | B | his 20 coins |
| X2 | B | his lowest level, 0.1 % |
| X3 | B | stop = 0.25 of the blow |
| X4 | B | stop = 0.35 of the blow |
| X5 | B | no clock of a minute (15 s of quiet) |
| X6 | B | bounce 1 % |
| X7 | B | one MACD: the order lives by the exit's set |
| X8 | B | his 2/39/15 on his 0.25-s bar |
| X9 | A | no range gate |
| X10 | A | the stop awake, 1 % from the average |
| X11 | A | his 20 coins |
| X12 | A | bare: X9 + X10 + X11 |

```
X1	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=20;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=1;sr=a;sg=0;rx=b;rq=1
X2	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=0.1;sr=a;sg=0;rx=b;rq=1
X3	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;rs=0.25;rx=b;rq=1
X4	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;rs=0.35;rx=b;rq=1
X5	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bq=15000;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=1;sr=a;sg=0;rx=b;rq=1
X6	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=1;bf=50;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=1;sr=a;sg=0;rx=b;rq=1
X7	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;wf=12;ws=104;wg=42;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=1;sr=a;sg=0;rx=b;rq=1
X8	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;ba=1;mx=1;mr=P;mf=2;ms=39;mg=15;ihs=1;sr=a;sg=0;rx=b;rq=1
X9	r2:120:2.5:a0.275@2:0:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=0;dmax=0;ls=0.25;lk=2;ln=10;ihs=0.1;sg=10;mx=1;mr=P;mi=0;mf=12;ms=104;mg=42;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1
X10	r2:120:2.5:a0.275@2:0:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;ihs=1;sr=a;sg=0;mx=1;mr=P;mi=0;mf=12;ms=104;mg=42;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1
X11	r2:120:2.5:a0.275@2:0:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=20;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;ihs=0.1;sg=10;mx=1;mr=P;mi=0;mf=12;ms=104;mg=42;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1
X12	r2:120:2.5:a0.275@2:0:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=20;rg=0;dmax=0;ls=0.25;lk=2;ln=10;ihs=1;sr=a;sg=0;mx=1;mr=P;mi=0;mf=12;ms=104;mg=42;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1
```

The bases, for comparison:

```
167	r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;mi=0;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1;be=4;bb=2;bf=50;bl=w;ba=1;mx=1;mr=P;mf=12;ms=104;mg=42;ihs=1;sr=a;sg=0;rx=b;rq=1
4350	r2:120:2.5:a0.275@2:0:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10;ihs=0.1;sg=10;mx=1;mr=P;mi=0;mf=12;ms=104;mg=42;mo=125;mw=250;ml=100;mt=2;fc=100;rn=1
```

Expected, so that nobody reads noise: X1 differs from its base by about one trade; X2 loses (−344 $ in the replay); X3 and X4 stand near the base (+480, +360 against +429); X10 loses most of A's money (estimate −5 813 $ [−7 880..−3 834]), and X12 with it: in the protocol X12 keeps A's own stop, see «Protocol spec-v6» of the record.
