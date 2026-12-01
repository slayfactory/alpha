"""TK-817 v2 step 2: structure and tails. All at-entry (past-only) facts of 552 R2 trades; one-feature tails (10/20/30 % each side), structure flags,
two-feature intersections; every cell: n, Sigma, stops, wins, small, months with Sigma<0 (of 11), random-subset p; family-wise p of the best cell by
shuffling P&L over the whole family (2 000 shuffles, seed 817). Found on these data (01.01-30.11): nothing here is out-of-sample.
  python3 v2_a2.py -> stdout"""
import itertools
import numpy as np, pandas as pd
pd.set_option("display.width", 250); pd.set_option("display.max_columns", 50); pd.set_option("display.max_rows", 500)
t = pd.read_csv("/data/p42-tk817/v2/table.csv")
t["e_natr"] = t.lvl_e_bp / t.natr_bp
t["t24M"] = t.t24 / 1e6; t["t1hM"] = t.t1h / 1e6
t["liq"] = np.where(t.t1h > 0, 750 / t.t1h * 100, np.nan)
t["lvl_abs"] = t.lvl_e_bp.abs()
t["coin_stop_any"] = (t.coin_stops >= 1).astype(int)
net = t.net.values; N = len(t); rng = np.random.default_rng(817)
months = sorted(t.month.unique())
NUM = ["mv24", "app15", "app60", "rng1h", "rng4h", "t24M", "t1hM", "btc24", "btc1h", "natr_bp", "lvl_e_bp", "e_natr", "age_born_min", "age_min", "first_bar",
       "coin_n", "coin_sum", "coin_gap_h", "day_n", "day_sum", "open_n", "prev30_n", "prev60_n", "prev60_sum", "last5_net_sum", "hour", "dow", "n2000", "h2000_pm", "vol_m", "leg_pm", "casc_k"]
cells = {}  # name -> bool mask


def add(name, m):
    m = np.asarray(m, dtype=bool)
    if 12 <= m.sum() <= N - 12:
        cells[name] = m


for f in NUM:
    x = t[f].values.astype(float); ok = ~np.isnan(x)
    if ok.sum() < 300 or len(np.unique(x[ok])) < 4:
        continue
    for q in (0.10, 0.20, 0.30):
        lo, hi = np.nanquantile(x, q), np.nanquantile(x, 1 - q)
        add(f"{f} <= p{int(q*100)} ({lo:.3g})", ok & (x <= lo)); add(f"{f} >= p{int(100-q*100)} ({hi:.3g})", ok & (x >= hi))
# structure flags
fl = {"coin_prior>=1": t.coin_n >= 1, "coin_prior>=2": t.coin_n >= 2, "coin_prior_losses>=1": t.coin_losses >= 1, "coin_prior_stops>=1": t.coin_stops >= 1,
      "coin_last=stop": t.coin_last_kind == "stop", "coin_last_net<0": t.coin_last_net < 0, "coin_prior_sum<0": (t.coin_sum < 0) & (t.coin_n >= 1),
      "coin_gap<24h": t.coin_gap_h < 24, "coin_gap<6h": t.coin_gap_h < 6, "same_level_prior>=1": t.same_lv_prior >= 1,
      "day_prior>=1": t.day_n >= 1, "day_prior>=2": t.day_n >= 2, "day_prior>=3": t.day_n >= 3, "day_sum<0": (t.day_sum < 0) & (t.day_n >= 1),
      "day_loss>=1": t.day_loss_n >= 1, "day_loss>=2": t.day_loss_n >= 2, "open>=1": t.open_n >= 1, "open>=2": t.open_n >= 2,
      "prev30>=1": t.prev30_n >= 1, "prev30>=2": t.prev30_n >= 2, "prev60>=2": t.prev60_n >= 2, "prev60>=3": t.prev60_n >= 3, "prev60_sum<0": (t.prev60_sum < 0) & (t.prev60_n >= 1),
      "last3_stops>=1": t.last3_stops >= 1, "last5_sum<0": t.last5_net_sum < 0, "lot2_not_relevant": t.hour < 0}
for k, v in fl.items():
    add(k, v.values)
for d in range(7):
    add(f"dow={d}", t.dow.values == d)
for h in range(0, 24, 4):
    add(f"hour {h}-{h+4}", (t.hour.values >= h) & (t.hour.values < h + 4))
for m in months:
    add(f"month={m}", t.month.values == m)
base_names = list(cells)
# two-feature intersections: tail cells (p20) of numeric features and structure flags
tails = [n for n in base_names if ("p10" in n or "p20" in n or "p80" in n or "p90" in n or n in fl) and not n.startswith("month") and "lot2_not" not in n]
for a, b in itertools.combinations(tails, 2):
    fa, fb = a.split(" ")[0], b.split(" ")[0]
    if fa == fb:
        continue
    m = cells[a] & cells[b]
    if 15 <= m.sum() <= N - 15:
        cells[f"{a} & {b}"] = m
names = list(cells); M = np.stack([cells[n] for n in names], axis=1).astype(np.float32)
print(f"trades {N}, sum {net.sum():.2f}; cells in family {len(names)} (1-feature {len(base_names)}, 2-feature {len(names)-len(base_names)})")
S = net.astype(np.float32) @ M; n_c = M.sum(0)
# family-wise null: shuffle P&L, min over cells of Sigma with n in [15, N-15]
ok = n_c >= 15
nulls = np.empty(2000)
for i in range(2000):
    nulls[i] = (rng.permutation(net).astype(np.float32) @ M[:, ok]).min()
mon = {m: (t.month.values == m) for m in months}


def row(j):
    m = M[:, j].astype(bool); sub = t[m]
    mneg = sum(1 for mm in months if sub[sub.month == mm].net.sum() < 0 and (sub.month == mm).any())
    mpos = sum(1 for mm in months if sub[sub.month == mm].net.sum() > 0)
    h1 = sub[sub.day < "2026-07-01"].net.sum(); h2 = sub[sub.day >= "2026-07-01"].net.sum()
    return dict(cell=names[j][:78], n=int(n_c[j]), S=round(float(S[j]), 1), avg=round(float(S[j] / n_c[j]), 2), stops=int((sub.kind == "stop").sum()), stopS=round(sub[sub.kind == "stop"].net.sum(), 1),
                wins=int((sub.net > 0).sum()), winS=round(sub[sub.net > 0].net.sum(), 1), smallS=round(sub[(sub.net <= 0) & (sub.kind != "stop")].net.sum(), 1),
                mneg=mneg, mpos=mpos, H1=round(h1, 1), H2=round(h2, 1), p1=round(float((nulls <= S[j]).mean()), 3))
order = np.argsort(S)
okidx = [j for j in order if n_c[j] >= 15]
print("\n== family min-Sigma null (shuffled P&L): median %.1f, p5 %.1f  -> best cell Sigma %.1f ; family-wise p = %.3f" % (np.median(nulls), np.quantile(nulls, 0.05), S[okidx[0]], float((nulls <= S[okidx[0]]).mean())))
print("(mneg = months with Sigma<0 among 11; p1 = family-wise p of this cell's Sigma)")
print("\n== TOP 40 CELLS BY Sigma (most negative; removing them gains |Sigma|), n>=15")
print(pd.DataFrame([row(j) for j in okidx[:40]]).to_string(index=False))
one = [j for j in okidx if names[j] in base_names]
print("\n== TOP 30 ONE-FEATURE / FLAG CELLS BY Sigma")
print(pd.DataFrame([row(j) for j in one[:30]]).to_string(index=False))
print("\n== ALL STRUCTURE FLAGS (not only the worst)")
fn = [j for j in range(len(names)) if names[j] in fl]
print(pd.DataFrame([row(j) for j in fn]).sort_values("S").to_string(index=False))
print("\n== STOP TAILS: share of the 28 stops inside each one-feature tail cell vs share of all trades (n_stop / n_cell)")
st = t.kind.values == "stop"
rows = []
for j in range(len(base_names)):
    m = M[:, j].astype(bool)
    rows.append((names[j][:60], int(m.sum()), int(st[m].sum()), round(100 * st[m].sum() / m.sum(), 1)))
print(pd.DataFrame(rows, columns=["cell", "n", "stops", "stop_%"]).sort_values("stop_%", ascending=False).head(25).to_string(index=False))
np.save("/data/p42-tk817/v2/cells_names.npy", np.array(names))
