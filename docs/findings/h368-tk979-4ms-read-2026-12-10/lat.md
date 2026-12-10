# TK-979 latency table — the same events at taker 4 / 50 / 250 ms (audit D3; fresh coin-days, one position per coin)

| event | exit rule | entry | trades | slip mean / median bps | net bps print [95 %] | net bps book (event type) [95 %] | Σ net $ print |
|---|---|---|---|---|---|---|---|
| approach (V2 primary) | P: take L + 1 NATR, stop 0,5 NATR, 5 min | taker 4 ms | 107698 | +11.4 / +3.7 | -23.7 [-24.8; -22.6] | -25.7 [-30.3; -21.1] (measured 645 moments / 152 coin-days) | -637,338 |
| approach (V2 primary) | P: take L + 1 NATR, stop 0,5 NATR, 5 min | taker 50 ms | 107227 | +15.8 / +5.5 | -27.5 [-28.6; -26.4] | -28.9 [-34.2; -23.7] (measured 658 moments / 153 coin-days) | -737,833 |
| approach (V2 primary) | P: take L + 1 NATR, stop 0,5 NATR, 5 min | taker 250 ms | 107079 | +18.8 / +7.7 | -31.0 [-32.1; -29.9] | -22.7 [-28.1; -17.3] (measured 671 moments / 153 coin-days) | -830,153 |
| approach (V2 primary) | take at L, stop 0,5 NATR, 5 min | taker 4 ms | 103821 | +9.2 / +3.7 | -22.5 [-23.2; -21.7] | -22.7 [-26.5; -18.9] (measured 645 moments / 152 coin-days) | -582,931 |
| approach (V2 primary) | take at L, stop 0,5 NATR, 5 min | taker 50 ms | 102230 | +12.1 / +5.3 | -26.0 [-26.7; -25.2] | -26.5 [-31.0; -21.9] (measured 658 moments / 153 coin-days) | -663,744 |
| approach (V2 primary) | take at L, stop 0,5 NATR, 5 min | taker 250 ms | 101529 | +14.3 / +7.5 | -29.1 [-29.8; -28.4] | -20.2 [-25.5; -15.0] (measured 671 moments / 153 coin-days) | -738,991 |
| burst at X* (V1t primary) | P: take L + 1 NATR, stop 0,5 NATR, 5 min | taker 4 ms | 44802 | +22.6 / +8.9 | -11.8 [-13.6; -10.2] | -0.2 [-6.8; +6.4] (measured 171 moments / 53 coin-days) | -132,475 |
| burst at X* (V1t primary) | P: take L + 1 NATR, stop 0,5 NATR, 5 min | taker 50 ms | 44197 | +32.6 / +16.2 | -21.3 [-23.0; -19.7] | -9.1 [-15.6; -2.6] (measured 175 moments / 54 coin-days) | -235,070 |
| burst at X* (V1t primary) | P: take L + 1 NATR, stop 0,5 NATR, 5 min | taker 250 ms | 44125 | +36.6 / +19.8 | -26.7 [-28.3; -25.2] | -7.2 [-14.9; +0.5] (measured 177 moments / 55 coin-days) | -294,353 |
| burst at X* (V1t primary) | take at L, stop 0,5 NATR, 5 min | taker 4 ms | 38056 | +15.8 / +7.5 | -12.2 [-13.2; -11.2] | +0.2 [-5.9; +6.4] (measured 171 moments / 53 coin-days) | -116,124 |
| burst at X* (V1t primary) | take at L, stop 0,5 NATR, 5 min | taker 50 ms | 35198 | +20.0 / +12.6 | -18.9 [-19.9; -17.9] | -7.3 [-13.1; -1.6] (measured 175 moments / 54 coin-days) | -166,660 |
| burst at X* (V1t primary) | take at L, stop 0,5 NATR, 5 min | taker 250 ms | 34089 | +22.3 / +15.2 | -22.9 [-24.0; -21.9] | -3.5 [-11.2; +4.2] (measured 177 moments / 55 coin-days) | -195,494 |

The trades of one row differ a little between latencies (one position per coin is sequenced on each entry's own exits).
