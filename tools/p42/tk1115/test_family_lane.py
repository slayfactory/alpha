"""TK-1117 part W: the lane's side of the family ledger and the holdout (`idea_lib.py`: the split, the family block of the answer, promote) on a synthetic finished run. The engine's own part is proved on srv by `family_proof.sh`."""
import json
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402
import idea_lib as L  # noqa: E402
from test_idea import box  # noqa: E402

D = 400


def test_the_held_back_windows_are_the_last_quarter_in_the_set_order():
    ws = "y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd".split()
    vis, held = L.hold_split(ws)
    assert (len(vis), held) == (12, ["wb", "wc", "n1", "fwd"]) and vis == ws[:12]
    assert L.hold_split("y08 m03 wa n1 fwd".split()) == (["y08", "m03", "wa", "n1"], ["fwd"])
    assert L.hold_split(["a", "b", "c"]) == (["a", "b", "c"], [])
    assert L.hold_split(ws, hold=False) == (ws, [])


def mk_supers(tmp_path, names):
    items = []
    for i, w in enumerate(names):
        d = tmp_path / w
        d.mkdir()
        json.dump({"t0_epoch_ms": 1000 + i, "n_sig": 10 + i}, open(d / "xtable.json", "w"))
        json.dump({"rows_key": f"rk{i}", "cols": [{"name": "c1", "kind": "i32", "known_at": "signal"}]}, open(d / "xcols.json", "w"))
        items.append(f"{w}={d}")
    return ",".join(items)


def test_inspect_writes_the_shown_and_the_held_tables(tmp_path, capsys):
    names = [f"w{i:02d}" for i in range(8)]
    out, stamp = tmp_path / "tables.tsv", tmp_path / "stamp.new"
    assert L.main(["inspect", "--supers", mk_supers(tmp_path, names), "--out", str(out), "--stamp", str(stamp)]) == 0
    assert [ln.split("\t")[0] for ln in open(str(out) + ".vis").read().split("\n") if ln] == names[:6]
    assert [ln.split("\t")[0] for ln in open(str(out) + ".held").read().split("\n") if ln] == names[6:]
    assert len(open(out).read().strip().split("\n")) == 8
    assert L.main(["inspect", "--supers", mk_supers(tmp_path / "x" if (tmp_path / "x").mkdir() is None else tmp_path, names), "--out", str(out), "--stamp", str(stamp), "--hold", "off"]) == 0
    assert open(str(out) + ".held").read() == "" and len(open(str(out) + ".vis").read().strip().split("\n")) == 8


def mk_screened(tmp_path, family="fam", draws_real=130.0, seed=1112, sha="ab" * 32):
    """A finished run: plan with column entries, entries / spec files, the engine's `signull-draws.json` of one judged cell, a dump of 1 exit config x 2 entries."""
    run = tmp_path / "run"
    (run / "ftab").mkdir(parents=True)
    (run / "xgrid" / "dump").mkdir(parents=True)
    (run / "xgrid" / "dump" / "dump-0.bin").write_bytes(box(0, 1, [1.0, 1.0]) + box(1, 1, [2.0, 2.0]))
    json.dump({"variants": 2, "invalid_variants": 0, "wall_s": 1.0, "threads": 8}, open(run / "xgrid" / "run.json", "w"))
    json.dump({"mode": "mask", "exit_configs": 1, "entries": [{"id": "a", "col": None}, {"id": "m1", "col": "f1", "op": "lo", "q": 25.0, "kept_known": 0.5}], "variants": 2}, open(run / "plan.json", "w"))
    (run / "spec.txt").write_text("s = 1\nen = all\n")
    (run / "entries.txt").write_text("a x=1\nm1 from=a fa=f1 fo=lo fv=3.0 fu=1\n")
    json.dump({"feature": "/x/f.py", "sha256": sha, "names": ["f1"], "known_at_check": "prefix probe", "unchecked_known_at": []}, open(run / "ftab" / "feature.json", "w"))
    g = np.random.default_rng(3)
    dj = {"kind": "x", "seed": seed, "draws": D, "sample": {"asked": 24, "taken": 1, "population": 9},
          "cells": [{"variant_id": 5, "action": "mask en=m1", "action_key": 0, "real_score": draws_real, "label": "ok", "need": 4, "pool": 30, "draw_scores": [float(x) for x in 100 + 10 * g.standard_normal(D)]}],
          "best_real": draws_real, "best_draw_scores": []}
    json.dump(dj, open(run / "xgrid" / "signull-draws.json", "w"))
    return run


def answer_args(run, ledger, family="fam", held="wb wc n1 fwd", hold="on", stamp=None):
    a = ["answer", "--run", str(run), "--set", "u16", "--windows", "12", "--visible", "y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa", "--held", held, "--hold", hold, "--family", family,
         "--family-ledger", str(ledger)]
    return a + (["--stamp", str(stamp)] if stamp else [])


def test_the_answer_writes_the_family_line_and_prints_k_and_both_p(tmp_path, capsys):
    run = mk_screened(tmp_path)
    stamp = tmp_path / "stamp.new"
    stamp.write_text("y08 rk1 86 a,b\ny09 rk2 90 a,b\n")
    led = tmp_path / "fam.jsonl"
    assert L.main(answer_args(run, led, stamp=stamp)) == 0
    txt = open(run / "answer.txt", encoding="utf-8").read()
    assert "windows 12 of 16 (4 held back: wb wc n1 fwd;" in txt
    assert "FAMILY fam: K = 1 feature(s) screened (1 signal set(s), 1 run(s)" in txt and "p feature" in txt and "p family" in txt
    recs = F.read_records(str(led), "fam")
    assert len(recs) == 1
    r = recs[0]
    # item 1: the hash of the feature code, the family, the signal-set key, the plan mode, the held-back windows, the statistic and the draws of every judged cell
    assert (r["code_sha256"], r["family"], r["mode"], r["held_back"]) == ("ab" * 32, "fam", "mask", ["wb", "wc", "n1", "fwd"])
    assert r["set_key"] == F.set_key_of(stamp.read_text()) and r["null"]["kind"] == "sample" and r["seed"] == 1112 and r["draws"] == D
    assert r["cells"][0]["col"] == "f1" and r["cells"][0]["op"] == "lo" and r["cells"][0]["entry"] == "m1" and r["real"] == [130.0]
    assert F.dec_f32(r["draws_b64"], tuple(r["draws_shape"])).shape == (1, D)
    ans = json.load(open(run / "answer.json"))
    assert ans["family"]["K"] == 1 and ans["family"]["features"][0]["col"] == "f1" and ans["family"]["features"][0]["p_feature"] == ans["family"]["features"][0]["p_family"]
    # the same run again is the same trial: the line is added, K does not grow
    assert L.main(answer_args(run, led, stamp=stamp)) == 0
    assert len(F.read_records(str(led), "fam")) == 2 and F.family_null(F.read_records(str(led), "fam"))["K"] == 1
    # another family does not see it
    assert F.read_records(str(led), "other") == []


def test_the_stream_of_the_feature_code_is_in_the_record_and_the_run_key(tmp_path, capsys):
    # TK-1117: the engine mixes the code identity into the draws; `idea_lib.py stream` prints the number idea.sh gives the engine, the record keeps what the engine says it used
    run = mk_screened(tmp_path)
    assert L.stream_of_sha("ab" * 32) == int("ab" * 7 + "a", 16) and 0 < L.stream_of_sha("00" * 32) == 1
    assert L.main(["stream", "--run", str(run)]) == 0
    assert capsys.readouterr().out.strip() == str(L.stream_of_sha("ab" * 32))
    keys = []
    for st in (77, 78):
        dj = json.load(open(run / "xgrid" / "signull-draws.json"))
        dj["stream"] = st
        json.dump(dj, open(run / "xgrid" / "signull-draws.json", "w"))
        led = tmp_path / f"s{st}.jsonl"
        assert L.main(answer_args(run, led)) == 0
        r = F.read_records(str(led), "fam")[0]
        assert r["stream"] == st
        keys.append(r["run_key"])
    assert keys[0] != keys[1]


def test_a_run_whose_engine_wrote_no_draws_is_counted_and_not_judged(tmp_path, capsys):
    run = mk_screened(tmp_path)
    os.remove(run / "xgrid" / "signull-draws.json")
    led = tmp_path / "fam.jsonl"
    assert L.main(answer_args(run, led)) == 0
    txt = open(run / "answer.txt", encoding="utf-8").read()
    assert "K = 1" in txt and "counted but not judged" in txt and "wrote no signull-draws.json" in txt
    assert F.read_records(str(led), "fam")[0].get("cells") is None


def test_no_holdout_is_said_in_the_header(tmp_path, capsys):
    run = mk_screened(tmp_path)
    args = answer_args(run, tmp_path / "f.jsonl", held="", hold="off")
    assert L.main(args) == 0
    assert "NO HOLDOUT: HOLD=off" in open(run / "answer.txt", encoding="utf-8").read()


HELD = "wb wc n1 fwd".split()
IMPORT_OK = "file rows 100 matched 100 unmatched 0 repeated 0, table rows without a value 0, asof none\n"


def mk_held(run, sha="ab" * 32, log=IMPORT_OK, n_sig=None):
    """The held run of a promote: its feature.json and dump, the importer's line of each held window (`log`, the key check reads it), the tables file, and (n_sig) the table sizes."""
    for w in HELD:
        (run / f"import-{w}.log").write_text(log)
        if n_sig:
            (run / "tables" / w / "batch" / "super").mkdir(parents=True, exist_ok=True)
            json.dump({"n_sig": n_sig}, open(run / "tables" / w / "batch" / "super" / "xtable.json", "w"))
    (run / "held-tables.tsv").write_text("".join(f"{w}\t1700000000000\t\n" for w in HELD))
    hd = run / "held"
    (hd / "ftab").mkdir(parents=True)
    (hd / "xgrid" / "dump").mkdir(parents=True)
    (hd / "xgrid" / "dump" / "dump-0.bin").write_bytes(box(0, 1, [1.0, 1.0]) + box(1, 1, [3.0, 3.0]))
    json.dump({"variants": 2, "invalid_variants": 0, "wall_s": 1.0, "threads": 8}, open(hd / "xgrid" / "run.json", "w"))
    json.dump({"feature": "/x/f.py", "sha256": sha, "names": ["f1"], "scales": {"f1": 1}}, open(hd / "ftab" / "feature.json", "w"))
    return hd


def promote_args(run, led, family="fam", stamp=None):
    a = ["promote", "--run", str(run), "--set", "u16", "--held", "wb wc n1 fwd", "--tables", str(run / "held-tables.tsv"), "--family", family, "--family-ledger", str(led)]
    return a + (["--stamp", str(stamp)] if stamp else [])


def test_promote_reveals_the_held_windows_records_the_reveal_and_counts_them(tmp_path, capsys):
    run = mk_screened(tmp_path)
    led = tmp_path / "fam.jsonl"
    assert L.main(answer_args(run, led)) == 0
    mk_held(run)
    assert L.main(promote_args(run, led)) == 0
    txt = open(run / "held" / "answer.txt", encoding="utf-8").read()
    assert "IDEA PROMOTE" in txt and "reveal #1" in txt and "pre-registered variant" in txt and "entry m1" in txt
    assert "held-back windows: net 6.000, d vs base +4.000" in txt and "the same as the screening's" in txt
    pr = [r for r in F.read_records(str(led), "fam") if r["kind"] == "promote"]
    assert len(pr) == 1 and pr[0]["reveal_no"] == 1 and pr[0]["held_back_revealed"] == ["wb", "wc", "n1", "fwd"] and pr[0]["result"]["same_sign"] is True and pr[0]["code_sha256"] == "ab" * 32
    # the second reveal of the same set is #2 and the family card shows the holdout as looked at
    import shutil
    shutil.rmtree(run / "held")
    mk_held(run)
    assert L.main(promote_args(run, led)) == 0
    assert "reveal #2" in open(run / "held" / "answer.txt", encoding="utf-8").read()
    assert F.family_null(F.read_records(str(led), "fam"))["reveals"] == 2


def test_promote_refuses_changed_code_and_an_unscreened_feature(tmp_path, capsys):
    run = mk_screened(tmp_path)
    led = tmp_path / "fam.jsonl"
    assert L.main(answer_args(run, led)) == 0
    mk_held(run, sha="cd" * 32)  # the code was edited between the screening and the promote
    assert L.main(promote_args(run, led)) == 2 and "changed since its screening run" in capsys.readouterr().err
    import shutil
    shutil.rmtree(run / "held")
    mk_held(run)
    assert L.main(promote_args(run, led, family="another")) == 2 and "no screening record" in capsys.readouterr().err
    assert [r for r in F.read_records(str(led), "fam") if r["kind"] == "promote"] == []


def test_promote_key_checks_the_held_windows_warns_in_the_head_and_refuses_when_nothing_matched(tmp_path, capsys):
    # the promote skips the plan step, so the key check of the plan never saw the held windows: a held window whose keys do not meet the feature file ran unfiltered and the reveal said nothing
    run = mk_screened(tmp_path)
    led = tmp_path / "fam.jsonl"
    assert L.main(answer_args(run, led)) == 0
    # every candidate of every held window without a key (the file matched 2 rows, the table has 40): exit 2, nothing written, no reveal counted
    mk_held(run, log="file rows 2 matched 2 unmatched 0 repeated 2, table rows without a value 40, asof none\n", n_sig=40)
    assert L.main(promote_args(run, led)) == 2
    err = capsys.readouterr().err
    assert "!! FAIL key check import" in err and "no_key 160 of 160 candidates" in err and "promote refused" in err
    assert not (run / "held" / "answer.txt").exists() and [r for r in F.read_records(str(led), "fam") if r["kind"] == "promote"] == []
    # 5 % without a key: a WARN on stderr and in the head of the held answer, the reveal goes on and is counted
    import shutil
    shutil.rmtree(run / "held")
    shutil.rmtree(run / "tables")  # the table sizes of the first part
    mk_held(run, log="file rows 95 matched 95 unmatched 0 repeated 0, table rows without a value 5, asof none\n")
    assert L.main(promote_args(run, led)) == 0
    assert "!! WARN key check import" in capsys.readouterr().err
    txt = open(run / "held" / "answer.txt", encoding="utf-8").read()
    assert "!! WARN key check import" in txt and "no_key 20 of 400 candidates" in txt and "reveal #1" in txt
    assert len([r for r in F.read_records(str(led), "fam") if r["kind"] == "promote"]) == 1


def test_a_forced_scale_keeps_the_screening_scale(tmp_path):
    names = tmp_path / "s.json"
    json.dump({"scales": {"f1": 7}}, open(names, "w"))
    forced = json.load(open(names))["scales"]
    assert L.choose_scale([np.array([1.5, 2.5])], forced.get("f1")) == 7
