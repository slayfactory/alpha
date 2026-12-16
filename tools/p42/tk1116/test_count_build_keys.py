"""TK-1116: the build-key count keeps its anchors (record counts, code classes)."""
import json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import count_build_keys as c  # noqa: E402


def test_x_sets_equal_check_supported():
    c.verify_supported()


def test_key_classes():
    assert c.key_class('s') == 'X' and c.key_class('p') == 'X' and c.key_class('fu') == 'X'
    assert c.key_class('tf') == 'LS' and c.key_class('n_bounce') == 'LS'
    assert c.key_class('e') == 'CA' and c.key_class('natr_min') == 'CA'
    assert c.key_class('natr_p') == 'SIG' and c.key_class('color') == 'SIG'
    assert c.key_class('tt') == 'B2' and c.key_class('ls') == 'B2' and c.key_class('natr_exit_p') == 'B2'
    assert c.key_class('track') == 'V' and c.key_class('fa') == 'F'


def test_variant_class_precedence():
    assert c.variant_class({'tf': 240, 's': 3}) == 'B1-LS'
    assert c.variant_class({'tt': 5, 's': 3}) == 'B2'
    assert c.variant_class({'s': 3}) == 'X' and c.variant_class({'track': 1}) == 'V'
    assert c.build_tuple({'s': 3}) == () and c.build_tuple({'tf': 240, 's': 3}) == (('tf', '240'),)


def test_record_counts():
    rows, n1, n_ext = c.l129()
    assert (n1, n_ext) == (70, 26)                  # report: 70 non-base values, 26 edge extensions, "97 configurations" with the base
    assert len(c.tk493()) == 54 + 59                # report m = 108 / 118 = two passes of 54 / 59 cells
    with tempfile.TemporaryDirectory() as d:
        subprocess.run([sys.executable, os.path.join(HERE, 'count_build_keys.py'), d], check=True, capture_output=True)
        js = json.load(open(os.path.join(d, 'build-keys-398.json'), encoding='utf-8'))
    assert js['L-129']['builds'] + js['TK-493']['builds'] == js['distinct_builds']
    assert js['L-129']['classes']['B1-LS'] == 20 and js['TK-493']['classes']['F'] == 24
