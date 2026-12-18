"""TK-1125 P3 tables: the reconciliation of the P3 run against the stored runs, and the mark-to-market drawdown per coin for the three bases (reads `per-coin-<base>.csv` written by `p0_tail.py`). Numpy only.
Usage: python -I p3_tables.py <data/wick-only dir> <run-grid-p3.npz (R2 engine)> <run-grid-p3r3.npz (R3 engine)> <out dir>
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): on a mark-to-market drawdown with 1-s marks, the largest drawdown of the R2 base reads >= 19.3 %, and the tail coin may change from PTB to AGT (critic round 2, §6 P3)."""
import csv
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import p3_lib as L

R, NPZ, NPZ3, OUT = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
fills, mtm, fmin, cap, own, trades_e1, e1coins, CTRL = L.load_run(R, NPZ, NPZ3)
U = lambda ms: "" if ms != ms else dt.datetime.fromtimestamp(ms / 1e3, dt.timezone.utc).strftime("%d.%m %H:%M:%S")

# ---------------------------------------------------------------------------- 1. reconcile against the stored per-coin files of the runs that made the bases
stored = {}
stored["E1"] = {r["coin"]: r for r in L.rd(R, "e1-exit-grid/base-per-coin.csv")}
stored["R2"] = {r["coin"]: r for r in L.rd(R, "r2-depth-window-gate/best-cell-per-coin.csv")}
stored["R0G"] = {r["coin"]: r for r in L.rd(R, "r3-cap-reentry/per-coin-all-cells.csv.gz") if r["cell"] == "gate0.33-capnone-reoff"}
lines = ["# Reconciliation of the P3 run against the stored runs (per coin, one capital)", ""]
bad_all = 0
for b in ("E1", "R2", "R0G"):
    f = fills[b]
    st = stored[b]
    u = L.usd_of(f)
    ix = L.by_coin(f)
    coins = sorted(set(ix) | set(st))
    nt = nn = nd = 0
    worst = []
    for c in coins:
        r = st.get(c)
        if c in ix:
            row = L.coin_row_one(f, ix[c], float(r["capital"]) if r else cap[c])
        else:
            row = dict(trades=0, net_usd=0.0, dd_pct=0.0)
        s_tr = int(float(r["trades"])) if r else 0
        s_net = float(r["net_usd"]) if r else 0.0
        s_dd = float(r["max_dd_pct"]) if r else 0.0
        a = int(row["trades"]) == s_tr
        bn = abs(row["net_usd"] - s_net) < 0.02
        cdd = abs(row["dd_pct"] - s_dd) < 0.02
        nt += not a
        nn += not bn
        nd += not cdd
        if not (a and bn and cdd):
            worst.append((c, int(row["trades"]), s_tr, round(row["net_usd"], 2), round(s_net, 2), round(row["dd_pct"], 2), round(s_dd, 2)))
    bad_all += nt + nn + nd
    lines.append(f"- {L.NAMES[b]}: fills here {len(f['t_in'])}, stored {int(sum(float(r['trades']) for r in st.values()))}; coins here {len(ix)}, stored {len(st)}; coins with a different trade count {nt}, net $ (> 0.02) {nn}, max dd % (> 0.02) {nd}")
    for w in worst[:12]:
        lines.append(f"    differs: {w[0]} trades {w[1]} / {w[2]}, net $ {w[3]} / {w[4]}, dd % {w[5]} / {w[6]} (here / stored)")
    # entries outside the month
    lines.append(f"    fills with an entry outside 14.10 - 14.11 UTC dropped (the stored runs count the month's entries): {f['n_outside']}; fills ended at the tape end (how = 3): {int((f['how'] == 3).sum())}")
# the E1 control of the R3 engine against the E1 cell of the R2 engine, fill by fill
fe, fc_ = fills["E1"], CTRL[0]
ke = sorted(zip(fe["coin"], fe["t_in"], fe["sd"], fe["rung"], np.round(fe["net_bps"], 3)))
kc = sorted(zip(fc_["coin"], fc_["t_in"], fc_["sd"], fc_["rung"], np.round(fc_["net_bps"], 3)))
lines.append("")
lines.append(f"- E1 control of the R3 engine (cell nogate-capnone-reoff) against the E1 cell of the R2 engine: fills {len(kc)} / {len(ke)}; the same (coin, entry time, side, rung, net bps) on both sides: {len(set(ke) & set(kc))}; only R2 engine {len(set(ke) - set(kc))}; only R3 engine {len(set(kc) - set(ke))}")
# the realised dd of the 1-s series against the stored method
lines.append("")
lines.append("Realised drawdown, the stored method (fills in exit order) against the same fills as a 1-s series (the exits of one second added before the drawdown is read):")
for b in ("E1", "R2", "R0G"):
    f = fills[b]
    u = L.usd_of(f)
    diffs = []
    for c, ix in L.by_coin(f).items():
        a = L.dd_real(f["t_out"][ix], u[ix])
        g = mtm[b][c]["dd_real_usd"]
        if abs(a - g) > 0.01:
            diffs.append((c[:-4], round(a / cap[c] * 100, 2), round(g / cap[c] * 100, 2)))
    lines.append(f"- {b}: coins where the two differ by more than 0.01 $: {len(diffs)} of {len(L.by_coin(f))} {diffs[:6]}")
open(f"{OUT}/reconcile.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("\n".join(lines))

# ---------------------------------------------------------------------------- 2. the MTM drawdown per coin and the tail coin
def load_pc(b):
    with open(f"{OUT}/per-coin-{b}.csv", encoding="utf-8", newline="") as fh:
        return list(csv.DictReader(fh))


top_rows, summ = [], []
TH = ["base", "rank", "coin", "realised dd % (one capital)", "floating lower bound %", "floating upper bound %", "MTM dd % (1-s marks, one capital)", "MTM dd % (own capital)", "MTM peak (UTC)", "MTM trough (UTC)", "trades", "net %", "capital one $", "capital own $", "net $"]
tail = {}
for b in ("E1", "R2", "R0G"):
    rows = load_pc(b)
    rows = sorted(rows, key=lambda r: -float(r["MTM dd % (1-s marks, one capital)"]))
    tail[b] = rows
    for k, r in enumerate(rows[:10]):
        c = r["coin"].rstrip("*") + "USDT"
        m = mtm[b][c]
        top_rows.append([b, k + 1, r["coin"], float(r["max dd % (one capital)"]), float(r["floating dd % lower bound"]), float(r["floating dd % upper bound"]), float(r["MTM dd % (1-s marks, one capital)"]), float(r["MTM dd % (own capital)"]),
                         U(m["t_peak_mtm"]), U(m["t_trough_mtm"]), int(float(r["trades"])), float(r["net %"]), float(r["capital one $"]), float(r["capital own $"]), float(r["net $"])])
t_top = L.md_table(TH, top_rows, {"capital one $": "{:.0f}", "capital own $": "{:.0f}", "net $": "{:.0f}", "trades": "{:.0f}"})
L.write_csv(f"{OUT}/mtm-top10-per-base.csv", TH, top_rows)

# summary per base: the largest realised vs the largest MTM, and what the coins above the thresholds are
SH = ["base", "fills", "coins", "largest realised dd % (coin)", "largest MTM dd % (coin)", "2nd MTM dd % (coin)", "3rd MTM dd % (coin)", "coins with MTM dd >= 10 %", "coins with MTM dd >= 20 %", "coins with realised dd >= 10 %", "coins with realised dd >= 20 %",
      "coins with MTM dd above realised by > 2 pp", "largest MTM dd without UAI % (coin)", "largest realised dd without UAI % (coin)"]
srows = []
for b in ("E1", "R2", "R0G"):
    rows = load_pc(b)
    mt = sorted(((float(r["MTM dd % (1-s marks, one capital)"]), r["coin"]) for r in rows), reverse=True)
    rl = sorted(((float(r["max dd % (one capital)"]), r["coin"]) for r in rows), reverse=True)
    mex = [x for x in mt if x[1] != "UAI"]
    rex = [x for x in rl if x[1] != "UAI"]
    gap = sum(float(r["MTM dd % (1-s marks, one capital)"]) - float(r["max dd % (one capital)"]) > 2 for r in rows)
    srows.append([b, len(fills[b]["t_in"]), len(rows), f"{rl[0][0]:.1f} ({rl[0][1]})", f"{mt[0][0]:.1f} ({mt[0][1]})", f"{mt[1][0]:.1f} ({mt[1][1]})", f"{mt[2][0]:.1f} ({mt[2][1]})", sum(v >= 10 for v, _ in mt), sum(v >= 20 for v, _ in mt),
                  sum(v >= 10 for v, _ in rl), sum(v >= 20 for v, _ in rl), gap, f"{mex[0][0]:.1f} ({mex[0][1]})", f"{rex[0][0]:.1f} ({rex[0][1]})"])
t_sum = L.md_table(SH, srows)
L.write_csv(f"{OUT}/mtm-summary.csv", SH, srows)

# the denominators of the largest drawdown (critic §1.3), one row per base: the same coin-level maximum under six readings
DH = ["base", "realised, one capital (the spec)", "realised, own capital", "floating lower bound (single worst fill), one capital", "floating upper bound (stack at one print), one capital", "MTM at 1-s marks, one capital", "MTM at 1-s marks, own capital", "MTM at 1-s marks, without UAI, one capital"]
drows = []
for b in ("E1", "R2", "R0G"):
    rows = load_pc(b)
    def mx(col, skip=None):
        v = sorted(((float(r[col]), r["coin"]) for r in rows if r["coin"] != skip), reverse=True)[0]
        return f"{v[0]:.1f} ({v[1]})"
    drows.append([b, mx("max dd % (one capital)"), mx("max dd % (own capital)"), mx("floating dd % lower bound"), mx("floating dd % upper bound"), mx("MTM dd % (1-s marks, one capital)"), mx("MTM dd % (own capital)"), mx("MTM dd % (1-s marks, one capital)", "UAI")])
t_den = L.md_table(DH, drows)
L.write_csv(f"{OUT}/mtm-denominators.csv", DH, drows)

# the fills at the MTM trough of the tail coin of each base (what is open when the drawdown bottoms out)
tr_lines = []
for b in ("E1", "R2", "R0G"):
    f = fills[b]
    for r in tail[b][:2]:
        c = r["coin"].rstrip("*") + "USDT"
        m = mtm[b][c]
        t_tr = m["t_trough_mtm"]
        ix = np.where((f["coin"] == c) & (f["t_in"] <= t_tr) & (f["t_out"] > t_tr))[0]
        sides = {1.0: 0, -1.0: 0}
        for i in ix:
            sides[f["sd"][i]] += 1
        fm_ix = np.where(fmin[b]["coin"] == c)[0]
        worst = np.sort(fmin[b]["mtm_min_bps"][fm_ix])[:3] / 100
        tr_lines.append(f"- {b} {r['coin']}: MTM dd {float(r['MTM dd % (1-s marks, one capital)']):.1f} % of {float(r['capital one $']):.0f} $ ({m['dd_mtm_usd']:.0f} $), peak {U(m['t_peak_mtm'])}, trough {U(t_tr)} UTC; open at the trough: {len(ix)} fills ({int(sides[1.0])} long / {int(sides[-1.0])} short); "
                        f"the three lowest single marks of the coin: {', '.join(f'{v:.1f} %' for v in worst)} of the entry price; largest floating loss of the coin's open fills together {m['float_min_usd']:.0f} $ at {U(m['t_float_min'])}")
open(f"{OUT}/mtm-tables.md", "w", encoding="utf-8").write("# P3: the mark-to-market drawdown (every open position marked at each 1-s close; % of the coin's ONE capital unless said)\n\n## Summary per base\n\n" + t_sum + "\n\n## The largest drawdown under six readings (coin in brackets)\n\n" + t_den + "\n\n## The ten coins with the largest MTM drawdown, per base\n\n" + t_top +
                                                          "\n\n## The tail coins at the trough\n\n" + "\n".join(tr_lines) + "\n")
print(t_sum)
print("\n".join(tr_lines))
