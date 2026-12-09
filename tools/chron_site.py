#!/usr/bin/env python3
"""chron_site — сайт летописи (:8091, /chron/…): страницы записей, разделов, протоколов и чисел поверх БД chron.sqlite (TK-646, вынесено из chron.py в TK-704).

Запускается командой `python3 chron.py serve` (юнит `kb-page` на srv) — рядом с chron.py должны лежать этот файл и kb.py (chron_deploy.sh кладёт оба).
Только чтение БД; статика kb — из каталога --static."""
import html
import http.server
import json
import re
import socketserver
import sys
from pathlib import Path
from urllib.parse import parse_qs, quote, unquote, urlencode, urlparse

from chron import (FMAP_CELLS, FMAP_CLAIMS, HERE, HYP_STATUSES, NO_SEC, SIDE_RU, VERDICTS, ChronError, Store, canon_ref, connect, fmt_num, local_db, mean_derived,
                   node_kind)


def kb_module():
    sys.path.insert(0, str(HERE))
    try:
        import kb as kbmod
        return kbmod
    except ImportError:
        return None
    finally:
        sys.path.pop(0)


EXTRA_CSS = """
.ctl input[type=date]{flex:0 1 150px}
.vd{font-weight:600}.v-работает{color:var(--ok)}.v-не.работает{color:var(--bad)}
.erow{display:grid;grid-template-columns:72px 120px 1fr;gap:2px 12px;padding:8px 0;border-bottom:1px solid var(--line);align-items:baseline}
.erow .d{color:var(--mut);font-size:13px}.erow .t{min-width:0;overflow-wrap:anywhere}.erow .b{display:flex;gap:6px;flex-wrap:wrap;margin-top:3px}
.fields{border-collapse:collapse;font-size:14px;margin:.6em 0}.fields th{width:180px;white-space:normal}
.sec{border-top:1px solid var(--line);padding-top:4px;margin-top:10px}.sec .meta{margin:2px 0 4px}
.amend{border-left:3px solid #ecd3a8;padding-left:10px}
.pager{display:flex;gap:14px;margin:12px 0}
table.m{font-size:13px}table.m td,table.m th{padding:4px 7px;white-space:nowrap}table.m td.c{white-space:normal;min-width:140px;max-width:340px;overflow-wrap:anywhere}
table.m td.n{text-align:right;font-variant-numeric:tabular-nums}table.m th a{color:inherit}.neg{color:var(--bad)}.pos{color:var(--ok)}
.ft{color:var(--mut);font-size:12px}.ctl input.sm{flex:0 1 110px}
.tabs{display:flex;gap:16px;margin:6px 0 10px}.tabs a.cur{font-weight:600;color:var(--fg)}
.secb{border-top:1px solid var(--line);padding-top:6px;margin-top:14px}.secb h2{margin:0 0 4px}.secb .vs{margin:4px 0}.secb .tk{display:flex;gap:6px;flex-wrap:wrap;margin:4px 0}
.secb .lr{display:grid;grid-template-columns:72px 90px 90px 1fr;gap:2px 12px;padding:5px 0;border-bottom:1px solid var(--line);align-items:baseline}
.secb .lr .d{color:var(--mut);font-size:13px}.secb .lr .t{min-width:0;overflow-wrap:anywhere}
.sbd{background:var(--soft)}
table.h td.c{min-width:260px;max-width:460px}table.h td.w{white-space:normal;min-width:120px;max-width:260px;overflow-wrap:anywhere}
.h-работает,.h-кандидат{color:var(--ok)}.h-не.работает,.h-dropped{color:var(--bad)}
table.fm td{vertical-align:top}table.fm tr.y0 td{border-top:2px solid var(--line)}table.fm td.c{min-width:220px;max-width:340px}
table.fm td.w{white-space:normal;min-width:140px;max-width:260px;overflow-wrap:anywhere}.cl-ИП,.cl-ИО{color:var(--ok);font-weight:600}.cl-ЛП,.cl-ЛО{color:var(--bad);font-weight:600}
.concl{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:4px 24px}.concl h3{margin:10px 0 2px;font-size:15px}.concl ul{margin:0;padding-left:18px;font-size:13px}
header.top nav{flex-wrap:wrap;gap:4px 16px}
@media(max-width:640px){.secb .lr{grid-template-columns:72px 1fr}.secb .lr .t{grid-column:1/-1}.secb h2{overflow-wrap:anywhere}}
article.body{overflow-wrap:anywhere}
@media(max-width:640px){.erow{grid-template-columns:1fr auto}.erow .t{grid-column:1/-1}.fields th{width:110px}}
"""


# доля ошибок авторазметки разделов — по последнему замеру проверяющего (TK-818); пока замера нет — «N»
SEC_ERR_PCT = "15"
SEC_ERR_LABEL = '<span class="ft" title="Правка вручную: chron.py sections set L-N «раздел»">разделы проставлены автоматически, ошибок ≈ %s %%</span>' % SEC_ERR_PCT


class Site:
    def __init__(self, db, static):
        self.db, self.static = db, static
        self.kb = kb_module()

    def store(self):
        return Store(connect(self.db, ro=True))

    def page(self, title, body, cur=""):
        css = (self.kb.CSS if self.kb else "") + EXTRA_CSS
        nav = "".join('<a href="%s"%s>%s</a>' % (h, ' class="cur"' if k == cur else "", l) for k, h, l in (
            ("cards", "/index.html", "Карточки"), ("graph", "/graph.html", "Граф"), ("chron", "/chron/", "Летопись"), ("nums", "/chron/m/", "Числа"),
            ("proto", "/chron/p/", "Протоколы"), ("hyp", "/chron/h/", "Гипотезы"), ("fmap", "/chron/f/", "Карта признаков")))
        return ('<!doctype html><html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
                '<link rel="icon" href="data:,"><title>%s</title><style>%s</style></head><body><header class="top"><b>alpha</b><nav>%s</nav></header>'
                '<main>%s</main></body></html>' % (html.escape(title), css, nav, body))

    def href(self, n, st=None):
        k = node_kind(n)
        if k == "entry":
            return "/chron/e/%s" % n[2:]
        if k == "psec":
            return "/chron/s/%s" % n[3:]
        if k == "commit":
            return "https://github.com/slayfactory/alpha/commit/%s" % n[7:]
        if k == "file":
            return "https://github.com/slayfactory/alpha/blob/master/%s" % quote(n[5:].split("#")[0])
        return "/chron/n/%s" % quote(n)

    def md(self, text, st):
        if not self.kb:
            return "<pre>%s</pre>" % html.escape(text)

        def link_for(t):
            c = canon_ref(t)
            n = st.canon(list(c)) if isinstance(c, tuple) else c
            return '<a href="%s">%s</a>' % (self.href(n or t), html.escape(t))
        try:
            return self.kb.md_to_html(text, link_for)
        except Exception:
            return "<pre>%s</pre>" % html.escape(text)

    def links_html(self, links):
        def ul(rows, arrow):
            if not rows:
                return "<p>—</p>"
            return '<ul class="links">%s</ul>' % "".join(
                '<li><a href="%s">%s</a><span>%s</span><span class="k">%s</span></li>' % (self.href(x["node"]), html.escape(x["node"]), html.escape(x["label"][:160]), html.escape(x["rel"]))
                for x in rows)
        return "<h2>Ссылки</h2>%s<h2>Обратные ссылки</h2>%s" % (ul(links["out"], "→"), ul(links["in"], "←"))

    def vbadge(self, v):
        return '<span class="badge vd v-%s">%s</span>' % (html.escape((v or "").replace(" ", ".")), html.escape(v or "не размечено"))

    def erow(self, r, orig=False):
        title = r["title"] if orig or not r.get("title_en") else r["title_en"]   # TK-838: the English title when it exists (?orig=1 — the originals)
        corr = ' <span class="badge">исправлена L-%s</span>' % r["corrected_by"] if r.get("corrected_by") else ""
        if r.get("n_metrics"):
            corr += ' <a class="badge" href="/chron/m/?entry=%d">чисел %d</a>' % (r["id"], r["n_metrics"])
        elif r.get("gap"):
            corr += ' <span class="badge">нет чисел: %s</span>' % html.escape(r["gap"])
        secs = "".join('<a class="badge sbd" href="/chron/?section=%s">%s</a>' % (quote(x), html.escape(x)) for x in (r.get("sections") or "").split("|") if x and x != NO_SEC)
        return ('<div class="erow"><a class="id" href="/chron/e/%d">L-%d</a><span class="d">%s</span><span class="t">%s'
                '<span class="b">%s%s%s%s%s%s</span></span></div>') % (
            r["id"], r["id"], html.escape((r.get("ts") or "")[:16].replace("T", " ")), html.escape(title),
            ('<a class="badge" href="/chron/n/%s">%s</a>' % (quote(r["project"].replace("П-", "P-", 1)), html.escape(r["project"]))) if r.get("project") else "",
            ('<a class="badge" href="/chron/n/%s">%s</a>' % (quote(r["task"]), html.escape(r["task"]))) if r.get("task") else "",
            '<span class="badge">%s</span>' % html.escape(r["kind"]), self.vbadge(r.get("verdict")), secs, corr)

    def tabs(self, cur):
        return '<p class="tabs"><a href="/chron/"%s>Записи</a><a href="/chron/?view=sections"%s>По разделам</a></p>' % (
            ' class="cur"' if cur == "list" else "", ' class="cur"' if cur == "sections" else "")

    def sections_view(self):
        st = self.store()
        v = st.sections_view()
        blocks = []
        for b in v["sections"]:
            sec = b["section"]
            vs = " · ".join("%s <b>%d</b>" % (html.escape(x), b["verdicts"].get(x, 0)) for x in VERDICTS)
            tasks = "".join('<a class="badge" href="/chron/?section=%s&amp;task=%s">%s <span class="ft">%d</span></a>' % (quote(sec), quote(t["task"]), html.escape(t["task"]), t["n"])
                            for t in b["tasks"]) or '<span class="ft">нет</span>'
            latest = "".join('<div class="lr"><a class="id" href="/chron/e/%d">L-%d</a><span class="d">%s</span><span>%s</span><span class="t">%s %s</span></div>' % (
                r["id"], r["id"], html.escape((r["ts"] or "")[:10]), ('<a href="/chron/n/%s">%s</a>' % (quote(r["task"]), html.escape(r["task"]))) if r["task"] else "—",
                self.vbadge(r["verdict"]), html.escape(r["title"])) for r in b["latest"]) or '<p class="ft">Вердиктов нет.</p>'
            blocks.append('<section class="secb" id="sec%d"><h2><a href="/chron/?section=%s">%s</a> <span class="ft">%d записей · %d вердиктов · %d задач</span></h2>'
                          '<p class="vs">Вердикты: %s</p><div class="tk">%s</div><details open><summary class="ft">последние %d вердиктов</summary>%s</details></section>' % (
                len(blocks), quote(sec), html.escape(sec), b["n"], sum(b["verdicts"].values()), len(b["tasks"]), vs, tasks, len(b["latest"]), latest))
        note = ('<p class="meta">Раздел — раздел «Конфига» стратегии (Уровень, Сигнал и фильтры, Вход, Выход, Портфель, Исполнение и издержки): по ключам движка, '
                'названным в записи; запись может быть в нескольких разделах. «—» — ключей нет (процесс, инфраструктура, другие проекты).%s</p>') % (
            (" Не размечено: %d (chron.py sections fill)." % v["untagged"]) if v["untagged"] else "")
        return self.page("Летопись — по разделам", "<h1>Летопись</h1>%s%s%s" % (self.tabs("sections"), note, "".join(blocks)), "chron")

    def tr_note(self, t, has_tr, orig, href, locked=False):
        """The line under the title: «translated from the original» + the way to the original, or (the original shown) the way back to the translation.
        locked: an immutable («before the run») section — the Russian original is the binding text."""
        if t and not orig:
            return '<p class="meta"><span class="badge">translated from the original</span>%s%s <a href="%s?orig=1">show the original</a></p>' % (
                ' <span class="badge">the Russian original is the binding text</span>' if locked else "",
                ' <span class="badge">STALE: the original changed</span>' if t.get("stale") else "", href)
        if has_tr and orig:
            return '<p class="meta"><span class="badge">original</span> <a href="%s">show the English translation</a></p>' % href
        return ""

    def index(self, qs):
        if (qs.get("view") or [""])[0] == "sections":
            return self.sections_view()
        st = self.store()
        f = {k: (qs.get(k) or [""])[0].strip() for k in ("q", "project", "verdict", "kind", "since", "until", "task", "nums", "section")}
        page_n = max(1, int((qs.get("page") or ["1"])[0] or 1))
        f.update(limit=100, offset=(page_n - 1) * 100)
        res = st.query(f)
        fc = st.facets()

        def sel(name, vals, first):
            return '<select name="%s" id="%s"><option value="">%s</option>%s</select>' % (name, name, first, "".join(
                '<option%s>%s</option>' % (" selected" if f[name] == v else "", html.escape(v)) for v in vals))
        ctl = ('<form class="ctl" method="get" action="/chron/"><input id="q" name="q" type="search" placeholder="поиск по тексту" value="%s">'
               '%s%s%s%s%s<input type="date" name="since" id="since" value="%s" title="с"><input type="date" name="until" id="until" value="%s" title="по">'
               '<input type="hidden" name="task" value="%s"><button>найти</button></form>') % (
            html.escape(f["q"]), sel("project", fc["projects"], "все проекты"), sel("verdict", fc["verdicts"] + ["—"], "любой вердикт"),
            sel("kind", fc["kinds"], "любой вид"), sel("section", fc["sections"], "любой раздел") + SEC_ERR_LABEL, sel("nums", ["есть", "файл", "текст", "нет", "пометка", "без объяснения"], "числа: любые"),
            html.escape(f["since"]), html.escape(f["until"]), html.escape(f["task"]))
        orig = bool((qs.get("orig") or [""])[0])
        rows = "".join(self.erow(r, orig) for r in res["rows"]) or "<p>Ничего не найдено.</p>"
        q = {k: v for k, v in f.items() if v and k not in ("limit", "offset")}
        pager = ""
        if res["total"] > 100:
            pages = (res["total"] + 99) // 100
            pager = '<div class="pager">%s<span>стр. %d из %d</span>%s</div>' % (
                ('<a href="?%s">← назад</a>' % urlencode(dict(q, page=page_n - 1))) if page_n > 1 else "", page_n, pages,
                ('<a href="?%s">дальше →</a>' % urlencode(dict(q, page=page_n + 1))) if page_n < pages else "")
        body = '<h1>Летопись</h1>%s%s<p id="cnt">%d записей</p><div id="list">%s</div>%s' % (self.tabs("list"), ctl, res["total"], rows, pager)
        return self.page("Летопись", body, "chron")

    def entry(self, n, orig=False):
        st = self.store()
        r = st.get("L-%d" % n, tr=not orig)
        e = r["entry"]
        t = r.get("tr")
        has_tr = bool(t or st.tr_row("L-%d" % n))
        title = t["title"] if t else e["title"]
        meta = '<p class="meta">%s<span class="badge">%s</span>%s%s<span>%s</span></p>' % (
            self.vbadge(e["verdict"]), html.escape(e["kind"]),
            ('<a class="badge" href="/chron/n/%s">%s</a>' % (quote(e["project"].replace("П-", "P-", 1)), html.escape(e["project"]))) if e["project"] else "",
            ('<a class="badge" href="/chron/n/%s">%s</a>' % (quote(e["task"]), html.escape(e["task"]))) if e["task"] else "",
            html.escape((e["ts"] or "без даты").replace("T", " ")))
        nums = [("$ (ставка 500 $)", e["usd"]), ("сделок", e["trades"]), ("Шарп", e["sharpe"]),
                ("найдено на этих данных", {1: "да", 0: "нет"}.get(e["same_data"]))]
        tbl = "".join("<tr><th>%s</th><td>%s</td></tr>" % (k, html.escape(str(v))) for k, v in nums if v is not None)
        if e["hypothesis"]:
            tbl = "<tr><th>гипотеза</th><td>%s</td></tr>" % html.escape((t or {}).get("hypothesis") or e["hypothesis"]) + tbl
        notes = ""
        if r.get("sections"):
            cur_src = "manual" if any(x["source"] == "manual" for x in r["sections"]) else "auto"
            cur = [x for x in r["sections"] if x["source"] == cur_src]
            notes += '<p class="meta">Раздел Конфига: %s</p>' % " ".join(
                '<a class="badge sbd" href="/chron/?section=%s">%s</a>' % (quote(x["section"]), html.escape(x["section"])) for x in cur)
            notes += '<p class="meta ft">%s: %s</p>' % ("вручную" if cur_src == "manual" else "найдено", html.escape("; ".join(x["keys"] for x in cur if x["keys"])[:600]))
        if e.get("parsed"):
            names = {"verdict": "вердикт", "usd": "$", "trades": "сделок", "sharpe": "Шарп", "same_data": "найдено на этих данных"}
            notes += '<details class="meta"><summary>откуда поля (разбор текста при переносе)</summary><table class="fields">%s</table></details>' % "".join(
                "<tr><th>%s</th><td>%s</td></tr>" % (names.get(k, k), html.escape(v)) for k, v in json.loads(e["parsed"]).items())
        if e["corrects"]:
            notes += '<p>Исправляет <a href="/chron/e/%d">L-%d</a>.</p>' % (e["corrects"], e["corrects"])
        if r["corrected_by"]:
            notes += "<p><b>Исправлена:</b> %s</p>" % ", ".join('<a href="/chron/e/%d">L-%d</a>' % (x, x) for x in r["corrected_by"])
        if e["fields"]:
            fl = json.loads(e["fields"])
            content = '<table class="fields">%s</table>' % "".join(
                "<tr><th>%s</th><td>%s</td></tr>" % (html.escape(k), self.kb.md_inline(v, lambda x: html.escape(x)) if self.kb else html.escape(v)) for k, v in fl.items())
            if t:   # the table of the source fields is Russian: the translated text is shown, the table stays folded
                content = '<article class="body">%s</article><details class="meta"><summary>fields of the source (original)</summary>%s</details>' % (self.md(t["body"], st), content)
        else:
            content = '<article class="body">%s</article>' % self.md(t["body"] if t else e["body"], st)
        src = '<p class="meta">%s · автор %s · записано %s</p>' % (html.escape(e["src"] or "chron add"), html.escape(e["author"] or "—"), html.escape(e["created"]))
        mt = ""
        if r["metrics_total"]:
            mt = '<h2 id="nums">Числа (%d%s)</h2>%s' % (r["metrics_total"], ", показаны первые %d" % len(r["metrics"]) if r["metrics_total"] > len(r["metrics"]) else "",
                                                     self.metrics_table(r["metrics"], with_entry=False))
            mt += '<p><a href="/chron/m/?entry=%d">все числа записи — фильтры и сортировка</a></p>' % n
        if r.get("metric_fixes"):
            mt += '<p class="meta">заменено строк: %d — %s (прежние в БД, не действуют)</p>' % (len(r["metric_fixes"]), "; ".join(
                "#%d %s → #%d %s" % (fx["metric"], html.escape(fx["old_ptr"] or ""), fx["replaced_by"], html.escape(fx["new_ptr"] or "")) for fx in r["metric_fixes"]))
        if r.get("gaps"):
            mt += "".join(('<p class="gap meta">снята: числа добавлены · <s>нет чисел: %s%s%s</s></p>' if gp.get("lifted") else '<p class="gap"><b>Нет чисел: %s</b>%s%s</p>') % (
                html.escape(gp["reason"]), " — " + html.escape(gp["note"]) if gp["note"] else "",
                ' <span class="meta">(%s%s)</span>' % (html.escape(gp["src"]), " " + html.escape(gp["src_ptr"]) if gp["src_ptr"] else "") if gp["src"] else "")
                for gp in r["gaps"])
        body = '%s<h1>L-%d <span style="color:var(--mut);font-weight:400">· %s</span></h1>%s%s%s%s%s%s' % (
            meta, n, html.escape(title), self.tr_note(t, has_tr, orig, "/chron/e/%d" % n) + (('<table class="fields">%s</table>' % tbl) if tbl else ""), notes, mt, content, src,
            self.links_html(r["links"]))
        return self.page("L-%d — %s" % (n, title[:80]), body, "chron")

    def src_href(self, m):
        path = re.sub(r":\d+(-\d+)?$", "", m["src"])
        ref = m["src_commit"] or "master"
        line = re.match(r"^строка (\d+)", m["src_ptr"] or "")
        return "https://github.com/slayfactory/alpha/blob/%s/%s%s" % (quote(ref), quote(path), "#L%s" % line.group(1) if line else "")

    def metrics_table(self, rows, with_entry=True, sort_link=None):
        def th(key, label):
            if not sort_link or not key:
                return "<th>%s</th>" % label
            return '<th><a href="%s">%s</a></th>' % (html.escape(sort_link(key)), label)

        def money(v, nd=2):
            if v is None:
                return "—"
            return '<span class="%s">%s</span>' % ("neg" if v < 0 else "pos" if v > 0 else "", fmt_num(v, nd))
        head = "".join([th("entry", "запись")] if with_entry else []) + "".join(th(k, l) for k, l in (
            (None, "сторона"), (None, "клетка"), (None, "вселенная"), (None, "окно"), ("trades", "сделок"), ("usd", "Σ $ (500 $)"),
            ("mean", "$ / сделку"), ("sharpe", "Шарп"), (None, "вердикт"), (None, "найдено на этих данных"), (None, "источник")))
        body = []
        for m in rows:
            ex = json.loads(m["extra"]) if m.get("extra") else {}
            note = []
            if ex.get("usd_raw") is not None:
                note.append("$ в файле %s (ставка не названа)" % fmt_num(ex["usd_raw"]))
            if ex.get("pass") is not None:
                note.append("ворота: %s" % ("да" if ex["pass"] else "нет"))
            if ex.get("verdict_text"):
                note.append(ex["verdict_text"][:80])
            body.append("<tr>%s<td>%s</td><td class=\"c\">%s%s</td><td>%s</td><td>%s</td><td class=\"n\">%s</td><td class=\"n\">%s</td><td class=\"n\">%s</td>"
                        "<td class=\"n\">%s</td><td>%s</td><td>%s</td><td><a href=\"%s\">%s</a>%s</td></tr>" % (
                ('<td><a href="/chron/e/%d">L-%d</a></td>' % (m["entry"], m["entry"])) if with_entry else "",
                SIDE_RU.get(m["side"], "—"), html.escape(m["cell"] or "—"), ('<div class="ft">%s</div>' % html.escape("; ".join(note))) if note else "",
                html.escape(m["uni"] or "—"), html.escape(m["win"] or "—"), m["trades"] if m["trades"] is not None else "—", money(m["usd"]),
                money(m["mean_usd"], 3) + (' <span class="ft">= Σ/n</span>' if mean_derived(m) else ""), fmt_num(m["sharpe"]), html.escape(m["verdict"] or "—"), {1: "да", 0: "нет"}.get(m["same_data"], "—"),
                html.escape(self.src_href(m)), html.escape(Path(re.sub(r":\d+$", "", m["src"])).name),
                ' <span class="ft">%s%s</span>' % (html.escape((m["src_ptr"] or "")[:60]), " · «из текста»" if m["from_text"] else "")))
        return '<div class="tw"><table class="m"><thead><tr>%s</tr></thead><tbody>%s</tbody></table></div>' % (head, "".join(body))

    def metrics_page(self, qs):
        st = self.store()
        keys = ("entry", "project", "side", "uni", "win", "cell", "verdict", "same_data", "text", "min_trades", "src", "sort", "cells")
        f = {k: (qs.get(k) or [""])[0].strip() for k in keys}
        f["sort"] = f["sort"] or "-date"
        page_n = max(1, int((qs.get("page") or ["1"])[0] or 1))
        q = {k: v for k, v in f.items() if v}
        res = st.metrics_query(dict(f, limit=200, offset=(page_n - 1) * 200))
        fc = st.metrics_facets()

        def sel(name, vals, first, labels=None):
            return '<select name="%s" id="m-%s"><option value="">%s</option>%s</select>' % (name, name, first, "".join(
                '<option value="%s"%s>%s</option>' % (html.escape(v), " selected" if f[name] == v else "", html.escape((labels or {}).get(v, v))) for v in vals))

        def sort_link(key):
            cur = f["sort"]
            nxt = ("-" + key) if cur != "-" + key else key
            return "?" + urlencode(dict(q, sort=nxt))
        ctl = ('<form class="ctl" method="get" action="/chron/m/">'
               '<input name="cell" id="m-cell" type="search" placeholder="клетка (подстрока)" value="%s">%s%s%s%s%s%s%s'
               '<input class="sm" name="min_trades" id="m-min" type="number" min="0" placeholder="сделок ≥" value="%s">'
               '<input class="sm" name="entry" id="m-entry" placeholder="L-N" value="%s">'
               '%s%s<button>показать</button></form>') % (
            html.escape(f["cell"]), sel("project", fc["projects"], "все проекты"), sel("side", ["long", "short", "both", "—"], "любая сторона", SIDE_RU),
            sel("uni", fc["uni"], "любая вселенная"), sel("win", fc["win"], "любое окно"), sel("verdict", list(VERDICTS) + ["—"], "любой вердикт"),
            sel("same_data", ["1", "0", "—"], "найдено на этих данных: всё", {"1": "найдено на этих данных", "0": "не на этих данных", "—": "не сказано"}),
            sel("text", ["0", "1"], "источник: любой", {"0": "из файлов результатов", "1": "«из текста»"}),
            html.escape(f["min_trades"]), html.escape(f["entry"]), sel("cells", ["1"], "без клеток хранилища", {"1": "клетки хранилища (TK-674)"}),
            sel("sort", ["-date", "-usd", "usd", "-sharpe", "sharpe", "-trades", "-mean", "mean", "entry"], "порядок",
                {"-date": "новые записи", "-usd": "Σ $ ↓", "usd": "Σ $ ↑", "-sharpe": "Шарп ↓", "sharpe": "Шарп ↑", "-trades": "сделок ↓",
                 "-mean": "$ / сделку ↓", "mean": "$ / сделку ↑", "entry": "по записи"}))
        pager = ""
        if res["total"] > 200:
            pages = (res["total"] + 199) // 200
            pager = '<div class="pager">%s<span>стр. %d из %d</span>%s</div>' % (
                ('<a href="?%s">← назад</a>' % urlencode(dict(q, page=page_n - 1))) if page_n > 1 else "", page_n, pages,
                ('<a href="?%s">дальше →</a>' % urlencode(dict(q, page=page_n + 1))) if page_n < pages else "")
        note = ('<p class="meta">Σ $ — на ставку 500 $ (движок П-42); у других проектов ставка в файле не названа — $ пуст, сумма файла в примечании. '
                'Шарп — годовой по дневному ряду. «= Σ/n» — $ / сделку равен Σ $ / сделок (посчитан из них, если в источнике не напечатан). '
                '«из текста» — число из таблицы отчёта md, не из файла результатов.</p>')
        body = '<h1>Числа</h1>%s%s<p id="cnt">%d строк</p>%s%s' % (ctl, note, res["total"],
                                                                   self.metrics_table(res["rows"], True, sort_link) if res["rows"] else "<p>Ничего не найдено.</p>", pager)
        return self.page("Числа", body, "nums")

    def section(self, n, orig=False):
        st = self.store()
        r = st.get("PS-%d" % n, tr=not orig)
        s = r["psec"]
        t = r.get("tr")
        has_tr = bool(t or st.tr_row("PS-%d" % n))
        meta = '<p class="meta"><a class="badge" href="/chron/p/%s">%s</a><span class="badge">%s</span>%s<span class="badge">%s</span>%s</p>' % (
            quote(s["protocol"]), html.escape(s["short"]), html.escape(s["kind"] or ""),
            ('<span class="badge st-done">до счёта %s</span>' % html.escape(s["prereg_at"] or "")) if s["prereg"] else "",
            "неизменяем" if s["locked"] else "черновик", (' <span>α %s</span>' % html.escape(s["alpha"])) if s["alpha"] else "")
        notes = ""
        if s["amends"]:
            notes += '<p>Поправка к <a href="/chron/s/%d">PS-%d</a>.</p>' % (s["amends"], s["amends"])
        if r["amended_by"]:
            notes += "<p><b>Поправки:</b> %s</p>" % ", ".join('<a href="/chron/s/%d">PS-%d</a>' % (x, x) for x in r["amended_by"])
        body = '%s<h1>PS-%d <span style="color:var(--mut);font-weight:400">· %s §%s</span></h1>%s%s<article class="body">%s</article><p class="meta">%s · записано %s</p>%s' % (
            meta, n, html.escape(s["short"]), html.escape(s["num"] or "—"), self.tr_note(t, has_tr, orig, "/chron/s/%d" % n, s["locked"]), notes, self.md(t["body"] if t else s["body"], st),
            html.escape(s["src"] or "chron psec add"), html.escape(s["created"]), self.links_html(r["links"]))
        return self.page("PS-%d — %s" % (n, (t["title"] if t else s["heading"])[:80]), body, "proto")

    def protocols(self):
        st = self.store()
        rows = "".join('<div class="erow"><a class="id" href="/chron/p/%s">%s</a><span class="d">%d разд. · до счёта %d</span><span class="t">%s</span></div>' % (
            quote(p["id"]), html.escape(p["short"]), p["sections"], p["prereg"] or 0, html.escape(p["title"])) for p in st.protocols())
        return self.page("Протоколы", "<h1>Протоколы</h1><div id=\"list\">%s</div>" % rows, "proto")

    def protocol(self, pid, orig=False):
        st = self.store()
        r = st.get(pid)
        if not r.get("protocol"):
            return None
        p = r["protocol"]
        parts = []
        for s in r["sections"]:
            g = st.get("PS-%d" % s["id"], tr=not orig)
            full, t = g["psec"], g.get("tr")
            stale = bool(t and t.get("stale"))   # a stale translation is never shown: the original is, with the mark
            if stale:
                t = None
            mark = ""
            if g.get("tr"):
                mark = (' <span class="badge">STALE: the original changed — the Russian original is shown</span>' if stale else
                        ' <span class="badge">translated from the original%s</span>' % (" — the Russian original is the binding text" if full["locked"] else ""))
            parts.append('<section class="sec%s" id="s%d"><p class="meta"><a href="/chron/s/%d">PS-%d</a>%s%s</p>%s</section>' % (
                " amend" if s["amends"] else "", s["id"], s["id"], s["id"],
                ' <span class="badge st-done">до счёта %s</span>' % html.escape(s["prereg_at"] or "") if s["prereg"] else "",
                ((' <span class="badge">поправка к PS-%d</span>' % s["amends"]) if s["amends"] else "") + mark,
                self.md(t["body"] if t else full["body"], st)))
        toc = "".join('<li style="margin-left:%dpx"><a href="#s%d">%s</a></li>' % (max(0, s["level"] - 2) * 16, s["id"], html.escape(s["heading"][:140]))
                      for s in r["sections"] if s["level"] <= 3)
        body = '<h1>%s</h1><p class="meta"><span>%s</span><span>%d разделов</span><a href="/chron/n/%s">связи</a></p><details><summary>Оглавление</summary><ul>%s</ul></details>%s' % (
            html.escape(p["title"]), html.escape(p["id"]), len(r["sections"]), quote(p["short"]), toc, "".join(parts))
        return self.page(p["short"] + " — " + p["title"][:80], body, "proto")

    def hyp_page(self, qs):
        """The hypothesis bank (TK-970): a read-only list, filters status / class / era / found by + text."""
        st = self.store()
        f = {k: (qs.get(k) or [""])[0].strip() for k in ("q", "status", "class", "era", "found_by")}
        rows = st.hyp_list(f)
        fc = st.hyp_facets()

        def sel(name, vals, first):
            return '<select name="%s" id="h-%s"><option value="">%s</option>%s</select>' % (name, name, first, "".join(
                '<option%s>%s</option>' % (" selected" if f[name] == v else "", html.escape(v)) for v in vals))
        ctl = ('<form class="ctl" method="get" action="/chron/h/"><input id="h-q" name="q" type="search" placeholder="поиск: текст, Г-NN, Fable:A1" value="%s">'
               '%s%s%s%s<button>показать</button></form>') % (
            html.escape(f["q"]), sel("status", list(HYP_STATUSES), "любой статус"), sel("class", fc["class"], "любой класс"),
            sel("era", fc["era"], "любая эпоха"), sel("found_by", fc["found_by"], "кто нашёл: все"))
        counts = " · ".join('<a href="/chron/h/?status=%s">%s</a> <b>%d</b>' % (quote(s), html.escape(s), fc["counts"][s]) for s in HYP_STATUSES if s in fc["counts"])

        def refs(v):
            out = []
            for x in (v or "").split():
                out.append('<a href="%s">%s</a>' % (self.href(x), html.escape(x)))
            return " ".join(out) or "—"
        body = []
        for r in rows:
            sub = []
            if r.get("aliases"):
                sub.append("старые номера: " + html.escape(r["aliases"]))
            if r.get("notes"):
                sub.append(html.escape(r["notes"]))
            body.append('<tr id="%s"><td><a href="#%s">%s</a></td><td><span class="vd h-%s">%s</span></td><td class="c">%s%s</td><td>%s</td><td class="w">%s</td>'
                        '<td class="w">%s</td><td class="w">%s<div class="ft">%s</div></td><td class="w">%s</td><td class="w">%s</td><td class="w">%s</td></tr>' % (
                r["id"], r["id"], r["id"], html.escape(r["status"].replace(" ", ".")), html.escape(r["status"]), html.escape(r["title"]),
                "".join('<div class="ft">%s</div>' % x for x in sub),
                html.escape(r.get("class") or "—"), html.escape(r.get("era") or "—"), html.escape(r.get("found_by") or "—"),
                html.escape(r.get("source") or "—"), html.escape(r.get("src_date") or ""), refs(r.get("verdict")),
                html.escape(r.get("next_step") or "—"), html.escape(r.get("fable_reval") or "—")))
        head = "".join("<th>%s</th>" % h for h in ("id", "статус", "гипотеза", "класс", "эпоха", "кто нашёл", "источник", "вердикт", "дальше", "проверка Fable"))
        tbl = ('<div class="tw"><table class="m h"><thead><tr>%s</tr></thead><tbody>%s</tbody></table></div>' % (head, "".join(body))) if rows else "<p>Ничего не найдено.</p>"
        note = ('<p class="meta">Банк гипотез — одна строка на идею, старые номера (Г-NN, G16-…, g017:H-…, plan1205:H…, lever:…, Fable:A1…) в строке. '
                'Только чтение; правка — <code>python tools/chron.py hyp set H-NNN --status … --next …</code>, пакетом — <code>hyp set --from file.tsv</code>.</p>')
        page = '<h1>Гипотезы</h1>%s<p class="meta">всего %d: %s</p>%s<p id="cnt">%d строк</p>%s' % (ctl, fc["total"], counts, note, len(rows), tbl)
        return self.page("Гипотезы", page, "hyp")

    FMAP_CONCL_RU = (("gain→payment", "Что чем оплачено и цена против случайного"), ("pays nothing", "Ходы без оплаты"),
                     ("same both years", "Выше случайного в оба года (тот же размер, то же число сделок)"), ("reopen", "Ложно положительные / ложно отрицательные"),
                     ("note", "Примечания"))
    FMAP_LINES = (("1", "1 стопы"), ("2", "2 мелкие минусы"), ("3", "3 $ на тех же плюсовых"), ("4", "4 плюсовые сделки"))

    def fmap_page(self, qs):
        """The feature map (TK-974): every tested P-42 bank row × claim / cell × the owner's four lines per year (latest load), conclusions on top;
        load 2: base, affected trades, months + / −, Σ without the best month, excess over the random null, the 4 × 4 gain → payment table, months per item (?hyp=)."""
        st = self.store()
        f = {k: (qs.get(k) or [""])[0].strip() for k in ("q", "claim", "cell", "main", "run", "hyp")}
        try:
            res = st.fmap_list({"q": f["q"], "claim": f["claim"], "cell": f["cell"], "main": f["main"] == "1", "hyp": f["hyp"], "run": int(f["run"]) if f["run"].isdigit() else None})
        except ChronError:   # an unknown H-NNN in ?hyp=
            res = dict(st.fmap_list({"run": int(f["run"]) if f["run"].isdigit() else None}), rows=[])
        if not res["run"]:
            return self.page("Карта признаков", "<h1>Карта признаков</h1><p>Карта ещё не загружена (<code>chron.py map import</code>).</p>", "fmap")

        def sel(name, vals, first):
            return '<select name="%s" id="f-%s"><option value="">%s</option>%s</select>' % (name, name, first, "".join(
                '<option%s>%s</option>' % (" selected" if f[name] == v else "", html.escape(v)) for v in vals))
        ctl = ('<form class="ctl" method="get" action="/chron/f/"><input id="f-q" name="q" type="search" placeholder="поиск: признак, H-NNN, «стопы»" value="%s">'
               '%s%s<label class="ft"><input type="checkbox" name="main" value="1"%s> только решающая пара</label><button>показать</button></form>') % (
            html.escape(f["q"]), sel("claim", list(FMAP_CLAIMS), "любая заявка"), sel("cell", list(FMAP_CELLS), "любая клетка"), " checked" if f["main"] == "1" else "")
        num = lambda v, d=0: "—" if v is None else ("%+.*f" % (d, v)).replace(".", ",").replace("-", "−")

        def cls(v):
            return "" if v is None or abs(v) < 0.5 else (" pos" if v > 0 else " neg")

        def nd(n, usd):
            if usd is None:
                return '<td class="n">—</td>'
            return '<td class="n%s">%s · %s $</td>' % (cls(usd), num(n), num(usd))
        cnt = {}
        seen = set()
        for r in res["rows"]:
            if r["hyp"] not in seen:
                seen.add(r["hyp"])
                cnt[r["cell"]] = cnt.get(r["cell"], 0) + 1
        concl = []
        for k, title in self.FMAP_CONCL_RU:
            xs = [x for x in res["concl"] if x["kind"] == k]
            if xs:
                concl.append("<div><h3>%s</h3><ul>%s</ul></div>" % (html.escape(title), "".join("<li>%s</li>" % html.escape(x["text"]) for x in xs)))
        # the owner's rule «если 1, то (больше 2 или 3 или 4)»: gain line × payment line over the decisive items with stored trades (critic F8)
        allr = res["rows"] if not (f["q"] or f["claim"] or f["cell"] or f["hyp"]) else st.fmap_list({"run": res["run"]})["rows"]
        dec = [r for r in allr if r["main"] and r.get("item") and (r.get("paid_gain") or r.get("paid_pay"))]
        gp = '<div class="tw"><table class="m gp"><thead><tr><th>выигрыш на линии</th><th>признаков</th>%s<th>не платит</th><th>нетто + в оба года</th></tr></thead><tbody>%s</tbody></table></div>' % (
            "".join("<th>платит %s</th>" % k for k, _ in self.FMAP_LINES), "".join(
                "<tr><td>%s</td><td class=\"n\">%d</td>%s<td class=\"n\">%d</td><td>%s</td></tr>" % (
                    html.escape(t), len(g), "".join('<td class="n">%s</td>' % ("—" if k2 == k else sum(1 for r in g if k2 in r["paid_pay"])) for k2, _ in self.FMAP_LINES),
                    sum(1 for r in g if not r["paid_pay"]), html.escape(", ".join(r["hyp"] for r in g if (r.get("y25_usd") or 0) > 0 and (r.get("y26_usd") or 0) > 0) or "—"))
                for k, t in self.FMAP_LINES for g in [[r for r in dec if k in (r.get("paid_gain") or "")]]))
        body = []
        for r in res["rows"]:
            ys = [y for y in ("25", "26") if r.get("y%s_months" % y) is not None]
            scope = ('<div class="ft"><b>%s</b></div>' % html.escape(r["cell_scope"])) if r.get("cell_scope") else ""
            left = ('<td><a href="/chron/h/?q=%s#%s">%s</a>%s<div class="ft"><a href="/chron/f/?hyp=%s">по месяцам</a></div></td><td class="c">%s<div class="ft">%s%s</div></td><td>%s</td>'
                    '<td class="w"><span class="cl-%s">%s</span>%s<div class="ft">%s</div></td>') % (
                quote(r["hyp"]), r["hyp"], r["hyp"], "" if r["main"] else '<div class="ft">доп.</div>', quote(r["hyp"]), html.escape(r.get("title") or ""),
                html.escape(r.get("item") or "нет сохранённых сделок"), (" · база " + html.escape(r["base"])) if r.get("base") else "", html.escape(r["claim"]),
                html.escape(r["cell"]), html.escape(r["cell"]), scope, html.escape(r.get("cell_check") or ""))
            tail = '<td class="w">%s</td><td class="w">%s<div class="ft">%s</div></td>' % (html.escape(r.get("paid") or "—"), html.escape(r.get("sep") or "—"), html.escape(r.get("note") or ""))
            if not ys:
                body.append('<tr class="y0">%s<td colspan="11" class="w">%s</td>%s</tr>' % (left, html.escape(r.get("note") or "нет сохранённых сделок"), '<td class="w">—</td><td class="w">—</td>'))
                continue
            for i, y in enumerate(ys):
                g = lambda k: r.get("y%s_%s" % (y, k))
                lift = "%s из %s" % (g("lift"), g("weak")) if g("weak") is not None else "—"
                pr = ""
                if g("price") is not None:
                    pr = '<div class="ft">%s %s%s</div>' % ("отдаёт плюсовых на 1 $ сэкономленного" if r.get("price_kind") == "skip" else "возвращает на стопы и мелкие",
                                                          ("%.2f" % g("price")).replace(".", ","), (" (случайно %s)" % ("%.2f" % g("price0")).replace(".", ",")) if g("price0") is not None else "")
                cells = ('<td>20%s<div class="ft">%s мес · %s→%s сд.%s</div></td><td class="n">%s<div class="ft">мес. + / − %s / %s</div></td>%s%s<td class="n%s">%s $<div class="ft">%s</div></td>%s'
                         '<td class="n%s"><b>%s $</b><div class="ft">без лучшего мес. %s $</div></td><td class="n%s">%s%s</td>'
                         '<td class="n%s">%s<div class="ft">база %s</div></td><td class="n">%s<div class="ft">%s пп / слабый</div></td><td class="n">%s → %s</td>') % (
                    y, g("months"), g("n0") if g("n0") is not None else "—", g("n1") if g("n1") is not None else "—",
                    (" · WR %s→%s %%" % (round(g("wr0")), round(g("wr1")) if g("wr1") is not None else "—")) if g("wr0") is not None else "",
                    g("aff") if g("aff") is not None else "—", g("mpos") if g("mpos") is not None else "—", g("mneg") if g("mneg") is not None else "—",
                    nd(g("st_n"), g("st_usd")), nd(g("sm_n"), g("sm_usd")), cls(g("sz_usd")), num(g("sz_usd")), html.escape(r.get("l3") or ""), nd(g("w_n"), g("w_usd")),
                    cls(g("usd")), num(g("usd")), num(g("xbest")), cls(g("xs_usd")), (num(g("xs_usd")) + " $") if g("xs_usd") is not None else "—", pr,
                    cls(g("pct")), (num(g("pct"), 2) + " %") if g("pct") is not None else "не сравн.", num(g("pct0"), 2), lift, num(g("dpp"), 2),
                    g("gap0") if g("gap0") is not None else "—", g("gap1") if g("gap1") is not None else "—")
                if i == 0:
                    rs = ' rowspan="%d"' % len(ys)
                    body.append('<tr class="y0">%s%s%s</tr>' % (left.replace("<td", "<td" + rs), cells, tail.replace("<td", "<td" + rs)))
                else:
                    body.append("<tr>%s</tr>" % cells)
        head = "".join("<th>%s</th>" % h for h in ("id", "признак · пара · база", "заявка", "клетка · проверка", "год", "затронуто сделок", "1 стопы n · $", "2 мелкие минусы n · $",
                                                    "3 $ на тех же плюсовых (объём / выход)", "4 плюсовые n · $", "Δ $ за год", "сверх случайного", "нетто %/мес",
                                                    "слабые мес. → ≥ 3 %", "перехай дн. база → с ним", "чем заплатил", "против случайного"))
        tbl = '<div class="tw"><table class="m fm"><thead><tr>%s</tr></thead><tbody>%s</tbody></table></div>' % (head, "".join(body)) if res["rows"] else "<p>Ничего не найдено.</p>"
        months = ""
        if f["hyp"] and res["rows"]:
            ms = st.fmap_months([r["id"] for r in res["rows"]])
            mh = "".join("<th>%s</th>" % h for h in ("месяц", "затронуто", "сделок база → с ним", "1 стопы n · $", "2 мелкие n · $", "3 $ на тех же плюсовых", "4 плюсовые n · $",
                                                      "Δ $", "база → с ним %/мес", "WR база → с ним"))
            pc = lambda v: "—" if v is None else ("%.2f" % (v / 75)).replace(".", ",").replace("-", "−")
            wr = lambda v: "—" if v is None else "%d" % round(v)
            for r in res["rows"]:
                mr = ms.get(r["id"]) or []
                if not mr:
                    continue
                trs = "".join(('<tr><td>%s</td><td class="n">%s</td><td class="n">%s → %s</td>%s%s<td class="n%s">%s</td>%s<td class="n%s"><b>%s</b></td>'
                               '<td class="n">%s → %s</td><td class="n">%s → %s</td></tr>') % (
                    m["mo"], m.get("aff") or 0, m.get("n0") or 0, m.get("n1") or 0, nd(m.get("st_n"), m.get("st_usd")), nd(m.get("sm_n"), m.get("sm_usd")),
                    cls(m.get("sz_usd")), num(m.get("sz_usd")), nd(m.get("w_n"), m.get("w_usd")), cls(m.get("usd")), num(m.get("usd")),
                    pc(m.get("b_usd")), pc(m.get("v_usd")), wr(m.get("wr0")), wr(m.get("wr1"))) for m in mr)
                months += '<h3>%s · %s</h3><div class="tw"><table class="m mo"><thead><tr>%s</tr></thead><tbody>%s</tbody></table></div>' % (
                    html.escape(r["hyp"]), html.escape(r.get("item") or ""), mh, trs)
            months = ('<h2 id="months">По месяцам</h2><p class="meta">Δ = с признаком − без него; %%/мес без плеча = $ ÷ 75; <a href="/chron/f/">вся карта</a></p>%s' % months) if months else ""
        m = res["meta"]
        note = ('<p class="meta">Загрузка %d · %s · %s. Δ = с признаком − без него, из сохранённых сделок (без новых прогонов). $ = net × 5 (маржа 500 $); %%/мес без плеча = Σ $ ÷ 75. '
                '1 стопы и 2 мелкие минусы — изменение числа и $; 3 — $ на тех же плюсовых сделках (объём — размер, выход / вход — другой выход или вход); 4 — изменение числа плюсовых и их $. '
                'Затронуто — сделки, которых признак коснулся (убрал, добавил, изменил); меньше 20 в году — «мало сделок». Сверх случайного — Δ $ минус то, что дал бы '
                'тот же размер / пропуск на стольких же случайных сделках. '
                'Клетка: заявка × правда (ИП / ЛП / ИО / ЛО) — сначала вердикт источника (запись летописи, перечитка Fable), числа — только флаг «расходятся». '
                'Слабые мес. — месяцы базы &lt; 3 %%, поднятые до ≥ 3 %%. '
                'Источник: %s. Только чтение; новая загрузка — <code>python tools/chron.py map import file.json</code>.</p>') % (
            m["id"], html.escape(m["created"][:16]), html.escape(m.get("note") or ""), html.escape(m.get("src") or ""))
        counts = " · ".join('<a href="/chron/f/?cell=%s">%s</a> <b>%d</b>' % (quote(c), html.escape(c), cnt[c]) for c in FMAP_CELLS if c in cnt)
        if f["hyp"]:   # the month drill-down of one row: the row and its months, no conclusions on top
            return self.page("Карта признаков · %s" % f["hyp"], '<h1>Карта признаков · %s</h1><p class="meta"><a href="/chron/f/">вся карта</a></p><p id="cnt">%d строк</p>%s%s' % (
                html.escape(f["hyp"]), len(res["rows"]), tbl, months or "<p>Ничего не найдено.</p>"), "fmap")
        page = ('<h1>Карта признаков</h1><p class="meta">признаков %d: %s</p><div class="concl">%s</div>'
                '<h3>Правило «если 1, то больше 2, 3 или 4»: выигрыш на линии × чем оплачен (решающие пары с сделками)</h3>%s%s%s<p id="cnt">%d строк</p>%s%s') % (
            len(seen), counts, "".join(concl), gp, ctl, note, len(res["rows"]), tbl, months)
        return self.page("Карта признаков", page, "fmap")

    def node(self, n):
        st = self.store()
        r = st.get(n)
        parts = []
        if r.get("kb"):
            k = r["kb"]
            parts.append('<p class="meta"><a class="badge" href="/c/%s.html">карточка kb</a><span class="badge">%s</span><span class="badge st-%s">%s</span></p><h1>%s <span style="color:var(--mut);font-weight:400">· %s</span></h1>' % (
                quote(k["id"]), html.escape(k["type"]), html.escape(k["status"] or ""), html.escape(k["status"] or ""), html.escape(k["id"]), html.escape(k["title"])))
        else:
            parts.append("<h1>%s</h1>" % html.escape(n))
        for p in r.get("protocols") or []:
            parts.append('<p>Протокол: <a href="/chron/p/%s">%s</a> — %s</p>' % (quote(p["id"]), html.escape(p["id"]), html.escape(p["title"])))
        if r.get("entries"):
            parts.append("<h2>Записи летописи (%d)</h2><div>%s</div>" % (len(r["entries"]), "".join(self.erow(e) for e in r["entries"])))
        parts.append(self.links_html(r["links"]))
        return self.page(n, "".join(parts), "chron")


def make_handler(site):
    class H(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kw):
            super().__init__(*args, directory=site.static, **kw)

        def log_message(self, *args):
            pass

        def send_html(self, text, code=200):
            b = text.encode("utf-8")
            self.send_response(code)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(b)))
            self.send_header("Cache-Control", "no-cache")
            self.end_headers()
            self.wfile.write(b)

        def do_GET(self):
            u = urlparse(self.path)
            p = unquote(u.path)
            if not p.startswith("/chron"):
                return super().do_GET()
            try:
                if p in ("/chron", "/chron/"):
                    return self.send_html(site.index(parse_qs(u.query)))
                m = re.match(r"^/chron/e/(\d+)/?$", p)
                if m:
                    return self.send_html(site.entry(int(m.group(1)), "orig" in parse_qs(u.query)))
                m = re.match(r"^/chron/s/(\d+)/?$", p)
                if m:
                    return self.send_html(site.section(int(m.group(1)), "orig" in parse_qs(u.query)))
                if p in ("/chron/p", "/chron/p/"):
                    return self.send_html(site.protocols())
                if p in ("/chron/f", "/chron/f/"):
                    return self.send_html(site.fmap_page(parse_qs(u.query)))
                if p in ("/chron/h", "/chron/h/"):
                    return self.send_html(site.hyp_page(parse_qs(u.query)))
                if p in ("/chron/m", "/chron/m/"):
                    return self.send_html(site.metrics_page(parse_qs(u.query)))
                m = re.match(r"^/chron/p/(.+?)/?$", p)
                if m:
                    out = site.protocol(m.group(1), "orig" in parse_qs(u.query))
                    if out:
                        return self.send_html(out)
                m = re.match(r"^/chron/n/(.+?)/?$", p)
                if m:
                    return self.send_html(site.node(m.group(1)))
            except ChronError as e:
                return self.send_html(site.page("не найдено", "<h1>Не найдено</h1><p>%s</p>" % html.escape(str(e))), 404)
            except Exception as e:  # страница не должна ронять соединение
                return self.send_html(site.page("ошибка", "<h1>Ошибка</h1><p>%s</p>" % html.escape(repr(e))), 500)
            return self.send_html(site.page("не найдено", "<h1>Не найдено</h1>"), 404)

    return H


def serve(a):
    db = local_db()
    if not db:
        raise ChronError("serve — рядом с БД (srv) или с CHRON_DB")
    site = Site(db, a.static)
    socketserver.TCPServer.allow_reuse_address = True
    with http.server.ThreadingHTTPServer((a.host, a.port), make_handler(site)) as srv:
        print("chron: http://%s:%d/chron/ (static %s)" % (a.host, a.port, a.static), flush=True)
        srv.serve_forever()
    return 0
