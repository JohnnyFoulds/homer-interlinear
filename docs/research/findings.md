# Research findings

Probed 2026-11-27 with `probes/edition_diff.py` and ad-hoc checks. Counts only; no Loeb text is reproduced here beyond a few individual words quoted for discussion.

## Murray (Loeb) vs Monro-Allen (Perseus) — Iliad

- 21 of 24 books have identical line counts.
- Murray prints 9.458–461 (lines known only from Plutarch); Monro-Allen omits them (Book 9: 713 vs 709).
- Murray omits 11.543; a naive line parser stops at 11.542.
- Book 14 differs by one line; not yet identified.
- About 7% of compared lines (1,069 of 15,387 parsed) differ after folding accents and punctuation; per book from 22 (Book 12) to 68 (Book 16).
- In Book 1, 138 lines differ at all and 59 after full folding. The 59 fall into four classes: accent or breathing only, word division (e.g. ἤ τοι / ἤτοι), genuine editorial variants (e.g. 1.10 ὦρσε / ὄρσε) and conversion errors in the Logos export.

## Murray vs Perseus — Odyssey

- The Perseus Odyssey is Murray's own text. Book 1 (444 lines) differs in only 5 lines, all conversion errors in the Logos export, so Perseus can proofread it. Other books not yet checked.

## Other data notes

- Murray Greek Markdown: one line per book, inline line numbers, bare-digit footnote markers in the same stream. The Iliad uses `# ΙΛΙΑΔΟΣ Α` headings; the Odyssey a plain `ΟΔΥΣΣΙΑ Α` prefix.
- Murray English Markdown: volume 1 uses `# BOOK II` headings, volume 2 runs `BOOK XIII 1 …` inline; paragraphs start with Greek line numbers.
- AGDT treebank v2.1: 130,479 (Iliad) and 105,612 (Odyssey) word elements, made on the older Perseus `grc1` text; some empty lemmas; elision sometimes written with a combining mark.
- LSJ (116,497 entries) and Autenrieth (9,824 entries) are keyed in Beta Code.
