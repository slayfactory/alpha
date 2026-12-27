#!/usr/bin/env python3
"""Сервер страницы П-42 (srv :8090) — как `python -m http.server`, плюс Cache-Control (TK-696):
страница, описи и всё без версии — no-cache (браузер сверяет каждый раз, 304 — если не менялось);
пакеты веера с ?v=<версия данных> — на год, адрес меняется вместе с данными.
TK-754: ручка «пересчитать движком» интерактивной «Воронки» — POST /api/recalc {q: [10 целых], zone: целое} и GET /api/recalc?h=<хэш>. Ключи движка собирает funnel_keys.py
(TK-804: белый список ступеней, база — набор `funnel` из engine_keys.json), произвольной строки в запуск не попадает; один движок за раз (занят — ответ «занято: <юнит>»); результат кэшируется по хэшу ключей.
TK-758: HTTP/1.1 с keep-alive (одно соединение на все файлы вместо нового TCP на каждый), очередь приёма 128 (было 5), сжатие gzip на лету для html/js/css/json
(gzip -1: 13 мс на файл сделки против 87 мс у -6 при +25 % байт; сжатое держится в памяти по mtime и размеру файла, ETag → 304;
при запуске фоном сжимаются index.html, trades-app/* и data/trades/*.json — первый клик по сделке не ждёт сжатия), trades-app/trades.js|css?v=<mtime> — на год (адрес меняется вместе с файлом).
TK-776b: ручки вкладки «Конструктор» — /api/ctor/live, /api/ctor/run (ctor_api.py рядом).
TK-776 M2: /api/ctor/runs, /api/ctor/graph, POST /api/ctor/promote; очередь прогонов — поток ctor_api.start_pump(); один замок движка (ctor_api.engine_lock) у «Прогнать» и /api/recalc.
Запуск: python3 ml_page_server.py <порт> <каталог>   (юнит ml-page-8090, ставит ml_page_update.sh)."""
import functools
import gzip
import hashlib
import http.server
import json
import os
import subprocess
import sys
import threading
import time
from urllib.parse import parse_qs, urlsplit

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ctor_api  # noqa: E402
import funnel_keys  # noqa: E402

RECALC = "/data/p42-tk754/recalc"
CODE = "/data/p42-tk754/code"
RUN_MAX_SEC = 300      # the engine unit stops itself after 5 min (a hung run does not hold srv)


def busy_units():
    out = subprocess.run(["systemctl", "list-units", "--no-legend", "--state=active", "tk7*-run*", "rv-run*"], capture_output=True, text=True, timeout=20).stdout
    return [ln.split()[0] for ln in out.splitlines() if ln.split()]


def state_of(h):
    d = "%s/%s" % (RECALC, h)
    if os.path.exists(d + "/result.json"):
        return {"state": "done", "h": h, "result": json.load(open(d + "/result.json", encoding="utf-8"))}
    if os.path.exists(d + "/error.txt"):
        msg = open(d + "/error.txt", encoding="utf-8").read().strip()
        return {"state": "busy" if msg.startswith("занято") else "error", "h": h, "msg": msg}
    act = subprocess.run(["systemctl", "is-active", "rv-run-ui-" + h], capture_output=True, text=True, timeout=20).stdout.strip()
    if act in ("active", "activating"):
        age = int(time.time() - os.path.getmtime(d)) if os.path.isdir(d) else 0
        return {"state": "running", "h": h, "msg": "движок считает (%d с)" % age}
    return {"state": "error", "h": h, "msg": "нет результата (юнит остановлен: лимит %d с или сбой)" % RUN_MAX_SEC}


def start(q, zone):
    keys, err = funnel_keys.check(q, zone)      # TK-804 (B4): the key line is built by funnel_keys.py, the server only accepts θ and queues the task
    if err:
        return {"state": "error", "msg": err}
    h = hashlib.sha1(keys.encode()).hexdigest()[:12]
    if os.path.exists("%s/%s/result.json" % (RECALC, h)):
        return state_of(h)
    os.makedirs(RECALC, exist_ok=True)
    with ctor_api.engine_lock():      # the «busy» check and the unit start — under the shared lock of the engine (TK-776 M2: the same one as the «Run» of the «Constructor»): two POST requests will not pass the check at the same time
        b = [u for u in busy_units() if u.split(".")[0] != "rv-run-ui-" + h]      # its own unit (a repeated POST of the same set) is not «busy» but «already computing»
        if b:
            return {"state": "busy", "h": h, "msg": "занято: " + ", ".join(b)}
        if subprocess.run(["systemctl", "is-active", "-q", "rv-run-ui-" + h]).returncode == 0:
            return {"state": "running", "h": h, "msg": "уже считает"}
        subprocess.run(["systemctl", "reset-failed", "rv-run-ui-" + h], capture_output=True)
        os.makedirs("%s/%s" % (RECALC, h), exist_ok=True)
        subprocess.run(["rm", "-f", "%s/%s/error.txt" % (RECALC, h)])
        r = subprocess.run(["systemd-run", "--quiet", "--unit", "rv-run-ui-" + h, "-p", "MemoryMax=40G", "-p", "CPUQuota=490%", "-p", "Nice=10", "-p", "RuntimeMaxSec=%d" % RUN_MAX_SEC, "-E", "THR=7", "bash", CODE + "/tk754_recalc.sh", h, keys], capture_output=True, text=True, timeout=30)
        if r.returncode != 0:
            return {"state": "error", "h": h, "msg": "не запустилось: " + r.stderr.strip()[:200]}
    return {"state": "running", "h": h, "msg": "запущено"}


GZ_EXT = (".html", ".js", ".css", ".json", ".txt", ".svg")      # TK-758: what to compress on the fly
GZ_MIN = 1024
GZ_MAX = 32 << 20      # larger — served as is (data/universe*.json are pre-compressed, see _gz)
GZ_CAP = 256 << 20      # compressed in memory: no more than 256 MB, beyond that the cache is reset
_gz_cache = {}
_gz_lock = threading.Lock()
_gz_total = [0]


def gz_of(path):
    """Сжатое содержимое файла (gzip -6) и его ETag; кэш по (mtime_ns, размер). None — файла нет или он маленький."""
    try:
        st = os.stat(path)
    except OSError:
        return None
    if not GZ_MIN <= st.st_size <= GZ_MAX or not os.path.isfile(path):
        return None
    key = (st.st_mtime_ns, st.st_size)
    with _gz_lock:
        hit = _gz_cache.get(path)
    if hit and hit[0] == key:
        return hit[1], hit[2], st
    with open(path, "rb") as f:
        b = gzip.compress(f.read(), 1, mtime=0)
    tag = '"%x-%x-gz"' % key
    with _gz_lock:
        old = _gz_cache.pop(path, None)
        if old:
            _gz_total[0] -= len(old[1])
        if _gz_total[0] + len(b) > GZ_CAP:
            _gz_cache.clear()
            _gz_total[0] = 0
        _gz_cache[path] = (key, b, tag)
        _gz_total[0] += len(b)
    return b, tag, st


class Server(http.server.ThreadingHTTPServer):
    request_queue_size = 128      # TK-758: the queue of 5 overflowed — a SYN was lost, the connection waited for a retry for 1…7 s


class Handler(http.server.SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"      # TK-758: keep-alive
    timeout = 60      # an idle connection is closed after a minute

    def end_headers(self):
        u = urlsplit(self.path)
        q = parse_qs(u.query)
        pack = u.path.startswith("/data/fan/") and u.path.endswith(".gz") and "v" in q
        app = u.path in ("/trades-app/trades.js", "/trades-app/trades.css") and "v" in q      # v = file mtime (tk593_page.py)
        self.send_header("Cache-Control", "public, max-age=31536000, immutable" if pack or app else "no-cache")
        super().end_headers()

    def guess_type(self, path):
        # TK-764: /VERSION (publish.sh) — text
        return "text/plain" if os.path.basename(path) == "VERSION" else super().guess_type(path)

    def _gz_file(self, path):
        # TK-758: a compressed response from the memory cache; 304 by ETag
        r = gz_of(path)
        if r is None:
            return False
        b, tag, st = r
        ctype = self.guess_type(path)
        if self.headers.get("If-None-Match") == tag:
            self.send_response(304)
            self.send_header("ETag", tag)
            self.end_headers()
            return True
        self.send_response(200)
        self.send_header("Content-Type", ctype + ("; charset=utf-8" if ctype.startswith("text/") or ctype.endswith("json") or ctype.endswith("javascript") else ""))
        self.send_header("Content-Encoding", "gzip")
        self.send_header("Vary", "Accept-Encoding")
        self.send_header("ETag", tag)
        self.send_header("Last-Modified", self.date_time_string(int(st.st_mtime)))
        self.send_header("Content-Length", str(len(b)))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(b)
        return True

    def _json(self, obj, code=200):
        b = json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)

    def _gz(self, path):
        # TK-754: data/universe*.json is served compressed (a .json.gz lies next to it): 15 MB instead of 85 (the «earlier» universe) over the network
        try:
            b = open(path, "rb").read()
        except OSError:
            return False
        self.send_response(200)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Encoding", "gzip")
        self.send_header("Content-Length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)
        return True

    def _packed(self, path):
        # TK-1125: a tick file gzipped to spare the disk answers to its plain name too (the older books' reader asks for `<name>.json`)
        try:
            b = open(path, "rb").read()
        except OSError:
            return False
        gz = "gzip" in (self.headers.get("Accept-Encoding") or "")
        if not gz:
            b = gzip.decompress(b)
        self.send_response(200)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        if gz:
            self.send_header("Content-Encoding", "gzip")
        self.send_header("Content-Length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)
        return True

    def do_GET(self):
        u = urlsplit(self.path)
        if u.path.startswith("/data/book/") and u.path.endswith(".json"):
            p = self.translate_path(u.path)
            if not os.path.exists(p) and self._packed(p + ".gz"):
                return
        if u.path.startswith("/data/universe") and u.path.endswith(".json") and "/" not in u.path[len("/data/"):] and "gzip" in (self.headers.get("Accept-Encoding") or ""):
            if self._gz(self.translate_path(u.path) + ".gz"):
                return
        if u.path == "/api/ctor/live":
            return self._json(ctor_api.live(self.directory))
        if u.path == "/api/ctor/run":
            q = parse_qs(u.query)
            return self._json(ctor_api.state((q.get("tag") or q.get("name") or [""])[0]))
        if u.path == "/api/ctor/runs":
            return self._json(ctor_api.runs())
        if u.path == "/api/ctor/graph":
            return self._json(ctor_api.graph_get((parse_qs(u.query).get("tag") or [""])[0]))
        if u.path == "/api/recalc":
            h = (parse_qs(u.query).get("h") or [""])[0]
            return self._json(state_of(h) if h and all(c in "0123456789abcdef" for c in h) and len(h) == 12 else {"state": "error", "msg": "нет хэша"})
        if "gzip" in (self.headers.get("Accept-Encoding") or ""):
            p = self.translate_path(u.path)
            if os.path.isdir(p):
                p = os.path.join(p, "index.html") if u.path.endswith("/") else ""
            if p and p.endswith(GZ_EXT) and self._gz_file(p):
                return
        return super().do_GET()

    def do_POST(self):
        if urlsplit(self.path).path in ("/api/ctor/run", "/api/ctor/promote"):
            try:
                n = int(self.headers.get("Content-Length") or 0)
                if n > ctor_api.GRAPH_MAX + 4096:
                    return self._json({"state": "error", "msg": "запрос больше 64 КБ"}, 413)
                body = json.loads(self.rfile.read(n) or b"{}")
                return self._json(ctor_api.start(body) if urlsplit(self.path).path == "/api/ctor/run" else ctor_api.promote(body))
            except Exception as e:      # noqa: BLE001
                return self._json({"state": "error", "msg": "запрос: %s" % str(e)[:150]}, 400)
        if urlsplit(self.path).path != "/api/recalc":
            return self._json({"state": "error", "msg": "нет такой ручки"}, 404)
        try:
            n = int(self.headers.get("Content-Length") or 0)
            body = json.loads(self.rfile.read(min(n, 4096)) or b"{}")
            return self._json(start(body.get("q"), body.get("zone")))
        except Exception as e:      # noqa: BLE001
            return self._json({"state": "error", "msg": "запрос: %s" % str(e)[:150]}, 400)


if __name__ == "__main__":
    port, root = int(sys.argv[1]), sys.argv[2]
    def warm():      # TK-758: warm-up of the compressed cache (zlib releases the GIL — responses do not wait)
        for d in ("", "trades-app", "data/trades"):
            try:
                names = sorted(os.listdir(os.path.join(root, d)))
            except OSError:
                continue
            for n in names:
                if n.endswith(GZ_EXT):
                    gz_of(os.path.join(root, d, n))
    threading.Thread(target=warm, daemon=True).start()
    ctor_api.start_pump()      # TK-776 M2: the run queue of the «Constructor»
    Server(("0.0.0.0", port), functools.partial(Handler, directory=root)).serve_forever()
