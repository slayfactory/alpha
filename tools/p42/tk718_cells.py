"""Старое имя модуля `cells.py` (TK-765, раскладка tools/p42): тонкий реэкспорт на один цикл — новый код импортирует `cells`."""
import sys

if __name__ == "__main__":
    import runpy

    runpy.run_module("cells", run_name="__main__", alter_sys=True)
else:
    import cells

    sys.modules[__name__] = cells
