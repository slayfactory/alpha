"""TK-965 report per PS-1251 §8 / §8a / §9 (+ PS-1253 §6 for the RL arms) from the `alpha pump runs` outputs.

Usage (srv): python3 tk965_report.py <B dir with runs.csv, trades_*.csv> [--rl <dir with rl_RLA.csv / rl_RLC.csv> ...]
             --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 > report.md
Money: $ per the $1,500 unit (margin $500 × 3); % = of the $500 margin. Verdict rules are applied mechanically; the critic
reads the result before any word «works» / «does not work».
"""
import argparse
import glob
import os

import numpy as np
import pandas as pd

H = 3600 * 10**9
KIND = {1: "take", 2: "stop", 3: "trail", 4: "timeout", 5: "liq"}
RNG = np.random.default_rng(965)
NB = 10_000


def ns(s):
    return int(pd.Timestamp(s, tz="UTC").value)


def boot_lo(vals, groups):
    """5th percentile of the mean / sum over block resamples (blocks = groups)."""
    df = pd.DataFrame({"v": vals, "g": groups}).groupby("g")["v"].agg(["sum", "count"])
    s, c = df["sum"].to_numpy(), df["count"].to_numpy()
    k = len(s)
    idx = RNG.integers(0, k, size=(NB, k))
    return s[idx].sum(1), c[idx].sum(1)


def stream_stats(tr, w0, w1):
    """Immortal-stream metrics (§8): trades ordered by exit time."""
    tr = tr.sort_values("t_out")
    out = {"trades": len(tr)}
    if tr.empty:
        return out
    net = tr["net"].to_numpy()
    kind = tr["kind"].to_numpy()
    win = net > 0
    stop = kind == 2
    liq = kind == 5
    small = (net < 0) & ~stop & ~liq
    out.update(
        sum=net.sum(),
        wr=win.mean() * 100,
        wins=f"{win.sum()} · {net[win].sum():+.0f}",
        stops=f"{stop.sum()} · {net[stop].sum():+.0f}",
        small_minus=f"{small.sum()} · {net[small].sum():+.0f}",
        liqs=f"{liq.sum()} · {net[liq].sum():+.0f}",
        rr=(net[win].mean() / -net[net < 0].mean()) if win.any() and (net < 0).any() else np.nan,
    )

    def run_max(m):
        best = cur = 0
        for x in m:
            cur = cur + 1 if x else 0
            best = max(best, cur)
        return best

    out["max_stops_row"] = run_max(stop)
    out["max_minus_row"] = run_max(net < 0)
    hrs = ((tr["t_out"].to_numpy() - w0) // H).clip(0, (w1 - w0) // H)
    hourly = np.bincount(hrs, weights=net, minlength=(w1 - w0) // H + 1)
    sd = hourly.std()
    out["sharpe"] = hourly.mean() / sd * np.sqrt(24 * 365) if sd > 0 else np.nan
    eq = np.cumsum(net)
    t = tr["t_out"].to_numpy()
    hi, t_hi, gap = 0.0, w0, 0
    for e, tt in zip(eq, t):
        if e > hi:
            gap = max(gap, tt - t_hi)
            hi, t_hi = e, tt
    gap = max(gap, w1 - t_hi)
    out["rehigh_h"] = gap / H
    dd = (np.maximum.accumulate(np.r_[0, eq]) - np.r_[0, eq]).max()
    out["max_dd"] = f"{dd:.0f} ({dd / 5:.0f} %)"
    s, c = boot_lo(hourly, np.arange(len(hourly)))
    out["boot_lo"] = np.percentile(s, 5)
    top3 = np.sort(net)[::-1][:3].sum()
    out["sum_wo_top3"] = net.sum() - top3
    for side, name in [(1, "long"), (-1, "short")]:
        m = tr["side"].to_numpy() == side
        out[f"{name}"] = f"{m.sum()} · {net[m].sum():+.0f} · WR {(net[m] > 0).mean() * 100 if m.any() else 0:.0f} %"
    return out


def thirds_of(tr, w0, w1):
    b = [w0 + (w1 - w0) // 3, w0 + 2 * (w1 - w0) // 3]
    t = tr["t_out"].to_numpy()
    k = np.where(t < b[0], 0, np.where(t < b[1], 1, 2))
    return [tr["net"].to_numpy()[k == i].sum() for i in range(3)]


def runs_block(r, w1):
    alive_h = (w1 - r["start_ns"]) / H
    died = r["first_death_ns"] < 2**62
    return {
        "runs": len(r),
        "mean $": r["pnl"].mean(),
        "$/h alive": (r["pnl"] / alive_h).mean(),
        "positive %": (r["pnl"] > 0).mean() * 100,
        "lives (mean)": r["lives"].mean(),
        "died %": died.mean() * 100,
        "h to 1st death (died)": ((r["first_death_ns"] - r["start_ns"])[died] / H).mean() if died.any() else np.nan,
        "0-trade runs": int((r["trades"] == 0).sum()),
        "max dd $ (mean)": r["max_dd"].mean(),
    }


def verdict(name, by_start, base, rnd_means, stream_tr, plac_by_start, w0, w1):
    """PS-1251 §9 on a per-start P&L series (mean over seeds for RL)."""
    m = by_start.mean()
    pos = (by_start > 0).mean() * 100
    st = stream_stats(stream_tr, w0, w1)
    th = thirds_of(stream_tr, w0, w1) if len(stream_tr) else [0, 0, 0]
    p50, p95 = np.percentile(rnd_means, 50), np.percentile(rnd_means, 95)
    d = (by_start - plac_by_start.reindex(by_start.index)).dropna()
    blk = ((d.index.to_numpy() - d.index.min()) // (4 * H)).astype(int)
    s, c = boot_lo(d.to_numpy(), blk)
    lo4 = np.percentile(s / c, 5)
    cond = [
        ("1 mean run $ > 0 and positive > 50 %", m > 0 and pos > 50, f"{m:+.1f} $, {pos:.0f} %"),
        ("2 stream 90 % 1-h block bootstrap lower > 0", st.get("boot_lo", -1) > 0, f"{st.get('boot_lo', np.nan):+.0f} $"),
        (
            "3 > RND p95, LONG, MOM, MR",
            m > p95 and all(m > base.get(k, np.inf) for k in ("LONG", "MOM", "MR")),
            f"RND p95 {p95:+.1f}, LONG {base.get('LONG', np.nan):+.1f}, MOM {base.get('MOM', np.nan):+.1f}, MR {base.get('MR', np.nan):+.1f}",
        ),
        ("4 minus PLACEBO, 4-h block bootstrap lower > 0", lo4 > 0, f"mean {d.mean():+.1f}, lower {lo4:+.1f}"),
        ("5 stream without top-3 trades > 0", st.get("sum_wo_top3", -1) > 0, f"{st.get('sum_wo_top3', np.nan):+.0f} $"),
        ("6 stream > 0 in ≥ 2 of 3 thirds", sum(x > 0 for x in th) >= 2, " / ".join(f"{x:+.0f}" for x in th)),
    ]
    works = all(c[1] for c in cond)
    fails = m <= 0 or m <= p50
    v = "WORKS" if works else ("DOES NOT WORK" if fails else "UNCLEAR")
    lines = [f"### Verdict {name}: **{v}** (RND p50 {p50:+.1f})", "", "| condition | pass | value |", "|---|---|---|"]
    lines += [f"| {a} | {'yes' if b else 'no'} | {c} |" for a, b, c in cond]
    return "\n".join(lines), st, th


def table(rows, cols=None):
    df = pd.DataFrame(rows).T
    if cols:
        df = df[cols]
    return df.to_markdown(floatfmt=".2f")


def capture(r_by, hold_by):
    j = pd.concat([r_by, hold_by], axis=1, keys=["m", "h"]).dropna()
    j = j[j["h"].abs() > 1e-9]
    cap = j["m"] / j["h"]
    return {
        "beats HOLD %": (j["m"] > j["h"]).mean() * 100,
        "captured p10": cap.quantile(0.1),
        "captured p50": cap.quantile(0.5),
        "captured p90": cap.quantile(0.9),
        "Σ model / Σ HOLD": j["m"].sum() / j["h"].sum(),
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("bdir")
    ap.add_argument("--rl", nargs="*", default=[])
    ap.add_argument("--w0", required=True)
    ap.add_argument("--w1", required=True)
    a = ap.parse_args()
    w0, w1 = ns(a.w0), ns(a.w1)
    R = pd.read_csv(os.path.join(a.bdir, "runs.csv"))
    hold = R[R.variant == "HOLD"].set_index("start_ns")
    out = ["# TK-965 FIGHT report (PS-1251 §8 / §8a / §9, PS-1253 §6)", ""]

    # §8a HOLD first
    arms = {}
    for v in ["B", "A", "LONG", "SHORT", "MOM", "MR", "PLACEBO"]:
        x = R[R.variant == v]
        if len(x):
            arms[v] = x.set_index("start_ns")["pnl"]
    rl_rows = {}
    for d in a.rl:
        for f in sorted(glob.glob(os.path.join(d, "rl_*.csv"))):
            df = pd.read_csv(f)
            arm = os.path.basename(f)[3:-4]
            rl_rows[arm] = (df, d)
            for v in [arm, f"{arm}-PLACEBO"]:
                x = df[df.variant == v]
                if len(x):
                    arms[v] = x.groupby("start_ns")["pnl"].mean()  # mean over seeds per start (PS-1253 §5)
    hb = hold["pnl"]
    out += ["## HOLD (headline benchmark, not a verdict gate)", "",
            f"HOLD: runs {len(hb)}, mean $ {hb.mean():+.1f}, positive {(hb > 0).mean() * 100:.0f} %, lives {hold['lives'].mean():.2f}, thirds "
            + " / ".join(f"{hold[f'third{i}'].mean():+.1f}" for i in (1, 2, 3)), ""]
    out += [table({k: capture(v, hb) for k, v in arms.items()}), ""]

    # §8 runs
    blocks = {v: runs_block(R[R.variant == v], w1) for v in ["B", "A", "LONG", "SHORT", "MOM", "MR", "PLACEBO", "HOLD"] if (R.variant == v).any()}
    for arm, (df, _) in rl_rows.items():
        for v in sorted(df.variant.unique()):
            if not v.endswith("-RND"):
                blocks[v] = runs_block(df[df.variant == v], w1)
    out += ["## Runs (roguelike, death = $300 from the life's peak)", "", table(blocks), ""]
    th = {v: {f"third{i} (mean $)": R[R.variant == v][f"third{i}"].mean() for i in (1, 2, 3)} for v in blocks if (R.variant == v).any()}
    out += ["Thirds (rise / top / rebound), mean run $ per third:", "", table(th), ""]

    # experience curve: mean run $ by 12-h start buckets
    exp = {}
    for v, s in arms.items():
        b = ((s.index.to_numpy() - w0) // (12 * H)).astype(int)
        exp[v] = s.groupby(b).mean().rename(lambda k: f"start {k * 12}-{k * 12 + 12} h")
    out += ["Experience curve, mean run $ by 12-h start bucket:", "", pd.DataFrame(exp).T.to_markdown(floatfmt="+.1f"), ""]

    # §9 verdicts
    rnd = R[R.variant == "RND"].groupby("seed")["pnl"].mean().to_numpy()
    base = {k: R[R.variant == k]["pnl"].mean() for k in ("LONG", "MOM", "MR")}
    streams = {}
    if "B" in arms:
        trB = pd.read_csv(os.path.join(a.bdir, "trades_B.csv"))
        txt, st, thB = verdict("B (LightGBM + frame)", arms["B"], base, rnd, trB, arms["PLACEBO"], w0, w1)
        out += [txt, ""]
        streams["B"] = st
        e = trB.assign(b=((trB.t_in - w0) // (12 * H)).astype(int)).groupby("b")["net"].agg(["count", "sum"])
        out += ["B stream by 12-h entry bucket: " + ", ".join(f"{k * 12}-{k * 12 + 12} h: {int(r['count'])} · {r['sum']:+.0f}" for k, r in e.iterrows()), ""]
    for arm, (df, d) in rl_rows.items():
        seeds = sorted(int(x) for x in df[df.variant == arm].seed.unique())
        # RND null for a mean over RL seeds (deviation 08.12): 1,000 draws, each = the mean over the RL seeds of one RND
        # series picked at random (seed 965) from that seed's matched series (RND seed column = RL seed × 1000 + k)
        rs = df[df.variant == f"{arm}-RND"].groupby("seed")["pnl"].mean()
        own = {s: rs[(rs.index // 1000) == s].to_numpy() for s in seeds}
        g = np.random.default_rng(965)
        rnd_a = np.array([np.mean([g.choice(own[s]) for s in seeds]) for _ in range(1000)])
        base_a = {k: df[df.variant == f"{arm}-{k}"]["pnl"].mean() for k in ("LONG", "MOM", "MR")}
        trs = [pd.read_csv(os.path.join(d, f"trades_{arm}_{s}.csv")) for s in seeds]
        tr = pd.concat(trs) if trs else pd.DataFrame()
        # stream conditions on the pooled seeds' streams, money ÷ number of seeds (mean over seeds)
        if len(tr):
            tr = tr.assign(net=tr["net"] / len(seeds))
        txt, st, _ = verdict(f"{arm} (mean over seeds {seeds})", arms[arm], base_a, rnd_a, tr, arms[f"{arm}-PLACEBO"], w0, w1)
        out += [txt, ""]
        streams[f"{arm} (mean of seeds)"] = st
        per = {f"seed {s}": {"mean run $": df[(df.variant == arm) & (df.seed == s)]["pnl"].mean(),
                             "placebo mean $": df[(df.variant == f'{arm}-PLACEBO') & (df.seed == s)]["pnl"].mean(),
                             "own RND p50": np.percentile(own[s], 50), "own RND p95": np.percentile(own[s], 95),
                             "own RND n": len(own[s])} for s in seeds}
        out += [table(per), ""]
    if streams:
        out += ["## Immortal stream (from the first start point; wins / stops / small minuses / liqs = n · $)", "", pd.DataFrame(streams).to_markdown(floatfmt=".2f"), ""]
        if "B" in arms:
            k = trB.groupby("kind")["net"].agg(["count", "sum"]).rename(index=KIND)
            out += ["B stream by exit kind: " + ", ".join(f"{i}: {int(r['count'])} · {r['sum']:+.0f}" for i, r in k.iterrows()), ""]
    if len(arms) > 1:
        out += [f"Trial count: {len(arms)} arm series in this report; PS-1253: 3 arms × 9 procedures = 27; «best of arms» is flagged.", ""]
    print("\n".join(out))


if __name__ == "__main__":
    main()
