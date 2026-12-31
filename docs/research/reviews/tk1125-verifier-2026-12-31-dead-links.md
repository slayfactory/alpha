# TK-1125 verifier: the dead links of 30 December, `t3/tk1125-dead-links` @ fd73a24b2 — RETURN (2 lines of `drop.sh`, 2 sentences of `dec30.md`)

Scope: the brief's items 1 - 3. CI on the head: GC and Quality success. No $ of 2025 read; nothing removed but my own scratch.

## 1. No figure of 30 December read a dead link: holds
- Times (journal, files on srv, UTC): `day28` removed 09:52:30 - 09:53:00, between two starts of the day's run, no dead link names it; lot table 11:10:30, `year.tsv` 11:19:57, `day.tsv` 11:20:00, page 11:22:55; the last stage was killed at 11:37:15 and wrote nothing; `day29b`, `dec28` archived and removed 11:39 - 11:42.
- Stronger than the times: the new walk table cut at 29.12 gives every band's no-book charge of the stored run (difference 0.00000); no lot row gone, 104 new, all of 30.12.
- **The named cause of the 8 rows is wrong.** The run's own log says `empty book 0`, so `aad4dd949` met nothing. The charge for an exit without a book is the mean of the worst quarter of its volume band over the whole range read, and the range grew by one day (19 - 29 → 19 - 30): BTWUSDT's band (70 - 850 M$) 86 → 94 lots, +21.78350 bps; TAKEUSDT's band (5 - 20 M$) 29 → 33 lots, +6.44522 bps. Both equal the rows' shift to 5 decimals.
- Do they change a figure? The four rows recounted with the 8 old lots put back (743 s, 1 core), 167 table lines in common, 16 differ, by at most 0.2 $ and 0.02 points of fall. Whole: version 4 7 150.4 | 7 150.3, C 11 779.7 | 11 779.5, B 12 489.0 | 12 488.8, A 12 967.9 | 12 967.7. December: 318.6 | 318.5, 557.3 | 557.1, 577.2 | 577.1, 587.3 | 587.1. The printed figures stand: they use the longer range, as the rule says. The site reads its own charge: none of the 8.

## 2. The repair: holds
- Dead links in `/dev/shm/tk1125-day30`: 0 of 211 103. 11 502 = 6 168 under `pass/` + 5 334 under `rows/`.
- Against the box: 226 files, 0 differ: all 196 taken from the two archives (82 `day29b`, 114 `dec28`) byte for byte, and 10 of each other source (`book-store`, `newdays`, `/tmp/tk1125-exam2`): the archived chain of links ends at the same file, same bytes. All 2 852 copies from `/tmp/tk1125-exam2` equal their live source. Both archives unpack to the end.

## 3. The guard and `drop.sh` (trial in my own scratch, a stand-in for the box)

| case | result |
|---|---|
| direct link from outside; chain of links; the chain's end only | refused |
| name outside, `..`, subdirectory, wildcard, a link as name, missing, good + bad name | refused (9 names + 3 calls) |
| upload error; archive cut before its first entries (0, 40, 1 000 bytes) | refused |
| **archive cut inside its last file (1 000 000, 2 990 000 of 3 000 000 bytes)** | **REMOVED, rc 0**, after `tar: Error is not recoverable` |
| **relative link from outside (`../../tk1125-zz-a/s/1`)** | **REMOVED**, the link is dead |
| middle hop outside the three roots | REMOVED, the link is dead |
| `base_links`: clean / dead / chain with a dead end / missing base | passes / stops / stops / stops |
| `base_links`: PREV itself a link, one dead inside | passes (0 found) |

- Cut archive: `|| true` hides the error of `zstd` / `tar`, and `tar -t` lists a file before its data is read. A plain upload error does stop; this is the case of an upload that reports success.
- Today: 210 relative links in the roots, none names a chain directory. `/data/pages/ml` is not a root and does link in: `stage-2026-12-29` has 4 links into the removed `day29b`, so that stage page is dead now.

Fix, tried on the same cases (cut archive and relative link refused, the clean case still removes):
```
held=$(find /dev/shm /tmp /data/tk1125 /data/pages/ml -type l \( -lname '/*' -printf '%p\t%l\n' -o -printf '%p\t%h/%l\n' \) | awk … '
  { while(sub(/\/[^\/]+\/\.\.\//,"/",$2)); own=0; …
got=$("${rc[@]}" cat "$a" | zstd -dq | tar -tvf - | awk '!/^d/{n++} END{print n+0}') || got="a broken archive,"
```
Optional: `find $PREV/` in `base_links` (follows a PREV that is a link).

## Texts for `dec30.md`
- The 8: «two sends with no picture of the book on 20.12 (BTWUSDT stick, TAKEUSDT version 4), four grids each. The charge for such an exit is the mean of the worst quarter of its band over the range read, and the range grew by 30.12: +21.78 and +6.45 bps. Not the links, not `aad4dd949` (0 empty books here). With the old 8 the rows move by at most 0.2 $.»
- `day29`: «holds 6 086 dead links; not a base of any run of 30 December, but the doubling's dry proof `t18` (11:53 - 12:38) read its books through them (`BOOKSFROM`), 38 files compared, bad=1: it counts only after a repeat on a repaired store.»

Not checked: whether the repeat of `t18` (`rep`, `rep2`, from 12:46) is complete; a removal while a process still writes into the directory.

Scope vs owner words: «нужна максимальная правдоподобность движка», «считать по вчера»: the figures of 30 December stand; the branch protects the next day's base.
Speed first: the guard costs one `find` per step (seconds); the recount 743 s on 1 core.
