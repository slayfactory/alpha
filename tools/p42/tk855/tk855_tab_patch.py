#!/usr/bin/env python3
"""TK-855: the «Бот» tab of the :8090 page (paper bot p42-fwdbot) — an idempotent patch of the page template / built index.html: a tab after
«Сделки», its pane = bot.html (tk855_mock2_build.py live page, data/bot/bot.json) in a frame loaded on first open.

v2 (owner 04.12 «нахуй тебе ограничение по вертикальности и прокрутка в блоке? это убери», «версия … движок … — это убери»): the frame has no
fixed height — bot.html sets the frame height to its full content (the page scrolls, not the frame); the version footer is hidden on the tab.

  python3 tk855_tab_patch.py <tk593_template.html | index.html> ...
"""
import sys

REP = [
    ("['trades', 'Сделки'], ['funnel', 'Воронка']", "['trades', 'Сделки'], ['bot', 'Бот'], ['funnel', 'Воронка']"),
    ('  <div class="pane" id="pane-ctor" hidden><div class="prog" id="ctor"></div></div>\n',
     '  <div class="pane" id="pane-ctor" hidden><div class="prog" id="ctor"></div></div>\n'
     '  <div class="pane" id="pane-bot" hidden><iframe id="botfr" title="Бот" style="width:100%;height:calc(100vh - 64px);border:0;display:block"></iframe></div>      <!-- TK-855: бумажный бот -->\n'),
    ("  if (ST.tab === 'ctor') renderCtor();      // TK-776b\n",
     "  if (ST.tab === 'ctor') renderCtor();      // TK-776b\n"
     "  if (ST.tab === 'bot') { const f = document.getElementById('botfr'); if (!f.src) f.src = 'bot.html'; }      // TK-855: бумажный бот p42-fwdbot\n"),
]
REP2 = [
    ('style="width:100%;height:calc(100vh - 64px);border:0;display:block"', 'style="width:100%;height:1600px;border:0;display:block" scrolling="no"'),
    ("  document.body.classList.toggle('ctorw', ST.tab === 'ctor');      // TK-776 M1\n",
     "  document.body.classList.toggle('ctorw', ST.tab === 'ctor');      // TK-776 M1\n"
     "  document.body.classList.toggle('botw', ST.tab === 'bot');      // TK-855: на вкладке «Бот» нет строки версии\n"),
    (".page-version{max-width:1400px;", "body.botw .page-version{display:none}\n.page-version{max-width:1400px;"),
]
for p in sys.argv[1:]:
    s = open(p, encoding="utf-8").read()
    for name, rep, mark in (("v1", REP, "pane-bot"), ("v2", REP2, "body.botw")):
        if mark in s:
            print(p, name, "already")
            continue
        for a, b in rep:
            assert s.count(a) == 1, (p, a[:50])
            s = s.replace(a, b)
        print(p, name, "patched")
    open(p, "w", encoding="utf-8", newline="\n").write(s)
