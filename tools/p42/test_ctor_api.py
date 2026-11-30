"""TK-776 (S0 page, M2): ручки «Конструктора» (ctor_api.py) и прогон ctor_run.sh — поддельные systemctl / systemd-run / review_srv.sh / упаковка / движок, без счёта.
Только Linux (fcntl): python3 tools/p42/test_ctor_api.py (София; pytest — тоже, если есть)."""
import json
import os
import subprocess
import sys
import threading
import time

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
    for k, v in (("CTOR_ROOT", tmp_path / "ctor"), ("CTOR_REVIEW", tmp_path / "review"), ("CTOR_PAGE", tmp_path / "page"), ("CTOR_EQ", tmp_path / "page" / "data" / "equity"),
                 ("P42_CODE", tmp_path / "code"), ("P42_BIN", tmp_path / "alpha"), ("PYV", sys.executable),
                 ("CTOR_PACK", "sync"), ("P42_ENGINE_SERVE", "")):      # TK-778: упаковка — в процессе прогона (без юнита rv-pack), движок — прежним вызовом
        monkeypatch.setenv(k, str(v))
    for d in ("code", "review", "page/data/trades", "page/data/equity", "page/data/book"):
        (tmp_path / d).mkdir(parents=True)
    (tmp_path / "page" / "data" / "trades" / "index.json").write_text('{"v": 1}')      # «Сделки» (Основной) — проверки: не тронуты пробным прогоном
    sys.modules.pop("ctor_api", None)
    import ctor_api
    st = {"busy": [], "calls": [], "hold": False, "active": set()}

    def sh(args, timeout=20):
        st["calls"].append(args)
        if args[0] == "systemctl":
            if args[1] == "list-units":
                return subprocess.CompletedProcess(args, 0, "\n".join("%s loaded active running x" % u for u in st["busy"] + sorted(st["active"])), "")
            if args[1] == "is-active":
                on = args[-1] in st["active"]
                return subprocess.CompletedProcess(args, 0 if on else 3, "active" if on else "inactive", "")
            return subprocess.CompletedProcess(args, 0, "", "")
        if args[0] == "systemd-run":      # поддельный systemd-run: команда после опций — сразу, в этом процессе; hold — юнит «ещё идёт»
            i = args.index("bash")
            r = subprocess.run(args[i:], capture_output=True, text=True, timeout=60)
            if st["hold"]:
                st["active"].add(args[args.index("--unit") + 1])
            return r
        return subprocess.run(args, capture_output=True, text=True, timeout=timeout)
    monkeypatch.setattr(ctor_api, "_sh", sh)
    return ctor_api, tmp_path, st


def graph(**p):
    return {"v": 1, "name": "x", "side": "short", "src": {"keys": "e=0.15"}, "ind": [{"id": "levels", "kind": "levels", "in": [], "p": {"tf": 60, "d": 0.5}}],
            "sens": [{"id": "feature", "kind": "feature", "in": [], "p": {"fa": "r15", "fo": None, "fv": None}}], "act": [{"id": "entry", "kind": "entry", "in": ["feature"], "p": {"e2": 0.05, **p}}], "ui": {"layout": "vertical"}}


def engine(t, ready=True, rc=0):
    """Поддельные review_srv.sh (проверяет NOPAGE=1 и P42_CODE; «Сделки» не трогает), tk741_pagedata.py, tk753_book.py и движок (`breakout graph lower`: блоки без name/ui/title)."""
    (t / "code" / "review_srv.sh").write_text('''TAG=$1; R=$CTOR_REVIEW/$TAG; [ "$NOPAGE" = 1 ] || exit 9; [ "$P42_CODE" = "$(dirname "$0")" ] || exit 8; [ -s "$P42_GRAPH" ] || exit 2
[ -f "$CTOR_REVIEW/rc" ] && { echo "СТОП: шаг"; exit $(cat "$CTOR_REVIEW/rc"); }
rm -rf $R; mkdir -p $R/res; cp $P42_GRAPH $R/graph.json; echo "ШАГ клетка: 0 с"; echo "ШАГ движок (wc, n1): 1 с"
echo '{"lo":"2026-09-25","hi":"2026-11-24","md5":"'$(md5sum "$2" | cut -d' ' -f1)'"}' > $R/meta.json; echo '{"n":2,"sum":2.0,"kinds":{"rt":1,"stop":1}}' > $R/summary.json
echo '[{"i":1000,"pnl":2.5,"gross":3.0,"fees":0.5,"entry_ms":1790300000000,"exit_ms":1790300600000},{"i":1001,"pnl":-0.5,"gross":0.0,"fees":0.5,"entry_ms":1790400000000,"exit_ms":1790480000000}]' > $R/res/trades.json
echo "ШАГ строки сделок: 0 с"
''')
    if not ready:      # review_srv.sh до TK-776a: без P42_GRAPH
        (t / "code" / "review_srv.sh").write_text("exit 2\n")
    (t / "code" / "tk741_pagedata.py").write_text('''import json, os, shutil, sys
rv, out = os.environ["TK745_REVIEW"], os.path.join(sys.argv[2], "data", "trades")
os.makedirs(out); json.dump({"v": int(os.path.getmtime(rv + "/res/trades.json")), "trades": json.load(open(rv + "/res/trades.json"))}, open(out + "/index.json", "w"))
print("data/trades: сделок 2")
''')
    (t / "code" / "tk753_book.py").write_text('import sys\nopen(sys.argv[4] if sys.argv[1] == "plan" else sys.argv[3] + "/x.json", "w").write("[]")\n')
    a = t / "alpha"
    a.write_text('''#!/bin/sh
# %s
[ "$1 $2 $3" = "breakout graph --help" ] && exit %d
if [ "$1 $2 $3" = "breakout graph lower" ]; then
  exec python3 -c 'import json, sys
g = json.load(open(sys.argv[1]))
bl = {c: [{k: v for k, v in b.items() if k not in ("title", "ui")} for b in g.get(c, [])] for c in ("ind", "sens", "act")}
if "BAD" in json.dumps(bl): sys.exit("граф: ключ zz не из блока entry")
print(json.dumps(bl, sort_keys=True))' "$4"
fi
exit 2
''' % ("--graph" if ready else "", 0 if ready else 2))
    a.chmod(0o755)
    if rc:
        (t / "review" / "rc").write_text(str(rc))


def test_check_graph(env):
    api, _, _ = env
    assert api.check_graph(graph(), "k1") is None
    g = graph(); g["sens"][0]["p"]["fa"] = ""; assert api.check_graph(g, "k1") is None      # выгрузка движка: fa = "" (признак не задан)
    assert api.check_graph(graph(e2="0.05 fw=1"), "k1")      # пробел в значении — отказ
    assert api.check_graph(graph(**{"e 2": 1}), "k1")
    g = graph(); g["act"].append(dict(g["act"][0])); assert api.check_graph(g, "k1")      # повтор метки
    g = graph(); g["v"] = 2; assert api.check_graph(g, "k1")
    g = graph(); g["src"] = {"keys": "e=1; rm -rf /"}; assert api.check_graph(g, "k1")
    g = graph(); g["extra"] = 1; assert api.check_graph(g, "k1")


def test_check_graph_v2(env):
    api, _, _ = env
    d = json.load(open(os.path.join(HERE, "..", "..", "src", "breakout", "graph", "default.graph.json"), encoding="utf-8"))
    assert api.check_graph(json.loads(json.dumps(d)), "k1") is None      # «по умолчанию» движка (V2-E)
    g = json.loads(json.dumps(d)); g["blocks"][0]["ui"] = {"pos": [1, 2]}; g["ui"]["pos"] = {"m1": [1, 2]}; assert api.check_graph(g, "k1") is None
    g = json.loads(json.dumps(d)); g["wires"].append(["m1.bars", "natr.bars; rm"]); assert api.check_graph(g, "k1")
    g = json.loads(json.dumps(d)); g["wires"].append(["m1.bars"]); assert api.check_graph(g, "k1")
    g = json.loads(json.dumps(d)); g["blocks"].append(dict(g["blocks"][0])); assert api.check_graph(g, "k1")      # повтор метки
    g = json.loads(json.dumps(d)); g["blocks"][3]["in"] = ["m1"]; assert api.check_graph(g, "k1")      # поле v1 в v2
    g = json.loads(json.dumps(d)); g["src"] = {"keys": ""}; assert api.check_graph(g, "k1")
    g = json.loads(json.dumps(d)); g["blocks"][3]["p"]["p"] = "30 x"; assert api.check_graph(g, "k1")


def test_wait_engine_names_refusal(env):
    api, t, st = env
    engine(t, ready=False)
    assert api.start({"graph": graph()})["state"] == "wait_engine"
    engine(t)
    api._probe[0] = 0
    assert api.start({"name": "bad name", "graph": graph()})["state"] == "error"
    r = api.start({"graph": graph(e2="BAD")})
    assert r["state"] == "error" and "не принят движком" in r["msg"] and "zz" in r["msg"], r
    (t / "review" / "fx300rk").mkdir()
    r = api.start({"name": "fx300rk", "graph": graph()})      # чужая метка review_loop.sh не перезаписывается — своя метка
    assert r["tag"] != "fx300rk" and r["tag"].startswith("c"), r
    assert not (t / "review" / "graphs" / "fx300rk.graph.json").exists()


def test_trial_run_cache_promote(env):
    api, t, st = env
    engine(t)
    live_ix = t / "page" / "data" / "trades" / "index.json"
    m0 = os.stat(live_ix).st_mtime_ns
    r = api.start({"name": "k2", "graph": graph(), "parent": "fx300rk", "label": "проба"})
    assert r["tag"] == "k2" and r["state"] in ("running", "done"), r
    run = [c for c in st["calls"] if c[0] == "systemd-run"]
    assert len(run) == 1 and "rv-run-k2" in run[0] and "P42_BIN=" + str(t / "alpha") in run[0]
    s = api.state("k2")
    log = (t / "ctor" / "runs" / "k2" / "log").read_text()
    assert s["state"] == "done", (s, log)
    assert s["n"] == 2 and s["sum"] == 2.0 and s["kinds"] == {"rt": 1, "stop": 1} and s["engine_md5"] == api.engine_md5() and s["parent"] == "fx300rk" and s["label"] == "проба"
    assert abs(s["dd"] - 0.5) < 1e-9 and s["sharpe"] is not None and s["flat_days"] > 50, s      # +2,5 → −0,5: просадка 0,5 $; максимум — первая сделка, дальше без нового
    assert log.count("ШАГ") == api.STEPS, log
    assert open(live_ix).read() == '{"v": 1}' and os.stat(live_ix).st_mtime_ns == m0      # «Сделки» не тронуты
    rt = json.load(open(t / "page" / "data" / "runs" / "k2" / "trades" / "index.json"))
    assert len(rt["trades"]) == 2 and not (t / "page" / "data" / "runs" / "k2" / ".pack").exists()
    eq = json.load(open(t / "page" / "data" / "equity" / "runs" / "k2.json"))
    assert eq["n"] == 2 and not (t / "page" / "data" / "equity" / "runs.json").exists()      # линия есть, в список «Эквити» не добавлена
    assert json.load(open(t / "review" / "graphs" / "k2.graph.json"))["name"] == "k2"
    # тот же граф (другие имя, раскладка, подпись блока) — готовый прогон сразу, без юнита
    g2 = graph(); g2["ui"] = {"layout": "horizontal"}; g2["act"][0]["title"] = "Вход"
    t0 = time.time()
    c = api.start({"name": "k2b", "graph": g2})
    assert c["state"] == "done" and c["tag"] == "k2" and c.get("cached") and time.time() - t0 < 2, c
    assert len([x for x in st["calls"] if x[0] == "systemd-run"]) == 1
    # правка значения — новый прогон
    d = api.start({"graph": graph(e2=0.1)})
    assert d["tag"] != "k2", d
    assert api.state(d["tag"])["state"] == "done"
    rows = api.runs()["runs"]
    assert [x["tag"] for x in rows] == [d["tag"], "k2"]
    assert api.graph_get("k2")["graph"]["name"] == "k2" and api.graph_get("nope")["state"] == "none"
    # «Сделать основным»
    assert api.promote({"tag": "nope"})["state"] == "error"
    p = api.promote({"tag": "k2"})
    assert p.get("promoted") and p["live_since"], p
    assert json.load(open(live_ix)) == rt
    lst = json.load(open(t / "page" / "data" / "equity" / "runs.json"))
    assert lst[0]["tag"] == "k2" and lst[0]["name"] == "проба"
    lv = api.live()
    assert lv["tag"] == "k2" and lv["live_since"] == p["live_since"] and lv["graph"]["name"] == "k2"
    p2 = api.promote({"tag": d["tag"]})
    assert p2.get("promoted") and api.live()["tag"] == d["tag"]
    assert [x["tag"] for x in api.runs()["runs"] if x["live_since"]] == [d["tag"]]      # указатель «Основной» — ровно на одной строке


def test_queue_one_engine(env):
    api, t, st = env
    engine(t)
    st["busy"] = ["tk773-run.service"]
    a = api.start({"graph": graph(e2=0.1)})
    b = api.start({"graph": graph(e2=0.2)})
    assert a["state"] == b["state"] == "queued" and a["pos"] == 1 and b["pos"] == 2 and "tk773-run" in b["msg"], (a, b)
    assert api.start({"graph": graph(e2=0.2)})["tag"] == b["tag"]      # тот же граф в очереди — та же строка
    assert not any(c[0] == "systemd-run" for c in st["calls"])
    st["busy"], st["hold"] = [], True
    ra = api.state(a["tag"])
    assert ra["state"] == "running" and ra["steps"] == api.STEPS and ra["step"] == api.STEPS, ra
    rb = api.state(b["tag"])
    assert rb["state"] == "queued" and rb["pos"] == 1 and "rv-run-" + a["tag"] in rb["msg"], rb      # один движок за раз: свой идущий прогон тоже «занято»
    st["active"].clear()
    assert api.state(a["tag"])["state"] == "done"      # насос: a кончился → b поставлен
    rb = api.state(b["tag"])
    assert rb["state"] == "running" and rb["expect"] is not None, rb
    st["active"].clear(); st["hold"] = False
    assert api.state(b["tag"])["state"] == "done"


def test_busy_requeue_and_error(env):
    api, t, st = env
    engine(t, rc=4)      # review_srv.sh: занято (код 4) — снова в очередь
    r = api.start({"graph": graph()})
    s = api.state(r["tag"])
    assert s["state"] in ("queued", "running"), s
    (t / "review" / "rc").write_text("3")
    for _ in range(3):
        s = api.state(r["tag"])
    assert s["state"] == "error" and "СТОП" in s["msg"], s


def test_runner_codes(env):
    api, t, _ = env
    engine(t, ready=False)
    g = t / "g.json"; g.write_text(json.dumps(graph()))
    r = subprocess.run(["bash", api.RUNNER, "k3", str(g)], capture_output=True, text=True)
    assert r.returncode == 5 and "TK-776a" in r.stdout
    assert subprocess.run(["bash", api.RUNNER, "--probe"]).returncode != 0


def test_live_legacy(env):
    api, t, _ = env
    page = t / "page"
    rv = t / "review" / "fx300rk" / "res"; rv.mkdir(parents=True)
    (rv / "trades.json").write_text("[]")
    (t / "review" / "fx300rk" / "meta.json").write_text('{"keys": "fw=30"}')
    (page / "data" / "trades" / "index.json").write_text(json.dumps({"v": int(os.path.getmtime(rv / "trades.json"))}))
    lv = api.live(str(page))
    assert lv["tag"] == "fx300rk" and lv["meta"] == {"keys": "fw=30"} and lv["graph"] is None and lv["busy"] == [] and lv["live_since"] is None
    assert api.state("nope")["state"] == "none" and api.state("bad tag")["state"] == "error"


def test_eq_stats(env):
    api, _, _ = env
    e = {"days": 3, "start_ms": 0, "d": [0, 1, 2], "t": [1 * 864e5, 2 * 864e5, 2.5 * 864e5], "v": [1.0, -2.0, 3.0]}
    sh, dd, fl = api.eq_stats(e)
    m, sd = 2 / 3, (((1 - 2 / 3) ** 2 + (-2 - 2 / 3) ** 2 + (3 - 2 / 3) ** 2) / 2) ** 0.5
    assert abs(sh - m / sd * 365 ** 0.5) < 1e-12 and dd == 2.0 and abs(fl - 1.5) < 1e-12      # новый максимум: сутки 1 и 2,5 → самый долгий срок без него 1,5 сут
    assert api.eq_stats(None) == (None, None, None)


def test_shared_engine_lock(env, monkeypatch):
    """/api/recalc (ml_page_server.start) и «Прогнать» — один замок: пока замок у одного, второй не проверяет «занято» и не запускает."""
    api, t, _ = env
    import ml_page_server as srv
    monkeypatch.setattr(srv, "ctor_api", api)
    monkeypatch.setattr(srv, "RECALC", str(t / "recalc"))
    monkeypatch.setattr(srv, "busy_units", lambda: ["tk773-run.service"])
    out = []
    with api.engine_lock():
        th = threading.Thread(target=lambda: out.append(srv.start([0] * len(srv.funnel_keys.LIMITS), 0)))
        th.start()
        time.sleep(0.5)
        assert not out      # ждёт замок
    th.join(10)
    assert out and out[0]["state"] == "busy", out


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
                f(*[e if a == "env" else mp if a == "monkeypatch" else tp for a in inspect.signature(f).parameters])
                for u in reversed(mp.undo):
                    u()
            n += 1
            print("ok", name)
    print("тестов: %d, все прошли" % n)
