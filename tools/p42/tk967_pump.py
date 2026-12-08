#!/usr/bin/env python3
"""TK-967: data of the page «Памп — промежуточно» (srv :8090/pump/, static /data/pages/ml/pump/) from a running TK-965 RL run.

Read-only on the run: the per-seed table comes from the TK-965 interim script itself (`tk965_interim.arm`, imported from --rpt, never
edited), at the common clock of all arms (min of the last live_stats row of every rl_/pl_ seed), exactly as the :8091 interim text.
View by PS-1265 (TK-965 amendment 13: the unit of result is one seed): seeds ranked best first by the stream's marked $ at the common
clock (session means exist only at the end of the run), every RL seed against the BEST PLACEBO seed («лучше лучшего плацебо»), the seed
mean only as a grey line; per arm the equity line of `stream_marked` (live_stats.csv, step per update round) on a 15-min grid + the clock
point, hourly-curve Sharpe and перехай (tk965_rl_report.curve_metrics), 6-h blocks of the pump ($ = change of marked equity, deaths);
HOLD (1 unit $1,500 long from the first trade at W start, fees in; the interim formula) on the same grid and blocks; a history row per call. Prices of the grid are cached in --state (the stream is
history, a point never changes).

    tk967_pump.py --run /data/tk965/<run> --stream /data/tk965/stream --seeds 966,967,968,969 --w0 2026-11-28T22:00 \
        --log <run>/stage1_rl.log,<run>/stage1_pl.log --unit tk965-<run> --title "..." --state /data/tk967/state/<run> --out /data/pages/ml/pump/data.json

Runs from a systemd timer (tk967_install.sh): Nice 19, CPUWeight 10, one core.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import time
from datetime import datetime, timezone

import numpy as np

KINDS = ["market", "limit", "stop", "take", "liquidation", "death", "funding"]
STEP = 15 * 60 * 10**9  # equity grid, ns
UNIT_USD = 1500.0
FEE = 3.15e-4


def ns_of(s):
    return int(datetime.strptime(s, "%Y-%m-%dT%H:%M").replace(tzinfo=timezone.utc).timestamp() * 1e9)


def iso(ns):
    return datetime.fromtimestamp(ns / 1e9, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def load_json(path, default):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return default


def clean(x):
    """NaN / inf -> None (strict JSON for the browser), numpy scalars -> Python."""
    if isinstance(x, dict):
        return {k: clean(v) for k, v in x.items()}
    if isinstance(x, (list, tuple)):
        return [clean(v) for v in x]
    if isinstance(x, (np.floating, float)):
        return float(x) if np.isfinite(x) else None
    if isinstance(x, np.integer):
        return int(x)
    return x


def save_json(path, obj):
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(clean(obj), f, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    os.replace(tmp, path)


def progress(logs):
    """Highest «point N/M» of each run log (the interim text reads it the same way); several logs (RL, PLACEBO) — the slowest one."""
    got = []
    for log in logs:
        best = None
        try:
            with open(log, encoding="utf-8", errors="replace") as f:
                for m in re.finditer(r"point (\d+)/(\d+)", f.read()):
                    n, tot = int(m.group(1)), int(m.group(2))
                    if best is None or n > best[0]:
                        best = (n, tot)
        except OSError:
            pass
        if best:
            got.append(best)
    return min(got) if got else None


def unit_state(unit):
    if not unit:
        return ""
    r = subprocess.run(["systemctl", "is-active", unit], capture_output=True, text=True, timeout=20)
    return r.stdout.strip()


def seed_mean(ms):
    out = {k: float(np.mean([m[k] for m in ms])) for k in ("usd", "marked", "n", "wr", "deaths", "max_loss_row", "max_stop_row")}
    for k in ("win", "stop", "forced", "small"):
        out[k] = [float(np.mean([m[k][0] for m in ms])), float(np.mean([m[k][1] for m in ms]))]
    out["kinds"] = {k: [float(np.mean([m["kinds"][k][0] for m in ms])), float(np.mean([m["kinds"][k][1] for m in ms]))] for k in KINDS}
    return out


def plain(m):
    o = {k: (float(v) if isinstance(v, (int, float, np.floating, np.integer)) else v) for k, v in m.items() if k != "kinds" and k not in ("win", "stop", "forced", "small")}
    for k in ("win", "stop", "forced", "small"):
        o[k] = [float(m[k][0]), float(m[k][1])]
    o["kinds"] = {k: [float(m["kinds"][k][0]), float(m["kinds"][k][1])] for k in KINDS}
    return o


def hour_prices(stream, hour_ns, points, pq):
    """Last trade price at or before each point inside one stream hour (NaN where the hour has no trade before the point)."""
    name = datetime.fromtimestamp(hour_ns / 1e9, timezone.utc).strftime("%Y-%m-%d-%H") + ".parquet"
    path = os.path.join(stream, name)
    if not os.path.exists(path):
        return [float("nan")] * len(points)
    tb = pq.read_table(path, columns=["ex_ns", "kind", "px_e8", "qty_e8"])
    ex = tb.column("ex_ns").to_numpy()
    ok = (tb.column("kind").to_numpy() == 2) & (tb.column("px_e8").to_numpy() > 0) & (tb.column("qty_e8").to_numpy() > 0)
    ex, px = ex[ok], tb.column("px_e8").to_numpy()[ok].astype(float)
    out = []
    for p in points:
        j = int(np.searchsorted(ex, p, side="right")) - 1  # ex_ns sorted in the stream files; rows with ex_ns <= p
        out.append(float(px[j]) if j >= 0 else float("nan"))
    return out


def grid_prices(stream, w0, clock, cache):
    """{grid ns: price e8} for the 15-min grid (w0, clock]; carried forward from the previous point where an hour has no trade yet."""
    import pyarrow.parquet as pq
    pts = list(range(w0 + STEP, clock + 1, STEP))
    todo = [p for p in pts if str(p) not in cache]
    by_hour = {}
    for p in todo:
        by_hour.setdefault(p - p % (3600 * 10**9) - (3600 * 10**9 if p % (3600 * 10**9) == 0 else 0), []).append(p)
    for h, ps in sorted(by_hour.items()):
        for p, v in zip(ps, hour_prices(stream, h, ps, pq)):
            cache[str(p)] = v
    last = float("nan")
    out = []
    for p in pts:
        v = cache.get(str(p))
        if v is None or v != v:
            v = last
        last = v
        out.append((p, v))
    return out


def hold_at(t, w0, clock, px, p0, p1):
    if t == w0:
        return 0.0
    p = p1 if t == clock else px.get(t, float("nan"))
    return UNIT_USD * (p / p0 - 1.0) - 2 * UNIT_USD * FEE if p == p and p0 == p0 else None


def at(c, ts, col):
    """Step value of a live_stats column at the times ts (0 before the first round)."""
    j = np.searchsorted(c["t_ns"], np.asarray(ts, dtype=np.int64), side="right") - 1
    return np.where(j >= 0, c[col][np.clip(j, 0, None)], 0.0)


def per_seed(run, names, w0, clock, grid, p0, p1):
    """PS-1265 view (unit of result = one seed): equity line of every arm, hourly curve metrics, 6-h blocks ($ and deaths per block)."""
    from tk965_rl_report import curve_metrics, read_cols  # noqa: E402 (from --rpt)
    LS = {n: read_cols(os.path.join(run, n, "live_stats.csv")) for n in names}
    px = {p: v for p, v in grid}
    ts = [w0] + [p for p, _ in grid if p < clock] + [clock]
    eq = {"t": [int(t // 10**6) for t in ts], "hold": [hold_at(t, w0, clock, px, p0, p1) for t in ts],
          "arms": {n: [round(float(v), 2) for v in at(LS[n], ts, "stream_marked")] for n in names}}
    H = 3600 * 10**9
    hts = list(range(w0, clock, H)) + [clock]
    curve = {}
    for n in names:
        cm = curve_metrics(at(LS[n], hts, "stream_marked")) if len(hts) > 1 else {}
        curve[n] = {"sharpe": cm.get("sharpe"), "perehai_h": cm.get("perehai"), "maxdd": cm.get("maxdd"), "hours": cm.get("hours")}
    B = 6 * H
    edges = list(range(w0, clock, B)) + [clock]
    blocks = {"t0": [int(t // 10**6) for t in edges[:-1]], "t1": [int(t // 10**6) for t in edges[1:]],
              "full": [e1 - e0 == B for e0, e1 in zip(edges[:-1], edges[1:])], "arms": {}}
    hv = [hold_at(t, w0, clock, px, p0, p1) for t in edges]
    blocks["hold"] = [None if a is None or b is None else round(b - a, 2) for a, b in zip(hv[:-1], hv[1:])]
    for n in names:
        m, d = at(LS[n], edges, "stream_marked"), at(LS[n], edges, "stream_deaths")
        blocks["arms"][n] = {"usd": [round(float(x), 2) for x in np.diff(m)], "deaths": [int(x) for x in np.diff(d)]}
    return eq, curve, blocks


def write_out(out, data):
    os.makedirs(os.path.dirname(out), exist_ok=True)
    save_json(out, data)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", required=True)
    ap.add_argument("--stream", default="/data/tk965/stream")
    ap.add_argument("--seeds", default="966,967,968,969")
    ap.add_argument("--w0", default="2026-11-28T22:00")
    ap.add_argument("--log", default="", help="run logs with «point N/M», comma-separated (progress = the slowest)")
    ap.add_argument("--unit", default="")
    ap.add_argument("--title", default="")
    ap.add_argument("--rpt", default="/data/tk965/rpt")
    ap.add_argument("--state", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    sys.path.insert(0, a.rpt)
    import tk965_interim as ti  # noqa: E402 — the TK-965 interim script itself (read-only)
    from tk965_rl_report import read_cols  # noqa: E402

    os.makedirs(a.state, exist_ok=True)
    seeds = [int(s) for s in a.seeds.split(",")]
    w0 = ns_of(a.w0)
    logs = [x for x in a.log.split(",") if x]
    clocks = []
    for pre in ("rl", "pl"):
        for s in seeds:
            f = os.path.join(a.run, f"{pre}_{s}", "live_stats.csv")
            t = read_cols(f)["t_ns"] if os.path.exists(f) and os.path.getsize(f) > 0 else []
            clocks.append(int(t[-1]) if len(t) else None)
    if None in clocks:  # the run has not started (or an arm has no update round yet): the page says so, the history is kept
        prog = progress(logs)
        data = {"title": a.title, "run": a.run, "unit": a.unit, "unit_state": unit_state(a.unit), "updated": int(time.time() * 1000),
                "waiting": True, "arms_ready": sum(c is not None for c in clocks), "arms_total": len(clocks), "seeds": seeds,
                "progress": {"done": prog[0], "total": prog[1], "pct": round(100.0 * prog[0] / prog[1], 1)} if prog else None,
                "history": load_json(os.path.join(a.state, "history.json"), [])[::-1]}
        write_out(a.out, data)
        print(f"waiting: {data['arms_ready']}/{data['arms_total']} arms have a round")
        return
    clock = min(clocks)
    R = {(pre, s): ti.arm(os.path.join(a.run, f"{pre}_{s}"), clock) for pre in ("rl", "pl") for s in seeds}
    p0, p1 = ti.first_trade_px(a.stream, w0), ti.last_trade_px(a.stream, clock)
    hold = UNIT_USD * (p1 / p0 - 1.0) - 2 * UNIT_USD * FEE
    means = {pre: seed_mean([R[(pre, s)] for s in seeds]) for pre in ("rl", "pl")}

    cache_path = os.path.join(a.state, "prices.json")
    cache = load_json(cache_path, {})
    grid = grid_prices(a.stream, w0, clock, cache)
    save_json(cache_path, cache)
    names = [f"{pre}_{s}" for pre in ("rl", "pl") for s in seeds]
    eq, curve, blocks = per_seed(a.run, names, w0, clock, grid, p0, p1)
    # PS-1265: seeds ranked best first; the interim ranking key = marked $ of the stream at the common clock (session means exist only at
    # the end of the run); the bar = the BEST PLACEBO seed by the same key
    rank = {pre: sorted(seeds, key=lambda s: -R[(pre, s)]["marked"]) for pre in ("rl", "pl")}
    best_pl = rank["pl"][0]
    bpl = R[("pl", best_pl)]["marked"]
    beat = {s: bool(R[("rl", s)]["marked"] > bpl) for s in seeds}

    prog = progress(logs)
    now = time.time()
    hist_path = os.path.join(a.state, "history.json")
    hist = load_json(hist_path, [])
    row = {"t": int(now * 1000), "done": prog[0] if prog else None, "total": prog[1] if prog else None,
           "pct": round(100.0 * prog[0] / prog[1], 1) if prog else None, "clock": int(clock // 10**6),
           "rl": round(means["rl"]["usd"], 2), "pl": round(means["pl"]["usd"], 2), "hold": round(hold, 2),
           "drl": round(means["rl"]["deaths"], 2), "dpl": round(means["pl"]["deaths"], 2),
           "brl_seed": rank["rl"][0], "brl": round(R[("rl", rank["rl"][0])]["marked"], 2), "bpl_seed": best_pl, "bpl": round(bpl, 2),
           "nbeat": sum(beat.values()), "nseeds": len(seeds), "rlm": round(means["rl"]["marked"], 2)}
    last = hist[-1] if hist else None
    if not last or (last["clock"], last["done"]) != (row["clock"], row["done"]):  # a finished / stalled run adds no copies
        hist.append(row)
        save_json(hist_path, hist)

    data = {
        "title": a.title, "run": a.run, "unit": a.unit, "unit_state": unit_state(a.unit),
        "updated": int(now * 1000), "w0": int(w0 // 10**6), "clock": int(clock // 10**6), "seeds": seeds,
        "progress": row if prog else None,
        "hold": {"usd": hold, "p0": p0 / 1e8, "p1": p1 / 1e8, "unit_usd": UNIT_USD},
        "arms": [dict(plain(R[(pre, s)]), name=f"{pre}_{s}", pre=pre, seed=s, rank=rank[pre].index(s) + 1, curve=curve[f"{pre}_{s}"],
                      beat=beat.get(s) if pre == "rl" else None) for pre in ("rl", "pl") for s in seeds],
        "rank": rank, "best_pl": best_pl, "nbeat": sum(beat.values()),
        "means": means, "kinds": KINDS, "history": hist[::-1], "equity": eq, "blocks": blocks,
    }
    write_out(a.out, data)
    print(f"ok clock {iso(clock)} best rl_{rank['rl'][0]} {R[('rl', rank['rl'][0])]['marked']:+.0f} best pl_{best_pl} {bpl:+.0f} "
          f"beat {sum(beat.values())}/{len(seeds)} hold {hold:+.0f} eq {len(eq['t'])} pts, {len(blocks['t0'])} blocks")


if __name__ == "__main__":
    main()
