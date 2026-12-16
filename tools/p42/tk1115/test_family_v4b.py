"""TK-1117 proof v4b: the seed shift / family range of `family_calib.sh`, the `ref_dump.py` template and the numbers of `family_v4b_stats.py` (intra-day ICC, day-mask inflation, the lean) on synthetic data."""
import json
import math
import os
import re
import shutil
import subprocess
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family_v4b_stats as B  # noqa: E402
import idea_lib as L  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
DAY = 86400000


def clustered(n_days, per, icc, seed=1):
    """Random-effects data: y = a_day + e, the share of the variance between days = icc."""
    rng = np.random.default_rng(seed)
    day = np.repeat(np.arange(n_days), per)
    y = math.sqrt(icc) * np.repeat(rng.standard_normal(n_days), per) + math.sqrt(1 - icc) * rng.standard_normal(n_days * per)
    return day, y


def test_icc_recovers_the_between_day_share_and_is_zero_for_noise():
    day, y = clustered(300, 6, 0.30)
    rng = np.random.default_rng(5)
    r = B.icc_block(day, y, rng, boot=300, perms=300)
    assert abs(r["icc"] - 0.30) < 0.06 and r["ci95"][0] < r["icc"] < r["ci95"][1] and r["perm_p"] < 0.01
    assert r["clusters"] == 300 and r["rows"] == 1800 and abs(r["m_w"] - 6.0) < 1e-9 and abs(r["design_effect"] - (1 + 5 * r["icc"])) < 1e-9
    day0, y0 = clustered(300, 6, 0.0, seed=2)
    z = B.icc_block(day0, y0, rng, boot=300, perms=300)
    assert abs(z["icc"]) < 0.05 and z["ci95"][0] < 0.0 < z["ci95"][1] and z["perm_p"] > 0.05


def test_icc_with_unequal_cluster_sizes():
    rng = np.random.default_rng(3)
    sizes = rng.integers(1, 12, 400)
    day = np.repeat(np.arange(400), sizes)
    y = math.sqrt(0.25) * np.repeat(rng.standard_normal(400), sizes) + math.sqrt(0.75) * rng.standard_normal(len(day))
    n, s, q = B.cluster_sums(day, y)
    assert abs(B.icc_from(n, s, q) - 0.25) < 0.05


def test_day_mask_inflation_is_one_without_a_day_effect_and_grows_with_it():
    d0, y0 = clustered(400, 5, 0.0, seed=7)
    d1, y1 = clustered(400, 5, 0.4, seed=8)
    rng = np.random.default_rng(9)
    n0, s0, q0 = B.cluster_sums(d0, y0)
    n1, s1, q1 = B.cluster_sums(d1, y1)
    f0 = B.day_mask_inflation(n0, s0, q0, rng, 0.5, 4000)
    f1 = B.day_mask_inflation(n1, s1, q1, rng, 0.5, 4000)
    assert abs(f0 - 1.0) < 0.12, f0
    icc = B.icc_from(n1, s1, q1)
    assert f1 > 1.5 and abs(f1 - math.sqrt(1 + 4 * icc)) < 0.25, (f1, icc)  # the design effect with 5 rows per day
    c0, q95 = B.day_corr_inflation(n0, s0, q0, rng, 4000)
    assert abs(c0 - 1.0) < 0.12 and 2.5 < q95 < 5.5
    assert B.day_corr_inflation(n1, s1, q1, rng, 4000)[0] > 1.5


def test_read_dump_keeps_the_longest_record_per_window_and_drops_missing_nets(tmp_path):
    p = tmp_path / "ref_dump.jsonl"
    short = {"window": "w1", "rows": 2, "ms": [1, 2], "day": [0, 0], "sym": ["A", "B"], "ref": [1.0, 2.0]}
    full = {"window": "w1", "rows": 4, "ms": [1, 2, 3, 4], "day": [0, 0, 1, 1], "sym": ["A", "B", "A", "B"], "ref": [1.0, None, 3.0, 4.0]}
    other = {"window": "w2", "rows": 1, "ms": [5], "day": [2], "sym": ["A"], "ref": [-1.0]}
    p.write_text("\n".join(json.dumps(r) for r in (full, short, other)) + "\n")
    d = B.read_dump(str(p))
    assert d["rows_handed"] == 5 and d["windows"] == 2 and d["day"].tolist() == [0, 1, 1, 2] and d["ref"].tolist() == [1.0, 3.0, 4.0, -1.0]


def test_one_signal_per_coin_and_day_is_the_earliest():
    day = np.array([0, 0, 0, 1, 1])
    sym = np.array(["A", "A", "B", "A", "A"])
    ms = np.array([30, 10, 20, 5, 6])
    keep = B.one_per_coin_day(day, sym, ms)
    assert sorted(ms[keep].tolist()) == [5, 10, 20]


def test_lean_block_in_se_and_the_mean_p():
    rng = np.random.default_rng(1)
    tr = np.array([1.9] * 15 + [2.1] * 15) + 0.0
    tm = np.full((30, 50), 1.7)
    pf = list(np.linspace(0.02, 0.98, 30))
    d = {"tr": tr, "tm": tm, "pf": pf}
    L_ = B.lean_block(d, rng, boot=500)
    assert abs(L_["diff"] - 0.3) < 1e-9 and L_["diff_in_se"] > 5 and L_["diff_ci95"][0] > 0.2 and abs(L_["p_mean"] - 0.5) < 1e-9 and abs(L_["p_mean_se_below_half"]) < 1e-9


def test_ref_dump_template_logs_the_day_coin_and_net_of_every_row(tmp_path, monkeypatch):
    code = open(os.path.join(HERE, "examples", "ref_dump.py"), encoding="utf-8").read()
    ns: dict = {}
    exec(compile(code, "ref_dump.py", "exec"), ns)
    n = 50
    rng = np.random.default_rng(3)
    d = tmp_path / "w1" / "batch" / "super"
    d.mkdir(parents=True)
    sigs = np.zeros(n, dtype=ns["DT"])
    sigs["sig_ms"] = 3_000 + np.arange(n) * 3_600_000
    sigs["sym"] = rng.integers(0, 3, n)
    sigs["ref_net"] = rng.standard_normal(n)
    (d / "xtable.json").write_text(json.dumps({"n_sig": n, "syms": ["AAAUSDT", "BBBUSDT", "CCCUSDT"]}))
    (d / "xtable.bin").write_bytes(b"\0" * 24 + sigs.tobytes())
    ns["BATCH"] = str(tmp_path) + "/{w}/batch"
    log = tmp_path / "log"
    log.mkdir()
    monkeypatch.setenv("PLANT_LOG_DIR", str(log))
    t0 = 1_700_000_000_000
    sym = np.array(["AAAUSDT", "BBBUSDT", "CCCUSDT"])[sigs["sym"]]
    w = L.Win("w1", t0, sym, sigs["sig_ms"].astype(np.int64), {})
    out = ns["feature"](w)["ref_dump"]
    assert out.shape == (n,) and np.array_equal(out, ns["feature"](w)["ref_dump"])
    rec = json.loads((log / "ref_dump.jsonl").read_text().splitlines()[0])
    assert rec["rows"] == n and rec["sym"] == sym.tolist() and np.allclose(rec["ref"], sigs["ref_net"]) and rec["day"] == [(t0 + int(m)) // DAY for m in sigs["sig_ms"]]
    got = B.read_dump(str(log / "ref_dump.jsonl"))
    assert len(got["ref"]) == n and got["windows"] == 1


def _bash():
    return shutil.which("bash")


def test_a_later_batch_has_its_own_seeds_names_and_dump_job(tmp_path):
    bash = _bash()
    if bash is None:
        return
    code = tmp_path / "code"
    (code / "examples").mkdir(parents=True)
    for f in ("family_calib.sh",):
        shutil.copy(os.path.join(HERE, f), code / f)
    for f in ("ref_dump.py", "planted_corr.py"):
        shutil.copy(os.path.join(HERE, "examples", f), code / "examples" / f)
    (code / "idea.sh").write_text("#!/bin/bash\necho stub\n", newline="\n")
    out = tmp_path / "out"
    env = dict(os.environ, NOISE="day", FAM_FROM="2", FAMILIES="2", K="3", SEED_SHIFT="30000", DUMPREF="1", NO_PLANTED="1", YIELD="0", WORKERS="1")
    subprocess.run([bash, str(code / "family_calib.sh").replace("\\", "/"), str(out).replace("\\", "/")], env=env, capture_output=True, text=True, timeout=120)
    names = sorted(p.name for p in (out / "noise").iterdir())
    assert names == ["noise_cd2n001.py", "noise_cd2n002.py", "noise_cd2n003.py", "noise_cd3n001.py", "noise_cd3n002.py", "noise_cd3n003.py", "ref_dump.py"], names
    seeds = sorted(int(open(out / "noise" / n, encoding="utf-8").read().split("SEED = ")[1].split()[0]) for n in names if n.startswith("noise_"))
    assert seeds == [40001, 40002, 40003, 41001, 41002, 41003]
    assert not set(seeds) & (set(range(7001, 7031)) | set(range(9001, 9031)) | set(range(10001, 20004)))  # the seeds of proof v4 and its planted features stay free
    jobs = (out / "jobs.txt").read_text().splitlines()
    assert jobs[0].endswith("ref_dump.py calib-rd ref_dump") and jobs[1].endswith("noise_cd2n001.py calib-cd2 noise_cd2n001") and len(jobs) == 7


def test_a_shift_below_the_planted_range_or_mixed_noise_types_are_refused(tmp_path):
    bash = _bash()
    if bash is None:
        return
    script = os.path.join(HERE, "family_calib.sh").replace("\\", "/")
    for extra in ({"FAM_FROM": "2", "SEED_SHIFT": "0"}, {"FAM_FROM": "1", "SEED_SHIFT": "100"}, {"NOISE": "coin,day", "FAM_FROM": "2", "SEED_SHIFT": "30000"}, {"FAM_FROM": "2", "SEED_SHIFT": "30000", "K": "1000"}, {"FAM_FROM": "2", "SEED_SHIFT": "30000", "K": "501"}):
        env = {**os.environ, "NOISE": "day", "FAMILIES": "1", "K": "3", **extra}
        r = subprocess.run([bash, script, str(tmp_path / "out").replace("\\", "/")], env=env, capture_output=True, text=True, timeout=60)
        assert r.returncode == 2 and "SEED_SHIFT >= 30000" in r.stderr, (extra, r.returncode, r.stderr[-300:])
        assert not (tmp_path / "out").exists()


def _noise_seeds(tmp_path, tag, **env_extra):
    """Run `family_calib.sh` with a stub lane, return the sorted SEED values written into the noise features (the noise files only, not the dump job)."""
    code = tmp_path / ("code-" + tag)
    (code / "examples").mkdir(parents=True)
    shutil.copy(os.path.join(HERE, "family_calib.sh"), code / "family_calib.sh")
    for f in ("ref_dump.py", "planted_corr.py"):
        shutil.copy(os.path.join(HERE, "examples", f), code / "examples" / f)
    (code / "idea.sh").write_text("#!/bin/bash\necho stub\n", newline="\n")
    out = tmp_path / ("out-" + tag)
    env = dict(os.environ, NO_PLANTED="1", YIELD="0", WORKERS="1", **env_extra)
    r = subprocess.run([_bash(), str(code / "family_calib.sh").replace("\\", "/"), str(out).replace("\\", "/")], env=env, capture_output=True, text=True, timeout=300)
    assert r.returncode == 0, r.stderr[-300:]
    return sorted(int(open(out / "noise" / p.name, encoding="utf-8").read().split("SEED = ")[1].split()[0]) for p in (out / "noise").iterdir() if p.name.startswith("noise_"))


def test_coin_and_day_batches_under_one_shift_never_share_a_seed(tmp_path):
    """The critic (v4b): with SEED_SHIFT the coin family f + 2 had the seeds of the day family f (6000 + (f + 2) x 1000 = 8000 + f x 1000); the coin seeds now sit 500 higher under a shift."""
    if _bash() is None:
        return
    kw = dict(FAM_FROM="1", FAMILIES="4", K="3", SEED_SHIFT="30000")
    coin = _noise_seeds(tmp_path, "coin", NOISE="coin", **kw)
    day = _noise_seeds(tmp_path, "day", NOISE="day", **kw)
    assert day == sorted(38000 + f * 1000 + i for f in range(1, 5) for i in range(1, 4)), day  # the v4b day seeds are unchanged (40001.. for f = 2)
    assert coin == sorted(36500 + f * 1000 + i for f in range(1, 5) for i in range(1, 4)), coin
    assert not set(coin) & set(day)
    # the worst case, K = 500 (the largest K the shifted guard allows), from the offsets the script itself carries: a shell run of 500 stub jobs is minutes on Windows
    sh = open(os.path.join(HERE, "family_calib.sh"), encoding="utf-8").read().replace("\r\n", "\n")
    m = re.search(r'if \[ "\$nz" = coin \]; then seedoff=(\d+); \[ "\$SEED_SHIFT" -gt 0 \] && seedoff=(\d+);', sh)
    d = re.search(r"else seedoff=(\d+); keyline='key = \(w\.sig_epoch_ms", sh)
    assert m and d, "the seed offsets are not where the test reads them"
    coin_off, day_off = int(m.group(2)), int(d.group(1))
    c = {f * 1000 + i + coin_off for f in range(1, 40) for i in range(1, 501)}
    dd = {f * 1000 + i + day_off for f in range(1, 40) for i in range(1, 501)}
    assert len(c) == len(dd) == 39 * 500 and not c & dd
    assert {f * 1000 + i + 6000 for f in (3,) for i in range(1, 501)} & dd, "the unshifted coin offset would collide (the old overlap)"


def test_the_unshifted_v4_seeds_are_unchanged(tmp_path):
    if _bash() is None:
        return
    assert _noise_seeds(tmp_path, "v4coin", NOISE="coin", FAMILIES="2", K="2") == [7001, 7002, 8001, 8002]
    assert _noise_seeds(tmp_path, "v4day", NOISE="day", FAMILIES="2", K="2") == [9001, 9002, 10001, 10002]
