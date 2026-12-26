import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle, statistics as st
import numpy as np
new, seen = pickle.load(open(sys.argv[1] + "/lots.pkl", "rb")); RNG = {"new": (20485, 20665), "seen": (20727, 20805)}
def cell(v, c=3404, f=True): return [l for l in v if l["cell"] == c and (l["fine"] or not f)]
D, rows = {}, []
for n, v, O in (("new", new, NEW), ("seen", seen, SEEN)):
    lo, hi = RNG[n]; b = grant(cell(v)); tick = {}; import glob
    for p in glob.glob(O + "/ctx-db/*/ticks.tsv"):
        for line in open(p):
            c = line.split()
            if len(c) >= 3 and c[1].isdigit(): tick[(c[0], int(c[1]))] = float(c[2])
    usd = collections.Counter(); 
    for r in table(O + "/list/days.tsv"): usd[int(r["day"])] += float(r["usd"])
    B = collections.defaultdict(lambda: [0, 0, 0, 0.0]); un = set()
    for r in table(f"{O}/sn/p0/blow-orders.tsv"):
        if r["cell"] != "3404" or r["coin"] == "LYNUSDT": continue
        d = int(r["t_blow_ms"]) // DAY
        if not lo <= d <= hi: continue
        f = (r["coin"], d) in tick and tick[(r["coin"], d)] / float(r["extreme"]) < 1e-4
        B[d][0] += 1; B[d][1] += f; B[d][2] += f and r["gone"] == "filled"; B[d][3] += f * float(r["max1s_pct"])
    g0 = collections.Counter(); 
    for l in b: g0[l["t_in"] // DAY] += l["usd"] / 4
    nt = collections.Counter(l["t_in"] // DAY for l in b)
    for d in range(lo, hi + 1): rows.append((d, month(d * DAY), g0[d], nt[d] / 4, B[d][0], B[d][1], B[d][2], usd[d] / 1e9))
A = np.array([[r[2], r[3], r[4], r[5], r[6], r[7]] for r in rows], float); mo = np.array([r[1] for r in rows])
print("month days $ | a day: trades blows fine-blows fine-filled turnover bn$ | $/trade R")
M = []
for m in sorted(set(mo)):
    x = A[mo == m]; M.append((m, len(x), x[:, 0].sum(), x[:, 1].mean(), x[:, 2].mean(), x[:, 3].mean(), x[:, 4].mean(), x[:, 5].mean(), x[:, 0].sum() / x[:, 1].sum() / 5)); print(m, len(x), round(M[-1][2]), *(round(z, 2) for z in M[-1][3:]), "filled share", round(x[:, 4].sum() / x[:, 3].sum(), 2))
c = np.array([m[2:] for m in M], float); pd = c[:, 0] / np.array([m[1] for m in M]); r_ = lambda a, b: round(float(np.corrcoef(a, b)[0, 1]), 2)
rk = lambda a: np.argsort(np.argsort(a))
print("over 9 months, $ a day against: trades", r_(pd, c[:, 1]), "all blows", r_(pd, c[:, 2]), "fine blows", r_(pd, c[:, 3]), "turnover", r_(pd, c[:, 5]), "R", r_(pd, c[:, 6]), "| trades against R", r_(c[:, 1], c[:, 6]), "| trades against turnover", r_(c[:, 1], c[:, 5]))
lg = np.log; v1, v2 = lg(c[:, 1]), lg(c[:, 6]); print("log variance of $ a day: trades", round(v1.var(), 3), "R", round(v2.var(), 3), "cov2", round(2 * np.cov(v1, v2, bias=True)[0, 1], 3))
for w in (1, 7):
    k = len(A) // w; W = np.array([A[i * w:(i + 1) * w].sum(0) for i in range(k)]); print(w, "day sums: $ against trades", r_(W[:, 0], W[:, 1]), "fine blows", r_(W[:, 0], W[:, 3]), "all blows", r_(W[:, 0], W[:, 2]), "turnover", r_(W[:, 0], W[:, 5]), "| next week $ against this week's $", r_(W[1:, 0], W[:-1, 0]), "trades to next trades", r_(W[1:, 1], W[:-1, 1]))
# is R the same in all months? episodes of one trade each
R = collections.defaultdict(list)
for v, n in ((new, "new"), (seen, "seen")):
    end = (RNG[n][1] + 1) * DAY - G4 - 1; e = collections.defaultdict(list)
    for l in grant(cell(v)): e[(l["coin"], l["sd"], l["tb"])].append(l)
    for x in e.values(): R[month(min(x[0]["t_out"], end))].append((x[0]["t_in"] // DAY, sum(l["usd"] for l in x) / len(x) / 5))
def cl(v):  # mean and its error by day clusters
    t = collections.defaultdict(list); [t[d].append(r) for d, r in v]; n = len(v); m = sum(r for _, r in v) / n
    return m, sum(sum(r - m for r in x) ** 2 for x in t.values()) ** .5 / n
q = {k: cl(v) for k, v in R.items()}; wsum = sum(1 / e ** 2 for _, e in q.values()); mean = sum(m / e ** 2 for m, e in q.values()) / wsum; chi = sum(((m - mean) / e) ** 2 for m, e in q.values())
print("R by month (error by days):", {k: (round(m, 2), round(e, 2)) for k, (m, e) in sorted(q.items())}, "common", round(mean, 3), "chi2", round(chi, 1), "on 8, sees 15.5")
# months drawn from blocks of 3 days
rnd = np.random.default_rng(1)
def draws(day_usd, nt, cost, n=20000, L=30):
    x = day_usd - cost * nt; bl = np.array([x[i:i + 3] for i in range(0, len(x) - 2)]); return bl[rnd.integers(0, len(bl), (n, L // 3))].reshape(n, -1)
base = A[:, 0]; newd = A[:181]
for name, a in (("Feb-Jul", newd), ("all 260 d", A), ("Feb+Mar+Dec", A[np.isin(mo, ["2026-02", "2026-03", "2026-12"])])):
    tot = a[:, 0].sum(); R0 = tot / a[:, 1].sum()
    for keep in (1, .72, .55, .3, 0):
        z = draws(a[:, 0], a[:, 1], R0 * (1 - keep)); s30 = z.sum(1); y = draws(a[:, 0], a[:, 1], R0 * (1 - keep), 4000, 180); cu = y.cumsum(1); top = np.maximum.accumulate(np.maximum(cu, 0), 1); dd = (top - cu).max(1)
        under = cu < top - 1e-9; run = np.zeros(len(y)); best = np.zeros(len(y))
        for i in range(y.shape[1]): run = np.where(under[:, i], run + 1, 0); best = np.maximum(best, run)
        print(name, f"keep {keep:.2f} of the $: a month below 0 {100*(s30<0).mean():.1f} of 100; month 5/50/95 %: {np.percentile(s30,[5,50,95]).round()}; 180 d: fall 50/95 {np.percentile(dd,[50,95]).round()}, days without a new high 50/95 {np.percentile(best,[50,95]).round()}, half-year below 0 {100*(cu[:,-1]<0).mean():.1f}")
