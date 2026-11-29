"""Старое имя модуля `mass.py` (TK-765, раскладка tools/p42): тонкий реэкспорт на один цикл — новый код импортирует `mass`."""
import sys

if __name__ == "__main__":
    import runpy

    runpy.run_module("mass", run_name="__main__", alter_sys=True)
else:
    import mass

    sys.modules[__name__] = mass
