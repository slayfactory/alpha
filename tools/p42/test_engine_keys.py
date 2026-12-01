"""TK-804: ключи и наборы из одного источника (engine_keys.json = `alpha breakout keys --json`) — Python-сторона.
  python -m pytest tools/p42/test_engine_keys.py"""
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import engine_keys as E  # noqa: E402
import funnel_keys as FK  # noqa: E402

REPO = os.path.dirname(os.path.dirname(HERE))


def _line(s):
    return dict(t.split("=", 1) for t in s.split())


def test_every_set_key_is_described():
    src = open(os.path.join(REPO, "src/breakout/params.rs"), encoding="utf-8").read()
    body = src[src.index("pub fn set("): src.index("pub fn validate(")]
    keys = set(re.findall(r'^\s*"([a-z0-9_]+)" =>', body, re.M)) - {"lo", "hi"}
    assert keys == set(E.BY_KEY), (keys ^ set(E.BY_KEY))
    assert len(E.KEYS) == len(E.BY_KEY)


def test_fields_keep_debug_only_rows_in_place():
    paths = list(E.FIELDS)
    i = paths.index("sig.jd_pm")
    assert paths[i + 1: i + 3] == ["exit.jw_pct", "exit.je_pm"]
    assert E.FIELDS["sig.lv.kd"][1] == "e" and E.FIELDS["sig.nr_m"][1:3] == ("pm", "доля")
    assert all(len(f) == 5 for f in E.FIELDS.values())


def test_defaults_are_numbers_in_key_units():
    assert E.DEFAULTS["tf"] == 60 and E.DEFAULTS["d"] == 0.5 and E.DEFAULTS["t1h"] == 0.5 and E.DEFAULTS["rp"] == 1
    assert "fa" not in E.DEFAULTS and "ug" not in E.DEFAULTS
    fd = E.field_defaults()
    assert fd["sig.t1h_u"] == 500_000 * 100_000 and fd["sig.lv.d_pm"] == 500 and fd["exit.rt_p"] is True


def test_tips_short():
    for k, t in E.TIPS.items():
        assert 1 <= len(t.split()) <= 8, (k, t)


def test_manifests_use_v1_own():
    v1 = E.preset("v1-own")
    for f, row in (("tk749_runs.tsv", "v-base"), ("tk754_runs.tsv", "u-base"), ("tk756_runs.tsv", "B0")):
        rows = {ln.split("\t")[0]: ln.rstrip("\n").split("\t")[2] for ln in open(os.path.join(HERE, f), encoding="utf-8") if not ln.startswith("#") and ln.strip()}
        assert rows[row] == v1, (f, rows[row])


def test_funnel_base_and_theta():
    assert FK.BASE_KEYS == "fh=0 lm=1 lz=1 pp=1 li=1 pb=0 ban=0 pk=0 lr=1 fk=30 fb=1"
    th = E.PRESETS["v1-own"]["theta"]
    got = _line(FK.keys_of(th["q"], th["zone"]))
    full = _line(E.preset("v1-own", full=True))
    full.setdefault("natr_min", str(E.DEFAULTS["natr_min"]))
    full.setdefault("t1h", str(E.DEFAULTS["t1h"]))
    for k in ("natr_min", "t1h", "t24", "fw", "fm", "ft", "fc", "e"):
        assert float(got[k]) == float(full[k]), (k, got[k], full[k])


def test_preset_cli():
    assert E.main(["preset", "v1-own"]) == 0 and E.main(["preset", "нет"]) == 2


def test_config_keys_skips_debug_only_and_rejects_unknown():
    import pytest
    import eq_config as EC
    head = "# t\n\n[Вход]\n"
    assert EC.config_keys(head + "e = 0.15 %  # x\njw = 50 %  # sig\njw = 50 %  # exit\nje = 0.15 %  # debug\n") == "e=0.15 jw=50"
    assert EC.config_keys(head + "je = 0.15  # x\nzz = 1  # нет в движке прогона\n") == ""
    with pytest.raises(ValueError, match="zz"):
        EC.config_keys(head + "zz = 1  # поле движка\n")
