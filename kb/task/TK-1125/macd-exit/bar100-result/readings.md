# TK-1125 MACD 0.1 s + rule P: readings by the rule written before the run (PS-1455 s 5, PS-1456 A1 - A4, PS-1457 R1)

Labels per combo and X on every cost row and set; `H-J / H-H` = the twin label of the host row (B1 word, D word). Combo label: 250ms-above = B1 worse on both hosts or D higher on both with X's return not above (c)'s;
0.1s-above = supports / dd-lower on both host rows; 0.1s-partly = partly on both; band = the rest (hosts disagree = the weaker host, our convention, it moves no carry).

## main / c0

| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C1 | R | a | partly (tie, tie) | partly (tie, tie) | 25.17 / 22.70 | 29.34 / 23.26 | 2.67 / 3.79 | 4.35 / 5.84 | 7.96 / 5.01 | 5.97 / 3.69 | **0.1s-partly** |
| C1 | R | b | not (tie, tie) | partly (tie, tie) | 25.17 / 22.70 | 24.45 / 22.75 | 2.67 / 3.79 | 2.68 / 3.77 | 7.96 / 5.01 | 8.35 / 5.02 | **band** |
| C2 | P | a | partly (tie, lower) | partly (tie, lower) | 12.85 / 16.67 | 18.87 / 19.04 | 1.18 / 2.43 | 2.29 / 3.81 | 10.43 / 5.63 | 7.43 / 4.30 | **0.1s-partly** |
| C2 | P | b | partly (better, tie) | partly (tie, tie) | 12.85 / 16.67 | 20.55 / 19.57 | 1.18 / 2.43 | 1.74 / 3.14 | 10.43 / 5.63 | 9.86 / 5.83 | **0.1s-partly** |
| C3 | R | a | partly (tie, lower) | partly (tie, lower) | 25.37 / 25.03 | 30.29 / 26.65 | 2.74 / 4.09 | 4.75 / 7.06 | 7.81 / 4.96 | 5.53 / 3.39 | **0.1s-partly** |
| C3 | R | b | partly (tie, tie) | not (tie, tie) | 25.37 / 25.03 | 25.44 / 25.58 | 2.74 / 4.09 | 2.69 / 4.01 | 7.81 / 4.96 | 8.34 / 5.06 | **band** |
| C4 | P | a | partly (better, lower) | partly (tie, lower) | 13.12 / 19.49 | 19.68 / 21.89 | 1.23 / 3.06 | 2.77 / 4.63 | 10.08 / 5.53 | 6.36 / 4.04 | **0.1s-partly** |
| C4 | P | b | partly (better, tie) | not (tie, tie) | 13.12 / 19.49 | 20.43 / 23.08 | 1.23 / 3.06 | 1.80 / 3.46 | 10.08 / 5.53 | 9.59 / 5.78 | **band** |
| C2T | T | a | not (tie, tie) | partly (tie, tie) | 28.63 / 21.56 | 15.38 / 18.63 | 2.64 / 2.54 | 1.48 / 3.49 | 10.29 / 6.86 | 10.14 / 4.50 | **band** |
| C2T | T | b | partly (tie, tie) | partly (tie, tie) | 28.63 / 21.56 | 32.45 / 21.50 | 2.64 / 2.54 | 2.72 / 2.61 | 10.29 / 6.86 | 10.00 / 7.21 | **0.1s-partly** |
| C4T | T | a | not (tie, tie) | partly (tie, lower) | 28.15 / 23.60 | 17.80 / 21.35 | 2.20 / 2.65 | 2.38 / 4.27 | 10.26 / 6.84 | 7.59 / 4.08 | **band** |
| C4T | T | b | not (tie, tie) | not (tie, tie) | 28.15 / 23.60 | 31.96 / 25.44 | 2.20 / 2.65 | 2.54 / 2.84 | 10.26 / 6.84 | 10.30 / 7.16 | **band** |

## main / c1

| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C1 | R | a | partly (tie, tie) | partly (tie, tie) | 12.23 / 18.55 | 15.40 / 18.34 | 1.23 / 2.83 | 1.82 / 3.72 | 9.93 / 5.72 | 7.96 / 4.37 | **0.1s-partly** |
| C1 | R | b | not (worse, tie) | not (worse, tie) | 12.23 / 18.55 | 9.63 / 17.20 | 1.23 / 2.83 | 0.86 / 2.60 | 9.93 / 5.72 | 10.69 / 5.96 | **250ms-above** |
| C2 | P | a | partly (tie, tie) | partly (tie, tie) | 4.61 / 13.47 | 4.30 / 13.59 | 0.33 / 1.67 | 0.39 / 2.70 | 13.99 / 5.82 | 10.55 / 4.79 | **0.1s-partly** |
| C2 | P | b | partly (tie, tie) | not (tie, tie) | 4.61 / 13.47 | 3.20 / 13.17 | 0.33 / 1.67 | 0.23 / 1.86 | 13.99 / 5.82 | 13.85 / 6.67 | **band** |
| C3 | R | a | partly (tie, lower) | partly (tie, tie) | 12.31 / 21.16 | 15.49 / 21.39 | 1.25 / 3.11 | 1.94 / 4.13 | 9.74 / 5.57 | 7.09 / 4.33 | **0.1s-partly** |
| C3 | R | b | partly (worse, higher) | not (tie, tie) | 12.31 / 21.16 | 10.84 / 19.94 | 1.25 / 3.11 | 1.05 / 2.90 | 9.74 / 5.57 | 10.03 / 5.81 | **band** |
| C4 | P | a | partly (tie, lower) | partly (tie, lower) | 3.87 / 15.73 | 6.06 / 17.12 | 0.28 / 2.25 | 0.58 / 3.34 | 12.07 / 5.68 | 8.39 / 4.67 | **0.1s-partly** |
| C4 | P | b | partly (tie, tie) | not (tie, tie) | 3.87 / 15.73 | 2.89 / 15.62 | 0.28 / 2.25 | 0.20 / 2.16 | 12.07 / 5.68 | 12.85 / 6.57 | **band** |
| C2T | T | a | not (worse, tie) | not (tie, tie) | 17.92 / 17.38 | 4.04 / 14.35 | 1.64 / 2.31 | 0.29 / 2.70 | 10.15 / 6.56 | 14.02 / 5.06 | **band** |
| C2T | T | b | not (tie, tie) | partly (tie, tie) | 17.92 / 17.38 | 21.21 / 17.60 | 1.64 / 2.31 | 1.75 / 2.31 | 10.15 / 6.56 | 10.55 / 7.04 | **band** |
| C4T | T | a | not (tie, tie) | partly (tie, tie) | 18.12 / 21.14 | 7.43 / 17.96 | 1.70 / 2.52 | 0.77 / 3.16 | 10.23 / 6.55 | 10.32 / 4.45 | **band** |
| C4T | T | b | partly (tie, tie) | partly (tie, tie) | 18.12 / 21.14 | 20.89 / 21.54 | 1.70 / 2.52 | 1.60 / 2.54 | 10.23 / 6.55 | 11.23 / 7.06 | **0.1s-partly** |

## main / c2

| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C1 | R | a | not (tie, tie) | partly (tie, tie) | 7.09 / 15.26 | 7.04 / 14.55 | 0.53 / 2.34 | 0.63 / 2.85 | 11.43 / 5.73 | 10.11 / 4.36 | **band** |
| C1 | R | b | not (tie, tie) | partly (tie, tie) | 7.09 / 15.26 | 7.33 / 17.41 | 0.53 / 2.34 | 0.61 / 2.57 | 11.43 / 5.73 | 11.32 / 6.07 | **band** |
| C2 | P | a | not (tie, tie) | partly (tie, tie) | 10.11 / 16.22 | 7.74 / 15.59 | 0.99 / 2.57 | 0.70 / 2.84 | 9.49 / 5.06 | 10.22 / 4.68 | **band** |
| C2 | P | b | not (worse, tie) | partly (tie, tie) | 10.11 / 16.22 | 8.12 / 15.72 | 0.99 / 2.57 | 0.62 / 2.60 | 9.49 / 5.06 | 11.93 / 5.73 | **band** |
| C3 | R | a | partly (tie, tie) | partly (tie, tie) | 7.12 / 17.85 | 7.86 / 17.58 | 0.64 / 3.09 | 0.77 / 3.56 | 9.95 / 5.41 | 7.73 / 4.35 | **0.1s-partly** |
| C3 | R | b | partly (tie, tie) | partly (tie, tie) | 7.12 / 17.85 | 8.27 / 20.18 | 0.64 / 3.09 | 0.79 / 2.88 | 9.95 / 5.41 | 10.62 / 5.88 | **0.1s-partly** |
| C4 | P | a | partly (tie, tie) | partly (tie, lower) | 8.54 / 18.37 | 9.61 / 19.77 | 0.79 / 3.11 | 0.96 / 3.84 | 9.37 / 4.98 | 8.27 / 4.36 | **0.1s-partly** |
| C4 | P | b | not (worse, tie) | not (tie, tie) | 8.54 / 18.37 | 7.18 / 18.52 | 0.79 / 3.11 | 0.54 / 2.85 | 9.37 / 4.98 | 11.18 / 5.66 | **band** |
| C2T | T | a | not (worse, tie) | partly (tie, tie) | 25.71 / 21.50 | 10.08 / 18.17 | 2.65 / 3.12 | 0.89 / 3.58 | 8.97 / 5.89 | 10.80 / 4.41 | **band** |
| C2T | T | b | partly (tie, tie) | partly (tie, tie) | 25.71 / 21.50 | 27.22 / 21.00 | 2.65 / 3.12 | 2.58 / 2.83 | 8.97 / 5.89 | 9.19 / 6.54 | **0.1s-partly** |
| C4T | T | a | not (tie, tie) | partly (tie, tie) | 25.87 / 25.24 | 13.82 / 21.38 | 2.48 / 3.26 | 1.64 / 4.22 | 9.16 / 5.89 | 7.89 / 4.23 | **band** |
| C4T | T | b | not (tie, tie) | not (tie, tie) | 25.87 / 25.24 | 26.48 / 24.49 | 2.48 / 3.26 | 2.20 / 2.98 | 9.16 / 5.89 | 9.91 / 6.52 | **band** |

## coinout / c0

| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C1 | R | a | partly (tie, lower) | partly (tie, lower) | 24.60 / 22.43 | 27.72 / 23.29 | 3.30 / 5.52 | 5.70 / 6.93 | 6.31 / 3.49 | 4.44 / 2.88 | **0.1s-partly** |
| C1 | R | b | not (tie, tie) | partly (tie, tie) | 24.60 / 22.43 | 24.07 / 21.91 | 3.30 / 5.52 | 3.25 / 5.23 | 6.31 / 3.49 | 6.46 / 3.74 | **band** |
| C2 | P | a | partly (tie, lower) | partly (tie, lower) | 12.88 / 16.83 | 17.99 / 19.86 | 1.12 / 2.85 | 2.36 / 5.52 | 9.69 / 4.88 | 6.80 / 3.36 | **0.1s-partly** |
| C2 | P | b | partly (tie, tie) | partly (tie, tie) | 12.88 / 16.83 | 19.91 / 19.22 | 1.12 / 2.85 | 2.24 / 3.65 | 9.69 / 4.88 | 7.63 / 4.48 | **0.1s-partly** |
| C3 | R | a | partly (better, lower) | partly (tie, lower) | 27.58 / 25.46 | 30.81 / 26.54 | 3.73 / 6.02 | 6.94 / 8.17 | 5.95 / 3.37 | 3.57 / 2.70 | **0.1s-partly** |
| C3 | R | b | not (tie, tie) | not (tie, tie) | 27.58 / 25.46 | 27.30 / 25.07 | 3.73 / 6.02 | 3.67 / 6.19 | 5.95 / 3.37 | 5.86 / 3.55 | **band** |
| C4 | P | a | partly (better, lower) | partly (tie, lower) | 15.73 / 20.22 | 22.39 / 23.51 | 1.55 / 3.57 | 3.98 / 6.70 | 8.64 / 4.78 | 4.86 / 3.08 | **0.1s-partly** |
| C4 | P | b | partly (tie, tie) | partly (tie, tie) | 15.73 / 20.22 | 23.15 / 22.62 | 1.55 / 3.57 | 2.62 / 4.23 | 8.64 / 4.78 | 7.00 / 4.40 | **0.1s-partly** |
| C2T | T | a | not (tie, tie) | partly (tie, tie) | 26.62 / 20.81 | 16.70 / 18.98 | 3.18 / 4.48 | 1.62 / 4.55 | 7.04 / 4.18 | 9.84 / 3.75 | **band** |
| C2T | T | b | supports (better, tie) | supports (better, tie) | 26.62 / 20.81 | 31.57 / 23.09 | 3.18 / 4.48 | 4.13 / 4.71 | 7.04 / 4.18 | 6.71 / 4.12 | **0.1s-above** |
| C4T | T | a | not (tie, tie) | partly (tie, lower) | 29.43 / 25.48 | 19.68 / 21.93 | 3.40 / 5.33 | 3.02 / 5.66 | 7.10 / 3.95 | 6.39 / 3.44 | **band** |
| C4T | T | b | partly (better, tie) | partly (tie, tie) | 29.43 / 25.48 | 32.41 / 25.94 | 3.40 / 5.33 | 4.38 / 5.26 | 7.10 / 3.95 | 6.32 / 4.07 | **0.1s-partly** |

## coinout / c1

| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C1 | R | a | partly (tie, lower) | partly (tie, tie) | 14.40 / 18.80 | 16.33 / 19.48 | 1.72 / 4.48 | 2.53 / 5.77 | 7.57 / 3.80 | 6.03 / 2.99 | **0.1s-partly** |
| C1 | R | b | not (worse, tie) | not (worse, tie) | 14.40 / 18.80 | 13.37 / 18.13 | 1.72 / 4.48 | 1.64 / 4.24 | 7.57 / 3.80 | 7.45 / 3.88 | **250ms-above** |
| C2 | P | a | partly (tie, tie) | partly (tie, tie) | 9.20 / 16.00 | 7.06 / 16.23 | 0.73 / 2.77 | 0.83 / 4.46 | 11.72 / 4.83 | 8.35 / 3.58 | **0.1s-partly** |
| C2 | P | b | not (tie, tie) | not (tie, tie) | 9.20 / 16.00 | 7.40 / 14.93 | 0.73 / 2.77 | 0.68 / 2.60 | 11.72 / 4.83 | 10.76 / 5.02 | **band** |
| C3 | R | a | partly (tie, lower) | partly (tie, lower) | 17.95 / 22.06 | 19.90 / 22.92 | 2.29 / 5.61 | 4.28 / 7.10 | 6.42 / 3.63 | 4.12 / 2.74 | **0.1s-partly** |
| C3 | R | b | not (worse, tie) | not (tie, tie) | 17.95 / 22.06 | 17.05 / 21.49 | 2.29 / 5.61 | 2.04 / 5.20 | 6.42 / 3.63 | 6.84 / 3.67 | **band** |
| C4 | P | a | partly (tie, lower) | partly (tie, lower) | 11.67 / 19.03 | 12.40 / 20.20 | 1.04 / 3.26 | 2.12 / 5.62 | 9.66 / 4.71 | 5.33 / 3.18 | **0.1s-partly** |
| C4 | P | b | partly (tie, tie) | not (tie, tie) | 11.67 / 19.03 | 10.15 / 17.96 | 1.04 / 3.26 | 0.92 / 3.05 | 9.66 / 4.71 | 9.97 / 4.94 | **band** |
| C2T | T | a | not (worse, tie) | partly (tie, tie) | 21.36 / 20.12 | 8.05 / 15.72 | 2.16 / 4.09 | 0.65 / 3.46 | 7.84 / 4.39 | 14.04 / 4.22 | **band** |
| C2T | T | b | not (tie, tie) | partly (tie, tie) | 21.36 / 20.12 | 23.34 / 19.67 | 2.16 / 4.09 | 2.57 / 4.09 | 7.84 / 4.39 | 8.30 / 4.15 | **band** |
| C4T | T | a | not (tie, tie) | partly (tie, tie) | 24.53 / 23.68 | 12.00 / 19.44 | 2.89 / 4.87 | 1.43 / 5.18 | 7.50 / 4.01 | 9.06 / 3.46 | **band** |
| C4T | T | b | not (tie, tie) | partly (tie, tie) | 24.53 / 23.68 | 24.22 / 22.56 | 2.89 / 4.87 | 2.91 / 4.66 | 7.50 / 4.01 | 8.45 / 4.09 | **band** |

## coinout / c2

| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C1 | R | a | not (tie, tie) | partly (tie, tie) | 10.73 / 17.60 | 9.12 / 16.55 | 1.16 / 3.51 | 1.18 / 4.58 | 8.78 / 4.28 | 7.41 / 3.43 | **band** |
| C1 | R | b | not (tie, tie) | partly (tie, tie) | 10.73 / 17.60 | 11.04 / 17.44 | 1.16 / 3.51 | 1.17 / 3.73 | 8.78 / 4.28 | 8.36 / 4.04 | **band** |
| C2 | P | a | partly (tie, tie) | partly (tie, tie) | 16.33 / 18.69 | 10.93 / 18.98 | 1.52 / 3.52 | 1.24 / 5.20 | 9.53 / 4.50 | 8.38 / 3.42 | **0.1s-partly** |
| C2 | P | b | not (worse, tie) | partly (worse, tie) | 16.33 / 18.69 | 12.90 / 16.93 | 1.52 / 3.52 | 1.26 / 3.52 | 9.53 / 4.50 | 9.94 / 4.29 | **250ms-above** |
| C3 | R | a | partly (tie, tie) | partly (tie, tie) | 14.26 / 20.90 | 13.57 / 20.36 | 1.74 / 4.11 | 2.45 / 5.72 | 7.13 / 4.08 | 5.04 / 3.11 | **0.1s-partly** |
| C3 | R | b | not (tie, tie) | not (tie, tie) | 14.26 / 20.90 | 14.91 / 20.90 | 1.74 / 4.11 | 1.55 / 4.93 | 7.13 / 4.08 | 7.95 / 3.85 | **band** |
| C4 | P | a | partly (tie, tie) | partly (tie, lower) | 18.21 / 21.58 | 16.37 / 23.07 | 1.79 / 4.10 | 2.69 / 6.16 | 8.26 / 4.18 | 5.73 / 3.16 | **0.1s-partly** |
| C4 | P | b | not (worse, tie) | not (worse, tie) | 18.21 / 21.58 | 14.98 / 20.33 | 1.79 / 4.10 | 1.50 / 4.28 | 8.26 / 4.18 | 8.72 / 4.29 | **250ms-above** |
| C2T | T | a | not (tie, tie) | partly (tie, tie) | 27.43 / 23.51 | 16.00 / 20.05 | 3.33 / 5.26 | 1.42 / 4.58 | 7.12 / 4.26 | 10.75 / 4.05 | **band** |
| C2T | T | b | partly (tie, tie) | partly (tie, tie) | 27.43 / 23.51 | 29.49 / 23.05 | 3.33 / 5.26 | 3.71 / 4.86 | 7.12 / 4.26 | 7.31 / 4.00 | **0.1s-partly** |
| C4T | T | a | partly (tie, tie) | partly (tie, tie) | 30.57 / 26.81 | 20.31 / 23.49 | 3.82 / 5.96 | 3.06 / 6.22 | 6.36 / 3.94 | 6.31 / 3.38 | **0.1s-partly** |
| C4T | T | b | not (tie, tie) | partly (tie, tie) | 30.57 / 26.81 | 30.30 / 25.89 | 3.82 / 5.96 | 3.75 / 5.42 | 6.36 / 3.94 | 7.61 / 3.95 | **band** |

## The decision (A4 with the PS-1457 guard); R = C1, C3; P = C2, C4 (C2T, C4T are the old reading, not in the family)

| X | rule | c1 carry (A4) | guard: main c2 | guard: coin-out c1 | also printed: coin-out c2 / main c0 / coin-out c0 | rule carries after the guard |
|---|---|---|---|---|---|---|
| a | R | open (0.1s-partly,0.1s-partly) | ok | ok | band,0.1s-partly / 0.1s-partly,0.1s-partly / 0.1s-partly,0.1s-partly | **open** |
| a | P | open (0.1s-partly,0.1s-partly) | ok | ok | 0.1s-partly,0.1s-partly / 0.1s-partly,0.1s-partly / 0.1s-partly,0.1s-partly | **open** |
| b | R | 250ms-above (250ms-above,band) | ok | — (carry not 0.1 s above; nothing vetoed) | band,band / band,band / band,band | **250ms-above** |
| b | P | open (band,band) | ok | ok | 250ms-above,250ms-above / 0.1s-partly,band / 0.1s-partly,0.1s-partly | **open** |

- money label for X = (a) 0.1 s, 2/39/15: **open (R open, P open)**
- money label for X = (b) 0.1 s, 5/98/38: **open (R 250ms-above, P open)**

## Trend breaks at 0.1 s (PS-1456 A1 - A3): p_newhigh_pct (share of P exits after which the trend made a new high), c1 main, median of 4 phases

| combo | X | newhigh % (c) H-J / H-H | newhigh % X H-J / H-H | diff (points) H-J / H-H | label |
|---|---|---|---|---|---|
| C2 | a | 50.83 / 51.75 | 52.48 / 54.84 | +1.65 / +3.09 | holds the trend |
| C4 | a | 50.40 / 51.61 | 52.57 / 55.14 | +2.17 / +3.53 | holds the trend |
| C2 | b | 50.83 / 51.75 | 62.63 / 63.75 | +11.80 / +12.00 | breaks early |
| C4 | b | 50.40 / 51.61 | 62.42 / 63.91 | +12.02 / +12.30 | breaks early |
- trend label for X = (a) 0.1 s, 2/39/15 (C2 and C4 agree or else mixed): **holds the trend**
- trend label for X = (b) 0.1 s, 5/98/38 (C2 and C4 agree or else mixed): **breaks early**

Lever of `breaks early` / `mixed` (A2): p_brk_silent_pct over both hosts and both P combos, X = a: 1.54, 1.60, 1.18, 1.22, X = b: 1.87, 1.95, 1.81, 1.86, (c): 1.12, 1.14, 1.03, 1.07; above 50 on both hosts -> skip silent bars, at most 50 on both -> confirmation bar.

## Per-lot early-break counts, 0.1 s against 0.25 s, normalised per bar (raw beside), c1 main, P combos

| combo | host | bar | exits | raw breaks / run (p_brk_mean) | run bars | breaks per bar (p_brk_per_bar) | breaks per s | silent-bar break exits % | silent share of breaks % | silent breaks / run | one-bar trend % | newhigh % | dip1 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| C2 | H-J | 250 ms (c) 2/39/15 | 5212 | 10.07 | 16.09 | 0.630 | 2.50 | 1.12 | 6.55 | 0.65 | 23.49 | 50.83 | 23.52 |
| C2 | H-J | 100 ms (a) 2/39/15 | 5502 | 10.23 | 16.56 | 0.620 | 6.18 | 1.54 | 13.14 | 1.33 | 24.36 | 52.48 | 22.79 |
| C2 | H-J | 100 ms (b) 5/98/38 | 5208 | 25.19 | 42.32 | 0.600 | 5.95 | 1.87 | 17.34 | 4.36 | 11.80 | 62.63 | 22.92 |
| C2 | H-H | 250 ms (c) 2/39/15 | 1914 | 10.62 | 16.99 | 0.620 | 2.50 | 1.03 | 5.78 | 0.61 | 21.86 | 51.75 | 24.10 |
| C2 | H-H | 100 ms (a) 2/39/15 | 1946 | 11.28 | 18.39 | 0.610 | 6.14 | 1.18 | 11.35 | 1.28 | 23.13 | 54.84 | 23.94 |
| C2 | H-H | 100 ms (b) 5/98/38 | 1914 | 26.45 | 44.66 | 0.590 | 5.94 | 1.81 | 16.21 | 4.29 | 11.05 | 63.75 | 23.06 |
| C4 | H-J | 250 ms (c) 2/39/15 | 4814 | 9.96 | 15.91 | 0.630 | 2.50 | 1.14 | 6.94 | 0.69 | 23.65 | 50.40 | 23.28 |
| C4 | H-J | 100 ms (a) 2/39/15 | 5107 | 10.17 | 16.43 | 0.620 | 6.19 | 1.60 | 13.63 | 1.39 | 24.67 | 52.57 | 23.00 |
| C4 | H-J | 100 ms (b) 5/98/38 | 4812 | 25.00 | 41.97 | 0.590 | 5.94 | 1.95 | 18.13 | 4.50 | 11.87 | 62.42 | 22.80 |
| C4 | H-H | 250 ms (c) 2/39/15 | 1806 | 10.54 | 16.92 | 0.620 | 2.49 | 1.07 | 6.01 | 0.63 | 21.98 | 51.61 | 24.05 |
| C4 | H-H | 100 ms (a) 2/39/15 | 1848 | 11.20 | 18.26 | 0.610 | 6.13 | 1.22 | 11.48 | 1.29 | 23.39 | 55.14 | 24.09 |
| C4 | H-H | 100 ms (b) 5/98/38 | 1808 | 26.33 | 44.46 | 0.590 | 5.92 | 1.86 | 16.41 | 4.30 | 10.98 | 63.91 | 23.21 |

## Our two readings counted per lot (A3), c1 main, P combos

| combo | host | bar | lots known | filled in the favourable colour % | left by P, favourable-colour lots % | left by P, opposite-colour lots % | hold med s fav / opp | net med bps fav / opp |
|---|---|---|---|---|---|---|---|---|
| C2 | H-J | 250 ms (c) | 5212 | 14.23 | 100.00 | 100.00 | 3.10 / 3.08 | 10.99 / 15.71 |
| C2 | H-J | 100 ms (a) | 5502 | 23.44 | 100.00 | 100.00 | 1.31 / 1.25 | 12.52 / 7.60 |
| C2 | H-J | 100 ms (b) | 5208 | 12.43 | 100.00 | 100.00 | 2.87 / 2.93 | 15.05 / 14.70 |
| C2 | H-H | 250 ms (c) | 1914 | 13.03 | 100.00 | 100.00 | 3.25 / 3.23 | 33.91 / 29.30 |
| C2 | H-H | 100 ms (a) | 1946 | 20.93 | 100.00 | 100.00 | 1.39 / 1.34 | 34.83 / 17.23 |
| C2 | H-H | 100 ms (b) | 1914 | 10.99 | 100.00 | 100.00 | 3.10 / 3.06 | 36.18 / 29.74 |
| C4 | H-J | 250 ms (c) | 5151 | 14.29 | 96.68 | 92.82 | 3.06 / 2.99 | 12.45 / 13.15 |
| C4 | H-J | 100 ms (a) | 5416 | 23.39 | 96.41 | 93.68 | 1.28 / 1.22 | 13.02 / 6.81 |
| C4 | H-J | 100 ms (b) | 5146 | 12.38 | 96.84 | 92.97 | 2.84 / 2.86 | 16.36 / 12.20 |
| C4 | H-H | 250 ms (c) | 1922 | 13.06 | 97.56 | 93.39 | 3.25 / 3.14 | 38.77 / 28.56 |
| C4 | H-H | 100 ms (a) | 1951 | 20.74 | 96.01 | 94.00 | 1.38 / 1.31 | 35.79 / 17.60 |
| C4 | H-H | 100 ms (b) | 1922 | 11.00 | 97.27 | 93.51 | 3.08 / 2.98 | 41.94 / 27.64 |

Reading note (A3): p_fav_entry_pct above 50 on no host (max over rows: 23.4).

## P against T (the old reading), same bar, c1 main, median of 4 phases (printed, not a label of this run)

| pair | bar | host | ret % P / T | dd % P / T | calmar P / T | new-high days P / T | lots P / T |
|---|---|---|---|---|---|---|---|
| C2 / C2T | 250 ms | H-J | 4.61 / 17.92 | 13.99 / 10.15 | 0.33 / 1.64 | 15.0 / 20.5 | 5212 / 5186 |
| C2 / C2T | 250 ms | H-H | 13.47 / 17.38 | 5.82 / 6.56 | 1.67 / 2.31 | 35.0 / 35.5 | 1914 / 1912 |
| C2 / C2T | 100 ms (a) | H-J | 4.30 / 4.04 | 10.55 / 14.02 | 0.39 / 0.29 | 10.5 / 7.5 | 5502 / 5464 |
| C2 / C2T | 100 ms (a) | H-H | 13.59 / 14.35 | 4.79 / 5.06 | 2.70 / 2.70 | 38.0 / 35.5 | 1946 / 1944 |
| C2 / C2T | 100 ms (b) | H-J | 3.20 / 21.21 | 13.85 / 10.55 | 0.23 / 1.75 | 11.5 / 21.5 | 5208 / 5189 |
| C2 / C2T | 100 ms (b) | H-H | 13.17 / 17.60 | 6.67 / 7.04 | 1.86 / 2.31 | 33.0 / 35.5 | 1914 / 1914 |
| C4 / C4T | 250 ms | H-J | 3.87 / 18.12 | 12.07 / 10.23 | 0.28 / 1.70 | 16.5 / 18.5 | 5151 / 5126 |
| C4 / C4T | 250 ms | H-H | 15.73 / 21.14 | 5.68 / 6.55 | 2.25 / 2.52 | 36.0 / 38.5 | 1922 / 1920 |
| C4 / C4T | 100 ms (a) | H-J | 6.06 / 7.43 | 8.39 / 10.32 | 0.58 / 0.77 | 20.5 / 11.0 | 5416 / 5380 |
| C4 / C4T | 100 ms (a) | H-H | 17.12 / 17.96 | 4.67 / 4.45 | 3.34 / 3.16 | 43.0 / 41.0 | 1951 / 1949 |
| C4 / C4T | 100 ms (b) | H-J | 2.89 / 20.89 | 12.85 / 11.23 | 0.20 / 1.60 | 13.0 / 21.5 | 5146 / 5130 |
| C4 / C4T | 100 ms (b) | H-H | 15.62 / 21.54 | 6.57 / 7.06 | 2.16 / 2.54 | 34.0 / 38.5 | 1922 / 1922 |

## Critic reading FIX (21.12.2026, record `docs/research/reviews/tk1125-critic-2026-12-21-bar100-reading.md`): F1 line, R1, R2 — text on the printed tables, no pass, no label changed

- **F1 (the line the critic asked to print).** C4 (a) c1: D is «lower» on both hosts (95.7 / 96.8 % of draws), return above 0 (6.06 / 17.12 %); the label is `partly` on both hosts only because `dd-lower` is granted to a row whose base label is «not» (`label_dd`, `combos_tables.rs`:1255) and C4 (a) is `partly`. Under the PS-1455 § 5 gloss («B1 better on both hosts, or D lower on both hosts with a positive return») C4 (a) would be «0.1 s above», rule P (a) «rule-specific (P)»; by the letter (the named twin label, never changed after the data) the label stays **open** for P at 0.1 s (a). The margin is thin: 95.7 and 96.8 against the 95 % bar, one book, 4 near-copy phases. The same pattern is in the printed rows coin-out c1 (C3, C4 (a)) and main c0 (C2, C4 (a)) — printed, not counted.
- **The hidden drawdown gain (a) c1: 8 of 8 drawdowns lower than at 0.25 s** (4 combos x 2 hosts, H-J / H-H): C1 9.93 → 7.96 / 5.72 → 4.37, C2 13.99 → 10.55 / 5.82 → 4.79, C3 9.74 → 7.09 / 5.57 → 4.33, C4 12.07 → 8.39 / 5.68 → 4.67 %. The B1 band holds 0 on all 8, so it is a direction, not a gain (measured).
- For the next pre-registration: either state the gloss as the rule (D lower on both hosts + return > 0 → «above» whatever B2 - B5 say) or state the «not» precondition in the text.
- **R1.** The guard column of the decision table printed VETO for (b) R where nothing is vetoed (PS-1457 vetoes only a «0.1 s above» carry; the carry is «250 ms above»); the cell above now reads «— (carry not 0.1 s above; nothing vetoed)». The script is not changed (the final carry column is right). The guard reads main c2 and coin-out c1; PS-1457's «on c2 or in the coin-out row» also admits coin-out c2, where (b) C2 and C4 are «250 ms above» — moot: P (b) carries nothing.
- **R2. «The label moves» lines (PS-1455 § 5, PS-1457 bullet 3)**, main c1 label against the other printed rows (main c0 / c2, coin-out c0 / c1 / c2); a combo not listed does not move:
  - (a) C1: moves on main c2 and coin-out c2 (`0.1s-partly` → band). (a) C2: moves on main c2 (→ band). (a) C3, C4: no move. (a) C4T: coin-out c2 → `0.1s-partly` (old reading, not in the family).
  - (b) C1: moves on main c0, main c2, coin-out c0, coin-out c2 (`250ms-above` → band). (b) C2: main c0, coin-out c0 → `0.1s-partly`; coin-out c2 → `250ms-above`. (b) C3: main c2 → `0.1s-partly`. (b) C4: coin-out c0 → `0.1s-partly`; coin-out c2 → `250ms-above`.
  - (b) C2T: main c0 / c2, coin-out c2 → `0.1s-partly`; coin-out c0 → `0.1s-above` (the only `supports` pair, both hosts; old reading, not in the family). (b) C4T: main c0 / c2, coin-out c1 / c2 → band.
