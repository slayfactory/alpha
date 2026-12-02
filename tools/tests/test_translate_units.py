"""TK-843: tools/translate_units.py — round trip on a fixture with every unit kind, bytes outside the units identical,
the three refusal cases (run: python tools/tests/test_translate_units.py). Writes only into a temporary folder."""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import translate_units as tu  # noqa: E402

MD = """---
id: TK-1
title: "TK-1: Тест"
status: open
---

## Слово владельца

> «Дословно», сказал владелец.

## Суть

Первая строка абзаца про `код` и 12 штук
вторая строка В-250.

- пункт списка с числом 3,5 и путём `a/b.py`
  продолжение пункта
- plain english item
- только `код` и В-1
- `только код` [[Ссылка]] В-2

| a | b |
|---|---|
| один | two |
| three | four |

> цитата вне блока владельца

```bash
# комментарий в блоке
echo "# не комментарий"   # хвост
ls
```

Конец.
"""
MD_TR = [
    ('"TK-1: Тест"', '"TK-1: Test"'),
    ("## Слово владельца", "## Owner's words"),
    ("## Суть", "## Summary"),
    ("Первая строка абзаца про `код` и 12 штук\nвторая строка В-250.",
     "First line of the paragraph about `код` and 12 pcs\nsecond line В-250."),
    ("- пункт списка с числом 3,5 и путём `a/b.py`\n  продолжение пункта",
     "- list item with the number 3.5 and the path `a/b.py`\n  continuation of the item"),
    ("- только `код` и В-1", "- only `код` and В-1"),
    ("| один | two |", "| one | two |"),
    ("> цитата вне блока владельца", "> quote outside the owner block"),
    ("# комментарий в блоке", "# comment in the block"),
    ("# хвост", "# tail"),
    ("Конец.", "The end."),
]
RS = """//! Модуль теста.
//! Вторая строка.
use std::fmt; // импорт
/// Поле: доля, 0,5 от цены.
/// Ещё строка `x_y`.
pub fn f<'a>(s: &'a str) -> char {
    let t = "строка // не комментарий";
    let r = r#"сырая "// тоже" строка"#;
    let c = '/'; // символ
    // отдельный
    // комментарий
    'х'
}
"""
RS_TR = [
    ("//! Модуль теста.\n//! Вторая строка.", "//! Test module.\n//! Second line."),
    ("// импорт", "// import"),
    ("/// Поле: доля, 0,5 от цены.\n/// Ещё строка `x_y`.", "/// Field: share, 0.5 of the price.\n/// One more line `x_y`."),
    ("// символ", "// symbol"),
    ("    // отдельный\n    // комментарий", "    // separate\n    // comment"),
]
PY = '''"""Докстринг не трогаем."""
x = "# не комментарий"  # хвост
# блок
# из двух
def f():  # трейл
    return '#'
'''
PY_TR = [("# хвост", "# tail"), ("# блок\n# из двух", "# block\n# of two"), ("# трейл", "# trail")]
SH = """#!/bin/sh
# заголовок
echo $# "арг" # хвост
cat <<EOF
# строка в heredoc
EOF
echo 'a # б' # тест
"""
SH_TR = [("# заголовок", "# header"), ("# хвост", "# tail"), ("# тест", "# test")]
# Russian texts that must be translated, per fixture: (what the extractor must emit)
EXPECT = {
    'a.md': ['TK-1: Тест', 'Слово владельца', 'Суть',
             'Первая строка абзаца про `код` и 12 штук\nвторая строка В-250.',
             'пункт списка с числом 3,5 и путём `a/b.py`\nпродолжение пункта', 'только `код` и В-1',
             '| один | two |', 'цитата вне блока владельца', 'комментарий в блоке', 'хвост', 'Конец.'],
    'a.rs': ['Модуль теста.\nВторая строка.', 'импорт', 'Поле: доля, 0,5 от цены.\nЕщё строка `x_y`.', 'символ',
             'отдельный\nкомментарий'],
    'a.py': ['хвост', 'блок\nиз двух', 'трейл'],
    'a.sh': ['заголовок', 'хвост', 'тест'],
}
TRANS = {
    'a.md': {'TK-1: Тест': 'TK-1: Test', 'Слово владельца': "Owner's words", 'Суть': 'Summary',
             'Первая строка абзаца про `код` и 12 штук\nвторая строка В-250.':
                 'First line of the paragraph about `код` and 12 pcs second line В-250.',
             'пункт списка с числом 3,5 и путём `a/b.py`\nпродолжение пункта':
                 'list item with the number 3.5 and the path `a/b.py`\ncontinuation of the item',
             'только `код` и В-1': 'only `код` and В-1', '| один | two |': '| one | two |',
             'цитата вне блока владельца': 'quote outside the owner block', 'комментарий в блоке': 'comment in the block',
             'хвост': 'tail', 'Конец.': 'The end.'},
    'a.rs': {'Модуль теста.\nВторая строка.': 'Test module.\nSecond line.', 'импорт': 'import',
             'Поле: доля, 0,5 от цены.\nЕщё строка `x_y`.': 'Field: share, 0.5 of the price.\nOne more line `x_y`.',
             'символ': 'symbol', 'отдельный\nкомментарий': 'separate\ncomment'},
    'a.py': {'хвост': 'tail', 'блок\nиз двух': 'block\nof two', 'трейл': 'trail'},
    'a.sh': {'заголовок': 'header', 'хвост': 'tail', 'тест': 'test'},
}
SRC = {'a.md': MD, 'a.rs': RS, 'a.py': PY, 'a.sh': SH}
EXPECTED_OUT = {
    'a.md': MD.replace('"TK-1: Тест"', '"TK-1: Test"').replace('## Слово владельца', "## Owner's words")
              .replace('## Суть', '## Summary')
              .replace('Первая строка абзаца про `код` и 12 штук\nвторая строка В-250.',
                       'First line of the paragraph about `код` and 12 pcs second line В-250.')
              .replace('- пункт списка с числом 3,5 и путём `a/b.py`\n  продолжение пункта',
                       '- list item with the number 3.5 and the path `a/b.py`\n  continuation of the item')
              .replace('- только `код` и В-1', '- only `код` and В-1').replace('| один | two |', '| one | two |')
              .replace('> цитата вне блока владельца', '> quote outside the owner block')
              .replace('# комментарий в блоке', '# comment in the block').replace('# хвост', '# tail')
              .replace('Конец.', 'The end.'),
    'a.rs': RS.replace('//! Модуль теста.\n//! Вторая строка.', '//! Test module.\n//! Second line.')
              .replace('// импорт', '// import')
              .replace('/// Поле: доля, 0,5 от цены.\n/// Ещё строка `x_y`.', '/// Field: share, 0.5 of the price.\n/// One more line `x_y`.')
              .replace('// символ', '// symbol')
              .replace('    // отдельный\n    // комментарий', '    // separate\n    // comment'),
    'a.py': PY.replace('# хвост', '# tail').replace('# блок\n# из двух', '# block\n# of two').replace('# трейл', '# trail'),
    'a.sh': SH.replace('# заголовок', '# header').replace('# хвост', '# tail').replace('# тест', '# test'),
}


class Fx:
    def __init__(self, eol='\n', names=None):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.eol = eol
        self.names = names or list(SRC)
        for n in self.names:
            (self.dir / n).write_bytes(SRC[n].replace('\n', eol).encode('utf-8'))

    def p(self, name):
        return str(self.dir / name).replace('\\', '/')

    def extract(self):
        units = []
        for n in self.names:
            units += tu.extract_file(self.p(n))
        return units

    def translate(self, units, mutate=None):
        tr = {}
        for u in units:
            name = os.path.basename(u['path'])
            tr[u['id']] = TRANS[name][u['text']]
        if mutate:
            mutate(units, tr)
        return tr

    def read(self, n):
        return (self.dir / n).read_bytes().decode('utf-8')


class RoundTrip(unittest.TestCase):
    def check(self, eol):
        fx = Fx(eol)
        units = fx.extract()
        for n in fx.names:
            got = [u['text'] for u in units if u['path'].endswith('/' + n)]
            self.assertEqual(got, EXPECT[n], n)  # exactly these units: no string literal, no unit without Russian
        kinds = {u['kind'] for u in units}
        self.assertEqual(kinds, {'title', 'heading', 'paragraph', 'item', 'table-row', 'quote', 'fence-comment', 'comment', 'trail'})
        row = next(u for u in units if u['kind'] == 'table-row')
        self.assertEqual(row['header'], '| a | b |')
        done, refused, _ = tu.apply_units(units, fx.translate(units))
        self.assertEqual((done, refused), (len(units), []))
        for n in fx.names:
            # bytes outside the units are identical: the output is the source with the unit texts replaced, nothing else
            self.assertEqual(fx.read(n), EXPECTED_OUT[n].replace('\n', eol), n)
        data = (fx.dir / 'a.md').read_bytes()
        self.assertEqual(data.count(b'\n'), data.count(b'\r\n') if eol == '\r\n' else data.count(b'\n'))
        # a second extract finds nothing to translate; the owner's quote and code spans stay as allowed residual
        self.assertEqual(fx.extract(), [])

    def test_lf(self):
        self.check('\n')

    def test_crlf(self):
        self.check('\r\n')

    def test_residual_split(self):
        fx = Fx(names=['a.md', 'a.rs'])
        before = tu.md_residual(fx.p('a.md'), (fx.dir / 'a.md').read_bytes())
        self.assertGreater(before[1], 0)
        units = fx.extract()
        tu.apply_units(units, fx.translate(units))
        ok, bad = tu.md_residual(fx.p('a.md'), (fx.dir / 'a.md').read_bytes())
        self.assertEqual(bad, 0)
        self.assertGreater(ok, 0)  # owner quote, code spans, link target
        ok, bad = tu.code_residual(fx.p('a.rs'), (fx.dir / 'a.rs').read_bytes())
        self.assertEqual(bad, 0)
        self.assertGreater(ok, 0)  # string literals


class Refusals(unittest.TestCase):
    def one(self, name, pick, mutate):
        fx = Fx(names=[name])
        units = [u for u in fx.extract() if pick(u)]
        self.assertEqual(len(units), 1)
        before = fx.read(name)
        done, refused, _ = tu.apply_units(units, fx.translate(units, mutate))
        return fx, before, done, refused

    def test_sha_changed(self):
        fx = Fx(names=['a.rs'])
        units = fx.extract()
        tr = fx.translate(units)
        (fx.dir / 'a.rs').write_bytes(fx.read('a.rs').replace('// импорт', '// импорл').encode('utf-8'))
        before = fx.read('a.rs')
        done, refused, _ = tu.apply_units(units, tr)
        self.assertEqual(len(refused), 1)
        self.assertIn('sha', refused[0][1])
        self.assertEqual(done, len(units) - 1)
        self.assertIn('// импорл', fx.read('a.rs'))  # the stale unit is untouched

    def test_line_count_changed(self):
        pick = lambda u: u['text'].startswith('Модуль теста')
        fx, before, done, refused = self.one('a.rs', pick, lambda us, tr: tr.update({us[0]['id']: 'Test module. Second line.'}))
        self.assertEqual((done, len(refused)), (0, 1))
        self.assertIn('line count', refused[0][1])
        self.assertEqual(fx.read('a.rs'), before)

    def test_protected_token_changed(self):
        pick = lambda u: u['text'].startswith('Первая строка')
        for bad in ('First line about `код` and 13 pcs\nsecond line В-250.',   # number
                    'First line about `код` and 12 pcs\nsecond line В-251.',   # id
                    'First line about `код2` and 12 pcs\nsecond line В-250.',  # code span
                    'First line about `код` and 12 pcs, see a/b.py\nsecond line В-250.'):  # path
            fx, before, done, refused = self.one('a.md', pick, lambda us, tr, bad=bad: tr.update({us[0]['id']: bad}))
            self.assertEqual((done, len(refused)), (0, 1), bad)
            self.assertIn('protected', refused[0][1])
            self.assertEqual(fx.read('a.md'), before)

    def test_identifier_token_and_owner_quote(self):
        fx = Fx(names=['a.rs'])
        units = [u for u in fx.extract() if u['text'].startswith('Поле')]
        tr = {units[0]['id']: 'Field: share, 0.5 of the price.\nOne more line `x_y`, see foo_bar.'}
        self.assertEqual(len(tu.apply_units(units, tr)[1]), 0)  # an added token is not a loss
        src = 'Слово владельца 02.12: «перепробой после закола».'
        self.assertTrue(tu.protected_diff(src, 'Owner 02.12: «re-breakout after a zakol».', True))
        self.assertFalse(tu.protected_diff(src, 'The owner said 02.12: «перепробой после закола».', True))
        self.assertTrue(tu.protected_diff('Порог = 0,5 в `a_b`, ≥ 3 и X_Y', 'Threshold 0.5 in `a_b`, 3', False))


if __name__ == '__main__':
    unittest.main()
