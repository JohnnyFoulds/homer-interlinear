# Homer interlinear: spike report

Nov 27, 2026 · branch `spike/od1` · plan: [spike.md](spike.md)

## Summary

The spike ran end to end: Murray's Loeb Greek and English for *Od.* 1, the Perseus text, the AGDT treebank, LSJ and Autenrieth go through one Rust build into a 15 MB SQLite file, and a Tauri 2 + Svelte 5 app shows *Od.* 1.1–100 as an interlinear (four rows), as a reverse interlinear (Murray's English with linked Greek under each word), and the public Perseus *Od.* 1 (444 lines, six rows) as a scale test. No paid API or service was used.

Seven of the nine assumptions pass. Two land in **adjust**: A1 (word links) on precision, mostly because of one linking convention, and A2 (projection) on parse accuracy, because of treebank tag defects rather than projection errors. Three checks still need Johannes: a review of the gold labels, the 50-gloss rating (A5) and a look at the rendered glyphs (A3).

| # | Assumption | Result | Call |
| --- | --- | --- | --- |
| A1 | Word links without paid services | Session links: precision 0.861, recall 0.954, 3.0% flagged, 3.1 min per 112 lines. eflomal: precision 0.95 at recall 0.48 (intersection) | **Adjust** |
| A2 | Treebank projection onto Murray | *Od.* slice 99.85% analysed, *Il.* slice 99.76%; hand check 96/100 correct, 0 errors from projection | **Adjust** (treebank fixes) |
| A3 | Tauri + Svelte rendering in WebKit | 444 lines × 6 rows opens in 36–48 ms warm (256 ms cold); hover card on the next frame; scroll p95 18 ms | **Go**, glyph check pending |
| A4 | Murray Markdown parses reliably | *Od.* 1 and *Il.* 1: every line, every footnote digit, exact token round trip | **Go** |
| A5 | Lexicon links and glosses | 99.6% of slice lemmas linked, 97.2% with a short gloss; Beta Code 197/200 | **Go**, rating pending |
| A6 | SQLite token graph | All layers fit one schema; passage query 2.1 ms (100 lines), 5.9 ms (444 lines) | **Go** |
| A7 | English paragraphs align to Greek lines | 34/34 book 1 segment boundaries fall at a Greek sentence end | **Go** |
| A8 | Toolchain and dev loop | Rust edit to running app ~3 s rebuild; generated types compile; one-command rebuild 20 s | **Go** |
| A9 | Loeb text stays out of git | Leak check runs in 0.7 s, passes on the branch, catches a planted leak | **Go** |

## Results per assumption

### A1: word links (adjust)

**Method.** Gold: Claude hand-labelled the three segments covering *Od.* 1.1–31 (199 link groups, 306 Greek–English token pairs, `golden/od1-links-gold.tsv`), following `scripts/linking/INSTRUCTIONS.md`. Session links: a separate Claude Code session, which never saw the gold, linked the eight segments covering *Od.* 1.1–112 from the same instructions and the per-segment input files (lemma, parse and gloss hints). Local aligner: eflomal, built from source on the Mac (OpenMP via Homebrew libomp), trained on all 1,241 *Odyssey* segment pairs in 29 s, with Greek mapped to treebank lemmas through a folded-form index.

| Method | Precision | Recall | Flagged | Time |
| --- | --- | --- | --- | --- |
| Claude session | 0.861 | 0.954 | 3.0% | 3.1 min for 112 lines |
| Claude session, ignoring English determiners (the, his, her, their, a) | 0.939 | 0.952 | | |
| eflomal forward | 0.824 | 0.602 | | 29 s for the whole *Odyssey* |
| eflomal intersection | 0.948 | 0.477 | | |
| eflomal union | 0.793 | 0.641 | | |

Against the pass line (precision ≥ 90%, recall ≥ 80%, ≤ 15% flagged, under 1 hour per 100 lines), recall, flag rate and speed pass with large margins; precision falls between the fail line (80%) and the pass line. 27 of the 47 false positives on the gold lines are "the" or "his" attached to a noun where the gold leaves English-only determiners unlinked; the instructions were ambiguous on that point. With that convention settled, precision is 0.94.

The local aligner is useful as a cross-check: session links that eflomal (union) also proposes are 99.0% correct on the gold (193 links), the rest are 68.8% correct (144 links). 59% of all session links are confirmed this way.

At the measured pace the whole *Odyssey* (12,107 lines) needs about 6 hours of session time, against the proposed budget of 121 hours.

**Caveat.** The gold was labelled by Claude, not yet reviewed by Johannes, so these figures measure agreement between two independent Claude passes under one rule set. A Johannes review of the 31 gold lines is needed before the numbers become spec targets.

### A2: projection (adjust)

Both hops align whole-book word streams with Needleman-Wunsch over accent-folded forms. Per-line alignment was tried first and lost *Od.* 1.96–99, because the treebank's `cite` attributes are off by one line there.

| Slice | Murray tokens | Analysed | Exact on both hops |
| --- | --- | --- | --- |
| *Od.* 1.1–100 | 689 | 99.85% (688) | 688 |
| *Il.* 1.1–60 | 422 | 99.76% (421) | 413 |
| *Od.* 1, whole book | 3,175 | 99.84% | |
| *Il.* 1, whole book | 4,515 | 98.65% | |

The two unanalysed slice tokens are one treebank gap (*Od.* 1.59) and one word-division difference (Murray τόδε against Monro-Allen τὸ δέ, *Il.* 1.41). Both coverage pass lines are met.

Hand check of 100 random projected tokens (`golden/parse-check.tsv`): 96 correct. The four faults all come from the treebank, not from projection: two wrong values (an adjective tagged as a feminine noun; an imperfect tagged as present) and two incomplete tags (missing voice, missing gender). That is below the 98% pass line but far above the 90% *Iliad* fail line, and no second analysis source is needed. One projection error found during the check came from an apostrophe-normalisation bug (a final smooth breathing read as elision); it is fixed.

### A3: rendering (go, glyph check pending)

Measured in the release `.app` in macOS WebKit with Gentium Plus bundled (`document.fonts.check` true), five opens per view:

| View | Items | Open to paint, warm | First open | Scroll frame p50 / p95 / max |
| --- | --- | --- | --- | --- |
| Interlinear *Od.* 1.1–100, 4 rows | 689 tokens | 31–32 ms | 32 ms | 17 / 18 / 18 ms |
| Reverse *Od.* 1.1–100 | 1,209 words | 27–32 ms | 103 ms | 17 / 18 / 18 ms |
| Scale: Perseus *Od.* 1, 444 lines, 6 rows | 3,175 tokens | 36–48 ms | 256 ms | 17 / 18 / 32 ms |

Hover card (50 tokens): p50 16 ms, p95 17 ms, max 24 ms, measured from hover to the frame after the card is in the DOM; at 60 Hz it shows on the next frame. The book opens well under 100 ms once warm; the first open of the six-row book takes 256 ms, which line virtualisation (already planned) addresses. Scrolling holds 60 fps.

Not yet checked: whether every diacritic renders correctly and whether stacks wrap cleanly at line ends. That needs a look at the window; the screenshot step needs Johannes to allow window access.

### A4: Murray parse (go)

*Od.* 1: 444 lines, 3,175 tokens, 12 footnote digits; *Il.* 1: 611 lines, 4,515 tokens, 42 footnote digits; *Od.* 1 English: 34 segments, 4,830 words, 17 footnote digits. Line numbers are accepted only when they equal the next expected line, every other digit is a footnote anchor, and the token stream re-serialises to the source exactly for all three.

One override was needed in *Od.* 1: a full stop plus closing quote exported as `.ʼʼ` (line 177). Parsing the whole *Odyssey* for aligner training found the irregularities a P1 per-book override file must cover: book 5 marked with a Latin E, book 13 with ΟΔΥΣΣΕΙΑ, inline English book headings in volume 2, a missing line number in books 16 and 23 (handled by a guarded forward-jump rule), and one extra line in book 10.

### A5: lexica (go, rating pending)

527 distinct lemmas occur in the two slices. 525 (99.6%) link to LSJ or Autenrieth (511 LSJ, 493 Autenrieth), mostly by exact Unicode match after Beta Code conversion, the rest accent-folded. The two unlinked lemmas are εἶδον and Ἰθάκηνδε. 512 (97.2%) have a short gloss, taken from Autenrieth's definition with the morphological preamble stripped, otherwise from LSJ.

Beta Code on 200 sampled keys: 197 correct. One converter bug (a capital followed by a circumflex, `*o=`) and two malformed keys in the source data.

Johannes still has to rate the 50 sampled glosses as helpful or not: `golden/gloss-rating.tsv`, last column.

### A6: store (go)

One schema holds every layer with no special cases: editions, citation units (lines and English segments), tokens, analyses (treebank and projected, with confidence and hop path), lemmas, lexicon entries, alignments (both projection hops and both word-link methods) and span annotations (footnote anchors).

Release-build query times (p50 / p95): passage *Od.* 1.1–100 2.1 / 4.8 ms; 444-line passage 5.9 / 6.3 ms; reverse passage 3.1 / 3.2 ms; token detail 0.05 ms; lemma occurrences 0.2 ms. Two queries were rewritten to fetch links in one statement instead of one per token; before that the 444-line passage took 23 ms.

### A7: segments (go)

All 34 English segments in book 1, including the 8 in the slice, start at an existing Greek line whose previous line ends a sentence. 33 also coincide with a Perseus paragraph milestone; the exception (line 421) is a Loeb paragraph Perseus does not mark.

### A8: toolchain (go)

Rust 1.100 lives on /Volumes/Developer (`RUSTUP_HOME`, `CARGO_HOME`, `CARGO_TARGET_DIR`), sourced from one env file. An incremental Rust rebuild under `tauri dev` takes about 3 s before the app restarts. ts-rs generates the eight DTO types and `svelte-check` reports 0 errors. `scripts/spike/rebuild.sh` rebuilds the database and re-imports the links in 20 s, mostly release compilation; the data build itself takes 16 s.

Svelte hot-reload time was not measured separately.

### A9: leak check (go)

`scripts/spike/leak_check.py` compares every tracked file against 6-word runs of Murray's English and 4-word Greek runs that are in the Loeb but not in the public Perseus texts. It runs in 0.7 s, passes on the branch, and flags a test file containing the first Loeb sentence. The check also turned up one real gap: `.gitignore` had `/data/`, which does not ignore a `data` symlink. It now has `/data` and `/build` as well.

## Plan changes

1. **Word links (P7):** keep word-level reverse mode. Settle the determiner rule in the instructions (link "the" or "his" to the noun, or never) and relabel the gold to match. Produce links in sessions for the whole *Odyssey* (about 6 hours of session time), run eflomal on every rebuild, and treat agreement as the review signal: confirmed links need no review, unconfirmed ones go to the flagged queue. Johannes reviews the gold before the spec fixes targets.
2. **Projection (P3):** align whole books, not lines, on both hops, using a banded aligner, because whole-book alignment cost 13 s for two books. Drop the contingency of a second analysis source for the *Iliad*. Add a treebank override file (lemma and postag fixes per token ID) to the review files, since about 4% of hand-checked tags were wrong or incomplete.
3. **Murray import (P1):** add the per-book override file now, seeded with the irregularities listed under A4.
4. **Rendering (P2):** keep Tauri 2 + Svelte 5. Line virtualisation stays planned and becomes the fix for the 256 ms first open.
5. **Lexica (P3):** fix capital-plus-diacritic Beta Code, keep the folded-match fallback, and hand-map the few unlinked lemmas in `lemma-map.tsv`.
6. **Effort estimates:** the build steps, parsers and app shell took far less time than their time boxes. Phase sizes should be re-estimated from the spike, with review work (gold, overrides, gloss quality) carrying most of the remaining effort.

## Reproduce

```bash
source /Volumes/Developer/rust/env.sh
scripts/spike/rebuild.sh                                   # build/spike.sqlite
cargo run --release -p spike --bin links -- eval build/links/gold build/links/claude
PATH=/Volumes/Developer/rust/pyenv/bin:$PATH python3 scripts/spike/eflomal_links.py build
cargo run --release -p spike --bin query_bench
cd app/src-tauri && SPIKE_BENCH=1 ../ui/node_modules/.bin/tauri dev   # timings to build/reports/ui-timings.jsonl
python3 scripts/spike/leak_check.py /Volumes/Developer/logos-workbench/homer
```

Loeb-derived inputs and outputs (`build/links/`, `build/reports/`, the database) stay local and git-ignored.
