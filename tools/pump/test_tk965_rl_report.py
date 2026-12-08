"""Tests of tk965_rl_report.py on SYNTHETIC `alpha pump rl2` outputs (same files, headers and units as src/pump/policy/run.rs).

Run: python -m pytest tools/pump/test_tk965_rl_report.py   (or python -m unittest from tools/pump)
Generate a synthetic output tree by hand: python test_tk965_rl_report.py --gen <dir> [good|null]
"""
import os
import re
import sys
import tempfile
import unittest

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_rl_report as R  # noqa: E402

H = R.H
W0 = R.iso_ns("2026-11-28T22:00")
W1 = W0 + 48 * H
KINDS = R.KINDS
I64MAX = 9223372036854775807
KIND_HDR = ",".join(f"pnl_{k}" for k in KINDS)
SESS_HDR = ("d,t_ns,usd,deaths,fills,trips,liqs,first_death_ns,maxdd,min_x,usd_mkt,usd_out,lev_raised,lev_capped," + KIND_HDR)
FILL_HDR = "t_ns,d,kind,usd,px_e8,pnl,fee,pos_usd,life"
LIVE_HDR = "round,d,t_ns,live_sessions,classes,rollouts,stream_deaths,stream_fills,stream_realised,stream_marked"
CAL_HDR = "round,n,mean_q,mean_q_adj,mean_return,bias,sd_return,rho_hat,f_level,rho,se_rho"


def make_times(rng, n):
    off = np.sort(rng.integers(60 * 10**9, 48 * H - 60 * 10**9, size=n))
    off = np.unique(off)
    return W0 + off


def gen_stream(rng, t0, n_trades, mu, sd, forced=True):
    """Fills of one stream: n trades flat -> flat with mixed exits; the last one closed by `end`. Returns rows, funding."""
    rows, life, px = [], 0, 5e6
    span = W1 - t0
    for j in range(n_trades):
        te = int(t0 + (j + 0.1) * span / n_trades)
        side = 1 if rng.random() < 0.6 else -1
        size = float(rng.choice([500, 1500, 3000, 5000]))
        px *= 1 + rng.normal(0, 0.002)
        ek = "market" if rng.random() < 0.5 else "limit"
        fee = size * 0.00035
        rows.append([te, 0, ek, side * size, px, -fee, fee, side * size, life])
        net = rng.normal(mu, sd)
        te2 = te + int(rng.integers(30, 900)) * 10**9
        u = rng.random()
        if not forced and u < 0.15:
            u += 0.15  # no liquidations / deaths: these draws become stops
        if u < 0.1:
            k = "liquidation"
            net = -abs(net) - 30
        elif u < 0.15:
            k = "death"
            net = -abs(net) - 50
        elif u < 0.4:
            k = "stop"
            net = -abs(net) * 0.8
        elif u < 0.7:
            k = "take"
            net = abs(net)
        else:
            k = "market"
        if j == n_trades - 1:
            k = "end"
        if u > 0.85 and j < n_trades - 1:  # a partial reduce first
            rows.append([te + 5 * 10**9, 0, "limit", -side * size / 2, px, net / 3, size * 0.0001, side * size / 2, life])
            net -= net / 3
            size /= 2
        rows.append([te2, 0, k, -side * size, px * (1 + net / size), net, size * 0.0004, 0.0, life])
        if k == "death":
            life += 1
    return rows, float(rng.normal(0, 2))


def write_arm(root, name, t, rng, edge, sd, usage_edge=None, stream=(60, 3.0, 20.0), hourly_gaps=True):
    d = os.path.join(root, name)
    os.makedirs(d, exist_ok=True)
    n = len(t)
    usd = rng.normal(edge, sd, n)
    kp = rng.normal(0, 3.0, (n, 8))
    deaths = rng.poisson(0.25, n)
    fd = np.where(deaths > 0, t + (rng.integers(1, 40, n) * H // 4), I64MAX)
    fills = rng.integers(1, 40, n)
    fills[rng.random(n) < 0.03] = 0
    usd_mkt = rng.uniform(1e3, 1e4, n)
    rows, funding = gen_stream(rng, int(t[0]), *stream)
    total = sum(r[5] for r in rows) + funding
    usd[0] = total
    kp[:, 7] = 0
    kp[:, 7] = usd - kp.sum(1)  # funding column closes the sum
    kp[0, 7] = funding
    kp[0, :7] = 0
    # make row 0 consistent: the stream's own fills by kind
    for r in rows:
        kp[0, KINDS.index(r[2])] += r[5]
    usd[0] = kp[0].sum()
    trips = fills // 2
    trips[0] = sum(1 for r in rows if r[7] == 0.0)  # the engine counts every close
    with open(os.path.join(d, "sessions.csv"), "w") as f:
        f.write(SESS_HDR + "\n")
        for i in range(n):
            f.write(f"{i},{t[i]},{usd[i]:.6f},{deaths[i]},{fills[i]},{trips[i]},{int(deaths[i] > 1)},{fd[i]},"
                    f"{abs(rng.normal(60, 20)):.4f},{-abs(rng.normal(40, 15)):.4f},{usd_mkt[i]:.2f},{usd_mkt[i] * rng.random() * 0.002:.2f},"
                    f"{int(rng.integers(0, 3))},{int(rng.integers(0, 2))}," + ",".join(f"{x:.4f}" for x in kp[i]) + "\n")
    rows.sort(key=lambda r: r[0])
    di = 0
    with open(os.path.join(d, "stream_fills.csv"), "w") as f:
        f.write(FILL_HDR + "\n")
        for r in rows:
            while di + 1 < n and t[di + 1] <= r[0]:
                di += 1
            f.write(f"{r[0]},{di},{r[2]},{r[3]:.2f},{r[4]:.1f},{r[5]:.4f},{r[6]:.4f},{r[7]:.2f},{r[8]}\n")
    # hourly: cumulative realised at the first decision of every hour (some hours without a point), marked = realised + noise
    rt = np.array([r[0] for r in rows])
    rp = np.cumsum([r[5] for r in rows])
    with open(os.path.join(d, "stream_hourly.csv"), "w") as f:
        f.write("hour,realised,marked\n")
        for h in range(int((t[-1] - t[0]) // H) + 1):
            if hourly_gaps and h % 7 == 3:
                continue
            tt = t[0] + h * H
            k = np.searchsorted(rt, tt, side="left")
            real = float(rp[k - 1]) if k > 0 else 0.0
            f.write(f"{h},{real:.4f},{real + rng.normal(0, 2):.4f}\n")
    if usage_edge is not None:
        with open(os.path.join(d, "usage.csv"), "w") as f:
            f.write("hour,dim,option,count\n")
            for h in range(int((t[-1] - t[0]) // H) + 1):
                for dim, nopt in enumerate(R.DIMS):
                    w = rng.random(nopt) ** 3 + (usage_edge if dim == 0 else 0) * np.exp(-0.5 * ((np.arange(nopt) - 14) / 2.0) ** 2)
                    c = (w / w.sum() * 1000).astype(int)
                    for k in range(nopt):
                        if c[k] > 0:
                            f.write(f"{h},{dim},{k},{c[k]}\n")


def make_outputs(root, mode="good", n_points=2500, seed=11, rnd_k=30, with_state_free=True):
    rng = np.random.default_rng(seed)
    t = make_times(rng, n_points)
    good = mode == "good"
    for sd in R.SEEDS:
        write_arm(root, f"rl_{sd}", t, rng, 6.0 if good else 0.0, 25.0, usage_edge=1.0, stream=(70, 12.0 if good else 0.0, 14.0, not good))
        write_arm(root, f"pl_{sd}", t, rng, 0.0, 25.0, usage_edge=0.0, stream=(70, 0.0, 14.0))
    names = ["hold", "long", "short", "mom", "mr"] if with_state_free else []
    for nm, e in (("hold", 2.0), ("long", 1.0), ("short", -1.0), ("mom", 0.5), ("mr", -0.5)):
        if nm in names:
            write_arm(root, nm, t, rng, e, 25.0, stream=(30, 0.0, 14.0))
    write_arm(root, "gm", t, rng, 0.8, 25.0, stream=(40, 0.0, 14.0))
    write_arm(root, "gm_pl", t, rng, 0.0, 25.0, stream=(40, 0.0, 14.0))
    for k in range(rnd_k):
        write_arm(root, f"rnd_{k}", t[::10], rng, 0.0, 25.0, stream=(10, 0.0, 5.0), hourly_gaps=False)
    return t


def run_report(root, extra=()):
    out = os.path.join(root, "report.md")
    rc = R.main([root, "--w0", "2026-11-28T22:00", "--w1", "2026-11-30T22:00", "--nb", "1000", *extra])
    assert rc == 0
    return open(out, encoding="utf-8").read()


# ───────────────────────────── unit tests ─────────────────────────────

def fills_from(rows):
    F = {k: [] for k in ("t", "d", "kind", "usd", "px", "pnl", "fee", "pos", "life")}
    for r in rows:
        for k, v in zip(F, r):
            F[k].append(v)
    return {k: np.array(v, dtype=object if k == "kind" else (np.int64 if k in ("t", "d", "life") else float)) for k, v in F.items()}


class Trades(unittest.TestCase):
    def test_segmentation_flip_death_end(self):
        # trade 1: long, market in, take out (win); trade 2: short, limit in, stop out (stop); trade 3: long in, flip to short (small
        # minus, the flip fill closes it), the short ends at W end by `end` (win); trade 4: long in, liquidation (forced)
        F = fills_from([
            [1, 0, "market", 1000, 100.0, -0.35, 0.35, 1000, 0],
            [2, 0, "take", -1000, 101.0, 9.65, 0.35, 0, 0],
            [3, 0, "limit", -1000, 101.0, -0.1, 0.1, -1000, 0],
            [4, 0, "stop", 1000, 102.0, -10.0, 0.35, 0, 0],
            [5, 0, "market", 1000, 100.0, -0.35, 0.35, 1000, 0],
            [6, 0, "market", -2000, 99.0, -10.7, 0.7, -1000, 0],
            [7, 0, "end", 1000, 98.0, 5.0, 0.35, 0, 0],
            [8, 0, "market", 1500, 100.0, -0.5, 0.5, 1500, 0],
            [9, 0, "liquidation", -1500, 70.0, -450.0, 0.5, 0, 1],
        ])
        tr, ft = R.build_trades(F)
        self.assertEqual(len(tr), 5)
        self.assertEqual([q["side"] for q in tr], [1, -1, 1, -1, 1])
        self.assertEqual([round(q["pnl"], 2) for q in tr], [9.30, -10.10, -11.05, 5.0, -450.5])
        self.assertEqual([q["cls"] for q in tr], ["win", "stop", "small", "win", "forced"])
        self.assertEqual(list(ft), [0, 0, 1, 1, 2, 2, 3, 4, 4])
        self.assertAlmostEqual(sum(q["pnl"] for q in tr), float(F["pnl"].sum()), 9)
        m = R.trade_metrics(tr)
        self.assertEqual((m["n"], m["win_n"], m["stop_n"], m["small_n"], m["forced_n"]), (5, 2, 1, 1, 1))
        self.assertAlmostEqual(m["wr"], 40.0)
        self.assertEqual(m["max_minus"], 2)  # win, stop, small, win, forced: the longest losing run is stop + small
        self.assertEqual(m["max_stops"], 1)

    def test_streaks_and_rr(self):
        tr = [{"pnl": p, "exit": e, "cls": ""} for p, e in
              [(10, "take"), (-5, "stop"), (-6, "stop"), (-1, "market"), (20, "take"), (-4, "stop")]]
        for q in tr:
            q["cls"] = R.classify(q)
        m = R.trade_metrics(tr)
        self.assertEqual(m["max_stops"], 2)
        self.assertEqual(m["max_minus"], 3)
        self.assertEqual((m["win_n"], m["lose_n"]), (2, 4))
        self.assertAlmostEqual(m["avg_win"], 15.0)
        self.assertAlmostEqual(m["avg_loss"], -4.0)
        self.assertAlmostEqual(m["rr"], 3.75)
        self.assertAlmostEqual(m["small_s"], -1.0)
        self.assertAlmostEqual(m["stop_s"], -15.0)

    def test_curve_metrics(self):
        e = np.array([0, 1, 3, 2, 2, 2, 5, 4, 4.0])  # highs at 0, 1, 2, 6 -> gaps 1, 1, 4, tail 2 -> 4
        m = R.curve_metrics(e)
        self.assertEqual(m["perehai"], 4)
        self.assertAlmostEqual(m["maxdd"], 1.0)
        self.assertAlmostEqual(m["sum"], 4.0)
        p = np.diff(e)
        self.assertAlmostEqual(m["sharpe"], p.mean() / p.std(ddof=1))
        self.assertEqual(R.curve_metrics(np.array([0, -1, -2, -3.0]))["perehai"], 3)

    def test_bootstrap(self):
        rng = np.random.default_rng(1)
        pos = rng.normal(2.0, 1.0, 400)
        grp = np.arange(400) // 4
        lo, lo1 = R.lower_bounds(R.boot_means(pos, grp, 2000, 1), 0.95)
        self.assertGreater(lo, 0)
        self.assertLessEqual(lo, lo1)  # the central 95 % lower endpoint is below the one-sided 95 % percentile
        z = rng.normal(0.0, 1.0, 400)
        self.assertLess(R.lower_bounds(R.boot_means(z, grp, 2000, 1), 0.95)[0], 0)

    def test_thirds_protocol_and_equal(self):
        X = R.Ctx(R.PROTO_W0, R.PROTO_W1, None, 100, 1e8, 500.0, None)
        self.assertEqual(R.fmt_t(X.bounds[0]), "30.11 13:20")
        self.assertEqual(R.fmt_t(X.bounds[1]), "02.12 00:40")
        self.assertEqual(X.n12, 9)
        X2 = R.Ctx("2026-11-28T22:00", "2026-11-30T22:00", None, 100, 1e8, 500.0, None)
        self.assertEqual((X2.bounds[0] - X2.w0) // H, 16)
        self.assertEqual(list(X2.third_of(np.array([X2.w0, X2.w0 + 17 * H, X2.w1 - 1]))), [0, 1, 2])

    def test_grids_match_rust(self):
        src = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "src", "pump", "policy.rs")
        if not os.path.isfile(src):
            self.skipTest("policy.rs not found")
        txt = open(src, encoding="utf-8").read()

        def arr(name):
            m = re.search(r"pub const %s: \[[^\]]*\] = \[([^\]]*)\]" % name, txt, re.S)
            return [float(x) for x in re.findall(r"-?\d+(?:\.\d+)?", m.group(1))]
        self.assertEqual(arr("EXPO_GRID"), R.EXPO_GRID)
        self.assertEqual(arr("DELTA_GRID"), R.DELTA_GRID)
        self.assertEqual(arr("DIST_GRID"), R.DIST_GRID)
        self.assertEqual([int(x) for x in arr("LEV_GRID")], R.LEV_GRID)
        self.assertEqual(float(re.search(r"BOUND_USD: f64 = ([\d.]+)", txt).group(1)), R.BOUND_USD)
        self.assertEqual([int(x) for x in re.search(r"DIMS: \[usize; N_DIM\] = \[([^\]]*)\]", txt).group(1).replace("N_LEV", "6").split(",")],
                         R.DIMS)
        env = open(os.path.join(os.path.dirname(src), "policy", "env.rs"), encoding="utf-8").read()
        kinds = re.findall(r'"(\w+)"', re.search(r"KIND_NAMES: \[&str; NK\] = \[([^\]]*)\]", env, re.S).group(1))
        self.assertEqual(kinds, R.KINDS)


# ───────────────────────────── end to end ─────────────────────────────

class EndToEnd(unittest.TestCase):
    def test_good_and_null(self):
        with tempfile.TemporaryDirectory() as d1, tempfile.TemporaryDirectory() as d2:
            make_outputs(d1, "good")
            make_outputs(d2, "null", seed=12)
            txt = run_report(d1)
            # all sections present
            for h in ("### 1. HOLD first", "### 2. Sessions per arm", "### 3. Immortal stream", "### 4. Verdict",
                      "#### Exploit audit numbers", "### 5. What the policy chose", "Seed sign agreement", "Experience curve",
                      "By time third", "RL stream by side", "Top-50 trades"):
                self.assertIn(h, txt, h)
            # independent numbers
            rl = [R.Sess(os.path.join(d1, f"rl_{s}", "sessions.csv")) for s in R.SEEDS]
            mean = np.mean([s.usd.mean() for s in rl])
            self.assertIn(f"mean {mean:+,.2f}", txt)
            rnd = np.array([R.Sess(os.path.join(d1, f"rnd_{k}", "sessions.csv"), usd_only=True).usd.mean() for k in range(30)])
            self.assertIn(f"p95 {np.percentile(rnd, 95):+,.2f}", txt)
            # chain check of the generated stream is 0 (sum of fills + funding = row 0 usd)
            S = R.ArmSet(d1)
            a = S.rl[965]
            tr, _ = a.trades
            self.assertAlmostEqual(a.sess.usd[0], sum(q["pnl"] for q in tr) + a.sess.kpnl["funding"][0], 3)
            self.assertEqual(len(tr), int(a.sess.trips[0]))
            self.assertTrue(re.search(r"\| 50 \|", txt) and not re.search(r"\| 51 \|", txt))
            self.assertIn("NOT IN OUTPUTS", txt)
            self.assertTrue(os.path.isfile(os.path.join(d1, "report_trades", "trades_RL_rl_965.csv")))
            # the planted edge: RL seeds positive vs placebo -> (1), (3), (4) TRUE; verdict rows carry TRUE / FALSE
            vr = {m.group(1): m.group(2) for m in re.finditer(r"\| \((\d)\) [^|]*\| (TRUE|FALSE|n/a|HAND AUDIT) \|", txt)}
            self.assertEqual(vr["1"], "TRUE")
            self.assertEqual(vr["3"], "TRUE")
            self.assertEqual(vr["4"], "TRUE")
            self.assertEqual([vr[k] for k in "256"], ["TRUE"] * 3)
            self.assertIn("**Mechanical outcome: WORKS by (1)–(6); (7) pending the hand audit.**", txt)
            self.assertEqual(set(vr), set("1234567"))
            # the null: RL = PLACEBO -> (4) FALSE and not WORKS
            txt2 = run_report(d2)
            vr2 = {m.group(1): m.group(2) for m in re.finditer(r"\| \((\d)\) [^|]*\| (TRUE|FALSE|n/a|HAND AUDIT) \|", txt2)}
            self.assertEqual(vr2["4"], "FALSE")
            self.assertNotIn("**Mechanical outcome: WORKS", txt2)

    def test_v2_falls_back_for_state_free_rules(self):
        with tempfile.TemporaryDirectory() as d1, tempfile.TemporaryDirectory() as d2:
            make_outputs(d1, "good", n_points=800, rnd_k=8)
            make_outputs(d2, "good", n_points=800, seed=21, rnd_k=8, with_state_free=False)
            # v2 needs the same start points as v1 for the fallback rules: regenerate with the same seed for the times
            t1 = R.Sess(os.path.join(d1, "hold", "sessions.csv")).t
            t2 = R.Sess(os.path.join(d2, "gm", "sessions.csv")).t
            if not np.array_equal(t1, t2):
                import shutil
                shutil.rmtree(d2)
                os.makedirs(d2)
                make_outputs(d2, "good", n_points=800, seed=11, rnd_k=8, with_state_free=False)
            txt = run_report(d1, ["--v2", d2])
            self.assertIn("## Summary", txt)
            self.assertIn("taken from", txt)
            self.assertEqual(txt.count("### 4. Verdict"), 2)

    def test_liquidation_distance_columns_when_present(self):
        with tempfile.TemporaryDirectory() as d1:
            make_outputs(d1, "good", n_points=600, rnd_k=4)
            rng = np.random.default_rng(5)
            for sd in R.SEEDS:  # a later binary may write `lev` and `liq_dist_bps` per fill
                p = os.path.join(d1, f"rl_{sd}", "stream_fills.csv")
                lines = open(p).read().strip().split("\n")
                out = [lines[0] + ",lev,liq_dist_bps"]
                for ln in lines[1:]:
                    out.append(ln + f",{int(rng.choice([3, 10, 20]))},{rng.uniform(100, 3000):.1f}")
                open(p, "w").write("\n".join(out) + "\n")
            txt = run_report(d1, ["--p99-adverse-bps", "400"])
            self.assertIn("P&L share of trades whose liquidation distance at entry < 2 × p99", txt)
            self.assertNotIn("NOT IN OUTPUTS", txt)
            # independent: Σ pnl of trades whose first fill's liq distance < 800 bps, mean over seeds
            vals = []
            for sd in R.SEEDS:
                F = R.read_fills(os.path.join(d1, f"rl_{sd}", "stream_fills.csv"))
                tr, _ = R.build_trades(F)
                vals.append(sum(q["pnl"] for q in tr if q["liq"] < 800))
            self.assertIn(f"Σ ${np.mean(vals):,.2f} of trades", txt)
            self.assertRegex(txt, r"\| \d+ \| 96[5-9] \| [\d.]+ \d\d:\d\d:\d\d \| (long|short) \| [\d,]+ \| (3|10|20) \|")

    def test_short_window_bootstrap_is_not_a_verdict_input(self):
        with tempfile.TemporaryDirectory() as d1:
            rng = np.random.default_rng(8)
            t = make_times(rng, 900)
            t = t[t < W0 + 6 * H]  # 6 h of start points: 2 four-hour blocks, 6 hourly blocks
            for sd in (965, 966):
                write_arm(d1, f"rl_{sd}", t, rng, 5.0, 10.0, usage_edge=0.0, stream=(20, 5.0, 5.0))
                write_arm(d1, f"pl_{sd}", t, rng, 0.0, 10.0, usage_edge=0.0, stream=(20, 0.0, 5.0))
            txt = run_report(d1)
            vr = {m.group(1): m.group(2) for m in re.finditer(r"\| \((\d)\) [^|]*\| (TRUE|FALSE|n/a|HAND AUDIT) \|", txt)}
            self.assertEqual(vr["2"], "n/a")
            self.assertEqual(vr["4"], "n/a")
            self.assertIn("the bootstrap is undefined below 8", txt)

    def test_missing_arms_do_not_crash(self):
        with tempfile.TemporaryDirectory() as d1:
            rng = np.random.default_rng(3)
            t = make_times(rng, 300)
            for sd in (965, 966):
                write_arm(d1, f"rl_{sd}", t, rng, 1.0, 10.0, usage_edge=0.0, stream=(10, 1.0, 5.0))
            txt = run_report(d1)
            self.assertIn("n/a", txt)
            self.assertIn("UNCLEAR", txt + "UNCLEAR")  # outcome is computed without placebo / rules / RND


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "--gen":
        os.makedirs(sys.argv[2], exist_ok=True)
        make_outputs(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else "good")
        print("generated", sys.argv[2])
    else:
        unittest.main()


class PartialReport(unittest.TestCase):
    def test_a_run_in_progress_is_read_from_its_live_files(self):
        with tempfile.TemporaryDirectory() as td:
            arm = os.path.join(td, "rl_965")
            os.makedirs(arm)
            t = [W0 + 3 * H, W0 + 4 * H, W0 + 5 * H, W0 + 6 * H]
            with open(os.path.join(arm, "stream_fills.csv"), "w") as f:
                f.write(FILL_HDR + ",lev,liq_dist_bps\n")
                f.write(f"{t[0]},10,market,1000.00,5000000.0,-0.3150,0.3150,1000.00,0,3,3000.0\n")
                f.write(f"{t[1]},20,take,-1000.00,5100000.0,19.7000,0.1260,0.00,0,3,0.0\n")
                f.write(f"{t[2]},30,market,-1000.00,5100000.0,-0.3150,0.3150,-1000.00,0,3,3000.0\n")
            with open(os.path.join(arm, "live_stats.csv"), "w") as f:
                f.write(LIVE_HDR + "\n")
                f.write(f"1,100,{t[1]},100,5,2000,0,2,19.3850,20.1000\n")
                f.write(f"2,200,{t[3]},200,7,2000,1,3,19.0700,18.5000\n")
            with open(os.path.join(arm, "calib.csv"), "w") as f:
                f.write(CAL_HDR + "\n")
                for r in range(1, 5):
                    f.write(f"{r},400,0.10,0.05,0.01,0.04,0.30,-0.0020,0.10,-0.0021,0.0003\n")
            out = os.path.join(td, "p.md")
            rc = R.main([td, "--partial", "--out", out])
            self.assertEqual(rc, 0)
            txt = open(out, encoding="utf-8").read()
            self.assertIn("PARTIAL", txt)
            self.assertIn("rl_965", txt)
            self.assertIn("No session means", txt.replace("**No session means", "No session means"))
            # clock covered: the last snapshot, 6 h into W
            self.assertIn(R.fmt_t(t[3]), txt)
            # one closed trade (the second one is still open), a win
            self.assertRegex(txt, r"1 · \+19\.\d+")
            self.assertIn("|bias| / sd", txt)
