"""TK-776b: ручки вкладки «Конструктор» страницы П-42 :8090 (сервер — ml_page_server.py, этот модуль лежит рядом в /data/pages/_src).

GET  /api/ctor/live            — прогон на «Сделках»: метка (каталог review_loop.sh, у которого res/trades.json того же времени, что `v` в data/trades/index.json), meta, summary,
                                 его граф (<прогон>/graph.json или <REVIEW>/graphs/<метка>.graph.json — если прогон шёл графом), готовность движка к графу, занятость.
POST /api/ctor/run {name, graph} — пишет граф в <REVIEW>/graphs/<name>.graph.json (там же, куда кладёт граф review_loop.sh --graph) и ставит юнит rv-run-<name>: ctor_run.sh <name> <файл> (review_srv.sh с графом → «Сделки», «Эквити»).
GET  /api/ctor/run?name=<метка> — состояние: running (юнит идёт; последний шаг лога) / done (сделок, Σ) / error (хвост лога) / wait_engine.
Один движок счёта за раз: проверка «занято» (юниты tk7*-run*, rv-run*) и запуск — под замком файла, как у /api/recalc (TK-754). Граф проверяется по форме: метки, ключи и значения —
только латиница, цифры и `. _ -`; произвольной строки в запуск не попадает. Метка чужого прогона (каталог review_loop.sh без графа конструктора) не перезаписывается."""
import glob
import json
import os
import re
import subprocess
import time

HERE = os.path.dirname(os.path.abspath(__file__))
CTOR = os.environ.get("CTOR_ROOT", "/data/p42-ctor")
REVIEW = os.environ.get("CTOR_REVIEW", "/data/p42-review")
RUNNER = os.environ.get("CTOR_RUNNER", os.path.join(HERE, "ctor_run.sh"))      # проверки — поддельный исполнитель
RUN_MAX_SEC = 1800
TAG_RE = re.compile(r"^[A-Za-z0-9_-]{1,40}$")
ID_RE = re.compile(r"^[A-Za-z0-9_]{1,24}$")
VAL_RE = re.compile(r"^[A-Za-z0-9_.-]{1,40}$")
KEYS_RE = re.compile(r"^[A-Za-z0-9_=. -]{0,8000}$")
TOP = {"v", "name", "side", "src", "ind", "sens", "act", "ui"}      # поля графа и блока — как у движка (TK-776a, graph.rs: лишнее — отказ)
BLK = {"id", "kind", "p", "in", "title", "ui"}
GRAPH_MAX = 64 << 10
COLS = ("ind", "sens", "act")
_probe = [0.0, False]


def _sh(args, timeout=20):
    return subprocess.run(args, capture_output=True, text=True, timeout=timeout)


def busy_units():
    out = _sh(["systemctl", "list-units", "--no-legend", "--state=active", "tk7*-run*", "rv-run*"]).stdout
    return [ln.split()[0] for ln in out.splitlines() if ln.split()]


def engine_ready():
    """Движок страницы и review_srv.sh принимают граф (ctor_run.sh --probe); ответ держится 60 с."""
    if time.time() - _probe[0] > 60:
        try:
            _probe[1] = _sh(["bash", RUNNER, "--probe"], 30).returncode == 0
        except Exception:      # noqa: BLE001
            _probe[1] = False
        _probe[0] = time.time()
    return _probe[1]


def _load(path):
    try:
        return json.load(open(path, encoding="utf-8"))
    except (OSError, ValueError):
        return None


def graph_of(tag):
    for p in ("%s/%s/graph.json" % (REVIEW, tag), "%s/graphs/%s.graph.json" % (REVIEW, tag)):
        g = _load(p)
        if g is not None:
            return g
    return None


def live(page_root):
    ix = _load(os.path.join(page_root, "data", "trades", "index.json")) or {}
    v, tag = ix.get("v"), None
    for p in glob.glob(REVIEW + "/*/res/trades.json"):
        if v is not None and int(os.path.getmtime(p)) == v:
            tag = p.split("/")[-3]
            break
    out = {"tag": tag, "engine": engine_ready(), "busy": busy_units()}
    if tag:
        out.update(meta=_load("%s/%s/meta.json" % (REVIEW, tag)), summary=_load("%s/%s/summary.json" % (REVIEW, tag)), graph=graph_of(tag))
    return out


def check_graph(g, name):
    """Форма графа; None — годен, иначе текст отказа."""
    if not isinstance(g, dict) or g.get("v") != 1:
        return "граф: нужен объект с v = 1"
    if set(g) - TOP:
        return "граф: лишние поля %s" % ", ".join(sorted(set(g) - TOP))
    src = g.get("src", {})
    if not isinstance(src, dict) or set(src) - {"keys"} or not KEYS_RE.match(str(src.get("keys", ""))):
        return "граф: src — только keys (k=v через пробел)"
    if g.get("ui") is not None and (not isinstance(g["ui"], dict) or g["ui"].get("layout") not in (None, "vertical", "horizontal")):
        return "граф: ui"
    if g.get("side", "short") not in ("short", "long"):
        return "граф: side"
    seen = set()
    for c in COLS:
        bl = g.get(c, [])
        if not isinstance(bl, list) or len(bl) > 64:
            return "граф: %s — список до 64 блоков" % c
        for b in bl:
            if not isinstance(b, dict) or not isinstance(b.get("id"), str) or not ID_RE.match(b["id"]) or b["id"] in seen:
                return "граф: блок без метки или метка повторяется"
            seen.add(b["id"])
            if set(b) - BLK or not isinstance(b.get("in", []), list) or not all(isinstance(x, str) and ID_RE.match(x) for x in b.get("in", [])):
                return "граф: блок %s — поля или провода" % b["id"]
            if "title" in b and not (isinstance(b["title"], str) and len(b["title"]) <= 60 and b["title"].isprintable()):
                return "граф: блок %s — имя" % b["id"]
            if not isinstance(b.get("kind"), str) or not ID_RE.match(b["kind"]):
                return "граф: блок %s — вид" % b["id"]
            p = b.get("p", {})
            if not isinstance(p, dict) or len(p) > 64:
                return "граф: блок %s — параметры" % b["id"]
            for k, x in p.items():
                if not ID_RE.match(k) or not (x is None or isinstance(x, (bool, int, float)) or (isinstance(x, str) and VAL_RE.match(x))):
                    return "граф: блок %s, ключ %s — значение" % (b["id"], k)
    g["name"] = name
    return None


def state(name):
    if not TAG_RE.match(name or ""):
        return {"state": "error", "msg": "нет метки"}
    d = "%s/runs/%s" % (CTOR, name)
    act = _sh(["systemctl", "is-active", "rv-run-" + name]).stdout.strip()
    tail = []
    try:
        tail = open(d + "/log", encoding="utf-8", errors="replace").read().splitlines()[-40:]
    except OSError:
        pass
    if act in ("active", "activating"):
        age = int(time.time() - os.path.getmtime(d)) if os.path.isdir(d) else 0
        step = next((ln for ln in reversed(tail) if ln.startswith(("ШАГ", "прогон", "wc", "n1", "%s-" % name))), "")
        return {"state": "running", "name": name, "sec": age, "msg": step[:200]}
    rc = None
    try:
        rc = int(open(d + "/rc").read().strip())
    except (OSError, ValueError):
        pass
    if rc == 0:
        return {"state": "done", "name": name, "summary": _load("%s/%s/summary.json" % (REVIEW, name))}
    if rc == 5:
        return {"state": "wait_engine", "name": name, "msg": "ждёт движок TK-776a"}
    if rc == 4:
        return {"state": "busy", "name": name, "msg": "занято: идёт счёт другого движка"}
    if rc is None and not tail:
        return {"state": "none", "name": name}
    return {"state": "error", "name": name, "rc": rc, "msg": "\n".join(tail[-8:])[-1200:]}


def start(body, lock_path=None):
    name, g = body.get("name"), body.get("graph")
    if not isinstance(name, str) or not TAG_RE.match(name):
        return {"state": "error", "msg": "имя: латиница, цифры, _ и - (до 40)"}
    if os.path.isdir("%s/%s" % (REVIEW, name)) and not os.path.exists("%s/graphs/%s.graph.json" % (REVIEW, name)):
        return {"state": "error", "msg": "имя занято прогоном review_loop.sh — другое имя"}
    raw = json.dumps(g, ensure_ascii=False) if g is not None else ""
    if len(raw) > GRAPH_MAX:
        return {"state": "error", "msg": "граф больше 64 КБ"}
    bad = check_graph(g, name)
    if bad:
        return {"state": "error", "msg": bad}
    if not engine_ready():
        return {"state": "wait_engine", "name": name, "msg": "ждёт движок TK-776a"}
    import fcntl      # только srv (Linux)
    os.makedirs(CTOR, exist_ok=True)
    os.makedirs(REVIEW + "/graphs", exist_ok=True)
    with open(lock_path or (CTOR + "/.lock"), "w") as lk:      # проверка «занято» и запуск — под замком: два нажатия не пройдут проверку одновременно
        fcntl.flock(lk, fcntl.LOCK_EX)
        if _sh(["systemctl", "is-active", "-q", "rv-run-" + name]).returncode == 0:
            return {"state": "running", "name": name, "msg": "уже считает"}
        b = busy_units()
        if b:
            return {"state": "busy", "name": name, "msg": "занято: " + ", ".join(b)}
        gp = "%s/graphs/%s.graph.json" % (REVIEW, name)
        with open(gp + ".tmp", "w", encoding="utf-8") as f:
            json.dump(g, f, ensure_ascii=False, indent=1)
        os.replace(gp + ".tmp", gp)
        d = "%s/runs/%s" % (CTOR, name)
        os.makedirs(d, exist_ok=True)
        for f in ("rc", "log"):
            try:
                os.remove(os.path.join(d, f))
            except OSError:
                pass
        _sh(["systemctl", "reset-failed", "rv-run-" + name])
        r = _sh(["systemd-run", "--quiet", "--unit", "rv-run-" + name, "-p", "MemoryMax=40G", "-p", "CPUQuota=490%", "-p", "Nice=10", "-p", "RuntimeMaxSec=%d" % RUN_MAX_SEC,
                 "-E", "THR=7", "bash", "-c", 'bash "$0" "$1" "$2" > "$3/log" 2>&1; echo $? > "$3/rc"', RUNNER, name, gp, d], 30)
        if r.returncode != 0:
            return {"state": "error", "name": name, "msg": "не запустилось: " + r.stderr.strip()[:200]}
    return {"state": "running", "name": name, "sec": 0, "msg": "запущено"}
