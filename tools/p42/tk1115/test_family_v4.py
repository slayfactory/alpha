"""TK-1117 proof v4: the coin-wide and day-wide noise features of `family_calib.sh`, the planted-corr template and the numbers of `family_v4_stats.py` on synthetic data."""
import json
import math
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family_v4_stats as V  # noqa: E402
import idea_lib as L  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
DAY = 86400000


def shell_text():
    return open(os.path.join(HERE, "family_calib.sh"), encoding="utf-8").read().replace("\r\n", "\n")


def keyed_feature(kind, name, seed):
    """The coin-wide / day-wide feature code exactly as `family_calib.sh` writes it (the heredoc of the coin|day branch, its shell fields filled in)."""
    sh = shell_text()
    m = re.search(r'elif \[ "\$nz" = coin \] \|\| \[ "\$nz" = day \]; then\n(.*?)\n\s+cat > "\$OUT/noise/\$n\.py" <<PY\n(.*?)\nPY\n', sh, re.S)
    assert m, "the coin|day heredoc is not in family_calib.sh"
    keylines = re.findall(r"keyline='([^']*)'", m.group(1))
    assert len(keylines) == 2
    keyline = keylines[0] if kind == "coin" else keylines[1]
    code = m.group(2).replace("$((f * 1000 + i + seedoff + SEED_SHIFT))", str(seed)).replace("$keyline", keyline).replace("$what", "x").replace("$n", name)
    ns: dict = {}
    exec(compile(code, f"feature_{kind}.py", "exec"), ns)
    return ns["feature"]


def window(n_days=6, coins=("AAAUSDT", "BBBUSDT", "CCCUSDT"), per=3, window="w1", t0=1_700_000_000_000):
    sym, sig = [], []
    for d in range(n_days):
        for c in coins:
            for j in range(per):
                sym.append(c)
                sig.append(d * DAY + j * 3_000_000 + 12345)
    order = np.argsort(np.array(sig), kind="stable")
    return L.Win(window, t0 - t0 % DAY, np.array(sym)[order], np.array(sig, dtype=np.int64)[order], {})


def test_coin_wide_value_is_one_per_coin_over_all_days_and_windows():
    f = keyed_feature("coin", "noise_cw1n001", 7001)
    w = window()
    v = f(w)["noise_cw1n001"]
    by = {}
    for s, x in zip(w.sym, v):
        by.setdefault(str(s), set()).add(float(x))
    assert all(len(x) == 1 for x in by.values()) and len({next(iter(x)) for x in by.values()}) == 3
    assert np.array_equal(v, f(window(window="w2"))["noise_cw1n001"]), "the same coin must carry the same value in another window"
    assert all(0.0 <= float(x) < 1.0 for x in v)


def test_day_wide_value_is_one_per_day_over_all_coins():
    f = keyed_feature("day", "noise_cd1n001", 9001)
    w = window()
    v = f(w)["noise_cd1n001"]
    day = w.sig_epoch_ms // DAY
    by = {}
    for d, x in zip(day, v):
        by.setdefault(int(d), set()).add(float(x))
    assert all(len(x) == 1 for x in by.values()) and len({next(iter(x)) for x in by.values()}) == len(by) == 6


def test_row_value_does_not_read_other_rows_and_features_are_independent():
    for kind, seed in (("coin", 7001), ("day", 9001)):
        f = keyed_feature(kind, "noise_x1n001", seed)
        g = keyed_feature(kind, "noise_x1n002", seed + 1)
        w = window(n_days=400, coins=tuple(f"C{i:03d}USDT" for i in range(400)), per=1)
        a, b = f(w)["noise_x1n001"], g(w)["noise_x1n002"]
        k = w.n // 2
        assert np.array_equal(a[:k], f(w.take(np.arange(k)))["noise_x1n001"]), "a row value changed when later rows were cut away"
        assert abs(np.corrcoef(a, b)[0, 1]) < 0.2 and abs(a.mean() - 0.5) < 0.1  # 400 clusters: the sd of a correlation is 0.05, of a mean 0.014


def planted_feature(tmp_path, corr, seed, n=4000):
    """The template filled in as the driver does, a synthetic `xtable` batch of one window."""
    code = open(os.path.join(HERE, "examples", "planted_corr.py"), encoding="utf-8").read()
    code = code.replace("__NAME__", "planted_c010s1").replace("__CORR__", str(corr)).replace("__SEED__", str(seed))
    rng = np.random.default_rng(3)
    ns: dict = {}
    exec(compile(code, "planted.py", "exec"), ns)
    d = tmp_path / "w1" / "batch" / "super"
    d.mkdir(parents=True)
    sigs = np.zeros(n, dtype=ns["DT"])
    sigs["sig_ms"] = 1_700_000_000_000 + np.arange(n) * 60_000
    sigs["sym"] = rng.integers(0, 3, n)
    sigs["ref_net"] = rng.standard_normal(n) * 2.0
    (d / "xtable.json").write_text(json.dumps({"n_sig": n, "syms": ["AAAUSDT", "BBBUSDT", "CCCUSDT"]}))
    (d / "xtable.bin").write_bytes(b"\0" * 24 + sigs.tobytes())
    ns["BATCH"] = str(tmp_path) + "/{w}/batch"
    sym = np.array(["AAAUSDT", "BBBUSDT", "CCCUSDT"])[sigs["sym"]]
    w = L.Win("w1", 1_700_000_000_000, sym, sigs["sig_ms"].astype(np.int64), {})
    return ns, w, sigs


def test_planted_value_has_the_chosen_correlation_and_logs_it(tmp_path, monkeypatch):
    log = tmp_path / "log"
    log.mkdir()
    monkeypatch.setenv("PLANT_LOG_DIR", str(log))
    ns, w, sigs = planted_feature(tmp_path, 0.2, 10001)
    v = ns["feature"](w)["planted_c010s1"]
    r = float(np.corrcoef(v, sigs["ref_net"])[0, 1])
    assert abs(r - 0.2) < 0.04  # SE of the corr at n = 4000 is 0.016
    got, n, handed = V.realised_corr(str(log), "planted_c010s1")
    assert n == 4000 == handed and abs(got - r) < 1e-9
    ns["feature"](w.take(np.arange(1000)))  # the window handed over cut: the larger n is kept
    got2, n2, _ = V.realised_corr(str(log), "planted_c010s1")
    assert n2 == 4000 and abs(got2 - got) < 1e-12
    # the seed is the stream: the same seed, the same values; another seed, other values
    assert np.array_equal(v, ns["feature"](w)["planted_c010s1"])
    ns2, w2, _ = planted_feature(tmp_path / "b", 0.2, 10002)
    assert not np.array_equal(v, ns2["feature"](w2)["planted_c010s1"])


def test_family_p_is_the_engines_rule():
    rng = np.random.default_rng(1)
    comp = rng.standard_normal((10, 99))
    null_p = rng.standard_normal(99)
    # the family max per draw over the companions and the feature; p = (1 + #{max >= T}) / (D + 1)
    t = 2.0
    idx = np.arange(4)
    mx = np.maximum(comp[idx].max(axis=0), null_p)
    assert V.family_p(t, null_p, comp, idx) == (1 + int((mx >= t).sum())) / 100
    assert V.family_p(1e9, null_p, comp, idx) == 1 / 100


def test_the_script_branches_exist():
    sh = shell_text()
    for token in ('nz_pfx()', 'coin) echo "cw calib-cw"', 'day) echo "cd calib-cd"', 'PLANTS', 'examples/planted_corr.py', 'family_v4_stats.py', 'calib-pl-'):
        assert token in sh, token


def test_coin_and_day_seed_ranges_never_overlap_and_a_larger_request_is_refused(tmp_path):
    import shutil
    import subprocess
    seeds = {"coin": {f * 1000 + i + 6000 for f in (1, 2) for i in range(1, 1000)}, "day": {f * 1000 + i + 8000 for f in (1, 2) for i in range(1, 1000)}}
    assert not seeds["coin"] & seeds["day"]  # the range the script allows (FAMILIES <= 2, K < 1000)
    assert {f * 1000 + i + 6000 for f in (3,) for i in range(1, 31)} & seeds["day"], "the guard exists because FAMILIES = 3 would collide"
    bash = shutil.which("bash")
    if bash is None:
        return
    script = os.path.join(HERE, "family_calib.sh").replace("\\", "/")
    for env_extra in ({"FAMILIES": "3", "K": "30"}, {"FAMILIES": "1", "K": "1000"}):
        env = dict(os.environ, NOISE="coin,day", **env_extra)
        r = subprocess.run([bash, script, str(tmp_path / "out").replace("\\", "/")], env=env, capture_output=True, text=True, timeout=60)
        assert r.returncode == 2 and "FAMILIES <= 2" in r.stderr, (r.returncode, r.stderr[-300:])
        assert not (tmp_path / "out").exists(), "the refusal must come before anything is written"
