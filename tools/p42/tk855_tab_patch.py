#!/usr/bin/env python3
"""TK-855: the «Бот» tab of the :8090 page (paper bot p42-fwdbot) — an idempotent patch of the page template / built index.html: a tab after
«Сделки», its pane = bot.html (tk855_mock2_build.py live page, data/bot/bot.json) in a frame loaded on first open.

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
for p in sys.argv[1:]:
    s = open(p, encoding="utf-8").read()
    if "pane-bot" in s:
        print(p, "already")
        continue
    for a, b in REP:
        assert s.count(a) == 1, (p, a[:50])
        s = s.replace(a, b)
    open(p, "w", encoding="utf-8", newline="\n").write(s)
    print(p, "patched")
