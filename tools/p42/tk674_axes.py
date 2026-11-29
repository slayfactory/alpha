"""Старое имя модуля `axes_def.py` (TK-765, раскладка tools/p42): тонкий реэкспорт на один цикл — новый код импортирует `axes_def`."""
import sys

if __name__ == "__main__":
    import runpy

    runpy.run_module("axes_def", run_name="__main__", alter_sys=True)
else:
    import axes_def

    sys.modules[__name__] = axes_def
