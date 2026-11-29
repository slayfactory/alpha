"""TK-776b: ручки «Конструктора» (ctor_api.py) и прогон ctor_run.sh — поддельные systemctl / systemd-run / review_srv.sh / движок, без счёта. Только Linux (fcntl): python3 tools/p42/test_ctor_api.py (София; pytest — тоже, если есть)."""
import json
import os
import subprocess
import sys

try:
    import pytest
    fixture = pytest.fixture()
except ImportError:      # на Софии и srv pytest нет — свой запуск внизу
    def fixture(f):
        return f

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)


@fixture
def env(tmp_path, monkeypatch):
    for k, v in (("CTOR_ROOT", tmp_path / "ctor"), ("CTOR_REVIEW", tmp_path / "review"), ("CTOR_EQ", tmp_path / "eq"), ("P42_CODE", tmp_path / "code"), ("P42_BIN", tmp_path / "alpha")):
        monkeypatch.setenv(k, str(v))
    (tmp_path / "code").mkdir()
    (tmp_path / "review").mkdir()
    (tmp_path / "eq").mkdir()
    sys.modules.pop("ctor_api", None)
    import ctor_api
    st = {"busy": [], "calls": []}

    def sh(args, timeout=20):
        st["calls"].append(args)
        if args[0] == "systemctl":
            out = "\n".join("%s loaded active running x" % u for u in st["busy"]) if args[1] == "list-units" else "inactive"
            return subprocess.CompletedProcess(args, 0 if args[1] != "is-active" else 3, out, "")
        if args[0] == "systemd-run":      # поддельный systemd-run: команда после опций — сразу, в этом процессе
            i = args.index("bash")
            return subprocess.run(args[i:], capture_output=True, text=True, timeout=60)
        return subprocess.run(args, capture_output=True, text=True, timeout=timeout)
    monkeypatch.setattr(ctor_api, "_sh", sh)
    return ctor_api, tmp_path, st


def graph(**p):
    return {"v": 1, "name": "x", "side": "short", "src": {"keys": "e=0.15"}, "ind": [{"id": "levels", "kind": "levels", "in": [], "p": {"tf": 60, "d": 0.5}}],
            "sens": [{"id": "feature", "kind": "feature", "in": [], "p": {"fa": "r15", "fo": None, "fv": None}}], "act": [{"id": "entry", "kind": "entry", "in": ["feature"], "p": {"e2": 0.05, **p}}], "ui": {"layout": "vertical"}}


def engine(t, ready=True):
    (t / "code" / "review_srv.sh").write_text('''TAG=$1; R=$CTOR_REVIEW/$TAG; mkdir -p $R/res; [ -s "$P42_GRAPH" ] || exit 2; cp $P42_GRAPH $R/graph.json
echo '{"lo":"2026-09-25","hi":"2026-11-24"}' > $R/meta.json; echo '{"n":1,"sum":2.5}' > $R/summary.json
echo '[{"i":1000,"pnl":2.5,"gross":3.0,"fees":0.5,"entry_ms":1790300000000,"exit_ms":1790300600000}]' > $R/res/trades.json; echo "ШАГ движок: 1 с"
''' + ("# GRAPH\n" if ready else ""))
    (t / "alpha").write_bytes(b"\0bin --graph\0" if ready else b"\0bin\0")


def test_check_graph(env):
    api, _, _ = env
    assert api.check_graph(graph(), "k1") is None
    assert api.check_graph(graph(e2="0.05 fw=1"), "k1")      # пробел в значении — отказ
    assert api.check_graph(graph(**{"e 2": 1}), "k1")
    g = graph(); g["act"].append(dict(g["act"][0])); assert api.check_graph(g, "k1")      # повтор метки
    g = graph(); g["v"] = 2; assert api.check_graph(g, "k1")
    g = graph(); g["src"] = {"keys": "e=1; rm -rf /"}; assert api.check_graph(g, "k1")
    g = graph(); g["extra"] = 1; assert api.check_graph(g, "k1")


def test_wait_engine_busy_and_names(env):
    api, t, st = env
    engine(t, ready=False)
    assert api.start({"name": "k1", "graph": graph()})["state"] == "wait_engine"
    engine(t)
    api._probe[0] = 0
    assert api.start({"name": "bad name", "graph": graph()})["state"] == "error"
    (t / "review" / "fx300rk").mkdir()
    assert "занято прогоном" in api.start({"name": "fx300rk", "graph": graph()})["msg"]      # чужой прогон review_loop.sh не перезаписывается
    st["busy"] = ["tk773-run.service"]
    r = api.start({"name": "k1", "graph": graph()})
    assert r["state"] == "busy" and "tk773-run" in r["msg"]
    assert not any(c[0] == "systemd-run" for c in st["calls"])


def test_run_fake_runner(env):
    api, t, st = env
    engine(t)
    r = api.start({"name": "k2", "graph": graph()})
    assert r["state"] == "running", r
    run = [c for c in st["calls"] if c[0] == "systemd-run"][0]
    assert "rv-run-k2" in run and run[-3:] == ["k2", str(t / "review" / "graphs" / "k2.graph.json"), str(t / "ctor" / "runs" / "k2")]
    s = api.state("k2")
    assert s["state"] == "done" and s["summary"] == {"n": 1, "sum": 2.5}, (s, (t / "ctor" / "runs" / "k2" / "log").read_text())
    assert json.load(open(t / "review" / "k2" / "graph.json"))["name"] == "k2"
    eq = json.load(open(t / "eq" / "runs.json"))
    assert eq[0]["tag"] == "k2" and json.load(open(t / "eq" / "runs" / "k2.json"))["n"] == 1      # «Эквити»: прогон первым


def test_runner_codes(env):
    api, t, _ = env
    engine(t, ready=False)
    g = t / "g.json"; g.write_text(json.dumps(graph()))
    r = subprocess.run(["bash", api.RUNNER, "k3", str(g)], capture_output=True, text=True)
    assert r.returncode == 5 and "TK-776a" in r.stdout
    assert subprocess.run(["bash", api.RUNNER, "--probe"]).returncode != 0


def test_live_and_state(env, tmp_path):
    api, t, _ = env
    page = tmp_path / "page"; (page / "data" / "trades").mkdir(parents=True)
    rv = t / "review" / "fx300rk" / "res"; rv.mkdir(parents=True)
    (rv / "trades.json").write_text("[]")
    (t / "review" / "fx300rk" / "meta.json").write_text('{"keys": "fw=30"}')
    (page / "data" / "trades" / "index.json").write_text(json.dumps({"v": int(os.path.getmtime(rv / "trades.json"))}))
    lv = api.live(str(page))
    assert lv["tag"] == "fx300rk" and lv["meta"] == {"keys": "fw=30"} and lv["graph"] is None and lv["busy"] == []
    d = t / "ctor" / "runs" / "k4"; d.mkdir(parents=True)
    (d / "rc").write_text("3\n"); (d / "log").write_text("СТОП: движок wc\n")
    s = api.state("k4")
    assert s["state"] == "error" and "СТОП" in s["msg"]
    assert api.state("nope")["state"] == "none"


if __name__ == "__main__":
    import inspect
    import pathlib
    import tempfile

    class MP:
        def __init__(self):
            self.undo = []

        def setenv(self, k, v):
            self.undo.append(lambda o=os.environ.get(k): os.environ.pop(k, None) if o is None else os.environ.__setitem__(k, o))
            os.environ[k] = v

        def setattr(self, o, k, v):
            self.undo.append(lambda old=getattr(o, k): setattr(o, k, old))
            setattr(o, k, v)

    n = 0
    for name, f in sorted(globals().copy().items()):
        if name.startswith("test_") and callable(f):
            with tempfile.TemporaryDirectory() as d:
                mp, tp = MP(), pathlib.Path(d)
                e = env(tp, mp)
                f(*[e if a == "env" else tp for a in inspect.signature(f).parameters])
                for u in reversed(mp.undo):
                    u()
            n += 1
            print("ok", name)
    print("тестов: %d, все прошли" % n)
