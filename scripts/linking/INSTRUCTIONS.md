# Word-linking session instructions (spike A1)

These are the instructions a Claude Code session follows to link Murray's English to the Greek,
one segment at a time. No paid API is used: the work happens inside the session, reading local
files. Inputs and outputs live in the git-ignored `build/links/` directory and are never committed,
because they contain Loeb text.

## Input

`build/links/input/seg-NNN.txt`, one file per English segment (a Loeb paragraph). Each has:

- `GREEK`: one Greek token per row: `line.pos | form with punctuation | lemma | short parse | short gloss`.
  Lemma, parse and gloss come from the treebank and Autenrieth and are hints, not truth.
- `ENGLISH`: one English word per row: `pos word` (punctuation attached).

## Output

`build/links/<run>/seg-NNN.json`:

```json
{"segment": 11, "links": [
  {"g": ["11.1"], "e": [2], "conf": 0.95},
  {"g": ["11.4"], "e": [4, 5], "conf": 0.9},
  {"g": ["12.3", "12.4"], "e": [17], "conf": 0.6}
]}
```

- `g`: Greek refs exactly as in the input (`line.pos`).
- `e`: English positions from the input.
- A group links every listed Greek token to every listed English word.
- `conf`: your confidence the group is right, 0 to 1. Below 0.7 means "flag for review".

## Linking rules

1. Link a Greek word to the English word or words that translate it. Include the English
   words that only exist because of that Greek word: articles and auxiliaries that render
   its case, tense or mood (`of` for a genitive, `to` for a dative, `did`/`was`/`will` for a
   verb form, `the` when it renders a Greek article or demonstrative).
2. Multi-word renderings form one group: `πολύτροπον` → "of many devices" is one group of
   three English words.
3. Several Greek words rendered by one English word or phrase form one group
   (for example a Greek verb plus its particle rendered by one English verb).
4. Leave unlinked: English words with no Greek counterpart (added for English idiom, such as
   "aye", or connectives Murray inserts), and Greek particles Murray does not translate
   (`γε`, `τε` often, `περ`, `ἄρα`). Do not force a link.
5. Proper names: link the Greek name to the English name, even when Murray uses a different
   form (Ἠέλιος → "Helios").
6. Pronouns implied by a Greek verb ending ("he", "they") link to the verb.
7. Murray translates loosely; when the correspondence is plausible but not literal, link it
   with conf 0.5 to 0.7 rather than leaving it out.
8. Work clause by clause; Murray reorders freely, so do not assume left-to-right order.

## Time log

Record start and end times (`date -u +%FT%TZ`) for the whole run in `build/links/<run>/time.log`,
one line per segment: `seg-NNN start end`.
