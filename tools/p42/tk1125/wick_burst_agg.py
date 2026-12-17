"""TK-1125 wick-only v3 (rungs from the live burst): the tables of the `agg` stage (see `wick_burst.py`). One row per COIN; the headline is a COUNT OF COINS, never a pooled sum.
For every burst row (12), the same row capped at 3 fills per episode and side (the critic's «cap on rungs filled per episode», derived: positions are independent in the kernel, the cap is by entry time) and the v2 headline
(the stored v2 fills, rule a, ladder A, 1-s range >= 1.5 sigma), per coin and per period (12.12.2025 - 13.11.2026, the last two months 14.09 - 13.11.2026):
  vs v2 on the SAME episodes: (a) the episodes where the row traded, (b) the union of the episodes where either traded; the sign test over coins;
  vs the base's DEEP fills (the stored base, rungs with d_sig >= 38 sigma) on the episodes where the row traded: $ a fill, the sign test over coins (the base exits by its own rule: frozen target, 600-s clock);
  two shuffle nulls of 1 000 draws per coin: N1 = a random row of the family per episode (the v2 null: tests the choice among rows; a draw counts only when it fills - the verifier's finding on the v2 null), N2 = the same-depth fills of the coin's ALWAYS-ARMED fixed-sigma ladder (v2 control A,
  the same exit) drawn at random for the row's fills (tests whether the moment / the burst scale picks better fills than random times at that depth; a fill outside 27 - 120 sigma has no pool and is dropped from
  both sides, counted).
Usage: python wick_burst.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir> <v2 kb dir>"""
import math
import os

import numpy as np
import pandas as pd

import levers as lv
import wick_only as wo
import wick_only_agg as wa
import wick_burst as wb
from coin_fit import POS

N_DRAWS = 1000
SEED = 1125
M2_START = wa.M2_START
OFF = 1000                                         # v2 setting ids are offset by this in the joint frame
V2_BASE, V2_CTRL_A, V2_HEAD = OFF + 0, OFF + 2, OFF + 4
V2_LIVE = list(range(OFF + 4, OFF + 12))           # the eight live rows of rule a (1-s / 10-s gates x ladders A, B)
BASE_DEEP = OFF + 900                              # the base fills with d_sig >= DEEP
CAP_ID = 100                                       # the headline capped at CAP_N fills per episode and side
CAP_N = 3
DEEP = 38.0
BUCKETS = ((27.0, 47.0, 40.0), (47.0, 66.0, 55.0), (66.0, 120.0, 80.0))
BURST_IDS = [s["id"] for s in wb.SETTINGS if s["fam"] != "v2"]


def binom_ge(k, n, p=0.5):
    """P(X >= k) for X ~ Binomial(n, p)."""
    if n <= 0:
        return float("nan")
    return float(sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k, n + 1)))


def sign(wins, losses):
    """(wins, losses, one-sided p of at least this many wins against a fair coin); ties are not in the count."""
    return wins, losses, binom_ge(wins, wins + losses)


def bucket_of(d):
    """The pool depth (40 / 55 / 80 sigma) of a fill at realized depth d (sigma), NaN = no pool."""
    d = np.asarray(d, dtype=float)
    out = np.full(len(d), np.nan)
    for lo, hi, v in BUCKETS:
        out[(d >= lo) & (d < hi)] = v
    return out


def add_cap(F, hid):
    """The headline row capped at CAP_N fills per (coin, episode, side) by entry time -> the fills as setting CAP_ID."""
    h = F[F["setting"] == hid].sort_values(["sym", "k", "sd", "t_in", "rung"], kind="stable")
    cnt = h.groupby(["sym", "k", "sd"]).cumcount()
    h = h[cnt < CAP_N].copy()
    h["setting"] = CAP_ID
    return h


def joint_frame(F3, V2, hid):
    """All fills of the compared rows in one frame: burst rows (setting 1..12) and 0 (v2 reproduced; not used), the cap row, the stored v2 rows (+OFF), the base deep fills. Columns sym, k, setting, usd, t_in, d, how."""
    cols = ["sym", "k", "setting", "usd", "t_in", "how", "d", "sd", "rung"]
    a = F3[F3["setting"] > 0].rename(columns={"depth": "d"})[cols]
    b = V2[["sym", "k", "setting", "usd", "t_in", "how", "d_sig", "sd", "rung"]].rename(columns={"d_sig": "d"}).copy()
    b["setting"] = b["setting"] + OFF
    deep = b[(b["setting"] == V2_BASE) & (b["d"] >= DEEP)].copy()
    deep["setting"] = BASE_DEEP
    cap = add_cap(F3, hid).rename(columns={"depth": "d"})[cols]
    return pd.concat([a, b, deep, cap], ignore_index=True)


class Coin:
    """The episode-by-setting matrices of one coin."""

    def __init__(self, g):
        self.ks = sorted(set(g.index.get_level_values(0)))
        self.kix = {k: i for i, k in enumerate(self.ks)}
        self.E = len(self.ks)
        self.N, self.U = {}, {}
        for (k, s), r in g.iterrows():
            if s not in self.N:
                self.N[s] = np.zeros(self.E, int)
                self.U[s] = np.zeros(self.E)
            self.N[s][self.kix[k]] = int(r["n"])
            self.U[s][self.kix[k]] = float(r["usd"])

    def n(self, s):
        return self.N.get(s, np.zeros(self.E, int))

    def u(self, s):
        return self.U.get(s, np.zeros(self.E))


def null_rows(co, ids, rng):
    """N1: a random row of `ids` per episode (the episodes where any row of `ids` filled), N_DRAWS draws. A draw counts ONLY when it fills (at least one fill in the rows drawn): an empty draw is 0 $ and is not a draw of the
    strategy (the verifier's finding on the v2 null: on a coin whose base lost money an empty draw counted as a beat). -> (p5, p50, p95 of the coin's total $ over the filling draws, the share of empty draws); NaNs when no draw fills."""
    if not ids:
        return (np.nan,) * 4
    P = np.vstack([co.u(s) for s in ids]).T
    Nn = np.vstack([co.n(s) for s in ids]).T
    an = Nn.sum(axis=1) > 0
    P, Nn = P[an], Nn[an]
    E = len(P)
    if E == 0:
        return (np.nan,) * 4
    idx = rng.integers(0, len(ids), (N_DRAWS, E))
    rows_ = np.arange(E)[None, :]
    tot = P[rows_, idx].sum(axis=1)
    filled = Nn[rows_, idx].sum(axis=1) > 0
    empty = float(1.0 - filled.mean())
    if not filled.any():
        return (np.nan, np.nan, np.nan, empty)
    tot = tot[filled]
    return tuple(float(np.percentile(tot, q)) for q in (5, 50, 95)) + (empty,)


def null_depth(fills, pool, rng):
    """N2: the fills of a row (usd, depth) against random fills of the coin's always-armed ladder (pool: usd, depth) at the same depth bucket. -> (matched n, observed $, p5, p50, p95, unmatched n)."""
    if not len(fills):
        return 0, 0.0, np.nan, np.nan, np.nan, 0
    fb = bucket_of(fills["d"].to_numpy())
    pb = bucket_of(pool["d"].to_numpy()) if len(pool) else np.zeros(0)
    pu = pool["usd"].to_numpy() if len(pool) else np.zeros(0)
    fu = fills["usd"].to_numpy()
    tot = np.zeros(N_DRAWS)
    nm, obs = 0, 0.0
    for lo, hi, v in BUCKETS:
        m = fb == v
        pm = pu[pb == v]
        if not m.any() or not len(pm):
            continue
        nb = int(m.sum())
        nm += nb
        obs += float(fu[m].sum())
        for a in range(0, nb, 5000):
            b = min(nb, a + 5000)
            tot += pm[rng.integers(0, len(pm), (N_DRAWS, b - a))].sum(axis=1)
    if nm == 0:
        return 0, 0.0, np.nan, np.nan, np.nan, len(fills)
    return nm, obs, float(np.percentile(tot, 5)), float(np.percentile(tot, 50)), float(np.percentile(tot, 95)), len(fills) - nm


def per_coin_by_setting(J, hid, seed):
    """One row per (coin, setting) for the burst rows, the cap row and the stored v2 headline: counts, vs v2 / vs the base's deep fills on the same episodes, the two nulls."""
    rng = np.random.default_rng(seed)
    g = J.groupby(["sym", "k", "setting"])["usd"].agg(n="size", usd="sum")
    worst = J.groupby(["sym", "setting"])["usd"].min()
    rows = []
    for sym, gs in g.groupby(level=0):
        co = Coin(gs.droplevel(0))
        js = J[J["sym"] == sym]
        pool = js[js["setting"] == V2_CTRL_A][["usd", "d"]]
        n1_burst = null_rows(co, BURST_IDS, rng)
        n1_v2 = null_rows(co, V2_LIVE, rng)
        for s in BURST_IDS + [CAP_ID, V2_HEAD]:
            ns, us = co.n(s), co.u(s)
            if ns.sum() == 0:
                continue
            m = ns > 0
            n2, u2 = co.n(V2_HEAD), co.u(V2_HEAD)
            nb, ub = co.n(BASE_DEEP), co.u(BASE_DEEP)
            un = m | (n2 > 0)
            self_v2 = s == V2_HEAD
            r = dict(coin=sym, setting=s, episodes=int(m.sum()), fills=int(ns.sum()), usd=float(us.sum()), eps_up=int((us[m] > 1e-9).sum()), eps_down=int((us[m] < -1e-9).sum()),
                     worst_episode=float(us[m].min()), worst_fill=float(worst.get((sym, s), np.nan)),
                     v2_fills_same=(np.nan if self_v2 else int(n2[m].sum())), v2_usd_same=(np.nan if self_v2 else float(u2[m].sum())),
                     usd_union=(np.nan if self_v2 else float(us[un].sum())), v2_usd_union=(np.nan if self_v2 else float(u2[un].sum())),
                     bdeep_fills_same=int(nb[m].sum()), bdeep_usd_same=float(ub[m].sum()))
            n1 = n1_v2 if self_v2 else n1_burst
            r.update(n1_p5=n1[0], n1_p50=n1[1], n1_p95=n1[2], n1_empty_share=n1[3])
            f = js[js["setting"] == s]
            nm, obs, p5, p50, p95, nu = null_depth(f, pool, rng)
            r.update(n2_matched=nm, n2_obs=obs, n2_p5=p5, n2_p50=p50, n2_p95=p95, n2_unmatched=nu)
            rows.append(r)
    P = pd.DataFrame(rows)
    P["above_n1"] = P["usd"] > P["n1_p95"]
    P["above_n2"] = P["n2_obs"] > P["n2_p95"]
    return P


def counts_row(P, s, name, J):
    p = P[P["setting"] == s]
    r = dict(setting=s, name=name, coins_with_fills=len(p), up=int((p["usd"] > 1e-9).sum()), down=int((p["usd"] < -1e-9).sum()), fills=int(p["fills"].sum()), episodes=int(p["episodes"].sum()),
             eps_up=int(p["eps_up"].sum()), eps_down=int(p["eps_down"].sum()))
    if s != V2_HEAD:
        d = p["usd"] - p["v2_usd_same"]
        r["beat_v2_same_eps"] = f"{int((d > 0.005).sum())} / {int((d < -0.005).sum())} of {len(p)}"
        r["beat_v2_same_p"] = sign(int((d > 0.005).sum()), int((d < -0.005).sum()))[2]
        d = p["usd_union"] - p["v2_usd_union"]
        r["beat_v2_union_eps"] = f"{int((d > 0.005).sum())} / {int((d < -0.005).sum())} of {len(p)}"
        r["beat_v2_union_p"] = sign(int((d > 0.005).sum()), int((d < -0.005).sum()))[2]
        q = p[p["v2_fills_same"] > 0]
        d = q["usd"] / q["fills"] - q["v2_usd_same"] / q["v2_fills_same"]
        r["perfill_vs_v2"] = f"{int((d > 0.005).sum())} / {int((d < -0.005).sum())} of {len(q)}"
        r["perfill_vs_v2_p"] = sign(int((d > 0.005).sum()), int((d < -0.005).sum()))[2]
    q = p[p["bdeep_fills_same"] > 0]
    d = q["usd"] / q["fills"] - q["bdeep_usd_same"] / q["bdeep_fills_same"]
    r["perfill_vs_base_deep"] = f"{int((d > 0.005).sum())} / {int((d < -0.005).sum())} of {len(q)}"
    r["perfill_vs_base_deep_p"] = sign(int((d > 0.005).sum()), int((d < -0.005).sum()))[2]
    r["above_n1_p95"] = f"{int(p['above_n1'].sum())} of {int(p['n1_p95'].notna().sum())}"
    r["above_n2_p95"] = f"{int(p['above_n2'].sum())} of {int(p['n2_p95'].notna().sum())}"
    fs = J[J["setting"] == s]
    r["depth_p10_p50_p90"] = " / ".join(f"{np.nanpercentile(fs['d'], q):.0f}" for q in (10, 50, 90)) if len(fs) else ""
    r["fills_end_of_tape"] = int((fs["how"] == 3).sum())
    return r


def settings_names():
    nm = {s["id"]: s["name"] for s in wb.SETTINGS}
    nm[CAP_ID] = f"{wb.SETTINGS[wb.headline_id()]['name']} - capped at {CAP_N} fills per episode and side (by entry time)"
    nm[V2_HEAD] = "v2 headline (stored v2 fills, rule a): rungs 40/55/80 sigma, 1-s range >= 1.5 sigma"
    return nm


def counts_table(P, J):
    nm = settings_names()
    ids = BURST_IDS + [CAP_ID, V2_HEAD]
    return pd.DataFrame([counts_row(P, s, nm[s], J) for s in ids])


def headline_table(P, hid):
    """The per-coin table of the headline row (burst row `hid`)."""
    h = P[P["setting"] == hid].copy()
    h["usd_per_fill"] = h["usd"] / h["fills"]
    h["v2_usd_per_fill_same"] = h["v2_usd_same"] / h["v2_fills_same"].replace(0, np.nan)
    h["bdeep_usd_per_fill_same"] = h["bdeep_usd_same"] / h["bdeep_fills_same"].replace(0, np.nan)
    h["v3_minus_v2_same"] = h["usd"] - h["v2_usd_same"]
    h["v3_minus_v2_union"] = h["usd_union"] - h["v2_usd_union"]
    cap = P[P["setting"] == CAP_ID][["coin", "fills", "usd"]].rename(columns={"fills": "cap_fills", "usd": "cap_usd"})
    v2 = P[P["setting"] == V2_HEAD][["coin", "fills", "usd", "episodes", "n1_p95", "above_n1", "n2_obs", "n2_p95", "above_n2"]].rename(
        columns={"fills": "v2_fills_all", "usd": "v2_usd_all", "episodes": "v2_episodes", "n1_p95": "v2_n1_p95", "above_n1": "v2_above_n1", "n2_obs": "v2_n2_obs", "n2_p95": "v2_n2_p95", "above_n2": "v2_above_n2"})
    h = h.merge(cap, on="coin", how="left").merge(v2, on="coin", how="left")
    return h.sort_values(["episodes", "coin"], ascending=[False, True]).reset_index(drop=True)


def reconcile(F3, V2):
    """The burst module's setting 0 (v2 headline rebuilt on the new kernel) against the stored v2 fills (setting 4), after the same episode prep."""
    a = F3[F3["setting"] == 0][["coin", "sd", "rung", "t_in", "net", "t_out", "usd"]].copy()
    b = V2[V2["setting"] == 4][["coin", "sd", "rung", "t_in", "net", "t_out", "usd"]].copy()
    for x in (a, b):
        x["coin"] = x["coin"].astype(int)
    x = a.merge(b, on=["coin", "sd", "rung", "t_in"], how="outer", suffixes=("_new", "_v2"), indicator=True)
    both = x[x["_merge"] == "both"]
    return pd.DataFrame([dict(item="stored v2 headline fills (setting 4, rule a)", fills=len(b)), dict(item="this run, setting 0", fills=len(a)), dict(item="matched on (coin, side, rung, entry time)", fills=len(both)),
                         dict(item="only in this run", fills=int((x["_merge"] == "left_only").sum())), dict(item="only in the stored v2 set", fills=int((x["_merge"] == "right_only").sum())),
                         dict(item="max |net bps difference| over the matched", fills=len(both), value=float((both["net_new"] - both["net_v2"]).abs().max()) if len(both) else np.nan),
                         dict(item="max |exit time difference| ms over the matched", fills=len(both), value=float((both["t_out_new"] - both["t_out_v2"]).abs().max()) if len(both) else np.nan)])


def md(df, fmt=None):
    return wa.md_table(df, fmt)


def report(kb, S, Ca, Cb, Ha, Hb, rec, Wr):
    L = ["# TK-1125 wick-only v3: rungs from the live burst, PER COIN (executor, 17.12.2026)\n",
         "Seen data 12.12.2025 - 13.11.2026, a description, nothing registered; the headline is a COUNT OF COINS, no total. Rows, families and the null definitions: `wick_burst.py`, `wick_burst_agg.py` (docstrings). "
         f"Headline row (fixed before the run): {S[wb.headline_id()]['name']}.\n",
         "Columns: `beat v2 (same eps)` = coins where the row's $ on the episodes where it traded is above / below the v2 headline's $ on those episodes, of the coins with a fill; `union` = the same over the episodes where either "
         "traded; `$ a fill vs v2 / vs base deep` = coins where the row earns more / less per fill than the v2 headline / the base's fills at d_sig >= 38 sigma on those episodes (sign-test p of at least that many wins in the same "
         "line); `above N1 / N2 p95` = coins whose total is above the 95th percentile of their own shuffle (N1 random row per episode of the family, N2 same-depth fills of the always-armed fixed ladder).\n"]
    cols = ["name", "coins_with_fills", "up", "down", "beat_v2_same_eps", "beat_v2_same_p", "beat_v2_union_eps", "perfill_vs_v2", "perfill_vs_base_deep", "perfill_vs_base_deep_p", "above_n1_p95", "above_n2_p95", "depth_p10_p50_p90", "fills_end_of_tape"]
    ren = {"coins_with_fills": "coins with a fill", "beat_v2_same_eps": "beat v2 (same eps) wins / losses", "beat_v2_same_p": "p", "beat_v2_union_eps": "beat v2 (union) w / l", "perfill_vs_v2": "$ a fill vs v2 w / l",
           "perfill_vs_base_deep": "$ a fill vs base deep w / l", "perfill_vs_base_deep_p": "p ", "above_n1_p95": "above N1 p95", "above_n2_p95": "above N2 p95", "depth_p10_p50_p90": "depth sigma p10 / p50 / p90",
           "fills_end_of_tape": "fills closed at the tape end"}
    for tag, C in (("12.12.2025 - 13.11.2026", Ca), ("the last two months 14.09 - 13.11.2026", Cb)):
        L.append(f"\n## Counts of coins per row, {tag}\n")
        c = C.reindex(columns=[x for x in cols if x in C.columns]).rename(columns=ren)
        L.append(md(c, {"p": "{:.3f}", "p ": "{:.3f}"}))
    hid = wb.headline_id()
    for tag, H in (("12.12.2025 - 13.11.2026", Ha), ("the last two months", Hb)):
        L.append(f"\n## Per coin, the headline row, {tag}\n")
        t = pd.DataFrame(dict(coin=H["coin"], episodes=H["episodes"], fills=H["fills"], usd=H["usd"].round(0), v2_fills_same=H["v2_fills_same"], v2_usd_same=H["v2_usd_same"].round(0), bdeep_fills=H["bdeep_fills_same"],
                              bdeep_usd=H["bdeep_usd_same"].round(0), cap_fills=H["cap_fills"], cap_usd=H["cap_usd"].round(0), n1_p95=H["n1_p95"].round(0), above_n1=H["above_n1"], n2_p95=H["n2_p95"].round(0), above_n2=H["above_n2"]))
        L.append(md(t))
    L.append("\n## Reconcile (setting 0 of this run against the stored v2 headline fills)\n")
    L.append(md(rec))
    L.append(f"\nWindows by status (0 ok, 1 gap, 2 short, 4 no ladder): {Wr['status'].value_counts().sort_index().to_dict()}.\n")
    with open(f"{kb}/wick-burst-report.md", "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")


def main(argv):
    attrs_path, events_path, watch_path, outd, kb, v2dir = argv[:6]
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=list(wb.FCOLS3))
    Wr = pd.DataFrame(z["W"], columns=list(wb.WCOLS3))
    assert [s["name"] for s in wb.SETTINGS] == list(z["settings"]), "the settings of the run differ from the module"
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    F["depth"] = F["sd"] * (F["centre"] - F["level"]) / F["sigma"]
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    F = wa.prep(F, EV, TX, sym_of, wo.W24_MS)
    V2 = pd.read_csv(f"{v2dir}/fills.csv.gz", usecols=["coin", "setting", "sd", "rung", "d_sig", "t_in", "t_out", "net", "usd", "how", "sym", "k"])
    V2 = V2[V2["setting"].isin([0, 2, 4] + [i - OFF for i in V2_LIVE])].copy()
    rec = reconcile(F, V2)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    hid = wb.headline_id()
    J = joint_frame(F, V2, hid)
    Ja = J
    Jb = J[J["t_in"] >= M2_START]
    Pa = per_coin_by_setting(Ja, hid, SEED)
    Pb = per_coin_by_setting(Jb, hid, SEED + 100)
    Ca, Cb = counts_table(Pa, Ja), counts_table(Pb, Jb)
    Ha, Hb = headline_table(Pa, hid), headline_table(Pb, hid)
    nm = settings_names()
    Ca.assign(period="all").to_csv(f"{kb}/counts-all.csv", index=False)
    Cb.assign(period="last 2 months").to_csv(f"{kb}/counts-last-2-months.csv", index=False)
    Ha.to_csv(f"{kb}/per-coin.csv", index=False)
    Hb.to_csv(f"{kb}/per-coin-last-2-months.csv", index=False)
    Pa.assign(setting_name=Pa["setting"].map(nm)).to_csv(f"{kb}/per-coin-by-setting.csv.gz", index=False)
    Pb.assign(setting_name=Pb["setting"].map(nm)).to_csv(f"{kb}/per-coin-by-setting-last-2-months.csv.gz", index=False)
    pd.DataFrame([dict(id=s["id"], family=s["fam"], W=s["W"], gate=s["gate"][0], rungs=str(s["mult"]), name=s["name"]) for s in wb.SETTINGS]).to_csv(f"{kb}/settings.csv", index=False)
    F.drop(columns=["ep_start"], errors="ignore").assign(setting_name=F["setting"].map(nm)).to_csv(f"{kb}/fills.csv.gz", index=False)
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False)
    report(kb, wb.SETTINGS, Ca, Cb, Ha, Hb, rec, Wr)
    print("agg done", flush=True)
