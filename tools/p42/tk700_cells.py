"""Старое имя модуля `cellset.py` (TK-765, раскладка tools/p42): тонкий реэкспорт на один цикл — новый код импортирует `cellset`."""
import sys

if __name__ == "__main__":
    import runpy

    runpy.run_module("cellset", run_name="__main__", alter_sys=True)
else:
    import cellset

    sys.modules[__name__] = cellset
