## A. The denominator: how many (cell, coin) pairs change capital against the base, per table

| table | (cell, coin) pairs with trades | pairs on another capital than the base | share % | coins | coins that change capital in at least one cell |
|---|---|---|---|---|---|
| E1 exits | 11928 | 2193 | 18 | 56 | 26 |
| E1 gates | 6276 | 2746 | 44 | 56 | 47 |
| E1 latency | 504 | 9 | 2 | 56 | 3 |
| E1 re-entry | 4368 | 633 | 14 | 56 | 30 |
| E2 exits | 11536 | 2205 | 19 | 56 | 36 |
| N2 nonsense | 624 | 303 | 49 | 26 | 22 |
| P1a step / phase | 641 | 302 | 47 | 56 | 55 |
| P1b leg / floor | 798 | 415 | 52 | 56 | 56 |

P1a phases: 42 of 57 coins change capital between the four phases (the critic: 42 of 57).

## B. The P1a noise band on the base capital, the 17 coins with >= 30 base trades

| coin | trades | episodes (open stack) | base capital $ | phase capital min $ | phase capital max $ | band pp as written (each phase on its own capital) | band pp on the base capital |
|---|---|---|---|---|---|---|---|
| UAI | 83 | 26 | 5000 | 4500 | 5000 | 15.37 | 19.31 |
| LYN | 42 | 16 | 2500 | 2500 | 3500 | 14.32 | 13.79 |
| BULLA | 115 | 52 | 3500 | 3000 | 3500 | 10.18 | 11.20 |
| AGT | 109 | 46 | 3000 | 2500 | 3500 | 21.05 | 9.43 |
| Q | 233 | 97 | 4000 | 4000 | 4000 | 9.25 | 9.25 |
| THE | 39 | 23 | 2000 | 2000 | 2000 | 8.90 | 8.90 |
| SIREN | 57 | 24 | 5000 | 4000 | 5000 | 6.51 | 7.23 |
| PTB | 38 | 20 | 2500 | 2500 | 2500 | 7.16 | 7.16 |
| IDOL | 359 | 195 | 4500 | 3500 | 4500 | 7.34 | 6.42 |
| ARIA | 90 | 50 | 3000 | 3000 | 4500 | 5.00 | 6.00 |
| BTR | 66 | 34 | 2000 | 2000 | 2000 | 5.54 | 5.54 |
| EVAA | 44 | 25 | 1500 | 1500 | 2500 | 6.00 | 3.59 |
| AKE | 65 | 29 | 3000 | 3000 | 4000 | 4.64 | 2.99 |
| TA | 35 | 18 | 3000 | 2000 | 3500 | 2.42 | 2.55 |
| AIN | 168 | 76 | 4000 | 4000 | 4500 | 2.62 | 2.18 |
| PARTI | 47 | 25 | 3500 | 3500 | 4000 | 1.85 | 0.96 |
| CYBER | 34 | 18 | 3000 | 1500 | 3500 | 0.55 | 0.62 |

Median band, 17 coins >= 30 trades: as written 6.51 pp, on the base capital 6.42 pp; all 57 coins: 2.22 -> 2.53 pp. Coins whose band moves by more than 1 pp: 15 of 57; by more than 20 %: 25.

## C. Exit families (E1, E2) on one capital: how many rules differ from the centre exit by the rule

| table | family (code) | rules | differ below | differ above | do not differ | largest dd %: min | median | max | rules with >= 90 % ex-UAI money | their smallest largest dd % | highest ex-UAI money % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 exits | S | 5 | 2 | 0 | 3 | 13.7 | 29.3 | 47.1 | 0 |  | 82 |
| E1 exits | T | 7 | 2 | 0 | 5 | 18.2 | 36.6 | 53.8 | 2 | 53.6 | 100 |
| E1 exits | TS | 9 | 7 | 0 | 2 | 11.4 | 36.0 | 49.3 | 0 |  | 77 |
| E1 exits | TTi | 3 | 3 | 0 | 0 | 12.1 | 14.1 | 17.6 | 0 |  | 67 |
| E1 exits | TTii | 9 | 0 | 0 | 9 | 48.9 | 49.0 | 49.3 | 6 | 48.9 | 98 |
| E1 exits | BE | 2 | 1 | 0 | 1 | 34.6 | 41.8 | 48.9 | 0 |  | 60 |
| E1 exits | C | 3 | 1 | 0 | 2 | 35.9 | 41.2 | 43.7 | 0 |  | 86 |
| E1 exits | S+T | 9 | 6 | 0 | 3 | 10.8 | 19.5 | 33.8 | 0 |  | 73 |
| E1 exits | S+TS | 9 | 9 | 0 | 0 | 16.0 | 23.7 | 28.5 | 0 |  | 39 |
| E1 exits | S+TTi | 9 | 9 | 0 | 0 | 7.5 | 11.4 | 15.7 | 0 |  | 60 |
| E1 exits | S+TTii | 9 | 7 | 0 | 2 | 18.6 | 29.0 | 32.6 | 0 |  | 73 |
| E1 exits | S+BE | 6 | 6 | 0 | 0 | 16.2 | 23.0 | 32.2 | 0 |  | 35 |
| E1 exits | S+C | 9 | 5 | 0 | 4 | 18.7 | 26.0 | 33.8 | 0 |  | 73 |
| E1 exits | T+TS | 9 | 9 | 0 | 0 | 20.0 | 35.3 | 40.0 | 0 |  | 50 |
| E1 exits | T+TTi | 9 | 9 | 0 | 0 | 12.1 | 14.1 | 17.6 | 0 |  | 67 |
| E1 exits | T+TTii | 9 | 0 | 0 | 9 | 19.2 | 49.2 | 49.9 | 1 | 48.9 | 98 |
| E1 exits | T+BE | 6 | 3 | 0 | 3 | 19.2 | 35.0 | 49.8 | 0 |  | 71 |
| E1 exits | T+C | 9 | 7 | 0 | 2 | 14.8 | 35.9 | 43.7 | 0 |  | 86 |
| E1 exits | TS+TTi | 9 | 9 | 0 | 0 | 10.8 | 12.1 | 14.1 | 0 |  | 48 |
| E1 exits | TS+TTii | 9 | 9 | 0 | 0 | 34.8 | 36.0 | 39.8 | 0 |  | 49 |
| E1 exits | TS+BE | 6 | 6 | 0 | 0 | 34.6 | 34.8 | 39.3 | 0 |  | 30 |
| E1 exits | TS+C | 9 | 9 | 0 | 0 | 25.4 | 29.2 | 34.0 | 0 |  | 44 |
| E1 exits | TTi+TTii | 9 | 9 | 0 | 0 | 12.1 | 14.1 | 17.6 | 0 |  | 66 |
| E1 exits | TTi+BE | 6 | 6 | 0 | 0 | 10.9 | 13.1 | 16.4 | 0 |  | 48 |
| E1 exits | TTi+C | 9 | 9 | 0 | 0 | 9.3 | 12.3 | 16.7 | 0 |  | 63 |
| E1 exits | TTii+BE | 6 | 3 | 0 | 3 | 34.6 | 41.8 | 49.3 | 0 |  | 63 |
| E1 exits | TTii+C | 9 | 7 | 0 | 2 | 33.5 | 38.8 | 40.9 | 0 |  | 85 |
| E1 exits | BE+C | 6 | 6 | 0 | 0 | 25.3 | 31.3 | 40.5 | 0 |  | 48 |
| E1 exits | TS+TTi+TTii | 3 | 3 | 0 | 0 | 10.8 | 11.9 | 14.1 | 0 |  | 25 |
| E2 exits | ST | 1 | 0 | 0 | 1 | 47.1 | 47.1 | 47.1 | 0 |  | 82 |
| E2 exits | CU | 1 | 0 | 0 | 1 | 43.7 | 43.7 | 43.7 | 0 |  | 86 |
| E2 exits | TS | 1 | 0 | 0 | 1 | 49.1 | 49.1 | 49.1 | 0 |  | 77 |
| E2 exits | CTR | 12 | 0 | 2 | 10 | 42.6 | 57.5 | 83.4 | 5 | 55.4 | 169 |
| E2 exits | PCT | 8 | 7 | 0 | 1 | 12.1 | 15.8 | 34.8 | 0 |  | 76 |
| E2 exits | RR | 20 | 6 | 0 | 14 | 14.4 | 31.5 | 47.1 | 0 |  | 82 |
| E2 exits | NAT | 19 | 11 | 0 | 8 | 6.2 | 11.1 | 39.3 | 1 | 39.3 | 98 |
| E2 exits | CTR+ST | 12 | 2 | 0 | 10 | 40.8 | 48.7 | 76.2 | 1 | 53.0 | 102 |
| E2 exits | CTR+CU | 12 | 3 | 0 | 9 | 39.9 | 45.6 | 71.0 | 4 | 48.1 | 112 |
| E2 exits | CTR+TS | 12 | 7 | 0 | 5 | 38.4 | 54.5 | 74.3 | 2 | 56.6 | 103 |
| E2 exits | PCT+ST | 8 | 6 | 0 | 2 | 13.6 | 17.6 | 29.1 | 0 |  | 61 |
| E2 exits | PCT+CU | 8 | 7 | 0 | 1 | 11.5 | 14.6 | 27.2 | 0 |  | 66 |
| E2 exits | PCT+TS | 8 | 8 | 0 | 0 | 12.1 | 15.8 | 32.7 | 0 |  | 70 |
| E2 exits | RR+CU | 20 | 6 | 0 | 14 | 14.4 | 31.5 | 40.4 | 0 |  | 78 |
| E2 exits | RR+TS | 20 | 20 | 0 | 0 | 14.4 | 30.9 | 44.7 | 0 |  | 62 |
| E2 exits | NAT+ST | 5 | 2 | 0 | 3 | 16.8 | 18.2 | 32.6 | 0 |  | 80 |
| E2 exits | NAT+CU | 19 | 13 | 0 | 6 | 6.2 | 10.8 | 31.0 | 0 |  | 84 |
| E2 exits | NAT+TS | 19 | 16 | 0 | 3 | 6.2 | 11.6 | 34.8 | 0 |  | 76 |

## D. All cells with >= 90 % of the base's ex-UAI money, ranked by the largest drawdown (the critic's rule), top 30

| table | cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 gates | centre (base) · approach share >= 0.33 | 1357 | 10 / 17 / 29 | 3 / 9 | 3 / 3 | 2 / 3 | 0 / 1 | 22 / 1 | 13.7 LYN | 13.7 | -13.7 LYN | 91 | 80 | no: < 3 |
| E1 gates | cut2d · approach share >= 0.2 | 1737 | 9 / 28 / 19 | 2 / 3 | 2 / 1 | 1 / 1 | 0 / 1 | 13 / 3 | 15.5 LYN | 15.5 | -15.5 LYN | 100 | 85 | no: < 3 |
| E1 gates | cut2d · pre sweep $ >= own earlier median | 1169 | 8 / 27 / 21 | 3 / 4 | 3 / 1 | 2 / 1 | 1 / 1 | 17 / 1 | 15.8 UAI | 12.0 | -14.2 UAI | 91 | 93 | no: < 3 |
| E1 gates | centre (base) · approach share >= 0.2 | 1737 | 10 / 28 / 18 | 3 / 3 | 3 / 1 | 2 / 1 | 0 / 1 | 13 / 3 | 16.9 LYN | 16.9 | -16.9 LYN | 122 | 93 | no: < 3 |
| E1 gates | centre (base) · pre sweep $ >= own earlier median | 1169 | 7 / 27 / 22 | 3 / 5 | 3 / 2 | 2 / 2 | 1 / 1 | 17 / 2 | 16.9 UAI | 12.0 | -15.4 UAI | 103 | 97 | no: < 3 |
| E1 gates | cut2d · depth <= 12 V | 1867 | 8 / 38 / 10 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 1 | 7 / 2 | 17.1 LYN | 17.1 | -17.1 LYN | 96 | 74 | no: < 3 |
| E1 gates | cut2d · depth <= 15 V | 1919 | 5 / 43 / 8 | 1 / 1 | 1 / 1 | 0 / 1 | 0 / 1 | 4 / 3 | 17.3 LYN | 17.3 | -17.3 LYN | 90 | 82 | no: < 3 |
| E1 gates | stop4d · depth <= 12 V | 1867 | 7 / 38 / 11 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 1 | 6 / 3 | 17.3 LYN | 17.3 | -17.3 LYN | 95 | 79 | no: < 3 |
| E1 gates | stop4d · approach share >= 0.2 | 1737 | 9 / 28 / 19 | 2 / 3 | 2 / 1 | 1 / 1 | 0 / 1 | 12 / 3 | 18.3 PTB | 18.3 | -15.7 LYN | 94 | 82 | no: < 3 |
| E1 re-entry | b · ttakeI4V | 2398 | 17 / 28 / 11 | 2 / 0 | 1 / 0 | 1 / 0 | 0 / 0 | 4 / 15 | 19.5 LYN | 19.5 | -19.5 LYN | 92 | 68 | no: < 3 |
| E1 gates | centre (base) · depth <= 12 V | 1867 | 7 / 38 / 11 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 1 | 8 / 3 | 20.4 Q | 20.4 | -18.5 LYN | 108 | 80 | no: < 3 |
| E1 gates | centre (base) · depth <= 15 V | 1919 | 5 / 43 / 8 | 1 / 1 | 1 / 1 | 0 / 1 | 0 / 1 | 6 / 3 | 20.7 Q | 20.7 | -18.7 LYN | 103 | 87 | no: < 3 |
| E1 gates | centre (base) · depth <= 10 V | 1794 | 7 / 32 / 17 | 1 / 5 | 1 / 1 | 0 / 1 | 0 / 1 | 10 / 3 | 20.7 Q | 20.7 | -18.4 LYN | 95 | 70 | no: < 3 |
| P1b leg / floor | W60 | 1332 | 16 / 12 / 28 | 2 / 7 | 2 / 3 | 1 / 3 | 0 / 3 | 25 / 5 | 20.9 UAI | 13.7 | -16.8 UAI | 91 | 76 | no: < 3 |
| E1 gates | centre (base) · no swing point of 4 h within 10 V beyond the entry | 750 | 14 / 8 / 34 | 4 / 15 | 4 / 5 | 3 / 5 | 1 / 3 | 27 / 0 | 23.0 UAI | 12.0 | -20.3 UAI | 91 | 69 | no: < 3 |
| P1a step / phase | step250-unscaled | 3271 | 28 / 2 / 26 | 12 / 13 | 4 / 3 | 3 / 3 | 2 / 2 | 18 / 32 | 24.1 UAI | 13.0 | -23.0 UAI | 133 | 152 | no: < 3 |
| E1 gates | centre (base) · fewer than 2 swing points of 4 h within 10 V beyond the entry | 992 | 15 / 10 / 31 | 5 / 15 | 5 / 5 | 4 / 5 | 2 / 3 | 25 / 0 | 25.7 UAI | 12.0 | -22.5 UAI | 102 | 91 | no: < 3 |
| E1 gates | centre (base) · pre sweep levels >= own earlier median | 1231 | 8 / 26 / 22 | 3 / 5 | 3 / 3 | 2 / 3 | 1 / 2 | 17 / 1 | 29.2 UAI | 12.1 | -27.6 UAI | 91 | 93 | no: < 3 |
| P1b leg / floor | W30 | 1554 | 18 / 13 / 25 | 2 / 4 | 2 / 1 | 1 / 1 | 0 / 1 | 23 / 2 | 30.8 UAI | 13.8 | -27.7 UAI | 111 | 90 | no: < 3 |
| E1 gates | centre (base) · depth <= 20 V | 1964 | 4 / 47 / 5 | 1 / 0 | 1 / 0 | 0 / 0 | 0 / 0 | 4 / 2 | 31.0 UAI | 22.1 | -28.6 UAI | 101 | 93 | no: < 3 |
| E1 re-entry | b · take4V | 2038 | 11 / 43 / 2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 4 / 2 | 32.3 UAI | 23.9 | -30.4 UAI | 94 | 87 | no: < 3 |
| E1 re-entry | a · take4V | 2681 | 20 / 31 / 5 | 4 / 0 | 3 / 0 | 3 / 0 | 2 / 0 | 4 / 12 | 32.6 Q | 32.6 | -30.7 UAI | 120 | 118 | YES above |
| P1a step / phase | step500-unscaled | 2531 | 23 / 2 / 31 | 11 / 15 | 3 / 5 | 3 / 5 | 1 / 4 | 18 / 28 | 33.5 UAI | 15.1 | -32.0 UAI | 116 | 140 | no: < 3 |
| E1 re-entry | a · stop2d | 2526 | 19 / 30 / 7 | 4 / 1 | 3 / 1 | 3 / 1 | 2 / 1 | 5 / 12 | 33.6 UAI | 24.3 | -31.2 UAI | 97 | 88 | no: < 3 |
| E1 gates | centre (base) · at-fill sweep levels (not an entry gate) >= own earlier median | 1143 | 10 / 27 / 19 | 1 / 4 | 1 / 2 | 1 / 2 | 0 / 1 | 17 / 1 | 33.9 UAI | 13.4 | -33.1 UAI | 95 | 96 | no: < 3 |
| E2 exits | ntake4N | 1998 | 7 / 31 / 18 | 1 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 7 / 3 | 39.3 UAI | 24.5 | -37.2 UAI | 98 | 94 | no: < 3 |
| P1b leg / floor | W20 | 1701 | 20 / 14 / 22 | 1 / 3 | 1 / 1 | 1 / 1 | 0 / 1 | 22 / 2 | 39.9 UAI | 15.6 | -37.0 UAI | 120 | 112 | no: < 3 |
| E1 re-entry | a · cut1d | 2713 | 19 / 30 / 7 | 3 / 1 | 2 / 1 | 2 / 1 | 1 / 1 | 5 / 12 | 41.1 UAI | 20.0 | -39.1 UAI | 110 | 100 | no: < 3 |
| P1a step / phase | step1000-phase+750 | 2041 | 30 / 4 / 22 | 0 / 1 | 0 / 1 | 0 / 1 | 0 / 1 | 19 / 15 | 42.5 UAI | 24.3 | -35.5 UAI | 127 | 167 | no: < 3 |
| E1 latency | cut2d · 2 ms | 1995 | 14 / 37 / 5 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 12 / 1 | 43.0 UAI | 18.1 | -40.6 UAI | 91 | 95 | no: < 3 |

Cells with >= 90 % ex-UAI money: 101 of 669; of them the largest dd below 30 %: 18; below 20 %: 10.

## E. The critic's rows (his §1.2 and §1.3) on the band of one capital

Exits (centre exit is the reference; E2 rows from E2's own base, identical to E1's):

| table | cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 exits | ttakeI4V | 1998 | 15 / 16 / 25 | 5 / 8 | 1 / 4 | 0 / 4 | 0 / 2 | 16 / 13 | 17.6 LYN | 17.6 | -17.6 LYN | 67 | 60 | YES below |
| E1 exits | take2V | 1998 | 14 / 11 / 31 | 4 / 4 | 1 / 3 | 0 / 3 | 0 / 2 | 18 / 4 | 19.2 UAI | 18.2 | -17.0 LYN | 68 | 64 | no: < 3 |
| E1 exits | stop2d | 1998 | 9 / 33 / 14 | 1 / 2 | 1 / 2 | 0 / 2 | 0 / 0 | 10 / 10 | 33.8 UAI | 16.0 | -31.4 UAI | 73 | 91 | no: < 3 |
| E1 exits | stop4d | 1998 | 3 / 46 / 7 | 0 / 2 | 0 / 2 | 0 / 2 | 0 / 0 | 3 / 7 | 47.1 UAI | 19.2 | -44.7 UAI | 82 | 94 | no: < 3 |
| E1 exits | cut2d | 1998 | 9 / 33 / 14 | 0 / 1 | 0 / 1 | 0 / 1 | 0 / 0 | 10 / 10 | 43.7 UAI | 19.0 | -41.3 UAI | 86 | 96 | no: < 3 |
| E1 exits | take0.5d | 1998 | 19 / 7 / 30 | 5 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 13 / 2 | 51.8 UAI | 25.5 | -49.4 UAI | 86 | 102 | no: < 3 |
| E1 exits | tstop_a0_b0.25 | 1998 | 15 / 1 / 40 | 7 / 25 | 3 / 8 | 2 / 8 | 2 / 5 | 24 / 25 | 11.4 UAI | 8.7 | -10.4 UAI | -19 | -16 | YES below |
| E1 exits | stop1d | 1998 | 8 / 22 / 26 | 2 / 9 | 2 / 4 | 1 / 4 | 0 / 2 | 11 / 22 | 29.3 UAI | 18.8 | -27.2 UAI | 58 | 60 | no: < 3 |
| E1 exits | ttakeII_f0.75_k4V | 1998 | 3 / 43 / 10 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 4 / 3 | 48.8 UAI | 22.4 | -46.5 UAI | 91 | 92 | no: < 3 |
| E2 exits | nstop8N | 1998 | 8 / 40 / 8 | 1 / 3 | 1 / 2 | 0 / 2 | 0 / 0 | 8 / 7 | 18.2 Q | 18.2 | -16.2 UAI | 75 | 102 | no: < 3 |
| E2 exits | ntake2N | 1998 | 15 / 11 / 30 | 4 / 6 | 1 / 3 | 0 / 3 | 0 / 1 | 18 / 1 | 20.4 Q | 20.4 | -14.1 UAI | 69 | 82 | no: < 3 |
| E2 exits | ctrfrz30s | 1998 | 38 / 0 / 18 | 25 / 13 | 8 / 5 | 8 / 4 | 6 / 2 | 14 / 32 | 83.1 UAI | 74.0 | -79.1 UAI | 169 | 227 | YES above |
| E2 exits | takepct0.5 | 1998 | 16 / 4 / 36 | 5 / 13 | 1 / 5 | 0 / 5 | 0 / 3 | 34 / 1 | 13.9 PTB | 13.9 | -12.9 PTB | 36 | 51 | YES below |
| E2 exits | nstop2N | 1998 | 10 / 11 / 35 | 2 / 19 | 2 / 6 | 1 / 6 | 1 / 3 | 16 / 29 | 10.3 Q | 10.3 | -9.4 UAI | 28 | 60 | YES below |

Entry gates and caps on the centre exit (reference: the base):

| cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| centre (base) · wick age <= 3 h | 370 | 9 / 11 / 36 | 4 / 18 | 4 / 6 | 3 / 6 | 2 / 3 | 31 / 1 | 8.0 Q | 8.0 | -2.8 BTR | 31 | 27 | no: < 3 |
| centre (base) · wick age <= 6 h | 722 | 10 / 13 / 33 | 4 / 17 | 4 / 6 | 3 / 6 | 1 / 3 | 28 / 2 | 7.6 Q | 7.7 | -3.4 LYN | 67 | 54 | no: < 3 |
| centre (base) · wick age <= 12 h | 1287 | 9 / 17 / 30 | 4 / 11 | 3 / 4 | 3 / 4 | 1 / 1 | 16 / 2 | 54.8 UAI | 12.0 | -53.8 UAI | 114 | 85 | no: < 3 |
| centre (base) · approach share >= 0.2 | 1737 | 10 / 28 / 18 | 3 / 3 | 3 / 1 | 2 / 1 | 0 / 1 | 13 / 3 | 16.9 LYN | 16.9 | -16.9 LYN | 122 | 93 | no: < 3 |
| centre (base) · approach share >= 0.33 | 1357 | 10 / 17 / 29 | 3 / 9 | 3 / 3 | 2 / 3 | 0 / 1 | 22 / 1 | 13.7 LYN | 13.7 | -13.7 LYN | 91 | 80 | no: < 3 |
| centre (base) · approach share >= 0.5 | 877 | 12 / 10 / 34 | 3 / 16 | 3 / 6 | 2 / 6 | 0 / 3 | 29 / 1 | 12.3 PTB | 12.3 | -11.8 PTB | 53 | 48 | YES below |
| centre (base) · approach share >= 0.7 | 431 | 13 / 7 / 36 | 6 / 19 | 4 / 6 | 3 / 6 | 2 / 3 | 34 / 0 | 10.8 Q | 10.8 | -4.4 UAI | 33 | 49 | no: < 3 |
| centre (base) · approach share >= 0.9 | 149 | 13 / 5 / 38 | 4 / 22 | 3 / 7 | 2 / 7 | 1 / 4 | 37 / 0 | 7.4 Q | 7.4 | -4.1 LYN | 4 | 5 | YES below |
| centre (base) · depth <= 4 V | 1000 | 15 / 9 / 32 | 5 / 14 | 3 / 6 | 2 / 6 | 1 / 3 | 30 / 1 | 15.0 LYN | 15.0 | -15.0 LYN | 44 | 39 | YES below |
| centre (base) · depth <= 5 V | 1264 | 14 / 13 / 29 | 4 / 11 | 3 / 5 | 2 / 5 | 1 / 3 | 26 / 3 | 16.8 LYN | 16.8 | -16.8 LYN | 70 | 61 | no: < 3 |
| centre (base) · depth <= 6 V | 1421 | 10 / 21 / 25 | 3 / 9 | 3 / 3 | 2 / 3 | 0 / 1 | 20 / 3 | 17.9 LYN | 17.9 | -17.9 LYN | 85 | 53 | no: < 3 |
| centre (base) · depth <= 8 V | 1654 | 11 / 23 / 22 | 2 / 7 | 2 / 2 | 1 / 2 | 0 / 1 | 15 / 4 | 21.5 Q | 21.5 | -18.5 LYN | 87 | 74 | no: < 3 |
| centre (base) · depth <= 10 V | 1794 | 7 / 32 / 17 | 1 / 5 | 1 / 1 | 0 / 1 | 0 / 1 | 10 / 3 | 20.7 Q | 20.7 | -18.4 LYN | 95 | 70 | no: < 3 |
| centre (base) · depth <= 12 V | 1867 | 7 / 38 / 11 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 1 | 8 / 3 | 20.4 Q | 20.4 | -18.5 LYN | 108 | 80 | no: < 3 |
| centre (base) · depth <= 15 V | 1919 | 5 / 43 / 8 | 1 / 1 | 1 / 1 | 0 / 1 | 0 / 1 | 6 / 3 | 20.7 Q | 20.7 | -18.7 LYN | 103 | 87 | no: < 3 |
| centre (base) · depth <= 20 V | 1964 | 4 / 47 / 5 | 1 / 0 | 1 / 0 | 0 / 0 | 0 / 0 | 4 / 2 | 31.0 UAI | 22.1 | -28.6 UAI | 101 | 93 | no: < 3 |
| centre (base) · pre sweep $ >= own earlier median | 1169 | 7 / 27 / 22 | 3 / 5 | 3 / 2 | 2 / 2 | 1 / 1 | 17 / 2 | 16.9 UAI | 12.0 | -15.4 UAI | 103 | 97 | no: < 3 |
| centre (base) · pre sweep levels >= own earlier median | 1231 | 8 / 26 / 22 | 3 / 5 | 3 / 3 | 2 / 3 | 1 / 2 | 17 / 1 | 29.2 UAI | 12.1 | -27.6 UAI | 91 | 93 | no: < 3 |
| centre (base) · at-fill sweep $ (not an entry gate: known at the fill) >= own earlier median | 1081 | 11 / 25 / 20 | 1 / 6 | 1 / 3 | 1 / 3 | 0 / 1 | 17 / 1 | 48.5 UAI | 12.4 | -46.2 UAI | 94 | 95 | no: < 3 |
| centre (base) · at-fill sweep levels (not an entry gate) >= own earlier median | 1143 | 10 / 27 / 19 | 1 / 4 | 1 / 2 | 1 / 2 | 0 / 1 | 17 / 1 | 33.9 UAI | 13.4 | -33.1 UAI | 95 | 96 | no: < 3 |
| centre (base) · no swing point of 1 h within 5 V beyond the entry | 1447 | 10 / 15 / 31 | 1 / 8 | 0 / 2 | 0 / 2 | 0 / 1 | 13 / 2 | 53.2 UAI | 13.9 | -51.0 UAI | 93 | 106 | no: < 3 |
| centre (base) · no swing point of 1 h within 10 V beyond the entry | 1342 | 11 / 15 / 30 | 4 / 9 | 3 / 2 | 3 / 2 | 2 / 1 | 14 / 2 | 53.2 UAI | 14.1 | -51.0 UAI | 102 | 124 | no: < 3 |
| centre (base) · fewer than 2 swing points of 1 h within 10 V beyond the entry | 1575 | 12 / 18 / 26 | 2 / 6 | 1 / 2 | 1 / 2 | 0 / 1 | 11 / 1 | 53.2 UAI | 13.9 | -51.0 UAI | 105 | 119 | no: < 3 |
| centre (base) · no swing point of 1 h within 20 V beyond the entry | 1279 | 11 / 15 / 30 | 3 / 9 | 2 / 2 | 2 / 2 | 1 / 1 | 16 / 1 | 53.2 UAI | 14.4 | -51.0 UAI | 96 | 112 | no: < 3 |
| centre (base) · no swing point of 4 h within 5 V beyond the entry | 902 | 11 / 9 / 36 | 3 / 14 | 3 / 5 | 2 / 5 | 1 / 3 | 26 / 0 | 23.0 UAI | 12.0 | -19.3 UAI | 83 | 66 | no: < 3 |
| centre (base) · no swing point of 4 h within 10 V beyond the entry | 750 | 14 / 8 / 34 | 4 / 15 | 4 / 5 | 3 / 5 | 1 / 3 | 27 / 0 | 23.0 UAI | 12.0 | -20.3 UAI | 91 | 69 | no: < 3 |
| centre (base) · fewer than 2 swing points of 4 h within 10 V beyond the entry | 992 | 15 / 10 / 31 | 5 / 15 | 5 / 5 | 4 / 5 | 2 / 3 | 25 / 0 | 25.7 UAI | 12.0 | -22.5 UAI | 102 | 91 | no: < 3 |
| centre (base) · no swing point of 4 h within 20 V beyond the entry | 692 | 13 / 8 / 35 | 4 / 15 | 4 / 5 | 3 / 5 | 1 / 3 | 28 / 0 | 23.0 UAI | 12.0 | -20.3 UAI | 83 | 51 | no: < 3 |
| centre (base) · no swing point of 24 h within 5 V beyond the entry | 414 | 12 / 4 / 40 | 5 / 20 | 5 / 6 | 4 / 6 | 2 / 4 | 34 / 0 | 6.1 Q | 6.1 | -3.3 UAI | 62 | 55 | no: < 3 |
| centre (base) · no swing point of 24 h within 10 V beyond the entry | 287 | 13 / 3 / 40 | 5 / 23 | 5 / 7 | 4 / 7 | 2 / 4 | 35 / 0 | 4.5 IRYS | 4.5 | -1.8 PTB | 50 | 42 | no: < 3 |
| centre (base) · fewer than 2 swing points of 24 h within 10 V beyond the entry | 443 | 14 / 4 / 38 | 5 / 23 | 5 / 7 | 4 / 7 | 2 / 4 | 31 / 0 | 6.6 Q | 6.6 | -3.4 XAN | 55 | 44 | no: < 3 |
| centre (base) · no swing point of 24 h within 20 V beyond the entry | 241 | 13 / 3 / 40 | 5 / 23 | 5 / 7 | 4 / 7 | 2 / 4 | 35 / 0 | 4.5 IRYS | 4.5 | -3.3 PTB | 42 | 28 | no: < 3 |
| centre (base) · cap 1 | 971 | 10 / 9 / 37 | 2 / 15 | 2 / 6 | 1 / 6 | 0 / 3 | 29 / 0 | 7.6 Q | 7.6 | -6.4 UAI | 33 | 31 | YES below |
| centre (base) · cap 2 | 1458 | 10 / 15 / 31 | 2 / 10 | 2 / 4 | 1 / 4 | 0 / 2 | 21 / 4 | 14.8 Q | 14.8 | -13.0 UAI | 57 | 54 | no: < 3 |
| centre (base) · depth <= 5 V + cap 1 | 776 | 12 / 8 / 36 | 5 / 17 | 4 / 6 | 3 / 6 | 1 / 3 | 31 / 1 | 6.3 LYN | 6.3 | -6.3 LYN | 40 | 35 | no: < 3 |
| centre (base) · depth <= 5 V + cap 2 | 1077 | 14 / 9 / 33 | 4 / 15 | 3 / 6 | 2 / 6 | 1 / 3 | 30 / 2 | 11.9 Q | 11.9 | -11.7 LYN | 58 | 52 | YES below |
| centre (base) · depth <= 10 V + cap 1 | 942 | 9 / 9 / 38 | 2 / 17 | 2 / 6 | 1 / 6 | 0 / 3 | 29 / 0 | 6.8 Q | 6.8 | -5.9 LYN | 34 | 29 | YES below |
| centre (base) · depth <= 10 V + cap 2 | 1391 | 10 / 12 / 34 | 2 / 11 | 2 / 4 | 1 / 4 | 0 / 2 | 23 / 3 | 13.3 Q | 13.3 | -11.6 LYN | 57 | 47 | no: < 3 |
| centre (base) · depth <= 20 V + cap 1 | 970 | 10 / 9 / 37 | 2 / 15 | 2 / 6 | 1 / 6 | 0 / 3 | 29 / 0 | 7.6 Q | 7.6 | -6.4 UAI | 33 | 31 | YES below |
| centre (base) · depth <= 20 V + cap 2 | 1455 | 10 / 15 / 31 | 2 / 10 | 2 / 4 | 1 / 4 | 0 / 2 | 21 / 4 | 14.8 Q | 14.8 | -13.0 UAI | 57 | 54 | no: < 3 |

## F. P1a, P1b, N2 on one capital

### P1a step / phase

| cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| step1000-phase+250 | 2070 | 26 / 4 / 26 | 0 / 1 | 0 / 0 | 0 / 0 | 0 / 0 | 17 / 24 | 55.3 UAI | 20.6 | -54.8 UAI | 134 | 168 | no: < 3 |
| step1000-phase+500 | 2101 | 26 / 5 / 25 | 1 / 3 | 0 / 1 | 0 / 1 | 0 / 1 | 16 / 22 | 56.6 UAI | 25.6 | -54.4 UAI | 98 | 137 | no: < 3 |
| step1000-phase+750 | 2041 | 30 / 4 / 22 | 0 / 1 | 0 / 1 | 0 / 1 | 0 / 1 | 19 / 15 | 42.5 UAI | 24.3 | -35.5 UAI | 127 | 167 | no: < 3 |
| step250-scaled | 1083 | 22 / 2 / 32 | 6 / 16 | 2 / 6 | 1 / 6 | 0 / 4 | 29 / 9 | 25.9 UAI | 15.7 | -25.0 UAI | 75 | 62 | YES below |
| step500-scaled | 1477 | 19 / 9 / 28 | 5 / 10 | 2 / 4 | 2 / 4 | 1 / 3 | 22 / 17 | 47.0 UAI | 14.1 | -42.5 UAI | 114 | 126 | no: < 3 |
| step2000-scaled | 2419 | 33 / 6 / 17 | 8 / 4 | 4 / 2 | 4 / 2 | 3 / 2 | 14 / 25 | 52.6 UAI | 24.8 | -50.4 UAI | 148 | 152 | no: < 3 |
| step250-unscaled | 3271 | 28 / 2 / 26 | 12 / 13 | 4 / 3 | 3 / 3 | 2 / 2 | 18 / 32 | 24.1 UAI | 13.0 | -23.0 UAI | 133 | 152 | no: < 3 |
| step500-unscaled | 2531 | 23 / 2 / 31 | 11 / 15 | 3 / 5 | 3 / 5 | 1 / 4 | 18 / 28 | 33.5 UAI | 15.1 | -32.0 UAI | 116 | 140 | no: < 3 |
| step2000-unscaled | 1589 | 30 / 1 / 25 | 13 / 10 | 5 / 3 | 5 / 3 | 2 / 3 | 31 / 11 | 48.2 UAI | 16.7 | -44.9 UAI | 175 | 143 | no: < 3 |
| ref-one-price-reentry | 2717 | 23 / 30 / 3 | 4 / 0 | 3 / 0 | 3 / 0 | 2 / 0 | 4 / 12 | 53.5 UAI | 32.6 | -51.1 UAI | 142 | 142 | YES above |
| ref-h6c-all-machines4 | 2717 | 23 / 30 / 3 | 4 / 0 | 3 / 0 | 3 / 0 | 2 / 0 | 4 / 12 | 53.5 UAI | 32.6 | -51.1 UAI | 142 | 142 | YES above |

### P1b leg / floor

| cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs | episodes per coin (median, >= 30-trade coins) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| W3 | 2712 | 31 / 7 / 18 | 13 / 6 | 2 / 3 | 2 / 3 | 1 / 1 | 2 / 32 | 60.6 UAI | 40.2 | -59.4 UAI | 91 | 79 | no: < 3 | 30 |
| W5 | 2406 | 23 / 12 / 21 | 7 / 2 | 1 / 1 | 1 / 1 | 1 / 0 | 3 / 28 | 59.2 UAI | 28.4 | -57.9 UAI | 112 | 120 | no: < 3 | 28 |
| W20 | 1701 | 20 / 14 / 22 | 1 / 3 | 1 / 1 | 1 / 1 | 0 / 1 | 22 / 2 | 39.9 UAI | 15.6 | -37.0 UAI | 120 | 112 | no: < 3 | 25 |
| W30 | 1554 | 18 / 13 / 25 | 2 / 4 | 2 / 1 | 1 / 1 | 0 / 1 | 23 / 2 | 30.8 UAI | 13.8 | -27.7 UAI | 111 | 90 | no: < 3 | 23 |
| W60 | 1332 | 16 / 12 / 28 | 2 / 7 | 2 / 3 | 1 / 3 | 0 / 3 | 25 / 5 | 20.9 UAI | 13.7 | -16.8 UAI | 91 | 76 | no: < 3 | 23 |
| q0 | 6453 | 25 / 7 / 24 | 10 / 9 | 2 / 3 | 2 / 3 | 1 / 2 | 6 / 39 | 60.9 UAI | 24.4 | -56.1 UAI | 102 | 67 | no: < 3 | 83 |
| q5 | 4155 | 31 / 7 / 18 | 13 / 7 | 2 / 3 | 2 / 3 | 1 / 3 | 6 / 37 | 56.5 UAI | 22.9 | -53.5 UAI | 108 | 108 | no: < 3 | 72 |
| q30 | 869 | 15 / 3 / 38 | 4 / 14 | 2 / 4 | 2 / 4 | 1 / 2 | 34 / 0 | 52.1 UAI | 12.3 | -50.4 UAI | 103 | 109 | no: < 3 | 13 |
| q50 | 424 | 13 / 2 / 41 | 3 / 20 | 1 / 6 | 1 / 6 | 0 / 4 | 37 / 0 | 49.2 UAI | 8.2 | -48.6 UAI | 52 | 37 | YES below | 5 |
| 1V | 7784 | 25 / 0 / 31 | 11 / 13 | 2 / 3 | 2 / 3 | 1 / 2 | 8 / 43 | 59.7 UAI | 27.2 | -53.8 UAI | 76 | 21 | no: < 3 | 101 |
| 2V | 6660 | 24 / 1 / 31 | 16 / 14 | 3 / 2 | 3 / 2 | 2 / 1 | 8 / 43 | 60.0 UAI | 33.4 | -54.4 UAI | 100 | 58 | no: < 3 | 82 |
| 4V | 2572 | 23 / 2 / 31 | 9 / 8 | 2 / 1 | 2 / 1 | 1 / 1 | 22 / 25 | 55.5 UAI | 28.3 | -52.0 UAI | 127 | 97 | no: < 3 | 32 |
| nofloor | 8147 | 22 / 2 / 32 | 10 / 14 | 2 / 3 | 2 / 3 | 1 / 2 | 8 / 45 | 56.2 UAI | 26.3 | -50.4 UAI | 68 | -1 | no: < 3 | 101 |
| h6c as K1 (re-entry, doubles) | 2717 | 23 / 30 / 3 | 4 / 0 | 3 / 0 | 3 / 0 | 2 / 0 | 4 / 12 | 53.5 UAI | 32.6 | -51.1 UAI | 142 | 142 | YES above | 41 |

### N2 nonsense

| cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs | episodes per coin (median, >= 30-trade coins) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| h6c+Gd | 645 | 1 / 48 / 7 | 0 / 1 | 0 / 1 | 0 / 1 | 0 / 0 | 2 / 1 | 31.5 UAI | 12.3 | -29.8 UAI | 89 | 102 | no: < 3 | 29 |
| nr | 553 | 1 / 45 / 10 | 0 / 1 | 0 / 1 | 0 / 1 | 0 / 0 | 3 / 0 | 31.4 UAI | 12.3 | -29.5 UAI | 55 | 14 | no: < 3 | 24 |
| nr+Gd | 517 | 2 / 42 / 12 | 0 / 1 | 0 / 1 | 0 / 1 | 0 / 0 | 5 / 1 | 31.5 UAI | 12.3 | -29.8 UAI | 51 | 17 | no: < 3 | 24 |
| nr+Gd+cap2 | 394 | 6 / 42 / 8 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 7 / 4 | 8.9 PTB | 8.9 | -8.2 PTB | 26 | 14 | no: < 3 | 26 |
| c: cap1 | 280 | 7 / 36 / 13 | 2 / 3 | 1 / 1 | 0 / 1 | 0 / 0 | 9 / 3 | 4.7 IRYS | 4.7 | -4.0 PTB | 18 | 27 | no: < 3 | 26 |
| a: gate10 | 453 | 6 / 45 / 5 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 0 | 5 / 2 | 12.5 PTB | 12.5 | -11.8 PTB | 52 | 28 | no: < 3 | 23 |
| a: gate8 | 418 | 8 / 42 / 6 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 0 | 8 / 1 | 10.4 PTB | 10.4 | -10.1 PTB | 44 | 28 | no: < 3 | 22 |
| a: gate12 | 482 | 4 / 49 / 3 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 0 | 5 / 0 | 12.2 PTB | 12.2 | -11.5 PTB | 62 | 16 | no: < 3 | 24 |
| a: gate15 | 497 | 3 / 51 / 2 | 1 / 0 | 1 / 0 | 0 / 0 | 0 / 0 | 3 / 0 | 12.4 PTB | 12.3 | -11.6 PTB | 58 | 11 | no: < 3 | 24 |
| b: gate10+cap1 | 271 | 8 / 35 / 13 | 1 / 4 | 1 / 1 | 0 / 1 | 0 / 0 | 11 / 2 | 4.9 PTB | 4.9 | -4.2 PTB | 24 | 38 | no: < 3 | 26 |
| d: gate10+BE60 | 435 | 11 / 33 / 12 | 3 / 4 | 1 / 1 | 0 / 1 | 0 / 0 | 15 / 3 | 58.4 IRYS | 58.4 | -55.0 IRYS | -39 | -326 | no: < 3 | 22 |
| d: gate10+BE120 | 446 | 9 / 38 / 9 | 3 / 3 | 1 / 1 | 0 / 1 | 0 / 0 | 10 / 4 | 58.4 IRYS | 58.4 | -54.2 IRYS | -21 | -390 | no: < 3 | 22 |
| d: gate10+BE300 | 451 | 5 / 45 / 6 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 4 / 3 | 12.5 PTB | 12.5 | -11.8 PTB | 53 | 11 | no: < 3 | 22 |
| d2: gate10+tout60 | 453 | 10 / 32 / 14 | 4 / 3 | 1 / 1 | 0 / 1 | 0 / 0 | 10 / 8 | 11.3 PTB | 11.3 | -10.7 PTB | 20 | 57 | no: < 3 | 24 |
| d2: gate10+tout120 | 453 | 7 / 39 / 10 | 1 / 3 | 1 / 1 | 0 / 1 | 0 / 0 | 9 / 5 | 12.6 PTB | 12.6 | -12.1 PTB | 36 | 36 | no: < 3 | 23 |
| d2: gate10+tout300 | 453 | 5 / 45 / 6 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 0 | 4 / 3 | 12.5 PTB | 12.5 | -11.8 PTB | 47 | 42 | no: < 3 | 23 |
| e: gate10+stop10V | 442 | 4 / 43 / 9 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 4 / 6 | 14.7 Q | 14.7 | -8.9 PTB | 1 | -72 | no: < 3 | 23 |
| e: gate10+stop15V | 448 | 4 / 45 / 7 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 5 / 2 | 15.8 PTB | 15.8 | -15.1 PTB | 38 | -12 | no: < 3 | 23 |
| e: gate10+stop20V | 448 | 4 / 45 / 7 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 4 / 3 | 14.2 PTB | 14.2 | -13.5 PTB | 37 | 7 | no: < 3 | 23 |
| f: gate10+leg1V | 424 | 5 / 43 / 8 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 5 / 4 | 12.5 PTB | 12.5 | -11.8 PTB | 41 | 25 | no: < 3 | 24 |
| f: gate10+leg0.5V | 416 | 4 / 43 / 9 | 1 / 2 | 1 / 1 | 0 / 1 | 0 / 0 | 6 / 3 | 12.5 PTB | 12.5 | -11.8 PTB | 40 | 32 | no: < 3 | 24 |
| f: gate10+leg2V | 434 | 5 / 43 / 8 | 1 / 1 | 1 / 0 | 0 / 0 | 0 / 0 | 5 / 3 | 12.5 PTB | 12.5 | -11.8 PTB | 44 | 17 | no: < 3 | 24 |
| g: gate10+stop15V+tout120 | 448 | 7 / 39 / 10 | 1 / 2 | 1 / 0 | 0 / 0 | 0 / 0 | 10 / 4 | 14.7 PTB | 14.7 | -14.2 PTB | 34 | 10 | no: < 3 | 23 |

### E1 latency

| cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base · 3 ms | 1996 | 3 / 51 / 2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 0 | 53.6 UAI | 22.6 | -51.2 UAI | 100 | 99 | no: < 3 |
| base · 2 ms | 1995 | 4 / 48 / 4 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 0 | 53.6 UAI | 22.6 | -51.2 UAI | 101 | 99 | no: < 3 |
| stop4d · 3 ms | 1996 | 7 / 44 / 5 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 4 / 3 | 46.6 UAI | 19.2 | -44.2 UAI | 82 | 92 | no: < 3 |
| stop4d · 2 ms | 1995 | 8 / 41 / 7 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 6 / 2 | 45.9 UAI | 19.6 | -43.5 UAI | 83 | 94 | no: < 3 |
| cut2d · 3 ms | 1996 | 8 / 43 / 5 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 7 / 2 | 43.3 UAI | 18.6 | -40.9 UAI | 87 | 96 | no: < 3 |
| cut2d · 2 ms | 1995 | 14 / 37 / 5 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 12 / 1 | 43.0 UAI | 18.1 | -40.6 UAI | 91 | 95 | no: < 3 |

### P1b against the band, in the format of spec §2.4 (inside / outside above / outside below; 56 base coins, and the 32 with >= 10 base trades)

| variant | 56 coins: inside / above / below | 32 coins >= 10 base trades |
|---|---|---|
| W3 | 37 / 13 / 6 | 22 / 6 / 4 |
| W5 | 47 / 7 / 2 | 28 / 3 / 1 |
| W20 | 52 / 1 / 3 | 29 / 1 / 2 |
| W30 | 50 / 2 / 4 | 27 / 2 / 3 |
| W60 | 47 / 2 / 7 | 25 / 2 / 5 |
| q0 | 37 / 10 / 9 | 23 / 5 / 4 |
| q5 | 36 / 13 / 7 | 23 / 5 / 4 |
| q30 | 38 / 4 / 14 | 21 / 2 / 9 |
| q50 | 33 / 3 / 20 | 19 / 1 / 12 |
| 1V | 32 / 11 / 13 | 21 / 5 / 6 |
| 2V | 26 / 16 / 14 | 19 / 7 / 6 |
| 4V | 39 / 9 / 8 | 26 / 3 / 3 |
| nofloor | 32 / 10 / 14 | 20 / 5 / 7 |
| h6c as K1 (re-entry, doubles) | 52 / 4 / 0 | 28 / 4 / 0 |

### E1 re-entry (reference: the same exit rule without re-entry, E1 exits), centre-exit and stop4d / cut2d rows only

| cell | trades | above / equal / below ($ vs ref) | outside band above / below, all coins | same, >= 30-trade coins (17) | same, UAI out (16) | same, six out (11) | dd lower / higher (coins) | largest dd % | largest dd % UAI out | worst coin % | ex-UAI money % | ex-six money % | differs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| a · base | 2713 | 23 / 30 / 3 | 4 / 0 | 3 / 0 | 3 / 0 | 2 / 0 | 4 / 12 | 53.5 UAI | 32.6 | -51.1 UAI | 141 | 140 | YES above |
| b · base | 1998 | 0 / 56 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 53.6 UAI | 22.6 | -51.2 UAI | 100 | 100 | no: < 3 |
| a · stop4d | 2655 | 22 / 30 / 4 | 4 / 1 | 3 / 1 | 3 / 1 | 2 / 1 | 3 / 12 | 47.0 UAI | 20.9 | -44.6 UAI | 124 | 122 | no: < 3 |
| b · stop4d | 2035 | 5 / 46 / 5 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 3 / 5 | 52.3 UAI | 21.2 | -49.9 UAI | 85 | 104 | no: < 3 |
| a · cut2d | 2713 | 19 / 30 / 7 | 4 / 1 | 3 / 1 | 3 / 1 | 2 / 1 | 4 / 12 | 43.6 UAI | 23.4 | -41.2 UAI | 123 | 118 | no: < 3 |
| b · cut2d | 1998 | 0 / 56 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 43.7 UAI | 19.0 | -41.3 UAI | 86 | 96 | no: < 3 |

## H. The seven named coins, net % of the ONE capital (max drawdown %; trades), corrected spec §4.3 and §4.4

| table | cell | UAI | SIREN | Q | IRYS | AGT | AIN | BULLA |
|---|---|---|---|---|---|---|---|---|
| E1 exits | base | -51.2 (53.6; 83) | -9.3 (12.2; 57) | -7.4 (22.6; 233) | -0.3 (4.5; 17) | 37.2 (2.4; 109) | 15.8 (4.2; 168) | 17.3 (3.9; 115) |
| E1 exits | stop1d | -27.2 (29.3; 83) | -5.9 (8.6; 57) | 2.2 (9.1; 233) | -5.1 (8.7; 17) | 21.5 (5.6; 109) | 4.9 (10.2; 168) | 7.4 (4.2; 115) |
| E1 exits | stop4d | -44.7 (47.1; 83) | -9.3 (12.2; 57) | -2.7 (19.2; 233) | -0.3 (4.5; 17) | 23.6 (12.7; 109) | 10.9 (6.1; 168) | 17.3 (3.9; 115) |
| E1 exits | cut2d | -41.3 (43.7; 83) | -8.8 (11.7; 57) | -5.5 (19.0; 233) | -3.2 (7.3; 17) | 29.4 (4.9; 109) | 11.3 (5.3; 168) | 16.7 (3.9; 115) |
| E1 exits | tstop_a0_b0.25 | -10.4 (11.4; 83) | -3.6 (4.0; 57) | 0.5 (1.7; 233) | 3.2 (0.8; 17) | -3.8 (8.7; 109) | 0.2 (2.0; 168) | -2.0 (2.1; 115) |
| E1 exits | ttakeI4V | -5.2 (7.8; 83) | -5.0 (6.7; 57) | -2.4 (13.6; 233) | -5.2 (8.2; 17) | 21.3 (6.5; 109) | 10.9 (3.9; 168) | 12.1 (1.5; 115) |
| E2 exits | ctrfrz30s | -79.1 (83.1; 83) | 11.6 (5.6; 57) | 39.4 (34.1; 233) | -45.2 (74.0; 17) | -28.7 (62.6; 109) | -2.3 (23.4; 168) | 22.1 (8.5; 115) |
| E2 exits | takepct0.5 | -9.3 (11.4; 83) | -5.8 (7.0; 57) | -4.4 (9.8; 233) | 2.4 (0.0; 17) | 9.0 (0.8; 109) | 7.4 (0.6; 168) | 7.9 (0.4; 115) |
| E2 exits | nstop2N | -9.4 (9.9; 83) | -5.5 (6.5; 57) | -0.9 (10.3; 233) | -2.3 (4.3; 17) | 5.9 (9.3; 109) | 0.1 (9.8; 168) | 5.3 (3.9; 115) |
| E2 exits | nstop8N | -16.2 (18.0; 83) | -8.5 (11.4; 57) | -1.9 (18.2; 233) | -0.3 (4.5; 17) | 13.1 (12.2; 109) | 9.2 (8.0; 168) | 17.2 (3.1; 115) |
| E1 gates | centre (base) · wick age <= 3 h | -0.5 (0.7; 6) | 1.2 (0.2; 17) | -2.2 (8.0; 35) | 1.0 (0.3; 3) | 11.8 (0.0; 25) | 4.5 (0.9; 33) | 1.1 (0.4; 16) |
| E1 gates | centre (base) · wick age <= 6 h | 1.6 (0.7; 15) | 1.9 (0.2; 24) | 5.9 (7.7; 74) | -1.5 (3.5; 7) | 18.6 (1.7; 51) | 4.8 (1.4; 75) | 3.8 (0.5; 38) |
| E1 gates | centre (base) · wick age <= 12 h | -53.8 (54.8; 70) | 2.2 (0.2; 28) | 16.8 (7.4; 164) | 1.6 (4.5; 13) | 26.4 (2.4; 72) | 11.8 (1.4; 115) | 3.5 (3.9; 59) |
| E1 gates | centre (base) · approach share >= 0.2 | -4.4 (9.3; 46) | 2.2 (0.4; 33) | 5.5 (14.7; 214) | -0.2 (4.5; 16) | 27.9 (2.4; 80) | 14.1 (4.3; 151) | 16.2 (3.9; 100) |
| E1 gates | centre (base) · approach share >= 0.33 | -1.2 (6.6; 35) | 0.9 (0.7; 25) | 5.5 (12.9; 177) | -0.7 (4.5; 14) | 19.8 (1.7; 51) | 8.0 (3.2; 98) | 11.7 (2.1; 79) |
| E1 gates | centre (base) · approach share >= 0.5 | -3.3 (4.6; 17) | 0.3 (0.7; 15) | 2.3 (12.2; 119) | 2.0 (2.2; 9) | 11.3 (0.9; 26) | 6.2 (2.5; 70) | 6.0 (2.1; 38) |
| E1 gates | centre (base) · depth <= 10 V | -5.6 (9.2; 38) | -3.1 (5.8; 45) | -6.8 (20.7; 217) | -0.5 (4.5; 15) | 35.5 (1.7; 84) | 13.7 (4.2; 143) | 18.5 (2.1; 106) |
| E1 gates | centre (base) · depth <= 15 V | -14.9 (19.4; 57) | -5.3 (8.2; 53) | -5.2 (20.7; 224) | -0.3 (4.5; 17) | 37.4 (2.1; 95) | 14.6 (4.0; 159) | 17.3 (3.9; 115) |
| E1 gates | centre (base) · cap 1 | -6.4 (6.9; 26) | -0.5 (1.6; 24) | -2.8 (7.6; 97) | -1.1 (3.4; 9) | 13.2 (1.3; 46) | 4.8 (2.5; 76) | 2.8 (1.9; 52) |
| E1 gates | centre (base) · cap 2 | -13.0 (13.3; 42) | -1.3 (3.2; 38) | -6.1 (14.8; 154) | -1.8 (4.6; 13) | 21.0 (2.4; 74) | 8.7 (4.3; 112) | 7.4 (3.0; 81) |
| E1 gates | centre (base) · pre sweep $ >= own earlier median | -15.4 (16.9; 59) | -10.0 (12.0; 42) | 11.1 (6.6; 102) | 2.0 (4.5; 14) | 27.7 (1.7; 69) | 15.5 (2.4; 98) | 9.2 (2.1; 56) |
| E1 gates | centre (base) · no swing point of 4 h within 10 V beyond the entry | -20.3 (23.0; 50) | 0.5 (0.3; 17) | 8.7 (6.6; 96) | -1.2 (4.5; 13) | 25.8 (1.8; 70) | 7.9 (1.7; 62) | 7.5 (3.9; 38) |

## L. The thesis check: coins whose label (inside / outside above / outside below) changes between the spec's method and one capital

Spec's method: net % of the cell on its OWN capital minus net % of the reference on ITS own capital, against the band as written in `noise-band.csv` (each phase on its own capital). One capital: base capital for both, band on the base capital.

| table | cells | cells where >= 3 coins change label | median coins relabelled | max |
|---|---|---|---|---|
| E1 exits | 212 | 180 | 6 | 9 |
| E1 gates | 120 | 108 | 8 | 28 |
| E1 latency | 6 | 0 | 0 | 0 |
| E1 re-entry | 78 | 29 | 2 | 7 |
| E2 exits | 205 | 151 | 4 | 11 |
| N2 nonsense | 23 | 3 | 1 | 7 |
| P1a step / phase | 11 | 11 | 7 | 14 |
| P1b leg / floor | 14 | 14 | 8 | 15 |

Named rows (outside the band above / below, all coins): spec's method -> one capital

| cell | spec's method | one capital | coins relabelled |
|---|---|---|---|
| E2 exits: ctrfrz30s | 21 / 12 | 25 / 13 | 7 |
| E1 gates: centre (base) · cap 1 | 15 / 7 | 2 / 15 | 28 |
| E1 gates: centre (base) · cap 2 | 10 / 5 | 2 / 10 | 18 |
| E1 gates: centre (base) · depth <= 10 V | 2 / 2 | 1 / 5 | 4 |
| E1 exits: stop4d | 0 / 1 | 0 / 2 | 1 |
| E1 exits: cut2d | 0 / 1 | 0 / 1 | 0 |
| P1b leg / floor: W3 | 4 / 4 | 13 / 6 | 13 |
| P1b leg / floor: W60 | 7 / 4 | 2 / 7 | 12 |
| P1b leg / floor: q50 | 6 / 13 | 3 / 20 | 13 |
| P1b leg / floor: nofloor | 7 / 15 | 10 / 14 | 10 |
| P1a step / phase: step250-scaled | 5 / 15 | 6 / 16 | 8 |
| P1a step / phase: step2000-scaled | 7 / 4 | 8 / 4 | 11 |

## I. Check: the critic's recount reproduced (his band = the file's, own capitals; his columns: outside above / below (>= 30-trade coins), largest dd %, worst coin %, ex-UAI money %)

| cell | critic's record | this script, his band | same |
|---|---|---|---|
| E1 exits: ttakeI4V | 2 / 4 (1 / 1); 17.6; -17.6; 67 | 2 / 4 (1 / 1); 17.6; -17.6; 67 | yes |
| E1 exits: stop2d | 1 / 2 (1 / 1); 33.8; -31.4; 73 | 1 / 2 (1 / 1); 33.8; -31.4; 73 | yes |
| E1 exits: stop4d | 0 / 1 (0 / 1); 47.1; -44.7; 82 | 0 / 1 (0 / 1); 47.1; -44.7; 82 | yes |
| E1 exits: cut2d | 0 / 1 (0 / 1); 43.7; -41.3; 86 | 0 / 1 (0 / 1); 43.7; -41.3; 86 | yes |
| E1 exits: take0.5d | 4 / 1 (0 / 0); 51.8; -49.4; 86 | 4 / 1 (0 / 0); 51.8; -49.4; 86 | yes |
| E1 exits: tstop_a0_b0.25 | 7 / 27 (3 / 8); 11.4; -10.4; -19 | 7 / 27 (3 / 8); 11.4; -10.4; -19 | yes |
| E1 exits: take2V | 3 / 3 (1 / 0); 19.2; -17.1; 68 | 3 / 3 (1 / 0); 19.2; -17.0; 68 | yes |
| E2 exits: nstop8N | 1 / 3 (1 / 2); 18.2; -16.2; 75 | 1 / 3 (1 / 2); 18.2; -16.2; 75 | yes |
| E2 exits: ntake2N | 4 / 3 (1 / 1); 20.4; -14.1; 69 | 4 / 3 (1 / 1); 20.4; -14.1; 69 | yes |
| E1 gates: centre (base) · approach share >= 0.2 | 3 / 2 (3 / 0); 16.9; -16.9; 122 | 3 / 2 (3 / 0); 16.9; -16.9; 122 | yes |
| E1 gates: centre (base) · approach share >= 0.33 | 3 / 9 (3 / 2); 13.7; -13.7; 95 | 3 / 9 (3 / 2); 13.7; -13.7; 91 | differs |
| E1 gates: centre (base) · depth <= 15 V | 1 / 1 (1 / 0); 20.7; -18.7; 104 | 1 / 1 (1 / 0); 20.7; -18.7; 103 | yes |
| E1 gates: centre (base) · depth <= 10 V | 1 / 3 (1 / 0); 20.7; -18.4; 95 | 1 / 3 (1 / 0); 20.7; -18.4; 95 | yes |
| E1 gates: centre (base) · cap 2 | 2 / 10 (2 / 3); 14.8; -13.0; 57 | 2 / 10 (2 / 3); 14.8; -13.0; 57 | yes |
| E1 gates: centre (base) · cap 1 | 2 / 13 (2 / 5); 7.6; -6.4; 33 | 2 / 13 (2 / 5); 7.6; -6.4; 33 | yes |
| E1 gates: centre (base) · wick age <= 3 h | 4 / 19 (4 / 6); 8.0; -2.8; 31 | 4 / 19 (4 / 6); 8.0; -2.8; 31 | yes |
| E1 gates: centre (base) · wick age <= 6 h | 5 / 18 (4 / 5); 7.6; -3.4; 67 | 5 / 18 (4 / 5); 7.6; -3.4; 67 | yes |

16 of 17 rows reproduced; the one that differs (approach share >= 0.33, ex-UAI money 91 % against 95 %) is a flag the critic recounted himself from the fills (1 363 kept fills against E1's file 1 357).
