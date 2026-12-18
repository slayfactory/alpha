# Entry gates and cap as flags on the same pass (model: a refused fill is dropped and not re-armed; cap counts the coin's open positions across windows)

Counts of coins; refused $ is per coin under the named exit. «losing / earning on the refused part» is counted with |refused $| > 0.5. Gates are selected by nothing: every row is shown.

| exit | entry gate / cap | refused fills | coins touched | coins losing on the refused part (gate gained) | coins earning on it (gate cost) | kept: net $ above ungated | equal | below | dd lower | dd higher | worst better | worst worse | named coins: refused fills / refused $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| centre (base) | none | 0 | 0 | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |  |
| stop4d | none | 0 | 0 | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |  |
| cut2d | none | 0 | 0 | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |  |
| centre (base) | wick age <= 3 h | 1628 | 47 | 9 | 36 | 9 | 11 | 36 | 19 | 9 | 21 | 0 | AGT 84 / +765; AIN 135 / +452; BULLA 99 / +568; Q 198 / -207; SIREN 40 / -522; UAI 77 / -2535 |
| stop4d | wick age <= 3 h | 1628 | 47 | 9 | 36 | 9 | 11 | 36 | 20 | 8 | 21 | 0 | AGT 84 / +435; AIN 135 / +255; BULLA 99 / +568; Q 198 / -19; SIREN 40 / -522; UAI 77 / -2210 |
| cut2d | wick age <= 3 h | 1628 | 47 | 9 | 36 | 9 | 11 | 36 | 20 | 8 | 21 | 0 | AGT 84 / +607; AIN 135 / +273; BULLA 99 / +548; Q 198 / -114; SIREN 40 / -498; UAI 77 / -2039 |
| centre (base) | wick age <= 6 h | 1276 | 44 | 10 | 33 | 10 | 13 | 33 | 22 | 8 | 22 | 0 | AGT 58 / +558; AIN 93 / +439; BULLA 77 / +470; Q 159 / -530; SIREN 33 / -560; UAI 68 / -2642 |
| stop4d | wick age <= 6 h | 1276 | 44 | 9 | 34 | 9 | 13 | 34 | 22 | 8 | 21 | 0 | AGT 58 / +558; AIN 93 / +251; BULLA 77 / +470; Q 159 / -342; SIREN 33 / -560; UAI 68 / -2317 |
| cut2d | wick age <= 6 h | 1276 | 44 | 11 | 32 | 11 | 13 | 32 | 23 | 8 | 21 | 0 | AGT 58 / +496; AIN 93 / +302; BULLA 77 / +450; Q 159 / -438; SIREN 33 / -536; UAI 68 / -2146 |
| centre (base) | wick age <= 12 h | 711 | 41 | 9 | 30 | 9 | 17 | 30 | 15 | 7 | 13 | 0 | AGT 37 / +325; AIN 53 / +158; BULLA 56 / +483; Q 69 / -969; SIREN 29 / -572; UAI 13 / +127 |
| stop4d | wick age <= 12 h | 711 | 41 | 10 | 29 | 10 | 17 | 29 | 14 | 7 | 13 | 0 | AGT 37 / +325; AIN 53 / -20; BULLA 56 / +483; Q 69 / -781; SIREN 29 / -572; UAI 13 / +127 |
| cut2d | wick age <= 12 h | 711 | 41 | 9 | 30 | 9 | 17 | 30 | 15 | 7 | 12 | 0 | AGT 37 / +264; AIN 53 / +46; BULLA 56 / +469; Q 69 / -710; SIREN 29 / -548; UAI 13 / +127 |
| centre (base) | approach share >= 0.2 | 261 | 28 | 10 | 18 | 10 | 28 | 18 | 12 | 6 | 5 | 0 | AGT 29 / +279; AIN 17 / +67; BULLA 15 / +38; Q 19 / -517; SIREN 24 / -573; UAI 37 / -2342 |
| stop4d | approach share >= 0.2 | 261 | 28 | 9 | 19 | 9 | 28 | 19 | 11 | 6 | 4 | 0 | AGT 29 / +279; AIN 17 / +67; BULLA 15 / +38; Q 19 / -277; SIREN 24 / -573; UAI 37 / -2121 |
| cut2d | approach share >= 0.2 | 261 | 28 | 9 | 19 | 9 | 28 | 19 | 12 | 6 | 4 | 0 | AGT 29 / +279; AIN 17 / +67; BULLA 15 / +38; Q 19 / -355; SIREN 24 / -549; UAI 37 / -1925 |
| centre (base) | approach share >= 0.33 | 641 | 40 | 10 | 29 | 10 | 17 | 29 | 17 | 9 | 11 | 0 | AGT 58 / +522; AIN 70 / +312; BULLA 36 / +196; Q 56 / -515; SIREN 32 / -510; UAI 48 / -2500 |
| stop4d | approach share >= 0.33 | 641 | 40 | 12 | 28 | 12 | 16 | 28 | 15 | 10 | 9 | 0 | AGT 58 / +522; AIN 70 / +124; BULLA 36 / +196; Q 56 / -275; SIREN 32 / -510; UAI 48 / -2279 |
| cut2d | approach share >= 0.33 | 641 | 40 | 11 | 29 | 11 | 16 | 29 | 16 | 10 | 10 | 0 | AGT 58 / +460; AIN 70 / +185; BULLA 36 / +196; Q 56 / -374; SIREN 32 / -485; UAI 48 / -2083 |
| centre (base) | approach share >= 0.5 | 1121 | 46 | 12 | 34 | 12 | 10 | 34 | 18 | 7 | 19 | 0 | AGT 83 / +778; AIN 98 / +383; BULLA 77 / +395; Q 114 / -389; SIREN 42 / -478; UAI 66 / -2394 |
| stop4d | approach share >= 0.5 | 1121 | 46 | 14 | 32 | 14 | 10 | 32 | 21 | 5 | 20 | 0 | AGT 83 / +574; AIN 98 / +186; BULLA 77 / +395; Q 114 / -149; SIREN 42 / -478; UAI 66 / -2173 |
| cut2d | approach share >= 0.5 | 1121 | 46 | 13 | 33 | 13 | 10 | 33 | 18 | 8 | 20 | 0 | AGT 83 / +651; AIN 98 / +247; BULLA 77 / +389; Q 114 / -294; SIREN 42 / -454; UAI 66 / -1977 |
| centre (base) | approach share >= 0.7 | 1567 | 50 | 13 | 36 | 13 | 7 | 36 | 25 | 4 | 33 | 0 | AGT 93 / +923; AIN 126 / +516; BULLA 100 / +470; Q 176 / -147; SIREN 52 / -495; UAI 73 / -2343 |
| stop4d | approach share >= 0.7 | 1567 | 50 | 13 | 36 | 13 | 7 | 36 | 26 | 4 | 33 | 0 | AGT 93 / +719; AIN 126 / +319; BULLA 100 / +470; Q 176 / +19; SIREN 52 / -495; UAI 73 / -2122 |
| cut2d | approach share >= 0.7 | 1567 | 50 | 15 | 35 | 15 | 6 | 35 | 26 | 6 | 33 | 0 | AGT 93 / +797; AIN 126 / +374; BULLA 100 / +464; Q 176 / -158; SIREN 52 / -471; UAI 73 / -1925 |
| centre (base) | approach share >= 0.9 | 1849 | 52 | 13 | 38 | 13 | 5 | 38 | 24 | 6 | 31 | 0 | AGT 104 / +1030; AIN 154 / +601; BULLA 109 / +576; Q 208 / -199; SIREN 55 / -479; UAI 81 / -2584 |
| stop4d | approach share >= 0.9 | 1849 | 52 | 14 | 37 | 14 | 5 | 37 | 24 | 6 | 30 | 0 | AGT 104 / +621; AIN 154 / +404; BULLA 109 / +576; Q 208 / -7; SIREN 55 / -479; UAI 81 / -2259 |
| cut2d | approach share >= 0.9 | 1849 | 52 | 13 | 38 | 13 | 5 | 38 | 24 | 6 | 32 | 0 | AGT 104 / +795; AIN 154 / +439; BULLA 109 / +570; Q 208 / -185; SIREN 55 / -455; UAI 81 / -2088 |
| centre (base) | depth <= 4 V | 998 | 47 | 15 | 32 | 15 | 9 | 32 | 18 | 13 | 16 | 0 | AGT 78 / +734; AIN 92 / +313; BULLA 78 / +485; Q 131 / -221; SIREN 39 / -488; UAI 73 / -2558 |
| stop4d | depth <= 4 V | 998 | 47 | 15 | 32 | 15 | 9 | 32 | 17 | 13 | 16 | 0 | AGT 78 / +468; AIN 92 / +116; BULLA 78 / +485; Q 131 / -56; SIREN 39 / -488; UAI 73 / -2232 |
| cut2d | depth <= 4 V | 998 | 47 | 16 | 31 | 16 | 9 | 31 | 18 | 13 | 15 | 0 | AGT 78 / +556; AIN 92 / +193; BULLA 78 / +479; Q 131 / -186; SIREN 39 / -464; UAI 73 / -2040 |
| centre (base) | depth <= 5 V | 734 | 43 | 14 | 29 | 14 | 13 | 29 | 17 | 13 | 15 | 0 | AGT 64 / +580; AIN 73 / +221; BULLA 57 / +359; Q 90 / -303; SIREN 30 / -499; UAI 61 / -2544 |
| stop4d | depth <= 5 V | 734 | 43 | 14 | 29 | 14 | 13 | 29 | 16 | 13 | 15 | 0 | AGT 64 / +376; AIN 73 / +24; BULLA 57 / +359; Q 90 / -138; SIREN 30 / -499; UAI 61 / -2218 |
| cut2d | depth <= 5 V | 734 | 43 | 15 | 28 | 15 | 13 | 28 | 17 | 13 | 13 | 0 | AGT 64 / +449; AIN 73 / +113; BULLA 57 / +359; Q 90 / -229; SIREN 30 / -475; UAI 61 / -2026 |
| centre (base) | depth <= 6 V | 577 | 35 | 10 | 25 | 10 | 21 | 25 | 15 | 10 | 8 | 0 | AGT 55 / +401; AIN 58 / +176; BULLA 44 / +231; Q 62 / -443; SIREN 26 / -530; UAI 58 / -2556 |
| stop4d | depth <= 6 V | 577 | 35 | 11 | 24 | 11 | 21 | 24 | 15 | 9 | 8 | 0 | AGT 55 / +197; AIN 58 / -11; BULLA 44 / +231; Q 62 / -276; SIREN 26 / -530; UAI 58 / -2231 |
| cut2d | depth <= 6 V | 577 | 35 | 10 | 25 | 10 | 21 | 25 | 15 | 10 | 6 | 0 | AGT 55 / +303; AIN 58 / +69; BULLA 44 / +231; Q 62 / -364; SIREN 26 / -505; UAI 58 / -2038 |
| centre (base) | depth <= 8 V | 344 | 34 | 11 | 22 | 11 | 23 | 22 | 11 | 10 | 5 | 0 | AGT 37 / +233; AIN 36 / +132; BULLA 25 / +2; Q 24 / +45; SIREN 20 / -363; UAI 54 / -2467 |
| stop4d | depth <= 8 V | 344 | 34 | 13 | 20 | 13 | 23 | 20 | 11 | 9 | 5 | 0 | AGT 37 / +233; AIN 36 / -46; BULLA 25 / +2; Q 24 / -29; SIREN 20 / -363; UAI 54 / -2196 |
| cut2d | depth <= 8 V | 344 | 34 | 12 | 21 | 12 | 23 | 21 | 10 | 11 | 5 | 0 | AGT 37 / +233; AIN 36 / +32; BULLA 25 / +2; Q 24 / -7; SIREN 20 / -353; UAI 54 / -1993 |
| centre (base) | depth <= 10 V | 204 | 24 | 7 | 17 | 7 | 32 | 17 | 5 | 11 | 3 | 0 | AGT 25 / +51; AIN 25 / +84; BULLA 9 / -44; Q 16 / -24; SIREN 12 / -308; UAI 45 / -2279 |
| stop4d | depth <= 10 V | 204 | 24 | 8 | 16 | 8 | 32 | 16 | 7 | 10 | 3 | 0 | AGT 25 / +51; AIN 25 / -37; BULLA 9 / -44; Q 16 / -90; SIREN 12 / -308; UAI 45 / -2057 |
| cut2d | depth <= 10 V | 204 | 24 | 8 | 16 | 8 | 32 | 16 | 5 | 11 | 2 | 0 | AGT 25 / +51; AIN 25 / -11; BULLA 9 / -44; Q 16 / -28; SIREN 12 / -299; UAI 45 / -1839 |
| centre (base) | depth <= 12 V | 131 | 18 | 7 | 11 | 7 | 38 | 11 | 6 | 7 | 2 | 0 | AGT 16 / -47; AIN 15 / +55; BULLA 1 / -64; Q 13 / -112; SIREN 8 / -312; UAI 38 / -2234 |
| stop4d | depth <= 12 V | 131 | 18 | 7 | 11 | 7 | 38 | 11 | 6 | 6 | 2 | 0 | AGT 16 / -47; AIN 15 / +55; BULLA 1 / -64; Q 13 / -178; SIREN 8 / -312; UAI 38 / -2013 |
| cut2d | depth <= 12 V | 131 | 18 | 8 | 10 | 8 | 38 | 10 | 5 | 7 | 2 | 0 | AGT 16 / -47; AIN 15 / -21; BULLA 1 / -64; Q 13 / -115; SIREN 8 / -302; UAI 38 / -1795 |
| centre (base) | depth <= 15 V | 79 | 13 | 5 | 8 | 5 | 43 | 8 | 3 | 7 | 0 | 0 | AGT 14 / -4; AIN 9 / +49; Q 9 / -88; SIREN 4 / -199; UAI 26 / -1816 |
| stop4d | depth <= 15 V | 79 | 13 | 5 | 8 | 5 | 43 | 8 | 2 | 7 | 1 | 0 | AGT 14 / -4; AIN 9 / +49; Q 9 / -123; SIREN 4 / -199; UAI 26 / -1697 |
| cut2d | depth <= 15 V | 79 | 13 | 5 | 8 | 5 | 43 | 8 | 2 | 7 | 1 | 0 | AGT 14 / -4; AIN 9 / +21; Q 9 / -93; SIREN 4 / -199; UAI 26 / -1490 |
| centre (base) | depth <= 20 V | 34 | 9 | 4 | 5 | 4 | 47 | 5 | 3 | 2 | 0 | 0 | AGT 4 / -22; AIN 4 / +20; Q 6 / -23; SIREN 2 / -88; UAI 12 / -1129 |
| stop4d | depth <= 20 V | 34 | 9 | 4 | 5 | 4 | 47 | 5 | 2 | 3 | 1 | 0 | AGT 4 / -22; AIN 4 / +20; Q 6 / -23; SIREN 2 / -88; UAI 12 / -1097 |
| cut2d | depth <= 20 V | 34 | 9 | 4 | 5 | 4 | 47 | 5 | 2 | 3 | 1 | 0 | AGT 4 / -22; AIN 4 / +20; Q 6 / -23; SIREN 2 / -88; UAI 12 / -939 |
| centre (base) | pre sweep $ >= own earlier median | 829 | 30 | 7 | 22 | 7 | 27 | 22 | 16 | 5 | 10 | 0 | AGT 40 / +286; AIN 70 / +10; BULLA 59 / +283; Q 131 / -741; SIREN 15 / +37; UAI 24 / -1793 |
| stop4d | pre sweep $ >= own earlier median | 829 | 30 | 8 | 21 | 8 | 27 | 21 | 15 | 5 | 8 | 0 | AGT 40 / +286; AIN 70 / -9; BULLA 59 / +283; Q 131 / -582; SIREN 15 / +37; UAI 24 / -1572 |
| cut2d | pre sweep $ >= own earlier median | 829 | 30 | 8 | 21 | 8 | 27 | 21 | 15 | 6 | 8 | 0 | AGT 40 / +254; AIN 70 / -50; BULLA 59 / +283; Q 131 / -671; SIREN 15 / +37; UAI 24 / -1354 |
| centre (base) | pre sweep levels >= own earlier median | 767 | 30 | 8 | 22 | 8 | 26 | 22 | 15 | 6 | 7 | 0 | AGT 50 / +383; AIN 63 / -21; BULLA 52 / +278; Q 115 / -536; SIREN 16 / +56; UAI 14 / -1180 |
| stop4d | pre sweep levels >= own earlier median | 767 | 30 | 8 | 22 | 8 | 26 | 22 | 13 | 7 | 7 | 0 | AGT 50 / +383; AIN 63 / -31; BULLA 52 / +278; Q 115 / -459; SIREN 16 / +56; UAI 14 / -1044 |
| cut2d | pre sweep levels >= own earlier median | 767 | 30 | 8 | 22 | 8 | 26 | 22 | 13 | 7 | 5 | 0 | AGT 50 / +350; AIN 63 / -81; BULLA 52 / +278; Q 115 / -366; SIREN 16 / +56; UAI 14 / -912 |
| centre (base) | at-fill sweep $ (not an entry gate: known at the fill) >= own earlier median | 917 | 31 | 11 | 20 | 11 | 25 | 20 | 15 | 4 | 11 | 0 | AGT 55 / +590; AIN 79 / +149; BULLA 59 / +142; Q 124 / -574; SIREN 32 / -194; UAI 36 / -250 |
| stop4d | at-fill sweep $ (not an entry gate: known at the fill) >= own earlier median | 917 | 31 | 11 | 20 | 11 | 25 | 20 | 13 | 5 | 10 | 0 | AGT 55 / +386; AIN 79 / +139; BULLA 59 / +142; Q 124 / -312; SIREN 32 / -194; UAI 36 / -201 |
| cut2d | at-fill sweep $ (not an entry gate: known at the fill) >= own earlier median | 917 | 31 | 11 | 20 | 11 | 25 | 20 | 17 | 4 | 8 | 0 | AGT 55 / +525; AIN 79 / +112; BULLA 59 / +122; Q 124 / -521; SIREN 32 / -180; UAI 36 / -181 |
| centre (base) | at-fill sweep levels (not an entry gate) >= own earlier median | 855 | 30 | 10 | 19 | 10 | 27 | 19 | 15 | 4 | 10 | 0 | AGT 68 / +451; AIN 66 / +38; BULLA 63 / +189; Q 90 / -403; SIREN 28 / -182; UAI 42 / -904 |
| stop4d | at-fill sweep levels (not an entry gate) >= own earlier median | 855 | 30 | 11 | 18 | 11 | 27 | 18 | 13 | 5 | 9 | 0 | AGT 68 / +121; AIN 66 / -149; BULLA 63 / +189; Q 90 / -137; SIREN 28 / -182; UAI 42 / -610 |
| cut2d | at-fill sweep levels (not an entry gate) >= own earlier median | 855 | 30 | 12 | 17 | 12 | 27 | 17 | 16 | 5 | 8 | 0 | AGT 68 / +326; AIN 66 / -18; BULLA 63 / +169; Q 90 / -372; SIREN 28 / -168; UAI 42 / -576 |
| centre (base) | no swing point of 1 h within 5 V beyond the entry | 551 | 42 | 10 | 31 | 10 | 15 | 31 | 13 | 2 | 12 | 0 | AGT 14 / +222; AIN 44 / +176; BULLA 40 / +132; Q 58 / -319; SIREN 15 / +70; UAI 3 / -10 |
| stop4d | no swing point of 1 h within 5 V beyond the entry | 551 | 42 | 10 | 31 | 10 | 15 | 31 | 12 | 3 | 10 | 0 | AGT 14 / +222; AIN 44 / +166; BULLA 40 / +132; Q 58 / -166; SIREN 15 / +70; UAI 3 / -10 |
| cut2d | no swing point of 1 h within 5 V beyond the entry | 551 | 42 | 10 | 31 | 10 | 15 | 31 | 13 | 3 | 11 | 0 | AGT 14 / +222; AIN 44 / +151; BULLA 40 / +117; Q 58 / -175; SIREN 15 / +70; UAI 3 / -10 |
| centre (base) | no swing point of 1 h within 10 V beyond the entry | 656 | 42 | 11 | 30 | 11 | 15 | 30 | 14 | 2 | 13 | 0 | AGT 14 / +222; AIN 53 / +200; BULLA 45 / +175; Q 76 / -431; SIREN 23 / +85; UAI 3 / -10 |
| stop4d | no swing point of 1 h within 10 V beyond the entry | 656 | 42 | 11 | 30 | 11 | 15 | 30 | 14 | 3 | 11 | 0 | AGT 14 / +222; AIN 53 / +190; BULLA 45 / +175; Q 76 / -278; SIREN 23 / +85; UAI 3 / -10 |
| cut2d | no swing point of 1 h within 10 V beyond the entry | 656 | 42 | 11 | 30 | 11 | 15 | 30 | 15 | 3 | 13 | 0 | AGT 14 / +222; AIN 53 / +164; BULLA 45 / +161; Q 76 / -316; SIREN 23 / +85; UAI 3 / -10 |
| centre (base) | fewer than 2 swing points of 1 h within 10 V beyond the entry | 423 | 39 | 12 | 26 | 12 | 18 | 26 | 11 | 3 | 10 | 0 | AGT 10 / +189; AIN 32 / +102; BULLA 33 / +139; Q 50 / -422; SIREN 13 / +77; UAI 3 / -10 |
| stop4d | fewer than 2 swing points of 1 h within 10 V beyond the entry | 423 | 39 | 12 | 26 | 12 | 18 | 26 | 12 | 3 | 9 | 0 | AGT 10 / +189; AIN 32 / +93; BULLA 33 / +139; Q 50 / -269; SIREN 13 / +77; UAI 3 / -10 |
| cut2d | fewer than 2 swing points of 1 h within 10 V beyond the entry | 423 | 39 | 12 | 26 | 12 | 18 | 26 | 11 | 3 | 12 | 0 | AGT 10 / +189; AIN 32 / +74; BULLA 33 / +125; Q 50 / -272; SIREN 13 / +77; UAI 3 / -10 |
| centre (base) | no swing point of 1 h within 20 V beyond the entry | 719 | 42 | 11 | 30 | 11 | 15 | 30 | 16 | 2 | 14 | 0 | AGT 14 / +222; AIN 58 / +211; BULLA 47 / +174; Q 80 / -433; SIREN 24 / +87; UAI 3 / -10 |
| stop4d | no swing point of 1 h within 20 V beyond the entry | 719 | 42 | 11 | 30 | 11 | 15 | 30 | 15 | 2 | 12 | 0 | AGT 14 / +222; AIN 58 / +192; BULLA 47 / +174; Q 80 / -281; SIREN 24 / +87; UAI 3 / -10 |
| cut2d | no swing point of 1 h within 20 V beyond the entry | 719 | 42 | 11 | 30 | 11 | 15 | 30 | 16 | 3 | 14 | 0 | AGT 14 / +222; AIN 58 / +175; BULLA 47 / +160; Q 80 / -325; SIREN 24 / +87; UAI 3 / -10 |
| centre (base) | no swing point of 4 h within 5 V beyond the entry | 1096 | 48 | 11 | 36 | 11 | 9 | 36 | 19 | 7 | 22 | 0 | AGT 36 / +352; AIN 94 / +245; BULLA 64 / +232; Q 120 / -568; SIREN 30 / -192; UAI 29 / -1597 |
| stop4d | no swing point of 4 h within 5 V beyond the entry | 1096 | 48 | 13 | 34 | 13 | 9 | 34 | 20 | 6 | 21 | 0 | AGT 36 / +23; AIN 94 / +226; BULLA 64 / +232; Q 120 / -371; SIREN 30 / -192; UAI 29 / -1261 |
| cut2d | no swing point of 4 h within 5 V beyond the entry | 1096 | 48 | 12 | 35 | 12 | 9 | 35 | 21 | 5 | 21 | 0 | AGT 36 / +256; AIN 94 / +169; BULLA 64 / +218; Q 120 / -444; SIREN 30 / -188; UAI 29 / -1196 |
| centre (base) | no swing point of 4 h within 10 V beyond the entry | 1248 | 49 | 14 | 34 | 14 | 8 | 34 | 22 | 4 | 24 | 0 | AGT 39 / +344; AIN 106 / +317; BULLA 77 / +343; Q 137 / -643; SIREN 40 / -490; UAI 33 / -1546 |
| stop4d | no swing point of 4 h within 10 V beyond the entry | 1248 | 49 | 14 | 34 | 14 | 8 | 34 | 22 | 4 | 23 | 0 | AGT 39 / +14; AIN 106 / +298; BULLA 77 / +343; Q 137 / -454; SIREN 40 / -490; UAI 33 / -1210 |
| cut2d | no swing point of 4 h within 10 V beyond the entry | 1248 | 49 | 13 | 35 | 13 | 8 | 35 | 22 | 4 | 23 | 0 | AGT 39 / +248; AIN 106 / +234; BULLA 77 / +328; Q 137 / -579; SIREN 40 / -466; UAI 33 / -1145 |
| centre (base) | fewer than 2 swing points of 4 h within 10 V beyond the entry | 1006 | 47 | 15 | 31 | 15 | 10 | 31 | 21 | 5 | 20 | 0 | AGT 27 / +357; AIN 89 / +131; BULLA 58 / +255; Q 119 / -473; SIREN 35 / -450; UAI 23 / -1437 |
| stop4d | fewer than 2 swing points of 4 h within 10 V beyond the entry | 1006 | 47 | 14 | 32 | 14 | 10 | 32 | 19 | 6 | 17 | 0 | AGT 27 / +357; AIN 89 / +111; BULLA 58 / +255; Q 119 / -304; SIREN 35 / -450; UAI 23 / -1131 |
| cut2d | fewer than 2 swing points of 4 h within 10 V beyond the entry | 1006 | 47 | 14 | 32 | 14 | 10 | 32 | 20 | 5 | 19 | 0 | AGT 27 / +357; AIN 89 / +48; BULLA 58 / +241; Q 119 / -433; SIREN 35 / -426; UAI 23 / -1074 |
| centre (base) | no swing point of 4 h within 20 V beyond the entry | 1306 | 49 | 13 | 35 | 13 | 8 | 35 | 22 | 5 | 24 | 0 | AGT 39 / +344; AIN 109 / +332; BULLA 82 / +361; Q 142 / -685; SIREN 42 / -484; UAI 33 / -1546 |
| stop4d | no swing point of 4 h within 20 V beyond the entry | 1306 | 49 | 13 | 34 | 13 | 9 | 34 | 22 | 5 | 23 | 0 | AGT 39 / +14; AIN 109 / +313; BULLA 82 / +361; Q 142 / -497; SIREN 42 / -484; UAI 33 / -1210 |
| cut2d | no swing point of 4 h within 20 V beyond the entry | 1306 | 49 | 13 | 35 | 13 | 8 | 35 | 22 | 5 | 23 | 0 | AGT 39 / +248; AIN 109 / +249; BULLA 82 / +346; Q 142 / -616; SIREN 42 / -459; UAI 33 / -1145 |
| centre (base) | no swing point of 24 h within 5 V beyond the entry | 1584 | 53 | 12 | 40 | 12 | 4 | 40 | 25 | 3 | 28 | 0 | AGT 82 / +821; AIN 127 / +386; BULLA 88 / +366; Q 173 / -617; SIREN 45 / -438; UAI 59 / -2398 |
| stop4d | no swing point of 24 h within 5 V beyond the entry | 1584 | 53 | 12 | 40 | 12 | 4 | 40 | 25 | 3 | 29 | 0 | AGT 82 / +492; AIN 127 / +189; BULLA 88 / +366; Q 173 / -426; SIREN 45 / -438; UAI 59 / -2072 |
| cut2d | no swing point of 24 h within 5 V beyond the entry | 1584 | 53 | 12 | 40 | 12 | 4 | 40 | 27 | 2 | 29 | 0 | AGT 82 / +696; AIN 127 / +283; BULLA 88 / +352; Q 173 / -480; SIREN 45 / -414; UAI 59 / -1914 |
| centre (base) | no swing point of 24 h within 10 V beyond the entry | 1711 | 54 | 13 | 40 | 13 | 3 | 40 | 24 | 2 | 27 | 0 | AGT 90 / +899; AIN 135 / +448; BULLA 99 / +478; Q 190 / -662; SIREN 51 / -482; UAI 66 / -2484 |
| stop4d | no swing point of 24 h within 10 V beyond the entry | 1711 | 54 | 13 | 40 | 13 | 3 | 40 | 24 | 2 | 28 | 0 | AGT 90 / +570; AIN 135 / +251; BULLA 99 / +478; Q 190 / -474; SIREN 51 / -482; UAI 66 / -2159 |
| cut2d | no swing point of 24 h within 10 V beyond the entry | 1711 | 54 | 13 | 40 | 13 | 3 | 40 | 25 | 2 | 29 | 0 | AGT 90 / +774; AIN 135 / +345; BULLA 99 / +464; Q 190 / -578; SIREN 51 / -458; UAI 66 / -1988 |
| centre (base) | fewer than 2 swing points of 24 h within 10 V beyond the entry | 1555 | 53 | 14 | 38 | 14 | 4 | 38 | 20 | 5 | 23 | 0 | AGT 78 / +894; AIN 122 / +299; BULLA 90 / +447; Q 166 / -579; SIREN 47 / -482; UAI 57 / -2604 |
| stop4d | fewer than 2 swing points of 24 h within 10 V beyond the entry | 1555 | 53 | 14 | 38 | 14 | 4 | 38 | 19 | 6 | 22 | 0 | AGT 78 / +894; AIN 122 / +223; BULLA 90 / +447; Q 166 / -391; SIREN 47 / -482; UAI 57 / -2279 |
| cut2d | fewer than 2 swing points of 24 h within 10 V beyond the entry | 1555 | 53 | 14 | 38 | 14 | 4 | 38 | 21 | 5 | 24 | 0 | AGT 78 / +866; AIN 122 / +214; BULLA 90 / +433; Q 166 / -509; SIREN 47 / -458; UAI 57 / -2108 |
| centre (base) | no swing point of 24 h within 20 V beyond the entry | 1757 | 54 | 13 | 40 | 13 | 3 | 40 | 22 | 2 | 25 | 0 | AGT 90 / +899; AIN 138 / +464; BULLA 102 / +497; Q 192 / -642; SIREN 51 / -482; UAI 66 / -2484 |
| stop4d | no swing point of 24 h within 20 V beyond the entry | 1757 | 54 | 14 | 39 | 14 | 3 | 39 | 22 | 2 | 26 | 0 | AGT 90 / +570; AIN 138 / +267; BULLA 102 / +497; Q 192 / -453; SIREN 51 / -482; UAI 66 / -2159 |
| cut2d | no swing point of 24 h within 20 V beyond the entry | 1757 | 54 | 13 | 40 | 13 | 3 | 40 | 23 | 2 | 27 | 0 | AGT 90 / +774; AIN 138 / +361; BULLA 102 / +483; Q 192 / -564; SIREN 51 / -458; UAI 66 / -1988 |
| centre (base) | cap 1 | 1027 | 47 | 10 | 37 | 10 | 9 | 37 | 0 | 39 | 0 | 0 | AGT 63 / +721; AIN 92 / +440; BULLA 63 / +508; Q 136 / -184; SIREN 33 / -436; UAI 57 / -2241 |
| stop4d | cap 1 | 1016 | 47 | 10 | 37 | 10 | 9 | 37 | 0 | 39 | 5 | 0 | AGT 63 / +455; AIN 90 / +299; BULLA 63 / +508; Q 131 / -54; SIREN 33 / -436; UAI 56 / -1964 |
| cut2d | cap 1 | 1027 | 47 | 10 | 37 | 10 | 9 | 37 | 0 | 40 | 7 | 0 | AGT 63 / +559; AIN 92 / +306; BULLA 63 / +508; Q 136 / -183; SIREN 33 / -417; UAI 57 / -1823 |
| centre (base) | cap 2 | 540 | 41 | 10 | 31 | 10 | 15 | 31 | 0 | 35 | 0 | 0 | AGT 35 / +487; AIN 56 / +283; BULLA 34 / +347; Q 79 / -52; SIREN 19 / -398; UAI 41 / -1909 |
| stop4d | cap 2 | 524 | 41 | 9 | 32 | 9 | 15 | 32 | 0 | 35 | 3 | 0 | AGT 35 / +283; AIN 54 / +201; BULLA 34 / +347; Q 70 / +77; SIREN 19 / -398; UAI 40 / -1735 |
| cut2d | cap 2 | 540 | 41 | 10 | 31 | 10 | 15 | 31 | 0 | 36 | 3 | 0 | AGT 35 / +389; AIN 56 / +176; BULLA 34 / +347; Q 79 / -91; SIREN 19 / -385; UAI 41 / -1583 |
| centre (base) | depth <= 5 V + cap 1 | 1222 | 49 | 12 | 36 | 12 | 8 | 36 | 9 | 27 | 15 | 0 | AGT 82 / +822; AIN 112 / +463; BULLA 81 / +506; Q 150 / -410; SIREN 42 / -478; UAI 70 / -2607 |
| stop4d | depth <= 5 V + cap 1 | 1221 | 49 | 12 | 36 | 12 | 8 | 36 | 9 | 27 | 17 | 0 | AGT 82 / +556; AIN 112 / +266; BULLA 81 / +506; Q 150 / -267; SIREN 42 / -478; UAI 70 / -2282 |
| cut2d | depth <= 5 V + cap 1 | 1222 | 49 | 12 | 36 | 12 | 8 | 36 | 8 | 30 | 17 | 0 | AGT 82 / +628; AIN 112 / +326; BULLA 81 / +506; Q 150 / -353; SIREN 42 / -454; UAI 70 / -2090 |
| centre (base) | depth <= 5 V + cap 2 | 921 | 47 | 14 | 33 | 14 | 9 | 33 | 12 | 22 | 15 | 0 | AGT 72 / +731; AIN 90 / +316; BULLA 66 / +399; Q 115 / -357; SIREN 33 / -489; UAI 65 / -2568 |
| stop4d | depth <= 5 V + cap 2 | 920 | 47 | 14 | 33 | 14 | 9 | 33 | 13 | 21 | 15 | 0 | AGT 72 / +527; AIN 90 / +119; BULLA 66 / +399; Q 115 / -214; SIREN 33 / -489; UAI 65 / -2243 |
| cut2d | depth <= 5 V + cap 2 | 921 | 47 | 14 | 33 | 14 | 9 | 33 | 12 | 24 | 14 | 0 | AGT 72 / +600; AIN 90 / +196; BULLA 66 / +399; Q 115 / -292; SIREN 33 / -465; UAI 65 / -2051 |
| centre (base) | depth <= 10 V + cap 1 | 1056 | 47 | 9 | 38 | 9 | 9 | 38 | 1 | 38 | 3 | 0 | AGT 69 / +694; AIN 96 / +444; BULLA 64 / +485; Q 137 / -215; SIREN 34 / -430; UAI 63 / -2500 |
| stop4d | depth <= 10 V + cap 1 | 1049 | 47 | 9 | 38 | 9 | 9 | 38 | 1 | 38 | 6 | 0 | AGT 69 / +428; AIN 95 / +311; BULLA 64 / +485; Q 134 / -97; SIREN 34 / -430; UAI 63 / -2229 |
| cut2d | depth <= 10 V + cap 1 | 1056 | 47 | 9 | 38 | 9 | 9 | 38 | 1 | 39 | 8 | 0 | AGT 69 / +532; AIN 96 / +310; BULLA 64 / +485; Q 137 / -215; SIREN 34 / -411; UAI 63 / -2026 |
| centre (base) | depth <= 10 V + cap 2 | 607 | 44 | 10 | 34 | 10 | 12 | 34 | 2 | 33 | 3 | 0 | AGT 47 / +424; AIN 63 / +295; BULLA 39 / +325; Q 81 / -113; SIREN 21 / -386; UAI 54 / -2384 |
| stop4d | depth <= 10 V + cap 2 | 598 | 44 | 10 | 34 | 10 | 12 | 34 | 2 | 33 | 4 | 0 | AGT 47 / +220; AIN 62 / +162; BULLA 39 / +325; Q 76 / -4; SIREN 21 / -386; UAI 54 / -2163 |
| cut2d | depth <= 10 V + cap 2 | 607 | 44 | 10 | 34 | 10 | 12 | 34 | 2 | 34 | 4 | 0 | AGT 47 / +326; AIN 63 / +182; BULLA 39 / +325; Q 81 / -151; SIREN 21 / -373; UAI 54 / -1945 |
| centre (base) | depth <= 20 V + cap 1 | 1028 | 47 | 10 | 37 | 10 | 9 | 37 | 0 | 39 | 0 | 0 | AGT 64 / +710; AIN 92 / +440; BULLA 63 / +508; Q 136 / -184; SIREN 33 / -436; UAI 57 / -2241 |
| stop4d | depth <= 20 V + cap 1 | 1019 | 47 | 10 | 37 | 10 | 9 | 37 | 0 | 39 | 5 | 0 | AGT 64 / +444; AIN 90 / +299; BULLA 63 / +508; Q 133 / -66; SIREN 33 / -436; UAI 56 / -1964 |
| cut2d | depth <= 20 V + cap 1 | 1028 | 47 | 10 | 37 | 10 | 9 | 37 | 0 | 40 | 7 | 0 | AGT 64 / +548; AIN 92 / +306; BULLA 63 / +508; Q 136 / -183; SIREN 33 / -417; UAI 57 / -1823 |
| centre (base) | depth <= 20 V + cap 2 | 543 | 41 | 10 | 31 | 10 | 15 | 31 | 0 | 35 | 0 | 0 | AGT 37 / +467; AIN 56 / +283; BULLA 34 / +347; Q 79 / -52; SIREN 19 / -398; UAI 41 / -1909 |
| stop4d | depth <= 20 V + cap 2 | 531 | 41 | 9 | 32 | 9 | 15 | 32 | 0 | 35 | 3 | 0 | AGT 37 / +263; AIN 54 / +201; BULLA 34 / +347; Q 74 / +56; SIREN 19 / -398; UAI 40 / -1735 |
| cut2d | depth <= 20 V + cap 2 | 543 | 41 | 10 | 31 | 10 | 15 | 31 | 0 | 36 | 3 | 0 | AGT 37 / +369; AIN 56 / +176; BULLA 34 / +347; Q 79 / -91; SIREN 19 / -385; UAI 41 / -1583 |
