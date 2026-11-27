# Homer interlinear

A Greek–English interlinear reader for Homer's *Iliad* and *Odyssey*, built as a general interlinear engine in Rust with a Tauri desktop app. This repository holds all of the project's research, design and (from phase P0) code.

**Status:** design and planning; a spike (proof of concept) is planned next. No application code yet.

## Documents

- [Design document](docs/design.md): what interlinears are, a survey of Logos, Accordance, STEP Bible, BibleHub, Scaife and Perseus, the general app design (Part 1) and its application to Homer (Part 2).
- [Implementation plan](docs/plan.md): Rust/Tauri stack, repository layout, data pipeline, Murray vs Monro-Allen alignment, phases P0–P8, testing and risks. Where the two differ, the plan wins.
- [Spike plan](docs/spike.md): the minimal end-to-end proof of concept on *Odyssey* 1.1–100 that tests the riskiest assumptions before the full spec is written.
- [Research findings](docs/research/findings.md): results of probing the source data.

## What it will do

- Read Greek with selectable rows: lemma, parsing, gloss, dialect form, scansion.
- Switch between plain, parallel, interlinear and reverse-interlinear reading.
- Search by form, lemma, morphology, syntax and meter; highlight by rule.
- Link every word to LSJ and Autenrieth, and every line to Monro's *Homeric Grammar*.
- Mark formulae, repeated lines and edition differences.
- Answer the same queries for AI agents through an MCP server.

## Data sources

| Source | Use | Licence | How it gets here |
| --- | --- | --- | --- |
| Perseus Greek text of Homer (Iliad: Monro & Allen; Odyssey: Murray) | Alignment and proofreading | CC BY-SA | `scripts/fetch-perseus.sh` |
| Ancient Greek Dependency Treebank v2.1 | Lemmas, morphology, syntax | CC BY-SA | `scripts/fetch-perseus.sh` |
| Liddell–Scott–Jones (Perseus TEI) | Lexicon | CC BY-SA | `scripts/fetch-perseus.sh` |
| Autenrieth, *A Homeric Dictionary* (Perseus TEI) | Glosses, lexicon | CC BY-SA | `scripts/fetch-perseus.sh` |
| Murray, Loeb *Iliad* (1924) and *Odyssey* (1919), Greek and English; Monro, *Homeric Grammar* | Reading text and translation | Personal licence | Supplied locally by each user; **never committed** |

The reading text comes from the user's own licensed copies and stays on their machine (`HOMER_DATA`). The repository stores only token IDs, labels and hashes that refer to it. A planned check will fail the build if Loeb text appears in a tracked file.

### Attribution

Greek texts, treebank and lexica: Perseus Digital Library, Tufts University (Gregory R. Crane, editor-in-chief), https://www.perseus.tufts.edu, licensed CC BY-SA. Treebank: Ancient Greek Dependency Treebank v2.1, release editor Giuseppe G. A. Celano, https://github.com/PerseusDL/treebank_data.

## Getting the open data

```bash
./scripts/fetch-perseus.sh
```

This clones only the Homer, treebank and LSJ paths into `data/perseus/`, which is git-ignored.

## Licence

Code: MIT (`LICENSE`). Documentation and Perseus-derived data: CC BY-SA 4.0 (`LICENSE-docs`).
