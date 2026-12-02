"""TK-843: tools/translate_check.py — a residual exception cuts its token out and the REST of the line is tested again;
the exact-numbers gate (a decimal comma stays a comma); tools/translate_units.py refuses a unit with a translated quote
and a В-NNN id (run: python tools/tests/test_translate_check.py)."""
import collections
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import translate_check as tc  # noqa: E402
import translate_units as tu  # noqa: E402


def exc(residual=(), residual_token=()):
    e = collections.defaultdict(collections.Counter)
    for t in residual:
        e['residual'][t] += 1
    for t in residual_token:
        e['residual_token'][t] += 1
    return e


class ResidualException(unittest.TestCase):
    def test_substring_exception_does_not_pass_the_whole_line(self):
        line = 'case (б) and then a Russian sentence не переведено'
        left, hit = tc.residual_left(line, exc(residual=['(б)']))
        self.assertEqual(hit, ['(б)'])
        self.assertEqual(left, ['не', 'переведено'])  # the rest of the line is still Russian

    def test_line_with_only_the_excepted_token_passes(self):
        left, _ = tc.residual_left('case (б) and (в), stage А.', exc(residual=['(б)'], residual_token=['(в)', 'А']))
        self.assertEqual(left, [])

    def test_whole_token_is_not_a_substring(self):
        left, _ = tc.residual_left('the word Бизнес is Russian', exc(residual_token=['Б']))
        self.assertEqual(left, ['Бизнес'])


class ExactNumbers(unittest.TestCase):
    def test_decimal_comma_is_not_a_dot(self):
        d = tc.exact_number_diff('ОР 0,945 [0,909; 0,982]\nвторая 12', 'HR 0.945 [0.909; 0.982]\nsecond 12')
        self.assertEqual([x[0] for x in d], [1])
        self.assertEqual(d[0][1], ['0,945', '0,909', '0,982'])

    def test_same_notation_and_code_spans_pass(self):
        self.assertEqual(tc.exact_number_diff('цена `E + 0,2 %` и 1,5', 'price `E + 0,2 %` and 1,5'), [])

    def test_reordered_numbers_are_marked_as_the_same_multiset(self):
        d = tc.exact_number_diff('а 1,5 и 2', 'b 2 and 1,5')
        self.assertTrue(d and d[0][3])


class QuoteWithDecisionId(unittest.TestCase):
    def test_unit_with_a_decision_id_is_refused_instead_of_an_exception(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'a.md'
            p.write_bytes('Решение В-185: проверка «по вчера» после прогона.\n'.encode('utf-8'))
            units = tu.extract_file(str(p))
            self.assertEqual(len(units), 1)
            tr = {units[0]['id']: 'Decision В-185: check «through yesterday» after the run.'}
            done, refused, qexc = tu.apply_units(units, tr, True)
            self.assertEqual((done, len(qexc)), (0, 0))
            self.assertIn('В-NNN', refused[0][1])


if __name__ == '__main__':
    unittest.main()
