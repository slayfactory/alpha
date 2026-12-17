"""TK-1125 blind re-count of the per-coin walk-forward (verifier RETURN 17.12.2026), independent of pandas and of `levers_reading.per_coin_family`: reads the per-episode $ of every setting (`per-coin/<family>-episodes.csv`),
re-chooses the setting for each coin's episode j >= 2 from its earlier episodes (the largest sum, the base if none beats it), counts the coins where the chosen setting beat the coin's base on the later episodes, and the two blind checks:
the chosen settings SHUFFLED across the coin's later episodes, and a RANDOM setting per later episode. Plain python, 300 draws, seed 7. usage: python levers_percoin_check.py <per-coin dir> > blind-check.txt"""
import collections
import csv
import glob
import os
import random
import sys


def load(fn):
    rows = list(csv.reader(open(fn, encoding="utf-8")))
    sets = rows[0][2:]
    byc = collections.defaultdict(list)
    for r in rows[1:]:
        byc[r[0]].append((int(r[1].split("|")[1]), [float(x) for x in r[2:]]))
    coins = {}
    for c, lst in byc.items():
        lst.sort()
        P = [v for _, v in lst]
        n = len(P)
        if n <= 2:
            continue
        ch = []
        for j in range(2, n):
            prev = [sum(P[i][s] for i in range(j)) for s in range(len(sets))]
            m = max(prev[1:])
            best = 1 + prev[1:].index(m)
            ch.append(best if prev[best] > prev[0] else 0)
        coins[c] = (P[2:], ch, n)
    return coins, len(sets)


def beat(P, ch):
    return sum(P[i][ch[i]] for i in range(len(ch))) > sum(P[i][0] for i in range(len(ch))) + 0.005


def main(d, draws=300):
    print("family | coins with a later episode | observed beat | shuffle p5 / p50 / p95 | random setting p5 / p50 / p95 | observed coins >= 5 episodes")
    for fn in sorted(glob.glob(f"{d}/*-episodes.csv")):
        coins, S = load(fn)
        obs = sum(beat(P, ch) for P, ch, n in coins.values())
        obs5 = sum(beat(P, ch) for P, ch, n in coins.values() if n >= 5)
        rnd = random.Random(7)
        sh, rs = [], []
        for _ in range(draws):
            k = kr = 0
            for P, ch, n in coins.values():
                c2 = ch[:]
                rnd.shuffle(c2)
                k += beat(P, c2)
                kr += beat(P, [rnd.randrange(S) for _ in ch])
            sh.append(k)
            rs.append(kr)
        sh.sort()
        rs.sort()
        q = lambda a, p: a[min(len(a) - 1, int(p * len(a)))]
        print(f"{os.path.basename(fn)[:-13]} | {len(coins)} | {obs} | {q(sh, .05)} / {q(sh, .5)} / {q(sh, .95)} | {q(rs, .05)} / {q(rs, .5)} / {q(rs, .95)} | {obs5}")


if __name__ == "__main__":
    main(sys.argv[1])
