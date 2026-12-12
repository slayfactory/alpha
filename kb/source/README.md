# kb/source — lobby for third-party materials (В-296)

Other traders' systems, videos, tables, chats. Third-party material lands here, apart from our own results. A source is a **lead, never a result or a verdict** (В-282).

Per source `SRC-NNN` (the owner's words, TK-1031):
- `SRC-NNN.md` — the card (`kb.py new source SRC-NNN "title"`): id, type `source`, status (new / read / mapped), title, date, author (who made the material), form (video / table / text / chat), original (`data/external/SRC-NNN/`), links.
- `SRC-NNN/system.md` — the cleaned rules, each quoting the author (R01, R02 …); where the voice and the slide differ, the slide wins and it is said.
- `SRC-NNN/mapping.md` — one table: feature → mirrored short version → vessel (fewer coins by filters / size down / size up / long profit / cut long loss / small minuses) → have / part / new (engine key or TK / H id) → data needed.
- The original (video, xlsx, screenshots) stays out of git: `data/external/SRC-NNN/` (gitignored `/data/`).

Flow: new → read (system.md written) → mapped (mapping.md written, new features became hypothesis rows).
A new feature becomes `python tools/chron.py hyp add --found-by SRC-NNN`; a covered one only references the old row. No run, no trading number of ours in a source card.
Find: `python tools/kb.py list --type source`, `kb.py find "<words>"`. This README is not a card (`kb.py` skips `README.md`).
