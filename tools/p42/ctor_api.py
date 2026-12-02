"""TK-776: ручки вкладки «Конструктор» страницы П-42 :8090 (сервер — ml_page_server.py, этот модуль лежит рядом в /data/pages/_src).

M2 — пробные прогоны (дизайн TK-776 v2 §8–§9): прогон никогда не трогает «Сделки» (review_srv.sh с NOPAGE=1); сделки прогона — data/runs/<метка>/trades/ страницы («Сделки» #trades/<метка>),
линия «Эквити» — data/equity/runs/<метка>.json (без записи в runs.json); каждый прогон — строка ctor_run в БД srv (sqlite <CTOR>/ctor.sqlite, В-179).
  GET  /api/ctor/live              — «Основной»: строка ctor_run с live_since (если её сделки и есть «Сделки»), иначе каталог review_loop.sh, у которого res/trades.json того же времени,
                                     что `v` в data/trades/index.json; meta, summary, граф, готовность движка к графу, занятость, live_since.
  POST /api/ctor/run {graph, parent?, label?, name?} — граф опускается движком (`breakout graph lower`) → graph_hash = sha256(строка ключей и Debug параметров + lo + hi);
                                     тот же хэш и тот же md5 движка — готовый прогон сразу (cached: true); иначе строка в очередь (queued) → насос ставит юнит rv-run-<метка> (ctor_run.sh).
  GET  /api/ctor/run?tag=|name=    — queued (место в очереди, что занято) / running (сек, ожидаемо — среднее 5 последних, шаг i из n) / done (числа) / error (хвост лога).
  GET  /api/ctor/runs              — строки ctor_run, новые первыми.   GET /api/ctor/graph?tag= — граф прогона.
  POST /api/ctor/promote {tag}     — «Сделать основным»: сделки прогона → data/trades (подмена каталога), «Эквити» — первым, live_since — на этой строке.
Один движок счёта за раз: насос (поток сервера раз в 3 с и каждый запрос) ставит следующий из очереди, только когда нет активных юнитов tk7*-run*, rv-run*;
проверка «занято» и запуск — под общим замком движка engine_lock() (тот же у /api/recalc, TK-754). Граф проверяется по форме: метки, ключи и значения — только латиница, цифры и `. _ -`."""
import contextlib
import datetime as dt
import glob
import hashlib
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
CTOR = os.environ.get("CTOR_ROOT", "/data/p42-ctor")
REVIEW = os.environ.get("CTOR_REVIEW", "/data/p42-review")
PAGE = os.environ.get("CTOR_PAGE", "/data/pages/ml")
EQ = os.environ.get("CTOR_EQ", PAGE + "/data/equity")
BIN = os.environ.get("P42_BIN", "/data/p42-live/bin/alpha")
RUNNER = os.environ.get("CTOR_RUNNER", os.path.join(HERE, "ctor_run.sh"))      # checks — a stub runner
LOCK = os.environ.get("CTOR_LOCK", CTOR + "/.engine.lock")      # the engine's shared lock: «Run» and /api/recalc
LO, HI = "2026-09-25", "2026-11-24"      # two months of «Trades» (TK-767); the same in ctor_run.sh
STEPS = 4      # «ШАГ» (STEP) lines in the run log: cell, engine, trade rows (review_srv.sh) + equity (ctor_run.sh); TK-778: packing and ticks — after readiness, unit rv-pack-<label>
RUN_MAX_SEC = 1800
TAG_RE = re.compile(r"^[A-Za-z0-9_-]{1,40}$")
ID_RE = re.compile(r"^[A-Za-z0-9_]{1,24}$")
VAL_RE = re.compile(r"^[A-Za-z0-9_.-]{0,40}$")      # an empty string — the feature is not set (the engine dump's `fa`)
KEYS_RE = re.compile(r"^[A-Za-z0-9_=. -]{0,8000}$")
TOP = {"v", "name", "side", "src", "ind", "sens", "act", "ui"}      # graph and block fields — as in the engine (TK-776a, graph.rs: anything extra is rejected)
BLK = {"id", "kind", "p", "in", "title", "ui"}
GRAPH_MAX = 64 << 10
COLS = ("ind", "sens", "act")
TOP2 = {"v", "name", "side", "preset", "blocks", "wires", "ui"}      # graph v2 (TK-776 V2, graph/v2.rs): blocks and wires
BLK2 = {"id", "kind", "p", "title", "ui"}
PORT_RE = re.compile(r"^[A-Za-z0-9_]{1,24}\.[A-Za-z0-9_]{1,24}$")
_probe = [0.0, False]
_md5 = {}
SCHEMA = """CREATE TABLE IF NOT EXISTS ctor_run(
  tag TEXT PRIMARY KEY, parent_tag TEXT, label TEXT, star INTEGER NOT NULL DEFAULT 0, created_utc TEXT NOT NULL, graph_hash TEXT NOT NULL, engine_md5 TEXT,
  lo TEXT, hi TEXT, state TEXT NOT NULL, sec INTEGER, n INTEGER, sum REAL, sharpe REAL, dd REAL, flat_days REAL, kinds_json TEXT, live_since TEXT,
  started_utc TEXT, msg TEXT);
CREATE INDEX IF NOT EXISTS ctor_run_hash ON ctor_run(graph_hash, engine_md5);"""
ROW = ("tag", "parent_tag", "label", "star", "created_utc", "graph_hash", "engine_md5", "lo", "hi", "state", "sec", "n", "sum", "sharpe", "dd", "flat_days", "kinds_json",
       "live_since", "started_utc", "msg")


def _sh(args, timeout=20):
    return subprocess.run(args, capture_output=True, text=True, timeout=timeout)


def _now():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def _ts(s):
    return dt.datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=dt.timezone.utc).timestamp()


@contextlib.contextmanager
def engine_lock():
    """Общий замок движка: проверка «занято» и запуск юнита счёта — только под ним, у всех ручек страницы (/api/ctor/*, /api/recalc)."""
    import fcntl      # srv only (Linux)
    os.makedirs(os.path.dirname(LOCK), exist_ok=True)
    with open(LOCK, "w") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        yield


def db():
    os.makedirs(CTOR, exist_ok=True)
    c = sqlite3.connect(CTOR + "/ctor.sqlite", timeout=30, isolation_level=None)
    c.row_factory = sqlite3.Row
    c.executescript(SCHEMA)
    return c


def _row(c, tag):
    r = c.execute("SELECT * FROM ctor_run WHERE tag = ?", (tag,)).fetchone()
    return dict(r) if r else None


def busy_units():
    out = _sh(["systemctl", "list-units", "--no-legend", "--state=active", "tk7*-run*", "rv-run*"]).stdout
    return [ln.split()[0] for ln in out.splitlines() if ln.split()]


def engine_ready():
    """Движок и review_srv.sh принимают граф (ctor_run.sh --probe); ответ держится 60 с."""
    if time.time() - _probe[0] > 60:
        try:
            _probe[1] = _sh(["bash", RUNNER, "--probe"], 30).returncode == 0
        except Exception:      # noqa: BLE001
            _probe[1] = False
        _probe[0] = time.time()
    return _probe[1]


def engine_md5():
    p = os.path.realpath(BIN)
    try:
        st = os.stat(p)
    except OSError:
        return None
    k = (p, st.st_mtime_ns, st.st_size)
    if k not in _md5:
        h = hashlib.md5()
        with open(p, "rb") as f:
            for blk in iter(lambda: f.read(1 << 20), b""):
                h.update(blk)
        _md5.clear()
        _md5[k] = h.hexdigest()
    return _md5[k]


def lowered(path):
    """Граф → то, что увидит движок: `breakout graph lower` (строка ключей и Debug всех параметров). (текст, None) или (None, отказ движка)."""
    r = _sh([BIN, "breakout", "graph", "lower", path], 60)
    if r.returncode != 0:
        return None, (r.stderr or r.stdout).strip()[-400:] or "движок: код %d" % r.returncode
    return r.stdout.strip(), None


def graph_hash(low):
    return hashlib.sha256(("%s\n%s\n%s" % (low, LO, HI)).encode()).hexdigest()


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


def _trades_v(d):
    return (_load(os.path.join(d, "index.json")) or {}).get("v")


def live(page_root=None):
    page_root = page_root or PAGE
    v = _trades_v(os.path.join(page_root, "data", "trades"))
    tag, since = None, None
    try:
        with contextlib.closing(db()) as c:
            r = c.execute("SELECT tag, live_since FROM ctor_run WHERE live_since IS NOT NULL ORDER BY live_since DESC LIMIT 1").fetchone()
        if r and v is not None and _trades_v(os.path.join(page_root, "data", "runs", r["tag"], "trades")) == v:      # «Trades» has not been re-uploaded by review_loop.sh since then
            tag, since = r["tag"], r["live_since"]
    except sqlite3.Error:
        pass
    if tag is None:
        for p in glob.glob(REVIEW + "/*/res/trades.json"):
            if v is not None and int(os.path.getmtime(p)) == v:
                tag = p.split("/")[-3]
                break
    out = {"tag": tag, "live_since": since, "engine": engine_ready(), "busy": busy_units()}
    if tag:
        out.update(meta=_load("%s/%s/meta.json" % (REVIEW, tag)), summary=_load("%s/%s/summary.json" % (REVIEW, tag)), graph=graph_of(tag))
    return out


def check_p(b):
    p = b.get("p", {})
    if not isinstance(p, dict) or len(p) > 64:
        return "граф: блок %s — параметры" % b["id"]
    for k, x in p.items():
        if not ID_RE.match(k) or not (x is None or isinstance(x, (bool, int, float)) or (isinstance(x, str) and VAL_RE.match(x))):
            return "граф: блок %s, ключ %s — значение" % (b["id"], k)
    return None


def check_ui(g):
    return g.get("ui") is not None and (not isinstance(g["ui"], dict) or g["ui"].get("layout") not in (None, "vertical", "horizontal"))


def check_graph2(g, name):
    """Граф v2: только форма (виды, гнёзда, типы, обязательные — проверяет движок `graph lower`)."""
    if set(g) - TOP2:
        return "граф: лишние поля %s" % ", ".join(sorted(set(g) - TOP2))
    if check_ui(g):
        return "граф: ui"
    if g.get("side", "short") not in ("short", "long"):
        return "граф: side"
    if g.get("preset") is not None and not (isinstance(g["preset"], str) and ID_RE.match(g["preset"])):
        return "граф: preset"
    bl, ws = g.get("blocks", []), g.get("wires", [])
    if not isinstance(bl, list) or len(bl) > 96:
        return "граф: blocks — список до 96 блоков"
    if not isinstance(ws, list) or len(ws) > 512:
        return "граф: wires — список до 512 проводов"
    seen = set()
    for b in bl:
        if not isinstance(b, dict) or not isinstance(b.get("id"), str) or not ID_RE.match(b["id"]) or b["id"] in seen:
            return "граф: блок без метки или метка повторяется"
        seen.add(b["id"])
        if set(b) - BLK2:
            return "граф: блок %s — поля" % b["id"]
        if "title" in b and not (isinstance(b["title"], str) and len(b["title"]) <= 60 and b["title"].isprintable()):
            return "граф: блок %s — имя" % b["id"]
        if not isinstance(b.get("kind"), str) or not re.match(r"^[A-Za-z0-9_.]{1,32}$", b["kind"]):
            return "граф: блок %s — вид" % b["id"]
        if b.get("ui") is not None and not isinstance(b["ui"], dict):
            return "граф: блок %s — ui" % b["id"]
        bad = check_p(b)
        if bad:
            return bad
    for w in ws:
        if not (isinstance(w, list) and len(w) == 2 and all(isinstance(x, str) and PORT_RE.match(x) for x in w)):
            return "граф: провод — [\"<id>.<выход>\", \"<id>.<гнездо>\"]"
    g["name"] = name
    return None


def check_graph(g, name):
    """Форма графа; None — годен, иначе текст отказа."""
    if isinstance(g, dict) and g.get("v") == 2:
        return check_graph2(g, name)
    if not isinstance(g, dict) or g.get("v") != 1:
        return "граф: нужен объект с v = 1 или 2"
    if set(g) - TOP:
        return "граф: лишние поля %s" % ", ".join(sorted(set(g) - TOP))
    src = g.get("src", {})
    if not isinstance(src, dict) or set(src) - {"keys"} or not KEYS_RE.match(str(src.get("keys", ""))):
        return "граф: src — только keys (k=v через пробел)"
    if check_ui(g):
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
            bad = check_p(b)
            if bad:
                return bad
    g["name"] = name
    return None


def eq_stats(e):
    """Как eqStats страницы (Ctor.tsx): Шарп по суткам (годовой, √365), просадка $ от максимума, самый долгий срок без нового максимума (сутки)."""
    if not e or not e.get("v"):
        return None, None, None
    day = [0.0] * e["days"]
    for d, v in zip(e["d"], e["v"]):
        day[d] += v
    m = sum(day) / len(day)
    sd = (sum((x - m) ** 2 for x in day) / max(1, len(day) - 1)) ** 0.5
    cum = peak = dd = flat = 0.0
    last = e["start_ms"]
    for t, v in zip(e["t"], e["v"]):
        cum += v
        if cum > peak:
            flat, peak, last = max(flat, t - last), cum, t
        dd = max(dd, peak - cum)
    flat = max(flat, e["start_ms"] + e["days"] * 864e5 - last)
    return (m / sd * 365 ** 0.5 if sd > 0 else None), dd, flat / 864e5


def _log(tag):
    try:
        return open("%s/runs/%s/log" % (CTOR, tag), encoding="utf-8", errors="replace").read().splitlines()
    except OSError:
        return []


def _expect(c):
    xs = [r[0] for r in c.execute("SELECT sec FROM ctor_run WHERE state = 'done' AND sec IS NOT NULL ORDER BY started_utc DESC LIMIT 5")]
    return round(sum(xs) / len(xs)) if xs else None


def _finish(c, r):
    """Юнит прогона кончился: rc → done (числа из summary.json и линии «Эквити») / снова в очередь (занято, код 4) / error."""
    tag, d = r["tag"], "%s/runs/%s" % (CTOR, r["tag"])
    rc = None
    try:
        rc = int(open(d + "/rc").read().strip())
    except (OSError, ValueError):
        pass
    sec = int(time.time() - _ts(r["started_utc"])) if r["started_utc"] else None
    if rc == 0:
        sm = _load("%s/%s/summary.json" % (REVIEW, tag)) or {}
        meta = _load("%s/%s/meta.json" % (REVIEW, tag)) or {}
        sh, dd, fl = eq_stats(_load("%s/runs/%s.json" % (EQ, tag)))
        c.execute("UPDATE ctor_run SET state='done', sec=?, n=?, sum=?, sharpe=?, dd=?, flat_days=?, kinds_json=?, engine_md5=COALESCE(?, engine_md5), msg=NULL WHERE tag=?",
                  (sec, sm.get("n"), sm.get("sum"), sh, dd, fl, json.dumps(sm.get("kinds") or {}, ensure_ascii=False), meta.get("md5"), tag))
    elif rc == 4:      # another engine took the slot between the check and the start — back to the queue, to its own place
        c.execute("UPDATE ctor_run SET state='queued', started_utc=NULL WHERE tag=?", (tag,))
    else:
        tail = _log(tag)[-8:]
        msg = "ждёт движок TK-776a" if rc == 5 else ("\n".join(tail)[-1200:] if tail else "юнит остановлен без кода (лимит %d с или сбой)" % RUN_MAX_SEC)
        c.execute("UPDATE ctor_run SET state='error', sec=?, msg=? WHERE tag=?", (sec, msg, tag))


def _launch(c, r):
    tag, d = r["tag"], "%s/runs/%s" % (CTOR, r["tag"])
    os.makedirs(d, exist_ok=True)
    for f in ("rc", "log"):
        with contextlib.suppress(OSError):
            os.remove(os.path.join(d, f))
    _sh(["systemctl", "reset-failed", "rv-run-" + tag])
    c.execute("UPDATE ctor_run SET state='running', started_utc=?, msg=NULL WHERE tag=?", (_now(), tag))
    gp = "%s/graphs/%s.graph.json" % (REVIEW, tag)
    x = _sh(["systemd-run", "--quiet", "--unit", "rv-run-" + tag, "-p", "MemoryMax=40G", "-p", "CPUQuota=490%", "-p", "Nice=10", "-p", "RuntimeMaxSec=%d" % RUN_MAX_SEC,
             "-E", "THR=7", "-E", "P42_BIN=" + BIN, "-E", "CTOR_PAGE=" + PAGE, "-E", "CTOR_EQ=" + EQ, "-E", "CTOR_REVIEW=" + REVIEW, "bash", "-c", 'bash "$0" "$1" "$2" > "$3/log" 2>&1; echo $? > "$3/rc"', RUNNER, tag, gp, d], 60)
    if x.returncode != 0:
        c.execute("UPDATE ctor_run SET state='error', msg=? WHERE tag=?", ("не запустилось: " + x.stderr.strip()[:200], tag))


def pump():
    """Очередь: кончившиеся юниты → итог; движок свободен → следующий из очереди. Под общим замком движка."""
    with engine_lock(), contextlib.closing(db()) as c:
        for r in [dict(x) for x in c.execute("SELECT * FROM ctor_run WHERE state = 'running'")]:
            if _sh(["systemctl", "is-active", "rv-run-" + r["tag"]]).stdout.strip() not in ("active", "activating"):
                _finish(c, r)
        if c.execute("SELECT 1 FROM ctor_run WHERE state = 'running'").fetchone() or busy_units():
            return
        r = c.execute("SELECT * FROM ctor_run WHERE state = 'queued' ORDER BY created_utc, rowid LIMIT 1").fetchone()
        if r:
            _launch(c, dict(r))


def start_pump(every=3.0):
    def loop():
        while True:
            try:
                pump()
            except Exception as e:      # noqa: BLE001
                print("ctor pump:", e, file=sys.stderr)
            time.sleep(every)
    threading.Thread(target=loop, daemon=True, name="ctor-pump").start()


def _public(r, c, cached=False):
    out = {"state": r["state"], "tag": r["tag"], "name": r["tag"], "label": r["label"], "parent": r["parent_tag"], "graph_hash": r["graph_hash"], "engine_md5": r["engine_md5"],
           "lo": r["lo"], "hi": r["hi"], "created_utc": r["created_utc"], "live_since": r["live_since"], "star": r["star"]}
    if cached:
        out["cached"] = True
    if r["state"] == "queued":
        out["pos"] = c.execute("SELECT COUNT(*) FROM ctor_run WHERE state = 'queued' AND (created_utc < ? OR (created_utc = ? AND rowid <= (SELECT rowid FROM ctor_run WHERE tag = ?)))",
                               (r["created_utc"], r["created_utc"], r["tag"])).fetchone()[0]
        out["busy"] = busy_units()
        out["msg"] = "в очереди: %d-й%s" % (out["pos"], (" · занято: " + ", ".join(out["busy"])) if out["busy"] else "")
        out["expect"] = _expect(c)
    elif r["state"] == "running":
        log = _log(r["tag"])
        steps = [ln for ln in log if ln.startswith("ШАГ")]
        out.update(sec=int(time.time() - _ts(r["started_utc"])) if r["started_utc"] else 0, expect=_expect(c), step=len(steps), steps=STEPS,
                   msg=(steps[-1] if steps else next((ln for ln in reversed(log) if ln.strip()), ""))[:200])
    elif r["state"] == "done":
        kinds = json.loads(r["kinds_json"] or "{}")
        out.update(sec=r["sec"], n=r["n"], sum=r["sum"], sharpe=r["sharpe"], dd=r["dd"], flat_days=r["flat_days"], kinds=kinds,
                   summary={"n": r["n"], "sum": r["sum"], "kinds": kinds}, trades="data/runs/%s/trades/" % r["tag"], equity="data/equity/runs/%s.json" % r["tag"])
    else:
        out.update(sec=r["sec"], msg=r["msg"] or "")
    return out


def state(tag):
    if not TAG_RE.match(tag or ""):
        return {"state": "error", "msg": "нет метки"}
    try:      # the pump — and the server thread; here — so that the response does not wait for its tick
        pump()
    except Exception as e:      # noqa: BLE001
        print("ctor pump:", e, file=sys.stderr)
    with contextlib.closing(db()) as c:
        r = _row(c, tag)
        return _public(r, c) if r else {"state": "none", "tag": tag, "name": tag}


def runs(limit=300):
    with contextlib.closing(db()) as c:
        return {"runs": [{k: x[k] for k in ROW} for x in c.execute("SELECT * FROM ctor_run ORDER BY created_utc DESC, rowid DESC LIMIT ?", (limit,))]}


def graph_get(tag):
    if not TAG_RE.match(tag or ""):
        return {"state": "error", "msg": "нет метки"}
    g = graph_of(tag)
    return {"tag": tag, "graph": g} if g is not None else {"state": "none", "tag": tag}


def _taken(c, t):
    return _row(c, t) is not None or os.path.exists("%s/%s" % (REVIEW, t)) or os.path.exists("%s/graphs/%s.graph.json" % (REVIEW, t))


def _new_tag(c):
    base = "c" + (dt.datetime.now(dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%m%d-%H%M%S")      # GMT+4 time
    for k in range(100):
        t = base + ("" if k == 0 else "-%d" % k)
        if not _taken(c, t):
            return t
    raise RuntimeError("метки кончились")


def start(body):
    g, parent, label, name = body.get("graph"), body.get("parent"), body.get("label"), body.get("name")
    if parent is not None and not (isinstance(parent, str) and TAG_RE.match(parent)):
        return {"state": "error", "msg": "parent: метка"}
    if label is not None and not (isinstance(label, str) and len(label) <= 80 and label.isprintable()):
        return {"state": "error", "msg": "label: до 80 печатных знаков"}
    if name is not None and not (isinstance(name, str) and TAG_RE.match(name)):
        return {"state": "error", "msg": "имя: латиница, цифры, _ и - (до 40)"}
    raw = json.dumps(g, ensure_ascii=False) if g is not None else ""
    if len(raw) > GRAPH_MAX:
        return {"state": "error", "msg": "граф больше 64 КБ"}
    bad = check_graph(g, name or "x")
    if bad:
        return {"state": "error", "msg": bad}
    if not engine_ready():
        return {"state": "wait_engine", "msg": "ждёт движок TK-776a"}
    md5 = engine_md5()
    os.makedirs(CTOR + "/tmp", exist_ok=True)
    os.makedirs(REVIEW + "/graphs", exist_ok=True)
    tmp = "%s/tmp/%d-%d.graph.json" % (CTOR, os.getpid(), threading.get_ident())
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(g, f, ensure_ascii=False, indent=1)
    try:
        low, err = lowered(tmp)
        if err:
            return {"state": "error", "msg": "граф не принят движком: " + err}
        h = graph_hash(low)
        with engine_lock(), contextlib.closing(db()) as c:
            for r in c.execute("SELECT * FROM ctor_run WHERE graph_hash = ? AND engine_md5 = ? AND state IN ('done', 'running', 'queued') ORDER BY created_utc DESC", (h, md5)):
                r = dict(r)
                if r["state"] != "done" or os.path.exists("%s/runs/%s.json" % (EQ, r["tag"])):      # the same graph with the same engine — a finished (or already running) run
                    return _public(r, c, cached=r["state"] == "done")
            tag = name if name and not _taken(c, name) else _new_tag(c)
            g["name"] = tag
            gp = "%s/graphs/%s.graph.json" % (REVIEW, tag)
            with open(gp + ".tmp", "w", encoding="utf-8") as f:
                json.dump(g, f, ensure_ascii=False, indent=1)
            os.replace(gp + ".tmp", gp)
            c.execute("INSERT INTO ctor_run(tag, parent_tag, label, created_utc, graph_hash, engine_md5, lo, hi, state) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'queued')",
                      (tag, parent, label or name, _now(), h, md5, LO, HI))
    finally:
        with contextlib.suppress(OSError):
            os.remove(tmp)
    return state(tag)


def promote(body):
    """«Сделать основным»: сделки прогона → data/trades (копия рядом и подмена каталога), «Эквити» — первым в runs.json, live_since — на этой строке (у остальных NULL)."""
    tag = body.get("tag")
    if not isinstance(tag, str) or not TAG_RE.match(tag):
        return {"state": "error", "msg": "нет метки"}
    src = "%s/data/runs/%s/trades" % (PAGE, tag)
    with engine_lock(), contextlib.closing(db()) as c:
        r = _row(c, tag)
        if not r or r["state"] != "done":
            return {"state": "error", "tag": tag, "msg": "прогон не готов"}
        if not os.path.exists(src + "/index.json"):
            if _sh(["systemctl", "is-active", "rv-pack-" + tag]).stdout.strip() in ("active", "activating"):      # TK-778: packing happens after the run is ready
                return {"state": "error", "tag": tag, "msg": "сделки прогона ещё упаковываются — повторить через минуту"}
            return {"state": "error", "tag": tag, "msg": "нет сделок прогона (%s)" % src}
        dst = "%s/data/trades" % PAGE
        shutil.rmtree(dst + ".new", ignore_errors=True)
        shutil.copytree(src, dst + ".new")
        shutil.rmtree(dst + ".old", ignore_errors=True)
        if os.path.isdir(dst):
            os.rename(dst, dst + ".old")
        os.rename(dst + ".new", dst)
        shutil.rmtree(dst + ".old", ignore_errors=True)
        x = _sh([sys.executable, "-I", "-c", 'import sys; sys.path.insert(0, sys.argv[1]); import eq_runs; sys.argv = ["eq_runs"] + sys.argv[2:]; exec(eq_runs.REMOTE)',
                 HERE, EQ, "add", tag, r["label"] or ("конструктор: " + tag), "1", REVIEW], 60)
        if x.returncode != 0:
            return {"state": "error", "tag": tag, "msg": "«Сделки» выложены, «Эквити» — нет: " + (x.stderr or x.stdout).strip()[-300:]}
        c.execute("UPDATE ctor_run SET live_since = NULL WHERE live_since IS NOT NULL")
        c.execute("UPDATE ctor_run SET live_since = ? WHERE tag = ?", (_now(), tag))
        return dict(_public(_row(c, tag), c), promoted=True)
