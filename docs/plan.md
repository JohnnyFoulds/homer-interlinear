# Homer interlinear: implementation plan

Nov 27, 2026

## Summary

We build one Rust workspace that holds both the generic interlinear engine and the Homer corpus build, and ship it as a Tauri 2 desktop app with an HTML/CSS/TypeScript UI. Homer is the first and only corpus until the app is usable, so every feature is proven on real Murray data the day it lands.

This plan implements the [design document](design.md) with two changes agreed since: the whole stack is Rust instead of Python (build pipeline, query engine, MCP server), and the app and corpus are built together, phase by phase, rather than app first.

The order of work, each phase ending in something Johannes can open and use:

1. **Foundations**: workspace, core types, Greek text utilities, SQLite schema.
2. **Text base**: Murray Greek for both poems imported, aligned to Perseus, differences classified and reviewed.
3. **Reader shell**: Tauri app showing Greek beside Murray's English, synced by line range.
4. **Morphology and lexica**: treebank projected onto Murray; lemma and parse rows; hover card; LSJ and Autenrieth.
5. **Search, filters and notes**: morph search, concordance, highlight rules, personal notes.
6. **Homer layers**: scansion, dialect tags, Monro links, apparatus notes, formulae.
7. **Syntax, word study and passage reports**.
8. **Reverse interlinear**: word-level links between Murray's English and the Greek, Odyssey first.
9. **Agents and polish**: MCP server, exports, packaging.

Main technical choices: `rusqlite` with FTS5 as the single store; `quick-xml` for TEI and treebank; a hand-written Greek normalisation and Beta Code module; `chumsky` for the query language; Svelte 5 with TypeScript for the UI; `rmcp` for the MCP server. Loeb-derived data never enters git.

### Where this plan departs from the design doc

The plan wins where the two differ. The design doc has been annotated to point here.

| Topic | Design doc | This plan | Reason |
| --- | --- | --- | --- |
| Build pipeline and service | Python, FastAPI HTTP API | Rust crates; Tauri commands instead of HTTP | Agreed stack change; one language, no local server |
| MCP tools | `homer_passage`, `homer_search` … | Generic `passage`, `search` … with a `corpus` argument | Keeps the engine corpus-agnostic |
| Token ID | `Il.1.10.4` | `murray-il:1.10.4` (edition-qualified); `Il.1.10` stays the citation | Tokens belong to editions, as the design's own data model requires |
| Saved filters and notes | Tables in the corpus database | Separate user database | A rebuild must not delete user work |
| Notes and highlights | v1 | P4 | They need stable token IDs and the user database first |
| Projection confidence | "Weakest hop" | Product of hop confidences (design doc updated to match) | Two uncertain hops should score lower than one |

### Out of scope for this plan

These stay in the design doc as later work and are not scheduled: speech and speaker layer; named entities and places; audio; Morpheus integration; Cunliffe; constituency trees and clause outlines; a second corpus; mobile or public web publishing; editing treebanks inside the app.

## Stack

Rust everywhere except the view layer, which stays HTML/CSS/TypeScript inside Tauri's webview. Crate choices favour mature, widely used libraries; versions are pinned in the workspace `Cargo.toml` at the time we start.

| Concern | Choice | Why | Alternative considered |
| --- | --- | --- | --- |
| Desktop shell | Tauri 2 | Small native Mac app, Rust commands callable from the UI, no bundled Chromium | Electron (heavy), pure web app (no native file access) |
| UI framework | Svelte 5 + TypeScript + Vite | Little runtime, fine-grained reactivity suits thousands of token stacks, simple to read | SolidJS (similar); Leptos (Rust WASM, but slower iteration and smaller ecosystem) |
| UI styling | Plain CSS with custom properties; CSS grid for token stacks | Interlinear layout is bespoke; a utility framework adds little | Tailwind |
| Greek font | Bundled open fonts: Gentium Plus or New Athena Unicode for Greek, a serif for English | Full polytonic coverage, consistent rendering offline | System fonts (inconsistent polytonic support) |
| Storage | SQLite via `rusqlite` (bundled, FTS5 enabled) | One file per corpus, fast, queryable from the CLI and from agents | DuckDB (better analytics, weaker for app reads); custom binary format |
| Migrations | Plain numbered `.sql` files applied by a tiny runner | Schema is small and owned by us | `refinery`, `sqlx` migrations |
| XML | `quick-xml` (streaming) | TEI and treebank files are large (LSJ 27 files, treebank 130k words) | `roxmltree` (DOM; simpler, kept for small files) |
| Unicode | `unicode-normalization`, `unicode-segmentation` | NFC/NFD handling and grapheme-safe slicing | ICU4X (heavier) |
| Diff and alignment | Own Needleman-Wunsch over token sequences; `similar` for line-level diffs; `strsim` for edit distance | Alignment needs custom costs (accent-folded equality, word-division merges) | Generic diff only |
| Query language | `chumsky` parser to an AST compiled to SQL | Good error messages for the search box | `nom`, `pest` |
| CLI | `clap` with subcommands | `ig build`, `ig check`, `ig review`, `ig query` | none |
| Serialisation | `serde`, `serde_json`, `toml` | Corpus manifests, review files, JSON for the UI | none |
| Errors and logging | `thiserror` in libraries, `anyhow` in binaries, `tracing` | Standard Rust practice | none |
| Parallelism | `rayon` for per-book pipeline steps | 48 books, embarrassingly parallel | none |
| MCP server | `rmcp` (official Rust MCP SDK), stdio transport | Agents query the same SQLite file | Keep MCP in Python inside logos-mcp |
| Testing | `cargo test`, `insta` snapshots, `proptest`; Playwright for UI | Snapshot tests suit text pipelines; Playwright is already on the machine | none |

### Rust and TypeScript boundary

The UI never touches SQLite. It calls Tauri commands that return plain JSON DTOs, and types for those DTOs are generated from the Rust structs with `ts-rs` (or `specta` with `tauri-specta`) so the two sides cannot drift. Heavy work (search, reports) runs on a Tauri async command off the main thread.

The same query functions sit in a library crate used by three front doors: the Tauri app, the `ig` CLI and the MCP server. That keeps the app, scripts and agents answering identically.

### Two databases and where they live

- **Corpus database** (`homer.sqlite`): everything the build produces. It is read-only at runtime and is replaced wholesale by each rebuild.
- **User database** (`user.sqlite`): notes, highlights, saved filters, saved searches, review decisions made in the app, and settings. Rows anchor to token IDs plus content hashes, so a corpus rebuild never deletes user work; anchors that no longer resolve are listed for re-attachment rather than dropped.
- **Locations**: during development the app reads `build/homer.sqlite` from a path in `corpus.toml`. The packaged app (P8) keeps both files in `~/Library/Application Support/Interlinear/`, and `ig build --install` copies a new corpus there. Review decisions made in the app are exported to the TSV files in `corpora/homer/review/` so git stays the record.

## Repo layout

All work and research lives in the public GitHub repository [JohnnyFoulds/homer-interlinear](https://github.com/JohnnyFoulds/homer-interlinear) (decided 2026-11-27), cloned at `~/code/homer-interlinear`. It holds the design docs and research notes now, and the Cargo workspace and Tauri app from P0 on; the Homer corpus is configuration and review data, not code. Source texts stay outside the repository and are referenced through `corpus.toml` and the `HOMER_DATA` environment variable.

```text
homer-interlinear/
  README.md                   purpose, status, data sources and attribution
  LICENSE                     MIT (code)
  LICENSE-docs                CC BY-SA 4.0 (docs and Perseus-derived data)
  Cargo.toml                  workspace, shared versions and lints (from P0)
  crates/
    ig-core/                  IDs, citations, Token, Analysis, Alignment, Span, Layer traits
    ig-greek/                 NFC/NFD, accent folding, apostrophes, Beta Code <-> Unicode,
                              tokenizer, syllabifier, lemma normaliser
    ig-morph/                 AGDT 9-position postag: parse, format (short, long), patterns
    ig-store/                 SQLite schema, migrations, writers, read API, FTS5 setup
    ig-align/                 line and token alignment, diff classifier, projection
    ig-import/                importers: loeb_md (Greek, English), tei, agdt, lsj,
                              autenrieth, monro, loeb_apparatus
    ig-meter/                 hexameter scansion, caesurae, sedes
    ig-homer/                 dialect rules, formula detection, Homer citation parser
    ig-query/                 query language (chumsky) -> SQL, concordance, filters
    ig-report/                lemma report, passage report, reader's edition export
    ig-api/                   one facade over store + query + report, used by all front doors
    ig-cli/                   `ig` binary: build, check, review, query, export
    ig-mcp/                   MCP server binary over ig-api (rmcp, stdio)
  app/
    src-tauri/                Tauri 2 shell: commands wrap ig-api, window, menus
    ui/                       Svelte 5 + TS + Vite: reader, panels, search, filters
      src/lib/generated/      DTO types generated from Rust (ts-rs)
  corpora/
    homer/
      corpus.toml             editions, book lists, build options; paths via HOMER_DATA
      known-verses.toml       plus and minus verses per edition (e.g. Il. 9.458-461, 11.543)
      review/
        emendations.tsv       token ID, corrected form, evidence, hash of the Logos form
        variants.tsv          token ID, Monro-Allen reading, class, decision
        lemma-map.tsv         treebank lemma -> LSJ / Autenrieth key overrides
        alignment-*.jsonl     not in git: word links stay in local data/
      golden/                 expected outputs as token IDs, labels and hashes
  scripts/
    fetch-perseus.sh          sparse-clones the Perseus repos into data/perseus/
  docs/
    design.md                 design document (Markdown copy)
    plan.md                   this implementation plan (Markdown copy)
    adr/                      architecture decision records
    research/                 probes, findings and notes
  tests/                      cross-crate integration tests (Perseus fixtures only)
  data/                       git-ignored: Perseus clones, local Loeb exports
  build/                      git-ignored output: homer.sqlite, per-book JSON, reports
```

**Rules for the repo:**

- `build/` and data/ are git-ignored. Because the repository is public, no Loeb text is ever committed, not even single word forms: review and golden files store token IDs, the corrected or Monro-Allen form, labels and a hash of the Logos form, and the build joins them back to the local Murray text. Perseus data is not vendored; scripts/fetch-perseus.sh fetches it, and the few small Perseus fixtures used by tests are committed with CC BY-SA attribution; `golden/` stores Loeb text only as hashes plus line references, so tests run locally without the text entering history.
- Crates depend only downward: `ig-core` at the bottom; then `ig-greek` and `ig-morph`; then `ig-store`, `ig-align` and `ig-meter`; then `ig-import`, `ig-homer`, `ig-query` and `ig-report`; then `ig-api`; and on top `ig-cli`, `ig-mcp` and the app.
- Generic crates never mention Homer. Homer specifics live in `ig-homer` and `corpora/homer/`, which keeps a second corpus (say the Greek New Testament) a configuration job.
- Decisions are recorded as short ADRs in `docs/adr/` (for example ADR-001 Murray is the canonical text, ADR-002 token ID scheme).

## Data pipeline

`ig build homer` runs the stages below in order, writes `build/homer.sqlite`, and prints a coverage report. Each stage is a function from the previous stage's tables to new tables, so any stage can be re-run alone (`ig build homer --from project`). Book-level work runs in parallel. Target: a full rebuild in under two minutes on the Mac.

### Token graph tables (recap)

`work`, `edition`, `citation_unit`, `token`, `analysis`, `lemma`, `lexicon_entry`, `gloss`, `alignment` (+ `alignment_link`), `syntax_edge`, `span_annotation`, `xref`, `formula`, `form_index`, `grammar_section`, plus a `build_meta` table recording source file hashes and tool version. Token IDs are `edition:book.line.pos` (for example `murray-il:1.10.4`), with a content hash column used to re-anchor reviews and notes if tokenisation changes. Emendations never change token count or position: a corrected form is a span over the existing token, and a word-division fix is a span over two tokens. Murray-only lines (*Il.* 9.458–461) get ordinary IDs; Monro-Allen-only lines (*Il.* 11.543) exist only as `ma-il` tokens. The citation `Il.1.10` (design doc) maps to the line `murray-il:1.10` and to the deep link `homer://il/1.10`.

### Stages

| # | Stage | Phase | Input | Output | Key details |
| --- | --- | --- | --- | --- | --- |
| 0 | Form index | P1 | Treebank forms and lemmas (both poems), LSJ and Autenrieth headwords | `form_index` (folded form → lemma, postag, count) | Built first because stages 6 and 10 need it. Reads only the `form`, `lemma` and `postag` attributes, so it does not wait for the full treebank import in stage 7. |
| 1 | Murray Greek | P1 | `ILIAD{1,2}HOMERGRK.md`, `ODYSSEY{1,2}HOMERGRK.md` | `edition murray-il`, `murray-od`; `citation_unit`; `token` | *Iliad* books under `# ΙΛΙΑΔΟΣ X`, *Odyssey* under a plain `ΟΔΥΣΣΙΑ X` prefix. A digit is a line number only if it equals the expected next line or a jump listed in `known-verses.toml`; other digits become footnote anchors. Tokens split on whitespace; punctuation attached as `pre`/`post`; NFC; all apostrophes to U+02BC. |
| 2 | Loeb apparatus and footnotes | P1 | Leading `article` blocks of the Greek files; inline footnote anchors | `span_annotation` type `apparatus`, `footnote` | Patterns: "Line N was rejected by Zenodotus", "Lines N–M …", "form: variant Zenodotus". Unparsed notes kept as free text on the line. |
| 3 | Murray English | P2 | `ILIAD{1,2}HOMER.md`, `ODYSSEY{1,2}HOMER.md` | `edition murray-en-il`, `murray-en-od`; English tokens; `alignment` set `segment` | Two layouts seen: volume 1 files use `# BOOK II` headings, volume 2 files run `BOOK  XIII 1 …` inline. Each paragraph or run starts with a Greek line number; a segment runs to the next number. Footnote digits removed and anchored. Books split across `article` blocks are rejoined. English is tokenised now so P7 can align words without re-importing. |
| 4 | Perseus text | P1 | `iliad.perseus-grc2.xml`, `odyssey.perseus-grc2.xml` | `edition ma-il` (Monro-Allen), `perseus-od` (Murray) | Streaming `quick-xml` over `<div subtype="Book">` and `<l n>`; same tokenizer as stage 1. |
| 5 | Edition alignment | P1 | Stages 1 and 4 | `alignment` sets `murray-ma-il`, `murray-perseus-od`; `span_annotation` type `diff` | Line pairing by number with known plus/minus verses; token alignment within lines; diff classification (next section). |
| 6 | Proofreading | P1 | Stage 5 diffs classed as conversion errors; stage 0 | `review/emendations.tsv` candidates | For the *Odyssey*, any Murray vs Perseus difference is a presumed conversion error (same editor). For the *Iliad*, a form absent from the form index and within edit distance 2 of the Monro-Allen form. Accepted rows become `emendation` spans applied at render time and in search. |
| 7 | Treebank | P3 | `iliad.tb.xml`, `odyssey.tb.xml` | `edition agdt-il`, `agdt-od` tokens; `analysis` (source `agdt`); `syntax_edge` | Uses each word's `cite` URN for its line; combining-comma elisions normalised; punctuation tokens dropped but their AuxX/AuxK edges kept on a virtual node; empty lemmas flagged. |
| 8 | Projection | P3 | Stages 5 and 7 | `analysis` and `syntax_edge` on Murray tokens, `projected = true` | Two hops: AGDT (Perseus grc1) to Perseus grc2, then to Murray. Confidence is the product of hop confidences; identical forms 1.0, accent-only 0.95, word division 0.8, variant 0.5 (flagged for re-analysis). An emended token is matched on its emended form. |
| 9 | Lexica | P3 | `lsj/*.xml`, `autenrieth.xml` | `lexicon_entry` (rendered HTML), `lemma` links, `gloss` (Autenrieth short gloss) | Beta Code keys and every `<foreign lang="greek">` body string converted to Unicode; entry bodies rendered once to sanitised HTML at build time. Homograph digits stripped into a `sense_no`; lemma match exact, then accent-folded, then `lemma-map.tsv`. Short gloss = text up to the first semicolon of the first sense, cleaned. |
| 10 | Gap filling | P3 | Murray tokens without analysis; stage 0 | `analysis` candidates (source `formlist`) and a review list | Look up the folded form in the form index; if several analyses, keep all with `is_preferred` unset. Morpheus integration is out of scope for this plan. |
| 11 | Monro grammar | P5 | `HOMERCGRAM.md` | `grammar_section` (number, title, HTML), `xref` line → section | Sections from `§ N.` markers; citation regex for `Il. 4. 348`, `Od. 9. 1`, Greek-letter books, Roman numerals; references resolved to Murray lines. |
| 12 | Homer layers | P5 | Tokens, analyses | Scansion, dialect, formula spans | No-ops until P5. |
| 13 | Indexes and export | Every phase | Everything built so far | Folded-form and lemma indexes (FTS5 from P4), per-book JSON for first paint, `build/report.md` | Greek search uses our own folded columns rather than FTS5's diacritic removal, which is unreliable for polytonic Greek. Report lists coverage per layer per book, review-queue sizes and diff counts. |

### Review loop

Automated stages produce candidates; confident candidates are accepted automatically and Johannes reviews only those flagged uncertain, recording decisions in the TSV files under `corpora/homer/review/`. `ig review emendations --book il.1` prints each candidate with Murray, Perseus and the treebank form side by side and writes accept or reject decisions. Reviewed files are committed, so every judgement is versioned and the build is reproducible.

## Iliad alignment: Murray vs Monro-Allen

The treebank, and so all morphology and syntax, was made on the Perseus text, which for the *Iliad* is Monro-Allen. Murray is our reading text. This alignment is the bridge every later layer crosses, so it gets its own milestone and its own acceptance numbers.

**What we already know** (probe of 2026-11-27): 21 of 24 books have equal line counts; Murray adds 9.458–461 and omits 11.543; Book 14 differs by one line, cause unknown; about 7% of lines differ in wording after accent folding (1,069 of the lines compared); in Book 1 the 59 differing lines split into accent-only, word division, genuine variants and conversion errors.

### Algorithm

1. **Pair lines.** Walk both editions in book order by line number. `known-verses.toml` lists lines present in only one edition; those pair with nothing and are marked `edition-only`. If a book's counts still disagree after that, `ig check` fails and names the first line where the folded text stops matching, which is how we will find the Book 14 line.
2. **Fold for comparison.** NFD, drop all combining marks, lowercase, unify apostrophes, drop punctuation. Keep original forms for display.
3. **Align tokens within a line** with Needleman-Wunsch. Match cost 0 for identical folded forms, 1 for edit distance 1–2, a merge operation of cost 0.2 when two tokens on one side equal one token on the other with spaces removed (ἤ τοι / ἤτοι), and gap cost 2.
4. **Classify every non-identical link**: `accent` (equal after folding), `division` (merge), `conversion` (Murray form unknown to every form list and close to Monro-Allen), `variant` (everything else), `edition-only` (unpaired line or token).
5. **Write** an `alignment` set with one `alignment_link` per pair, carrying class and cost, plus a `diff` span on the Murray line for anything not `identical` or `accent`.

### Acceptance criteria

- Every Murray line in both poems is either paired or explained by `known-verses.toml`.
- Golden set: all 611 lines of *Iliad* 1 hand-checked, and the classifier agrees with the hand labels on at least 95% of differing tokens.
- Every `conversion` candidate in *Iliad* 1 and *Odyssey* 1 reviewed; the accepted rate tells us how much review the rest needs.
- Projection coverage after alignment: at least 97% of Murray *Iliad* tokens receive an analysis (projected or form-list).

### Things to watch

- **Footnote digits that look like line numbers.** Footnote markers are bare digits in the same stream as line numbers (… χαλκῷ · 1 459 …); the parser only accepts a digit equal to the next expected line, and `ig check` asserts monotonic, gap-free numbering apart from listed verses.
- **Different word order inside a line.** Rare, but Needleman-Wunsch will show it as two gaps; flag lines with more than two gaps for review rather than trusting the projection.
- **Treebank `grc1` vs Perseus `grc2`.** The treebank cites an older Perseus edition. The first hop is aligned the same way and should be near-identical; any difference is reported separately so we know which hop caused a bad projection.
- **Odyssey.** Same pipeline, but the Perseus text is Murray, so differences are almost all conversion errors and the alignment is close to trivial. Run all 24 books early because they give the cleanest measure of Logos conversion-error rates.

## Phases and milestones

Nine phases, each closed by a gate that Johannes can check in the app or the build report. Sizes are rough full-time weeks for one developer working with Claude, about 22 weeks in total; use them to compare phases, not as dates. The four reading modes from the design doc arrive in order: plain and parallel in P2, interlinear in P3, reverse in P7.

![Roadmap: nine phases with their gates, not to scale](img/roadmap.png)

P1 is highlighted because every later layer is keyed to the Murray token IDs it fixes.

| Phase | Delivers | Features in order | Gate (done when) | Size |
| --- | --- | --- | --- | --- |
| P0 Foundations | Workspace, local check script, core types, Greek utilities, schema v1 | `ig-core` IDs and citations; `ig-greek` normalise, fold, Beta Code, tokenizer; `ig-morph` postag parse/format; `ig-store` migrations for both databases; `ig` CLI skeleton; `just check`; ADR-001 to 003 | Beta Code round-trips all LSJ keys; tokenizer round-trips *Il.* 1 exactly; `just check` green | 1 |
| P1 Text base | Murray Greek both poems; Perseus TEI; edition alignment; diff classes; emendation review | Stages 0, 1, 2, 4, 5, 6; `known-verses.toml`; `ig check`; `ig review emendations`; Book 14 discrepancy found; tokenizer frozen (ADR) | Every Murray line paired or explained; *Il.* 1 classifier ≥95% on golden labels; all 24 *Odyssey* books proofread | 2–3 |
| P2 Reader shell | Tauri app with navigation and parallel reading | Stage 3 English segments; Tauri commands `passage`, `toc`; Svelte reader: book/line navigation, *plain* and *parallel* modes with synced segment highlight, deep links `homer://il/1.10`, apparatus and edition-difference badges (popover shows the Monro-Allen reading and its class), dark mode, Greek font | Johannes reads any book Greek beside English, jumps to any citation, and sees every Murray vs Monro-Allen difference | 2 |
| P3 Morphology and lexica | *Interlinear* mode and word details | Stages 7–10; interlinear mode with row picker (surface, lemma, parse short/long, Autenrieth gloss); hover card; word panel with LSJ and Autenrieth entries and alternative parses; projected and low-confidence styling | ≥97% of Murray tokens have lemma and parse; LSJ or Autenrieth link on ≥95% of lemmas | 3 |
| P4 Search, filters, notes | Morph search, concordance, Visual Filters, personal notes | `ig-query` grammar and SQL compiler; folded-form and lemma indexes; concordance view with KWIC; filter editor (query → colour or underline); saved filters and searches; notes and highlights on token ranges (user database); `ig query` CLI | 30 golden queries return exact expected hit lists; search under 200 ms; notes survive a corpus rebuild | 2 |
| P5 Homer layers | Meter, dialect, Monro, formulae | Stage 11 Monro sections and § badges; `ig-meter` scansion with caesurae and meter row; dialect rules with Attic equivalents and Monro links; formula detection, underline and occurrence panel; repeated-line margin marks; meter, dialect and formula terms added to the query language | Scansion ≥98% on 200 golden lines; formula list for *Il.* 1 reviewed | 3–4 |
| P6 Syntax and reports | Tree view, word study, passage guide | Dependency tree panel for the current sentence; lemma report (frequency by book, forms table, collocates, and English equivalents estimated from segment co-occurrence, labelled approximate until P7); passage report (Exegetical Guide equivalent) with Markdown export | Reports open in under 300 ms for any lemma or a 50-line passage | 2 |
| P7 Reverse interlinear | Word-linked Murray English for the whole Odyssey | Sentence alignment in all books; word links for the whole Odyssey produced in Claude Code sessions (no paid API) and by a free local aligner (eflomal or fast_align) with gloss matching as a cross-check, never inside the app; results stored locally, never committed; optional import of Alpheios alignment JSON; alignment review UI in the app; *reverse* mode; filters projected onto English; lemma report switches to aligned equivalents | All 24 *Odyssey* books word-linked; every flagged link reviewed; precision ≥95% on the golden sample *Od.* 1.1–100 | 4+ |
| P8 Agents and polish | MCP, exports, packaging | `ig-mcp` tools (`passage`, `token`, `search`, `lemma_report`, `passage_report`, `scan_line`, `formulae`), each taking a `corpus` argument; reader's edition export (PDF via HTML print); install to Application Support; signed local Mac build | An agent answers a morph-plus-context question from the database; app installs cleanly | 2 |

**Why this order.** P1 comes before any UI because every layer depends on the Murray token IDs being stable; changing the tokenizer after reviews exist is expensive. P2 gives a usable reader early and exercises the Tauri boundary. Morphology (P3) is the core of an interlinear, so it precedes search (P4), which reuses its tables. Homer layers (P5) need tokens and analyses but not search. Reverse interlinear (P7) is last among the features because it is the most review-heavy and the least certain to pay off with Murray's free English.

**Parallel tracks.** Inside a phase the Rust pipeline work and the Svelte UI work can run side by side once the DTOs for that phase are fixed. Scansion (`ig-meter`) has no dependency beyond tokens and can start any time after P1 if there is appetite.

## Testing and quality gates

A text pipeline fails quietly, so most tests check data, not just code. One command, `just check` (or a `scripts/check.sh`), runs everything below locally; GitHub Actions runs the unit, snapshot and UI tests that use only Perseus fixtures; the corpus checks run only locally, because the Loeb inputs never leave the machine.

| Layer | What is tested | How |
| --- | --- | --- |
| Unit | Normalisation, folding, apostrophes, Beta Code, postag parsing, syllabification, citation parsing | `cargo test` with table-driven cases; `proptest` for round-trips (Unicode ↔ Beta Code, tokenize → render) |
| Snapshot | Importer output for small fixtures (one TEI book excerpt, one treebank sentence, one LSJ entry, Perseus-only data) | `insta` snapshots committed; Loeb fixtures kept outside git and referenced by path |
| Corpus invariants | Every line has tokens; numbering monotonic; every Murray line paired or listed; no orphan analyses; every alignment link points to existing tokens | `ig check homer`, fails the build |
| Golden data | *Il.* 1 edition-diff labels; parses for 300 tokens; scansion for 200 lines; 30 search queries with expected hits; word alignment for *Od.* 1.1–100 | Stored in `corpora/homer/golden/` as references plus hashes; compared on every build with thresholds from the phase gates |
| Coverage report | Per book: % tokens with lemma, parse, gloss, scansion, English segment, word alignment; review-queue sizes | `build/report.md`, diffed against the previous build so regressions show |
| UI | Navigation, row toggles, hover card, search, filter application, deep links | Playwright against the Vite dev server with a mocked Tauri bridge; a few end-to-end runs against the built app with `tauri-driver` |
| Performance | Open book under 100 ms; hover card under 16 ms; search under 200 ms; reports under 300 ms; full rebuild under 2 minutes | `criterion` benchmarks for queries; timing in the build report |

**Definition of done for any feature:** tests for the new code, golden data updated if behaviour changed, coverage report not worse, and a short note in `docs/` if a data decision was made.

## Risks, decisions and first steps

### Risks

| Risk | Likelihood | Effect | Mitigation |
| --- | --- | --- | --- |
| Logos conversion errors are common across all books | Medium | Review queue grows into the thousands | Measure on all 24 *Odyssey* books in P1 first; prioritise by frequency; only uncertain items reach Johannes |
| Projection quality on *Iliad* variants | Medium | Wrong parses on about 1 in 15 lines | Variant tokens flagged and styled; form-list fallback; re-analysis queue |
| Tokenizer changes after reviews exist | Medium | Reviews and notes lose their anchors | Freeze tokenizer at end of P1 (ADR); content hashes for re-anchoring; migration script if it must change |
| Rendering thousands of token stacks in a webview | Low to medium | Slow scrolling on long books | Virtualise by line; precomputed per-book JSON; measure in P2 before adding rows |
| Scansion edge cases | Medium | Meter row wrong on some lines | Constraint solver with alternatives; ambiguous lines marked, not guessed |
| Murray English too free for word alignment | High | Reverse interlinear partial | Segment and sentence alignment remain the default; reverse mode only on reviewed books |
| Rust learning curve in UI-heavy areas | Low | Slower P2 | UI stays in Svelte/TypeScript; Rust only behind commands |
| Licence leakage | Low | Loeb text in git or shared artefacts | `.gitignore` rules, a check that fails if any full Murray line appears verbatim in a tracked file, local-only build output |

### Decisions

- **Repo (decided 2026-11-27)**: public GitHub repository [JohnnyFoulds/homer-interlinear](https://github.com/JohnnyFoulds/homer-interlinear) for all work and research. Consequence: no Loeb text in git at all, Perseus data fetched by script.
- **UI framework**: decided 2026-11-27: Svelte 5 with TypeScript inside Tauri 2; version 1 is a standalone desktop app.
- **Review effort**: decided 2026-11-27: manual review covers only items the tools flag as uncertain (low-confidence emendations, variants, projections, scansions and word links); everything else is accepted automatically and stays auditable in the review files.
- **Reverse interlinear scope**: decided 2026-11-27: the reverse interlinear starts with word-level English-Greek links for the whole Odyssey, produced in Claude Code sessions and by a free local aligner. No paid APIs or services are used anywhere in the project. The links are stored locally with the build data and never committed. The Iliad follows later. Effort per 100 lines is measured in the spike.

### First steps once approved

1. Add the workspace skeleton to the `homer-interlinear` repo (created 2026-11-27 with docs, README, licences and the Perseus fetch script), ADR-001 (Murray canonical), ADR-002 (token IDs) and ADR-003 (licensing).
2. Write `ig-greek` with tests for folding and Beta Code, using LSJ keys as the test corpus.
3. Port the throwaway probe into the stage 1 and stage 4 importers, then run the edition alignment over both poems and publish `build/report.md`.
4. Resolve the Book 14 line and record it in `known-verses.toml`.
5. Review *Il.* 1 and *Od.* 1 diffs to set the golden labels, then decide on the review-effort question above using the measured error rate.
