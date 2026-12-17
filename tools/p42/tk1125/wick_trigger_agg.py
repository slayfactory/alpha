"""TK-1125 wick-only v3 (the entry trigger): the tables of the `agg` stage (see `wick_trigger.py` for the rows and the two nulls). One row per COIN; no total is a headline, no average is a result: the headline is a COUNT OF COINS.
Per coin: the v3 headline row (ladder A, 1-s range jump above the coin's own prior-30-min q99), the v2 gate headline (ladder A, 1-s range >= 1.5 sigma), the always-armed control A and the stored base's deep fills (rung >= 38 sigma),
compared on the SAME episodes; the family shuffle (v2's null: a random row of the 8 rows per episode) and the timing shuffle (the armed state rolled over the selector seconds of every window), 1 000 draws each;
the same for the last two months (fills with an entry from 14.09.2026). A DRAW COUNTS ONLY WHEN IT FILLS (the verifier's rule from v2): per-coin quantiles over the draws with a fill, the
count-of-coins nulls add a coin to a draw only if that coin's draw filled.
Usage: python wick_trigger.py agg <attrs.npz> <events.npz> <watch.npz> <run dir> <kb out dir> [<v2 kb dir>]"""
import os
import sys
from math import comb

import numpy as np
import pandas as pd

import coin_fit as cf
import levers as lv
import levers_agg as lva
import wick_only as wo
import wick_only_agg as wa
import wick_trigger as wt
from coin_fit import POS

N_DRAWS = wt.N_DRAWS
SEED = wt.SEED
TOL = 0.005                                               # $: a difference below this is a tie
DEEP_SIG = {"A": 38.0, "B": 52.0}                         # the base's fills at or beyond the shallowest rung of the row (40 / 55 sigma, 5 % below): the same-depth comparison
S_ALL = wt.SETTINGS
NS = len(S_ALL)
HEADS = (("v3", wt.ID_HEAD), ("v2", wt.ID_V2_HEAD), ("ctrl", wt.ID_CONTROL_A))


def binom_two_sided(up, down):
    """Exact two-sided sign test of up vs down (ties left out), p = min(1, 2 P(X >= max)), X ~ Bin(up + down, 0.5)."""
    n = up + down
    if n == 0:
        return float("nan")
    k = max(up, down)
    return float(min(1.0, 2.0 * sum(comb(n, i) for i in range(k, n + 1)) / 2.0 ** n))


def ladder_letter(sid):
    return "B" if S_ALL[sid]["lad"] == ("live", wo.LIVE_LADDER_B) else "A"


# ---------------------------------------------------------------------------------------------- per coin, per episode
def episode_data(F):
    """{sym: (episode numbers, U (E x NS) $, NF (E x NS) fills, {'A': DU, 'B': DU} the base's $ in deep fills per episode)} from the fills frame (columns sym, k, setting, usd, d_sig)."""
    res = {}
    for sym, f in F.groupby("sym"):
        ks = np.sort(f["k"].unique())
        kix = {k: i for i, k in enumerate(ks)}
        E = len(ks)
        i = f["k"].map(kix).to_numpy()
        s = f["setting"].to_numpy().astype(int)
        u = f["usd"].to_numpy()
        U = np.zeros((E, NS))
        NF = np.zeros((E, NS), int)
        np.add.at(U, (i, s), u)
        np.add.at(NF, (i, s), 1)
        DU = {}
        for ln, thr in DEEP_SIG.items():
            m = ((f["setting"] == 0) & (f["d_sig"] >= thr)).to_numpy()
            d = np.zeros(E)
            np.add.at(d, i[m], u[m])
            DU[ln] = d
        res[sym] = (ks, U, NF, DU)
    return res


def pct(a):
    """p5 / p50 / p95 of the draws; NaN when there is no draw."""
    if len(a) == 0:
        return float("nan"), float("nan"), float("nan")
    return float(np.percentile(a, 5)), float(np.percentile(a, 50)), float(np.percentile(a, 95))


def filled_stats(tot, nfill, obs):
    """The null of one coin from its draws: quantiles of $ over the draws that FILLED only, the share of draws that filled, the share of filled draws with $ >= the observed."""
    f = np.asarray(nfill) > 0
    p5, p50, p95 = pct(np.asarray(tot)[f])
    return p5, p50, p95, float(f.mean()), (float((np.asarray(tot)[f] >= obs - 1e-9).mean()) if f.any() else float("nan"))


def count_null(draws, base):
    """Counts of coins per draw: draws = [(tot (N,), nfill (N,)) per coin], base = the coins' base $. A coin is added to a draw ONLY WHEN that draw filled -> (coins up (N,), coins above the base (N,))."""
    up = np.zeros(N_DRAWS, int)
    beat = np.zeros(N_DRAWS, int)
    for (tot, nf), b in zip(draws, base):
        f = np.asarray(nf) > 0
        up += (f & (np.asarray(tot) > TOL))
        beat += (f & (np.asarray(tot) > b + TOL))
    return up, beat


def coin_table(res, timing, period):
    """The per-coin table of one period -> (table, {(tag, kind): (draws per coin with observed fills, base $ of those coins)} for the count-of-coins nulls)."""
    rows = []
    cn = {}
    for j, sym in enumerate(sorted(res)):
        ks, U, NF, DU = res[sym]
        E = len(ks)
        r = dict(coin=sym, episodes_any=E, episodes_base=int((NF[:, 0] > 0).sum()), base_fills=int(NF[:, 0].sum()), base_usd=float(U[:, 0].sum()), base_deep_usd=float(DU["A"].sum()))
        for tag, sid in HEADS:
            u = U[:, sid]
            m = NF[:, sid] > 0
            r.update({f"{tag}_eps": int(m.sum()), f"{tag}_fills": int(NF[:, sid].sum()), f"{tag}_usd": float(u.sum()), f"{tag}_eps_up": int((u > TOL).sum()), f"{tag}_eps_down": int((u < -TOL).sum()),
                      f"{tag}_worst_episode": float(u[m].min()) if m.any() else np.nan})
        E3, E2 = NF[:, wt.ID_HEAD] > 0, NF[:, wt.ID_V2_HEAD] > 0
        Eu = E3 | E2
        for nm, m in (("v3eps", E3), ("v2eps", E2), ("union", Eu)):
            r[f"v3_on_{nm}"] = float(U[m, wt.ID_HEAD].sum())
            r[f"v2_on_{nm}"] = float(U[m, wt.ID_V2_HEAD].sum())
            r[f"ctrl_on_{nm}"] = float(U[m, wt.ID_CONTROL_A].sum())
            r[f"deep_on_{nm}"] = float(DU["A"][m].sum())
        rng = np.random.default_rng([SEED, period, j])
        for tag, ids in (("v3", wt.TRIG_IDS), ("v2", wt.V2_GATE_IDS)):
            Pm, Nm = U[:, list(ids)], NF[:, list(ids)]
            idx = rng.integers(0, len(ids), (N_DRAWS, E))
            rr = np.arange(E)[None, :]
            tot, nf = Pm[rr, idx].sum(axis=1), Nm[rr, idx].sum(axis=1)
            p5, p50, p95, fs, sh = filled_stats(tot, nf, r[f"{tag}_usd"])
            r.update({f"{tag}_fam_p5": p5, f"{tag}_fam_p50": p50, f"{tag}_fam_p95": p95, f"{tag}_fam_fill_share": fs, f"{tag}_fam_share_ge": sh})
            if r[f"{tag}_fills"] > 0:
                cn.setdefault((tag, "fam"), ([], []))
                cn[(tag, "fam")][0].append((tot, nf))
                cn[(tag, "fam")][1].append(r["base_usd"])
        for tag, sid in (("v3", wt.ID_HEAD), ("v2", wt.ID_V2_HEAD)):
            a = timing.get((sym, sid))
            if a is None:
                a = (np.zeros(N_DRAWS), np.zeros(N_DRAWS))
            p5, p50, p95, fs, sh = filled_stats(a[0], a[1], r[f"{tag}_usd"])
            r.update({f"{tag}_tim_p5": p5, f"{tag}_tim_p50": p50, f"{tag}_tim_p95": p95, f"{tag}_tim_fill_share": fs, f"{tag}_tim_share_ge": sh})
            if r[f"{tag}_fills"] > 0:
                cn.setdefault((tag, "tim"), ([], []))
                cn[(tag, "tim")][0].append(a)
                cn[(tag, "tim")][1].append(r["base_usd"])
        rows.append(r)
    T = pd.DataFrame(rows)
    return T.sort_values(["v3_eps", "coin"], ascending=[False, True]).reset_index(drop=True), cn


def cmp(a, b):
    d = np.asarray(a) - np.asarray(b)
    up, dn = int((d > TOL).sum()), int((d < -TOL).sum())
    return up, dn, len(d) - up - dn, binom_two_sided(up, dn)


def head_counts(T, cn):
    """The headline counts of one period: for the v3 and the v2 head row and the control: coins with fills, up, down, beat the coin's own base, above the family / timing p95 of the FILLED draws, and the count-of-coins nulls
    (a coin is added to a draw only when its draw filled); then the v3 row against the others on the same episodes."""
    rows = []
    for tag, nm in (("v3", "v3 headline: ladder A, 1-s range jump above the coin's own q99"), ("v2", "v2 gate headline: ladder A, 1-s range >= 1.5 sigma"), ("ctrl", "control: ladder A always armed")):
        h = T[T[f"{tag}_fills"] > 0]
        r = dict(row=nm, coins_with_fills=len(h), up=int((h[f"{tag}_usd"] > TOL).sum()), down=int((h[f"{tag}_usd"] < -TOL).sum()), beat_base=int((h[f"{tag}_usd"] > h["base_usd"] + TOL).sum()))
        if tag != "ctrl":
            for nl in ("fam", "tim"):
                r[f"above_{nl}_p95"] = int((h[f"{tag}_usd"] > h[f"{tag}_{nl}_p95"] + 1e-9).sum())
                r[f"below_{nl}_p5"] = int((h[f"{tag}_usd"] < h[f"{tag}_{nl}_p5"] - 1e-9).sum())
                r[f"never_fills_{nl}"] = int(h[f"{tag}_{nl}_p95"].isna().sum())
                r[f"mean_fill_share_{nl}"] = float(h[f"{tag}_{nl}_fill_share"].mean())
                r[f"mean_share_ge_{nl}"] = float(h[f"{tag}_{nl}_share_ge"].mean())
                if (tag, nl) in cn:
                    up, bt = count_null(*cn[(tag, nl)])
                    for nmk, obs, a in (("up", r["up"], up), ("beat_base", r["beat_base"], bt)):
                        p5, p50, p95 = pct(a)
                        r[f"{nmk}_null_{nl}_p5_p50_p95"] = f"{p5:.0f} / {p50:.0f} / {p95:.0f}"
                        r[f"{nmk}_null_{nl}_draws_ge"] = int((a >= obs).sum())
        rows.append(r)
    C = pd.DataFrame(rows)
    comp = []
    both = T[(T["v3_fills"] > 0) | (T["v2_fills"] > 0)]
    h3 = T[T["v3_fills"] > 0]
    for nm, d, a, b in (("v3 vs v2 gate head, on the union of their episodes", both, "v3_on_union", "v2_on_union"),
                        ("v3 vs v2 gate head, on v3's episodes", h3, "v3_on_v3eps", "v2_on_v3eps"),
                        ("v3 vs control A always armed, on v3's episodes", h3, "v3_on_v3eps", "ctrl_on_v3eps"),
                        ("v3 vs control A always armed, on the union", both, "v3_on_union", "ctrl_on_union"),
                        ("v3 vs the base's deep fills (>= 38 sigma), on v3's episodes", h3, "v3_on_v3eps", "deep_on_v3eps"),
                        ("v3 vs the base's deep fills (>= 38 sigma), on the union", both, "v3_on_union", "deep_on_union"),
                        ("v2 gate head vs control A always armed, on v2's episodes", T[T["v2_fills"] > 0], "v2_on_v2eps", "ctrl_on_v2eps"),
                        ("v2 gate head vs the base's deep fills (>= 38 sigma), on v2's episodes", T[T["v2_fills"] > 0], "v2_on_v2eps", "deep_on_v2eps")):
        up, dn, eq, p = cmp(d[a], d[b])
        comp.append(dict(comparison=nm, coins=len(d), above=up, below=dn, equal=eq, p_two_sided=p))
    return C, pd.DataFrame(comp)


def row_table(res, S_meta):
    """One row per setting, counts only (coins with fills / up / down, fills, episodes up / down) and the row against the v2 head, the control of its ladder and the base's same-depth fills on the row's own episodes."""
    rows = []
    for st in S_meta:
        sid = st["id"]
        ln = ladder_letter(sid)
        cid = wt.ID_CONTROL_B if ln == "B" else wt.ID_CONTROL_A
        cu, fl, eu, ed, ec = [], 0, 0, 0, 0
        a_v2, b_v2, a_c, b_c, a_d, b_d = [], [], [], [], [], []
        for sym, (ks, U, NF, DU) in res.items():
            m = NF[:, sid] > 0
            if not m.any():
                continue
            cu.append(U[m, sid].sum())
            fl += int(NF[:, sid].sum())
            ec += int(m.sum())
            eu += int((U[:, sid] > TOL).sum())
            ed += int((U[:, sid] < -TOL).sum())
            a_v2.append(U[m, sid].sum()); b_v2.append(U[m, wt.ID_V2_HEAD].sum())
            a_c.append(U[m, sid].sum()); b_c.append(U[m, cid].sum())
            a_d.append(U[m, sid].sum()); b_d.append(DU[ln][m].sum())
        cu = np.array(cu)
        r = dict(id=sid, family=st["fam"], setting=st["name"], coins_with_fills=len(cu), coins_up=int((cu > TOL).sum()), coins_down=int((cu < -TOL).sum()), fills=fl, episodes=ec, eps_up=eu, eps_down=ed)
        for nm, a, b in (("v2head", a_v2, b_v2), ("control", a_c, b_c), ("basedeep", a_d, b_d)):
            if len(a):
                up, dn, eq, p = cmp(a, b)
            else:
                up = dn = eq = 0
                p = np.nan
            r.update({f"vs_{nm}_above": up, f"vs_{nm}_below": dn, f"vs_{nm}_p": p})
        rows.append(r)
    return pd.DataFrame(rows)


def window_stats(Wr):
    """Armed share of the selector seconds per setting (windows that ran with a selector second): the share of windows with at least one armed second, the median / p90 share inside a window."""
    w = Wr[(Wr["status"] == 0) & (Wr["n_sel"] > 0)]
    rows = []
    for st in S_ALL:
        a = w[f"arm_{st['id']}"].to_numpy()
        sh = a / w["n_sel"].to_numpy()
        rows.append(dict(id=st["id"], setting=st["name"], windows=len(w), windows_armed=int((a > 0).sum()), share_median=float(np.median(sh)), share_p90=float(np.percentile(sh, 90)), share_mean=float(sh.mean())))
    return pd.DataFrame(rows)


def reconcile_v2(F, v2dir):
    """The v2 rows (controls and moving gates) of this run against the stored v2 fills (same name, key coin / side / rung / entry time)."""
    z = pd.read_csv(f"{v2dir}/fills.csv.gz", usecols=["coin", "sd", "rung", "t_in", "net", "t_out", "setting_name"])
    rows = []
    for st in S_ALL:
        if st["v2_id"] < 1:
            continue
        a = F[F["setting"] == st["id"]][["coin", "sd", "rung", "t_in", "net", "t_out"]].copy()
        b = z[z["setting_name"] == st["name"]][["coin", "sd", "rung", "t_in", "net", "t_out"]]
        key = ["coin", "sd", "rung", "t_in"]
        x = a.merge(b, on=key, how="outer", suffixes=("_v3run", "_v2"), indicator=True)
        both = x[x["_merge"] == "both"]
        rows.append(dict(id=st["id"], setting=st["name"][:90], fills_this_run=len(a), fills_v2=len(b), matched=len(both), only_this_run=int((x["_merge"] == "left_only").sum()), only_v2=int((x["_merge"] == "right_only").sum()),
                         max_abs_net_bps=float((both["net_v3run"] - both["net_v2"]).abs().max()) if len(both) else np.nan, max_abs_exit_ms=float((both["t_out_v3run"] - both["t_out_v2"]).abs().max()) if len(both) else np.nan))
    return pd.DataFrame(rows)


def prep_F(z, df, sym_of):
    F = pd.DataFrame(z["F"], columns=list(wo.FCOLS))
    F["coin"] = F["coin"].astype(int)
    F["setting"] = F["setting"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    evs = df.copy()
    evs["tk"] = (evs["minute"].astype(np.int64) + 1) * 60_000
    EV = {s: np.sort(g["tk"].to_numpy().astype(np.int64)) for s, g in evs.groupby("sym")}
    TX = {s: np.sort(g["tx_ms"].to_numpy().astype(np.int64)) for s, g in df.groupby("sym")}
    n0 = len(F)
    F = wa.prep(F, EV, TX, sym_of, wo.W24_MS)
    return F, n0 - len(F)


def timing_dict(z, key, nkey):
    out = {}
    if "null_sym" not in z.files:
        return out
    for s, sid, a, n in zip(z["null_sym"], z["null_sid"], z[key], z[nkey]):
        out[(str(s), int(sid))] = (a, n)
    return out


def md(df, fmt=None):
    return wa.md_table(df, fmt)


def main(argv):
    attrs_path, events_path, watch_path, outd, kb = argv[:5]
    v2dir = argv[5] if len(argv) > 5 else None
    os.makedirs(kb, exist_ok=True)
    M0, asyms, df, rank, widx = lv.build_ctx(attrs_path, events_path, watch_path)
    sym_of = {int(i): str(s) for i, s in enumerate(asyms)}
    z = np.load(f"{outd}/run.npz", allow_pickle=True)
    assert [s["name"] for s in S_ALL] == list(z["settings"]), "the settings of the run differ from the module"
    Wr = pd.DataFrame(z["W"], columns=list(wt.WCOLS3))
    F, dropped = prep_F(z, df, sym_of)
    print(f"fills {len(F)} (without an episode, dropped: {dropped}), draws {N_DRAWS}", flush=True)
    rec = wa.reconcile(F, outd, Wr)
    rec.to_csv(f"{kb}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    if v2dir and os.path.exists(f"{v2dir}/fills.csv.gz"):
        rec2 = reconcile_v2(F, v2dir)
        rec2.to_csv(f"{kb}/reconcile-v2-rows.csv", index=False)
        print(rec2.drop(columns=["setting"]).to_string(), flush=True)
    else:
        rec2 = None
    out = {}
    for pi, (period, Fp, key, nkey) in enumerate((("all", F, "null_all", "null_n_all"), ("last 2 months", F[F["t_in"] >= wt.M2_START], "null_m2", "null_n_m2"))):
        res = episode_data(Fp)
        timing = timing_dict(z, key, nkey)
        T, cn = coin_table(res, timing, pi)
        C, K = head_counts(T, cn)
        R = row_table(res, S_ALL)
        tag = "all" if pi == 0 else "last-2-months"
        T.to_csv(f"{kb}/per-coin{'' if pi == 0 else '-last-2-months'}.csv", index=False)
        C.assign(period=period).to_csv(f"{kb}/counts-head-rows-{tag}.csv", index=False)
        K.assign(period=period).to_csv(f"{kb}/counts-vs-others-{tag}.csv", index=False)
        R.assign(period=period).to_csv(f"{kb}/settings-{tag}.csv", index=False)
        out[period] = (T, C, K, R)
    ws = window_stats(Wr)
    ws.to_csv(f"{kb}/armed-share.csv", index=False)
    F.drop(columns=["ep_start"], errors="ignore").assign(setting_name=F["setting"].map(lambda i: S_ALL[i]["name"])).to_csv(f"{kb}/fills.csv.gz", index=False)
    Wr.to_csv(f"{kb}/windows.csv.gz", index=False)
    write_report(kb, out, ws, rec, rec2, Wr, dropped)
    print("agg done", flush=True)


def _fd(n, u):
    return f"{int(n)}, {u:.0f}"


def per_coin_md(T):
    rows = []
    for _, r in T.iterrows():
        rows.append({"coin": r["coin"], "episodes": int(r["episodes_any"]), "base: fills, $": _fd(r["base_fills"], r["base_usd"]),
                     "v3: fills, $": "" if r["v3_fills"] == 0 else _fd(r["v3_fills"], r["v3_usd"]),
                     "v3 timing null p5 / p95 (share of draws that filled)": "" if r["v3_fills"] == 0 else f"{r['v3_tim_p5']:.0f} / {r['v3_tim_p95']:.0f} ({r['v3_tim_fill_share']:.2f})",
                     "v2 gate: fills, $": "" if r["v2_fills"] == 0 else _fd(r["v2_fills"], r["v2_usd"]),
                     "v2 timing null p5 / p95 (share of draws that filled)": "" if r["v2_fills"] == 0 else f"{r['v2_tim_p5']:.0f} / {r['v2_tim_p95']:.0f} ({r['v2_tim_fill_share']:.2f})",
                     "control A: fills, $": "" if r["ctrl_fills"] == 0 else _fd(r["ctrl_fills"], r["ctrl_usd"]),
                     "on v3's episodes: v3 / v2 / control / base-deep $": "" if r["v3_fills"] == 0 else f"{r['v3_on_v3eps']:.0f} / {r['v2_on_v3eps']:.0f} / {r['ctrl_on_v3eps']:.0f} / {r['deep_on_v3eps']:.0f}"})
    return md(pd.DataFrame(rows))


def write_report(kb, out, ws, rec, rec2, Wr, dropped):
    L = ["# TK-1125 wick-only v3: the entry trigger (arm the rungs when the coin's move starts, pull when it fades), PER COIN (executor, 17.12.2026)\n",
         "Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. The headline is a COUNT OF COINS, no total and no average. Same windows, selector, frozen variant, 500 $ a position, fees 1.4 / 3.5 bps, latency 4 ms as v2 rule a "
         "(live centre target, no time-out). Rows, trigger and nulls: `tools/p42/tk1125/wick_trigger.py`. Headline row fixed before the run: ladder A (40 / 55 / 80 sigma), 1-s range jump above the coin's own prior-30-min q99; 8 trigger rows in all.\n"]
    for period, (T, C, K, R) in out.items():
        L.append(f"\n## Counts of coins, {'12.12.2025 - 13.11.2026' if period == 'all' else '14.09 - 13.11.2026'}\n")
        L.append(md(C, {f"mean_{k}_{nl}": "{:.3f}" for k in ("share_ge", "fill_share") for nl in ("fam", "tim")}))
        L.append("\nThe v3 headline against the others, per coin, on the same episodes (above = coins where v3 earns more; ties within 0.005 $):\n")
        L.append(md(K, {"p_two_sided": "{:.4f}"}))
        L.append("\nEvery row, counts of coins (the row against the v2 head, the always-armed control of its ladder and the base's same-depth fills, on the row's own episodes):\n")
        t = R.drop(columns=["family"]).copy()
        t["setting"] = t["setting"].str.replace("[a] ", "", regex=False).str.slice(0, 110)
        L.append(md(t, {c: "{:.3f}" for c in t.columns if c.endswith("_p")}))
    L.append("\n## Armed share of the selector seconds, windows that ran\n")
    L.append(md(ws.assign(setting=ws["setting"].str.replace("[a] ", "", regex=False).str.slice(0, 110)), {"share_median": "{:.3f}", "share_p90": "{:.3f}", "share_mean": "{:.3f}"}))
    for period, (T, C, K, R) in out.items():
        L.append(f"\n## Per coin, {period}\n")
        L.append(per_coin_md(T))
    L.append("\n## Reconcile\n")
    L.append(md(rec, {"usd": "{:.4f}"}))
    if rec2 is not None:
        L.append("\nThe v2 rows of this run against the stored v2 fills:\n")
        L.append(md(rec2.drop(columns=["setting"]), {"max_abs_net_bps": "{:.6f}"}))
    L.append(f"\nFills without an episode (dropped from the per-episode tables): {dropped}. Windows by status (0 ok, 1 gap, 2 short, 4 no ladder): {Wr['status'].value_counts().sort_index().to_dict()}.\n")
    with open(f"{kb}/wick-trigger-report.md", "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")
