"""Coordinator Stop hook (owner 10.12: «так было уже милион раз буквально»; 27.11 «ты чего то ждешь?»).
The coordinator asked «Запускать?» about a step of the owner's own order, the owner was away («я ушел»), 6 h 46 min idle.
Rule (AGENTS.md «Permission 27.11»): the next step in the owner's direction is launched at once; ask only about a new
direction, money, risk or anything irreversible. This hook blocks (once) a coordinator turn that ends by asking for a go
and makes the agent launch instead. Escape: a line «Owner decision: <new direction | money | risk | irreversible> — …»."""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from report_length import is_child, last_text  # noqa: E402

GO_ASK = re.compile(
    r"(запуска(ть|ем|ю)\s*\?|запустить\s*\?|стартуем\s*\?|начинаем\s*\?|можно\s+запуска\w*\s*\?|"
    r"жду\s+(тво(его|й|ё)|ваш)|нужно\s+тво[её]\s*«?да|скажи\s*«?да|дай\s+(добро|го|отмашку)|"
    r"тво[её]\s+«да»|после\s+твоего\s+«?да|shall i (launch|start|run)|should i (launch|start|run))",
    re.I,
)
ESCAPE = re.compile(r"^\s*[-*]?\s*(Owner decision|Решение владельца)\s*:", re.I | re.M)


def main():
    data = json.load(sys.stdin)
    if data.get("stop_hook_active") or is_child():
        return
    path = data.get("transcript_path")
    if not path or not os.path.exists(path):
        return
    text = last_text(path)
    if not text or ESCAPE.search(text):
        return
    tail = "\n".join(text.strip().splitlines()[-6:])
    tail = re.sub(r"«[^»]*»|`[^`]*`|\"[^\"]*\"", "", tail)  # quoted examples are not a question
    if not GO_ASK.search(tail):
        return
    print(json.dumps({"decision": "block", "reason": (
        "Owner rule (AGENTS.md Permission 27.11; owner 10.12 «так было уже милион раз буквально»): you ended by asking "
        "the owner for a go. A step of the owner's own order (protocol, critic, run, verifier, merge after PASS, the next "
        "task from a result, a Fable re-statement the owner asked for) is LAUNCHED NOW, not asked — the owner may be away "
        "and a question = hours idle. Launch it with the critic, then rewrite the message as «запущено: …». Only if it is "
        "truly a new direction / money / risk / irreversible, keep the question and add a line "
        "«Owner decision: <which of the four> — <why>».")}, ensure_ascii=False))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
