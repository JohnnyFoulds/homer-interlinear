# Interlinear reader design: general app and Homer

Nov 27, 2026

## Summary

*Update 2026-11-27: the stack is now Rust and Tauri, and a few details (token IDs, MCP tool names, a separate user database) have changed. The [implementation plan](plan.md) lists each change and takes precedence where the two differ.*

We should build a local, offline interlinear reader whose core is a **token graph**: every Greek word token gets a stable ID, and every other layer (lemma, parsing, gloss, translation alignment, syntax, meter, notes, variants) is a separate annotation that points at token IDs. That one decision is what lets Logos, Accordance and STEP offer interlinear rows, reverse interlinears, morph search and visual filters from the same data, and it is what lets us merge sources that disagree about the text.

For Homer the hard problem is not the UI, it is the **text base**. Our Loeb Greek is Murray's text, while the Perseus Iliad and the treebank use Monro-Allen. A probe of *Iliad* 1 shows both have 611 lines with identical numbering, but 138 lines differ in some way and 59 still differ after stripping all accents. Those 59 mix genuine editorial variants (ὦρσε vs ὄρσε at 1.10), word division (ἤ τοι vs ἤτοι) and conversion errors in the Logos text (ἐποιχοένην for ἐποιχομένην at 1.31). The design therefore makes Murray the reading text, projects treebank annotations onto it through a token-level alignment, and flags every token where the projection is uncertain.

Key decisions proposed:

1. **Murray (Loeb) is the canonical surface text** for both poems, because it pairs with the Murray English we already have. Monro-Allen and treebank data are aligned onto it, never the other way round.
2. **Line is the citation unit, token is the data unit.** Citations look like `Il.1.10` and tokens like `Il.1.10.4`; IDs survive re-tokenisation via a content hash.
3. **English alignment is two-level.** Murray's prose translation is aligned to Greek at the paragraph-span level (it already carries line numbers) and, for selected passages, at the word level through a reverse-interlinear layer we build ourselves.
4. **Homer-specific layers are first-class**: dialect form vs Attic equivalent, scansion per line, formula and epithet IDs, Monro grammar section links, and the Autenrieth and LSJ entries per lemma.
5. **Stack**: Python build pipeline producing SQLite plus static JSON, a TypeScript web front end, and a thin MCP surface reusing patterns from logos-mcp so agents can query the same data.

The document has two parts after a survey: Part 1 designs a general interlinear app, Part 2 applies it to the *Iliad* and *Odyssey*.

## Background: what an interlinear is

An interlinear sets a source text and one or more aligned annotation rows in vertical stacks, one stack per source word, so a reader sees each word with its meaning and grammar directly beneath it. The genre goes back to medieval glossed manuscripts and Renaissance polyglots; the modern print standard is the Greek-English New Testament interlinear (Marshall, Mounce), and the modern software standard was set by Logos and Accordance in the 2000s.

### Conventions every design must choose

| Convention | Options | What it decides |
| --- | --- | --- |
| Word order | Source order (traditional interlinear) or target order (reverse interlinear) | Which language reads naturally left to right |
| Gloss type | Context-free lexical gloss ("wrath"), contextual gloss ("the wrath"), or the published translation's own words | Whether the row is a dictionary hint or an explanation of this sentence |
| Gloss form | Inflected to match the form ("sing!") or a dictionary gloss ("to sing") | How much grammar the gloss carries |
| Parsing row | Full code (`v2spma---`), abbreviation (VPAM2S), or expanded words ("verb, present imperative active, 2nd singular") | Density versus readability |
| Lemma row | Dictionary headword, sometimes with root and number (Strong's, GK) | The key into lexica and word studies |
| Unit of stacking | One word, a phrase (multi-word idiom), or a clitic group | How elided and enclitic forms are shown |
| Many-to-many | Repeated gloss, bracketed supplied words, arrows showing reordering, or numbered order markers | How honest the display is about non-1:1 correspondence |
| Supplied words | Italics or brackets for English words with no source equivalent | Whether the reader can see the translator's additions |

### Traditional and reverse interlinears

A **traditional interlinear** keeps the Greek in its own order, so the English row reads as broken English ("wrath sing goddess of-Peleus-son Achilles"). It is best for learning to read the original.

A **reverse interlinear** keeps a published translation in its own order and hangs the source words, lemmas and parsing under the English words they translate. Source words with no English equivalent are shown as untranslated markers, and English words with no source are marked as supplied. Logos coined and popularised the term; the core data artefact is a **word-level alignment** between a translation and a tagged source text. A reverse interlinear is mainly a tool for readers who do not yet read the source fluently, and it depends on the translation being literal enough to align.

### The rows that recur across products

- **Surface**: the source word as printed, with punctuation.
- **Manuscript / normalised form**: the form with editorial punctuation removed, sometimes accent-normalised for searching.
- **Lemma**: dictionary headword. In Greek, this hides real choices (εἰμί vs εἶμι, proper-name lemmas, compound verbs).
- **Root**: lexical root, used for word-family studies.
- **Morphology**: part of speech, person, number, tense, mood, voice, case, gender, degree.
- **Lexical gloss** and **contextual gloss** (or "literal" and "sense" rows).
- **Lexicon key**: Strong's or GK number in Bible tools; LSJ or Autenrieth headword ID in classical tools.
- **Semantic domain**: Louw-Nida domain numbers or a sense inventory such as the Bible Sense Lexicon.
- **Transliteration** for readers who cannot read the script.

### Where the genre is weak

Interlinears encourage word-by-word reading, which hides syntax, idiom and sound. They also present one tagger's analysis as fact. Good tools offset both: syntax graphs and clause outlines restore structure, and showing alternative analyses (or confidence) restores honesty. For poetry the line, the meter and the formula are lost entirely by a word grid unless the design adds them back, which is the main reason Part 2 exists.

## Logos: the interlinear feature set

Logos builds every original-language feature on one substrate: a morphologically tagged base text (for example SBLGNT with Logos Greek Morphology) plus alignment datasets that map translations onto it. Each feature below is a different view over that substrate. Feature names follow Logos 10 and later; menus move between versions, so treat the paths as approximate.

| Feature | What it does | Data it needs | Lesson for us |
| --- | --- | --- | --- |
| Interlinear pane (inline interlinear) | Toggles rows under any tagged text, either inline in the reading pane or in a separate pane synced to the cursor. Rows are switched on and off by right-clicking a row label. | Token table with per-token row values | Rows are just columns of the token table; the UI picks which to show. |
| Interlinear rows | Surface, Manuscript, Transliteration, Lemma, Lemma transliteration, Root, Morphology, Strong's, Louw-Nida, Lexham English Glosses (literal), Sense (Bible Sense Lexicon), and for reverse interlinears the English order and supplied-word markers. Available rows vary by resource. | One dataset per row, keyed to token IDs | Keep rows pluggable; a resource declares which rows it has. |
| Reverse interlinear | ESV, NASB, LEB, NKJV and others with Greek or Hebrew rows hung under English words, untranslated source words marked, and English-only words flagged. | Hand-made word alignment translation-to-source | The alignment, not the display, is the expensive asset. |
| Hover and Information panel | Hovering a word shows lemma, parsing and gloss; the Information tool shows lexicon excerpts and links. Right-click opens the context menu with Search, Word Study and Selection actions on the surface, lemma, root or morph. | Same token data plus lexicon index | One token, many "selection types": the user can act on form, lemma, root or parse. |
| Bible Word Study | A guide for one lemma: translation counts, senses, grammatical relationships, phrases, root family, every lexicon entry, and a concordance. | Lemma index, alignment, sense data, syntax relations | A lemma page is a report assembled from indexes, built ahead of time. |
| Morph search | Queries by lemma and morphology, e.g. `@VAAI` (aorist active indicative verbs) or `lemma:λόγος @N?D`, with proximity operators. | Inverted index on lemma and morph fields | Morph codes must be queryable with wildcards per position. |
| Syntax search | Queries over syntax trees (Cascadia, Lexham Syntactic GNT, OpenText) for structures like "subject with participle". | Treebank in a tree store | Syntax queries need a tree-aware index, not just tokens. |
| Exegetical Guide | Passage report listing each word with parsing, lexicon entries, word-study links, and grammar references. | Token data, lexicon keys, grammar cross-references | The per-passage word list is the printable form of the interlinear. |
| Passage Guide | Passage report gathering commentaries, cross-references, parallel passages, cultural and textual notes, and links to word studies. | Reference index over the library | Every resource we hold (grammar, commentary) should be indexed by citation. |
| English-to-Greek alignment | Clicking an English word in a reverse interlinear highlights the Greek in a parallel original text, and vice versa. | Alignment table | Alignment drives synchronised highlighting across panes. |
| Strong's and Louw-Nida | Strong's numbers allow English-only users to key into lexica; Louw-Nida domains group words by meaning (e.g. 33 Communication). | Lexical keys and domain tags per lemma or sense | Classical texts have no Strong's; LSJ or Autenrieth IDs play that role. |
| Syntax graphs: Cascadia | Cascadia Syntax Graphs of the NT draw phrase-structure trees with clauses and phrases; Logos shows them in a graph view. | Constituency trees | A tree view needs both phrase-structure and dependency layouts. |
| Syntax graphs: Lexham | Lexham Syntactic Greek NT and Lexham Clausal Outlines give phrase-level analysis and indented clause outlines; Lexham Discourse GNT adds discourse markers. | Clause segmentation and discourse tags | Clause outlines are a readable middle ground between a tree and a grid. |
| Visual Filters | Rule-based highlighting over any tagged text: colour every aorist imperative red, every genitive absolute underlined, every occurrence of a lemma bold. Filters can be saved and combined. | Morph query engine plus a style layer | Highlighting is a saved search rendered as styles. |
| Highlighting by morphology | A morph-based Visual Filter applied to a Bible or reverse interlinear; it only works on texts with morphology. | Same as above | The filter must also project through the alignment onto English. |
| Text Comparison and Textual apparatus | Shows differences between editions and links to apparatus notes (NA28, SBLGNT apparatus). | Edition-to-edition token alignment | Variant handling is the same problem we face with Murray and Monro-Allen. |

### What Logos does not do well for Homer

The Loeb volumes in Logos are untagged: there are no Greek rows, no morph search and no reverse interlinear for Murray. Whatever tagged classical Greek Logos sells (I have not verified which Perseus-derived texts carry morphology), none offers a Murray alignment, meter or formula data. That gap is what our app fills.

## Other tools compared

The Bible tools are strong on interlinear display and search; the classics tools are strong on open data and citation. None combines a reverse interlinear, a treebank, meter and formula data for Homer.

| Tool | Interlinear model | Strengths | Weaknesses | What to borrow |
| --- | --- | --- | --- | --- |
| Logos | Inline or pane interlinear; reverse interlinears for many translations | Breadth of rows, guides, Visual Filters, syntax graphs, integrated library | Closed data; classics are second-class; heavy desktop app | Row model, selection types, guides as reports, filters as saved searches |
| Accordance | Tagged texts with an interlinear toggle; key-numbered English texts link to Greek and Hebrew; Instant Details pane on hover | Very fast search; Construct window for building grammatical searches graphically; syntax modules; strong Hebrew | Mac-centric look; classics limited | Instant Details panel; graphical query builder; speed as a feature |
| STEP Bible | Free web interlinear; any tagged version can set the word order, so a reader can switch between Greek order and English order by clicking the version label | Open data (Tyndale House), Strong's-based word links, colour-coded grammar, vocabulary lists, works on phones | Bible only; Strong's-centric lemma model | User-selectable word order instead of two fixed modes |
| BibleHub | Static web pages per verse with Greek, transliteration, Strong's, parsing and English, plus per-word lexicon pages | Zero friction, linkable URLs, fast to skim | Old public-domain data, no search over morphology, cluttered | Every verse and every word has a permanent, shareable URL |
| Scaife Viewer | Open-source reader on CTS URNs; the ATLAS backend serves texts, tokens, treebanks and translation alignments to widgets over GraphQL; the "Explore Homer" prototype combines these for Homer | Proper canonical citation, CTS passage URNs, word-level translation alignment widget, treebank widget, morphology from the treebank | Prototype quality; fixed to Perseus editions (Monro-Allen for the *Iliad*); limited search | Citation scheme, widget-per-layer architecture, alignment data model |
| Perseus Hopper (4.0) | Word links: every Greek word opens a morphological analysis (Morpheus) with all possible parses, LSJ and frequency | Huge lexical coverage, all candidate parses shown, word frequency statistics | Parses are not disambiguated, dated UI, no alignment | Showing alternative parses with the chosen one marked |
| Alpheios and Arethusa | Browser reading tools with a word-alignment editor and a treebank editor | The only mature tools for creating translation alignments and treebanks | Editing tools, not readers | Use the Alpheios alignment JSON shape as an import format |

### Patterns worth adopting

1. **Word order as a choice of the reading text**, as in STEP, rather than separate traditional and reverse products.
2. **Hover for a compact card, click for a panel**, as in Accordance Instant Details and the Logos Information panel.
3. **Every passage and every word addressable by URL**, as in BibleHub and Scaife.
4. **Layers as independent widgets fed by one API**, as in Scaife's ATLAS.
5. **Saved searches rendered as highlight styles**, as in Logos Visual Filters.
6. **Ambiguity shown, not hidden**, as in Perseus listing every parse.

## Part 1: Our own interlinear app

The app is a corpus-agnostic reader: any tokenised source text plus any set of aligned layers. Homer is the first corpus, but nothing in Part 1 assumes Homer.

### Goals and non-goals

- **Goals**: read a source text with selectable rows; switch word order between source and any aligned translation; look up any word in every lexicon and grammar we hold; search by form, lemma, morphology, syntax and (for poetry) meter; highlight by rule; work offline on a Mac; expose the same data to agents over MCP.
- **Non-goals for v1**: editing treebanks in the app (use Arethusa and import), multi-user sync, mobile apps, publishing a public website.

### Feature set

| Area | v1 (must) | v2 (should) | Later (could) |
| --- | --- | --- | --- |
| Reading | Source text with line or verse numbers; translation pane synced by citation; light and dark themes | Side-by-side editions with differences marked | Audio playback synced to tokens |
| Interlinear rows | Surface, normalised form, lemma, parsing (abbreviated and expanded), lexical gloss, contextual gloss, lexicon key | Root, semantic domain, transliteration, syntax relation, frequency | Learner rows ("word known" state) |
| Word order | Source order; reverse order for any translation with a word alignment | Mixed mode: translation order with Greek phrase blocks | Per-user order preferences per corpus |
| Hover and panel | Hover card: form, lemma, parse, short gloss. Click: side panel with full lexicon entries, all candidate parses, grammar links, occurrences | Inline notes and apparatus | Comparisons with other lexica on demand |
| Word study | Lemma report: frequency by book, forms table, translation equivalents from the alignment, collocates, concordance | Sense clustering of translation equivalents | Cross-corpus comparison |
| Passage report | Word list for a range with parsing, glosses and lexicon links (the Exegetical Guide equivalent); exportable to Markdown | Grammar topics present in the passage | Printable reader's edition (PDF) |
| Search | Form, lemma, morph with positional wildcards, phrase and proximity; results as concordance with context | Syntax search over dependency trees | Saved query library shared with agents |
| Visual filters | Rules of the form *query → style*; several active at once; legend shown | Filters projected through alignment onto the translation | Filter packs (e.g. "all participles") |
| Syntax view | Dependency tree for the current sentence, collapsible | Clause outline view | Constituency view when data exists |
| Notes | Personal notes and highlights anchored to token ranges | Export notes as Markdown | Import Logos notes via logos-mcp |

### Data model

Everything hangs on the **token**. A token has a stable ID; every layer is a table keyed by token ID or by a token span. Layers carry a `source` and `confidence` so conflicting analyses can coexist.

| Entity | Key fields | Notes |
| --- | --- | --- |
| `work` | `work_id` (e.g. `Il`), CTS URN, title | One row per work |
| `edition` | `edition_id` (e.g. `murray1924`), `work_id`, language, licence | Murray, Monro-Allen and the Murray English are three editions |
| `citation_unit` | `edition_id`, `ref` (e.g. `1.10`), order index, parent | Book and line, or chapter and verse; hierarchical |
| `token` | `token_id`, `edition_id`, `ref`, position, `surface`, `norm`, `pre`/`post` punctuation, `content_hash` | `token_id` = `edition.ref.position` plus a hash used to re-anchor after re-tokenisation |
| `analysis` | `token_id`, `lemma_id`, `morph` (fixed-width code), `source`, `confidence`, `is_preferred` | Several rows per token allowed (treebank, Morpheus, manual) |
| `lemma` | `lemma_id`, headword, normalised headword, POS, lexicon keys | Links out to LSJ, Autenrieth or other lexica |
| `lexicon_entry` | `entry_id`, lexicon, headword, key, HTML body, sense tree | Stored once, rendered on demand |
| `gloss` | `lemma_id` or `token_id`, gloss text, kind (lexical or contextual), source | Lexical glosses per lemma; contextual per token |
| `alignment` | `alignment_id`, set name, source token IDs, target token IDs, kind (1:1, 1:n, n:m, supplied, untranslated), confidence | One table covers translation alignment and edition-to-edition alignment |
| `syntax_node` | `token_id`, `head_token_id`, relation, sentence ID, source | Dependency trees; constituency trees as a separate table later |
| `span_annotation` | span start and end token, layer, type, value, source | Generic layer for notes, formulae, apparatus, discourse features, meter |
| `xref` | from span, to resource and location, kind | Grammar sections, commentary notes, parallels |
| `filter` | name, query, style, enabled | Saved visual filters |

Two modelling rules matter most:

1. **Tokens belong to an edition.** Two editions of the same work have separate tokens joined by an `alignment` set. This is how we hold Murray and Monro-Allen side by side without pretending they are the same text.
2. **Annotations never edit tokens.** A correction to the Logos text (for example a conversion error) is a `span_annotation` of type `emendation` that the renderer applies, so the original conversion stays reproducible.

### Morphology encoding

Use the 9-position AGDT/Perseus code as the storage format because the treebank already uses it: part of speech, person, number, tense, mood, voice, gender, case, degree (`v2spma---` = verb, 2nd person, singular, present, imperative, active). Map it to a readable abbreviation (`V-PAM-2S`) and to expanded English for display. Store each position as its own indexed column so a query like `tense=aorist mood=optative` is a plain index lookup.

### Search query language

A small text syntax, parsed to a structured query that agents can also send as JSON:

- `lemma:μῆνις` — every form of a lemma
- `form:ἄειδε` — exact surface form, accent-insensitive by default
- `@v-sao` — morph pattern, positions matched in order with `-` or `?` as wildcard
- `lemma:δίος BEFORE/1 pos:noun` — adjacency and proximity
- `rel:SBJ head.lemma:ἔφη` — syntax relation and head constraints
- `within:line`, `within:sentence`, `in:Il.1-6` — scope

### Architecture

Three layers, all local:

1. **Build pipeline (Python)**: importers per source (Markdown, TEI, treebank XML, lexicon TEI), a tokeniser, aligners, and validators. Output is one SQLite database per corpus with FTS5 indexes, plus pre-rendered JSON per book for fast first paint. Builds are deterministic and re-runnable from the raw files.
2. **Service (Python, FastAPI)**: read-only HTTP API over SQLite (passages, tokens with chosen layers, lemma reports, search, filters) and an MCP server exposing the same calls as tools. This sits next to logos-mcp and can reuse its packaging and its Logos readers.
3. **Front end (TypeScript, React, Vite)**: a reader that renders token stacks with CSS grid, virtualised by citation unit so a full book scrolls smoothly; panels for hover, word study, search and syntax; filter styles applied as CSS classes computed from search results.

![Build and runtime architecture (original Python version; the plan moves the build and service to Rust)](img/architecture.png)

The database is the only thing the reader and agents touch; every source is replaceable by re-running the pipeline.

An optional Tauri wrapper turns it into a Mac app later. No server outside the machine is needed.

### UX

**Layout.** A three-region window: the reading pane in the centre, a collapsible left rail (table of contents, search, filters) and a right panel (word details, word study, syntax). A row picker sits above the reading pane with toggles for each available row and a word-order switch naming the editions ("Greek order | Murray order").

**Reading modes.**

1. *Plain*: the source text as printed, word-hover only.
2. *Interlinear*: token stacks with the chosen rows; line numbers in the margin.
3. *Reverse*: translation order with source stacks under each translation word; untranslated source tokens shown as small grey chips at the end of the line or clause; supplied English words in italics.
4. *Parallel*: source and translation in two synced columns, alignment shown on hover by highlighting both sides.

**Interactions.**

- Hover a word: compact card (lemma, parse expanded, short gloss, source of the analysis).
- Click: pin the word in the right panel with full lexicon entries, every candidate parse, grammar links and an occurrences sparkline by book.
- Alt-click or right-click: act on form, lemma, root or parse (search, filter, word study), mirroring Logos selection types.
- Select a range: passage report, copy as interlinear table, add note.
- Keyboard: `j`/`k` next and previous line, `h`/`l` previous and next token, `r` to cycle reading modes, `/` to search.

**Honesty in the UI.** Low-confidence analyses and projected (not native) annotations are marked with a dotted underline; the panel names the source of each analysis. Where two analyses disagree, both are shown with the preferred one first.

### Quality and testing

- Golden passages per corpus with hand-checked tokens, parses and alignments, run on every build.
- Coverage reports per layer: percentage of tokens with a lemma, a parse, an English alignment, a scansion.
- Round-trip check: rendering the tokens of an edition must reproduce its source text exactly.

### Licensing

Perseus texts, treebanks and lexica are CC BY-SA, so derived layers we publish must carry the same licence and attribution. The Loeb text and translation come from a purchased Logos licence and are for personal use; the app must keep them local and must never ship or publish them.

## Part 2: Applying it to Homer

The Homer corpus is Murray's Loeb Greek and English for both poems, enriched with Perseus morphology and syntax, two lexica and Monro's grammar. The work is mostly in the build pipeline: getting six sources onto one set of Murray tokens.

### Data inventory

All paths are relative to a local data folder (`$HOMER_DATA`); the Loeb files are exported from a personal Logos library and are never distributed. Figures come from probing the files on 2026-11-27.

| Source | File | Edition | Shape | Quirks found |
| --- | --- | --- | --- | --- |
| Murray *Iliad* Greek | `ILIAD1HOMERGRK.md`, `ILIAD2HOMERGRK.md` | Murray, Loeb 1924 | One Markdown line per book under `# ΙΛΙΑΔΟΣ Α`; inline line numbers; tokens separated by three spaces; apparatus notes as earlier `article` blocks | Footnote markers are bare digits indistinguishable from line numbers; conversion errors in the Greek |
| Murray *Odyssey* Greek | `ODYSSEY1HOMERGRK.md`, `ODYSSEY2HOMERGRK.md` | Murray, Loeb 1919 | Book heading is a plain `ΟΔΥΣΣΙΑ Α` prefix, not a Markdown heading | Different layout from the *Iliad* files, so a separate importer |
| Murray English | `ILIAD1HOMER.md` etc. | Murray, Loeb 1924 and 1919 | Prose paragraphs under `# BOOK II`, with Greek line numbers at paragraph starts (1, 16, 30 …) | Some books split across several `article` blocks; footnote digits inline |
| Perseus *Iliad* | `perseus/text/iliad.perseus-grc2.xml` | Monro-Allen (OCT) | TEI `<l n>` per line, 15,687 lines | Different editor from Murray |
| Perseus *Odyssey* | `perseus/text/odyssey.perseus-grc2.xml` | Murray | TEI, 12,107 lines | Same editor as our Loeb |
| Treebank | `perseus/treebank/iliad.tb.xml`, `odyssey.tb.xml` | AGDT 2.1 on Perseus `grc1` text | 130,479 and 105,612 word elements with form, lemma, 9-position postag, head and relation; `cite` URN per word | Some empty lemmas (Ἄϊδι at 1.3); elision written with a combining mark (`μυρί̓`); punctuation has no `cite` |
| LSJ | `perseus/lexica/lsj/` (27 files) | Perseus LSJ | 116,497 TEI entries keyed in Beta Code (`mh=nis`) | Needs Beta Code to Unicode conversion for lookup |
| Autenrieth | `perseus/lexica/autenrieth/autenrieth.xml` | *A Homeric Dictionary* | 9,824 TEI entries, Beta Code keys | Homeric-specific glosses, ideal for the gloss row |
| Monro grammar | `HOMERCGRAM.md` | Monro, *Homeric Grammar* | 34,255 lines of Markdown; `§ N.` section markers; citations like `Il. 4. 348` | Fragmented headings from conversion |

Not available: Cunliffe's lexicon (no public XML), any machine-readable scansion, any Murray word alignment.

### Text base and edition alignment

I compared Murray against the Perseus text line by line for every book of both poems, after folding accents and punctuation.

- ***Iliad***: twenty-one of 24 books have identical line counts. My quick parser read 15,387 Murray lines (it stops at 11.542, see below) against 15,687 in Monro-Allen, and 1,069 of those lines (about 7%) still differ after folding, from 22 in Book 12 to 68 in Book 16.
- **Line-count mismatches are real textual decisions**, not noise. Murray prints 9.458–461 (lines known only from Plutarch), which Monro-Allen omits, so Book 9 has 713 against 709. Murray omits 11.543, so a naive parser stops at 542 in Book 11. Book 14 has one extra Murray line still to identify.
- ***Odyssey***: Perseus prints Murray's own text, and Book 1 differs in only 5 of 444 lines. All five are conversion errors in the Logos Greek (εσεξατο for ἐδέξατο at 1.121, πυδεται for πύθεται at 1.161, πατα for παρὰ at 1.285). So for the *Odyssey* the Perseus text is a free proofreader for the Logos text. Only Book 1 was checked; the other 23 books need the same run.

In *Iliad* 1 the 59 differing lines fall into four classes, which the aligner must label because each is handled differently:

| Class | Example | Handling |
| --- | --- | --- |
| Accent or breathing only | ὁ vs ὃ (1.9), θεά vs θεὰ (1.1) | Ignore for alignment; keep Murray's accents for display |
| Word division | ἤ τοι vs ἤτοι (1.68), διιφίλε vs Διὶ φίλε (1.74), Φθίηνδʼ vs Φθίην δʼ (1.169) | 1:n token alignment; project the analysis of each part |
| Genuine variant | ὦρσε vs ὄρσε (1.10), σόον vs σῶν (1.117), ἀποτίσομεν vs ἀποτείσομεν (1.128), ἔδδεισεν vs ἔδεισεν (1.33) | Record as a variant annotation; re-analyse the Murray form (treebank parse may not fit) |
| Conversion error in Logos text | ἐποιχοένην (1.31), ἐρέθιξε (1.32), ἐχεπευλές (1.51), ἀμύμεν (1.92) | Emendation annotation after review; never silently overwrite |

The classifier is mechanical: accent-only if equal after folding; word division if equal after removing spaces; conversion error if the Murray form is not in the LSJ, Autenrieth or treebank form lists and is within edit distance 1 or 2 of the Perseus form; otherwise a variant. Conversion-error candidates go to a review queue, not straight into the text.

### The alignment pipeline

1. **Parse Murray Greek** into lines. Line numbers are digits that equal the expected next line or match a known jump; every other bare digit is a footnote marker and becomes a note anchor. Gaps (11.543) and insertions (9.458–461) are checked against a hand-kept list of known plus and minus verses.
2. **Tokenise** with Unicode NFC, keeping elided forms whole (μυρίʼ) and normalising every apostrophe variant (ʼ, ’, combining ̓) to U+02BC. Punctuation is stored as `pre`/`post` on the token, not as tokens.
3. **Align editions** line by line (both use the vulgate numbering), then token by token within each line with a Needleman-Wunsch alignment on folded forms. Output is an `alignment` set `murray↔monro-allen` with each pair labelled by the four classes above.
4. **Project the treebank** in two hops: treebank `grc1` tokens to Perseus `grc2` tokens (mostly identical; same aligner), then to Murray tokens. A projected analysis gets the product of the hop confidences and is marked `projected`.
5. **Fill gaps**: Murray tokens with no projection (variants, Murray-only lines such as 9.458–461, empty treebank lemmas) get candidate parses from a morphological analyser (Morpheus, or a lookup on all treebank forms plus LSJ headwords) and go to a review list. Expect a few thousand tokens across both poems.
6. **Link lexica**: convert LSJ and Autenrieth Beta Code keys to Unicode, match treebank lemmas to headwords (exact, then accent-folded, then a manual mapping table for known mismatches such as proper names), and store both entry IDs on the `lemma` row.
7. **Align the English** (next section).
8. **Validate**: round-trip each book; check every line has tokens; report coverage per layer.

### English alignment

Murray's English is prose, archaic ("spake", "thou", "holden") and freer than a Bible reverse-interlinear translation. Alignment is therefore done in two levels.

- **Segment level (all of both poems)**: Murray already prints the Greek line number at each paragraph start. Each English paragraph becomes a segment aligned to its Greek line range (for example English ¶ at 16 covers *Il.* 2.16–29). This is exact and cheap, and it alone powers the parallel mode with synced scrolling and highlighting.
- **Sentence level (all)**: split each segment into sentences on both sides and align them with a monotonic length-and-lexicon aligner seeded by Autenrieth glosses; inspect a sample per book.
- **Word level (selected passages first)**: generate candidate word links with a combination of gloss lookup (Autenrieth and LSJ English senses matched against Murray's words) and a multilingual embedding or LLM aligner, then review in a small alignment editor or Alpheios. Start with *Il.* 1, *Il.* 6, *Il.* 9, *Il.* 22, *Il.* 24, *Od.* 1, *Od.* 9 and *Od.* 23 as golden books, then extend. Word-level links are what enable a true reverse interlinear in Murray order.

An optional **modern gloss row** sits beside Murray: the Autenrieth or LSJ short gloss per lemma, so a reader sees "sing" under ἄειδε even where Murray writes "Sing, O goddess".

### Dialect forms

Homeric Greek is an artificial mixture, mostly Ionic with Aeolic elements and archaisms, and learners trip on forms rather than words. The app adds a **dialect layer** per token:

| Feature | Example | Attic equivalent | Detection |
| --- | --- | --- | --- |
| Genitive in -οιο, -αο, -εω | Πηληϊάδεω (1.1) | -ου | Ending plus parse (genitive singular) |
| Dative plural in -εσσι, -οισι, -ῃσι | κύνεσσιν (1.4) | -σι, -οις, -αις | Ending plus parse |
| Ionic η for Attic long α | βουλή, ἀγορή | -ά after ε, ι, ρ | Lemma comparison |
| Unaugmented past tenses | τεῦχε (1.4) | ἔτευχε | Parse is past indicative and no augment |
| Infinitives in -μεν(αι) | ἔμμεναι (1.117) | εἶναι | Ending plus parse |
| Suffix -φι(ν) | βίηφι | instrumental dative | Ending |
| Iteratives in -σκ- | καλέεσκε | imperfect | Stem pattern |
| Uncontracted and distracted forms | ἀντιόωσαν (1.31), ἠγορόωντο | contracted forms | Lemma plus ending |
| Tmesis | ἐπὶ … ἔθηκε | compound verb | Treebank relation linking preverb to verb |
| Digamma effects | hiatus before ἄναξ, ἔπος, οἶκος | none (lost sound) | Lemma list from Monro, used by the scansion engine |

Each dialect tag carries a link to the relevant Monro section, so the right panel can say "Genitive in -εω, see Monro § 98" (section numbers to be verified when the grammar index is built).

### Monro's Homeric Grammar

Two indexes link the grammar to the text:

1. **Citation index**: parse every citation in `HOMERCGRAM.md` (`Il. 4. 348`, `Od. 9. 1`, `Δ 348`) to a line reference and store it as an `xref` from the line to the grammar section. In the reader, a line with grammar references gets a small § chip; opening it shows Monro's discussion of exactly that line.
2. **Topic index**: map grammar sections to rules over the token data (a dialect feature, a construction such as κε with subjunctive). This is the Homeric equivalent of the Exegetical Guide's grammar links.

The Markdown needs a cleanup pass first: headings were split by the conversion, so sections are recovered from the `§ N.` markers rather than from `#` headings.

### Meter and scansion

Every line is a dactylic hexameter: six feet, the first five dactyls (– ∪ ∪) or spondees (– –), the sixth – ×. There are 32 possible patterns, which makes scansion a small constraint problem rather than a guess.

**Algorithm.**

1. Syllabify the line as one continuous stream (word boundaries do not stop syllables), treating elided vowels as absent.
2. Mark quantities known by nature (η, ω, diphthongs, circumflexed vowels long; ε, ο short) and by position (a vowel before two consonants or a double consonant ζ ξ ψ is long), with exceptions for mute plus liquid (*correptio Attica*, optional in Homer).
3. Leave α, ι, υ open where the length is not determined, using lexicon quantity marks where available.
4. Apply Homeric options as alternatives: epic correption (a long vowel or diphthong shortened before a following vowel), synizesis (εω as one syllable, as in Πηληϊάδεω in 1.1), digamma (no correption and lengthening by position before words that once began with ϝ), and lengthening at the caesura.
5. Search the 32 patterns for those consistent with the marks, preferring the solution with the fewest options applied. Lines with no or several solutions go to review.
6. Locate caesurae (penthemimeral after 3½ feet, trochaic third-foot, hephthemimeral) and the bucolic diaeresis.

**Display.** An optional meter row shows – and ∪ above syllables with foot boundaries and the caesura as ‖. Lines can be coloured by pattern (for example a spondaic fifth foot) through a visual filter.

**Search.** Queries like `meter:foot5=spondee`, `caesura:trochaic`, or `sedes:lemma(Ἀχιλλεύς)=end` (where in the line a word sits) make metrical study possible.

**Validation.** Hand-scan the opening 100 lines of *Il.* 1 and *Od.* 1 as a golden set; target over 98% agreement before trusting the layer. Published scansions such as Pharr's school edition can be checked by hand, but no machine-readable scansion is in our data.

### Formulae and repetition

Homeric diction is formulaic: noun-epithet formulae that fill fixed metrical slots (πόδας ὠκὺς Ἀχιλλεύς, γλαυκῶπις Ἀθήνη), speech introductions (τὸν δʼ ἀπαμειβόμενος προσέφη), whole repeated lines (ἦμος δʼ ἠριγένεια φάνη ῥοδοδάκτυλος Ἠώς) and type scenes (arming, sacrifice, feasting).

- **Detection**: find repeated sequences of three or more lemmas that recur at the same metrical position (sedes) across both poems, using the scansion layer; then group by shared lemmas with different case or person (the same formula declined) and by whole-line repeats. This follows Parry's definition of the formula: a group of words regularly used under the same metrical conditions to express an essential idea.
- **Storage**: a `formula` table (ID, canonical form, metrical slot, type) and `span_annotation` rows for each occurrence.
- **Display**: formulae get a subtle underline; hover shows the count and the first few occurrences; the right panel lists every occurrence with context. Whole repeated lines are marked in the margin with a link to their other occurrences.
- **Epithet study**: a report per person or god lists every epithet used, with metrical slot and case, which shows how the economy of the formula system works.

### Line numbering and citation

- Canonical reference is `Il.1.10` and `Od.9.1`, matching the CTS URN `urn:cts:greekLit:tlg0012.tlg001:1.10` used by the treebank and Scaife.
- The citation parser accepts the forms found in our sources: `Il. 4. 348`, `iv. 348`, `Δ 348` (capital letters for *Iliad* books, lower case for *Odyssey* books by convention), `Book IV`, and "line 444" relative to the current book.
- Lines present in only one edition keep their number with a suffix where needed (`Il.9.458` exists in Murray only), and the UI shows them with a bracket marker and the reason.
- The Loeb apparatus notes at the head of each Greek volume ("Lines 4 f. were rejected by Zenodotus", "πᾶσι: δαῖτα Zenodotus") are parsed into `span_annotation` rows of type `apparatus`, giving a small critical apparatus with Alexandrian athetesis and readings.
- The English paragraph numbers give the segment boundaries already described.

### Homer-specific reading UX

- **Line-first layout**: each hexameter is one row of token stacks, wrapped when the selected rows make it too wide; the line number sits in the margin every line and in bold every fifth.
- **Default rows for Homer**: surface, lemma, short parse, Autenrieth gloss. Optional: meter, dialect tag, Attic equivalent, syntax relation, Murray word.
- **Badges in the margin**: § (Monro discusses this line), ≡ (repeated line), A (apparatus note), and a diamond for edition differences against Monro-Allen.
- **Speech and speaker layer** (v2): mark direct speech spans and their speaker, a layer easily seeded from speech-introduction formulae; enables filters like "all speeches of Achilles".
- **Names and places** (v2): link proper names to entities, which helps the Catalogue of Ships in *Il.* 2.
- **Reader's edition export**: a printable passage with the text, running vocabulary for words below a chosen frequency, and the parse of difficult forms.

### Integration with logos-mcp

The logos-mcp repo already exposes the user's local Logos library to agents with tools such as `logos_read_resource`, `logos_list_articles` and `logos_read_article`. The Homer build should use those readers (or the Markdown they produced) as its Murray importer, so a re-export from Logos can rebuild the corpus. The new interlinear service should be a sibling MCP server, or a tool group in logos-mcp, offering `homer_passage`, `homer_token`, `homer_search`, `homer_lemma_report` and `homer_scan_line`, so an agent can answer "show every optative of εἰμί in speeches by Nestor" from the same database the reader uses.

## Roadmap, risks and open questions

The order is chosen so each phase ends in something usable: a parallel reader first, a real interlinear second, the Homer-specific layers third.

| Phase | Scope | Exit criterion |
| --- | --- | --- |
| 0. Text base | Murray importers for both poems; line parser with footnote handling; edition alignment against Perseus; classification of differences; review queue for conversion errors | Every Murray line of both poems parsed; differences classified; round-trip passes |
| 1. Parallel reader | Segment-level English alignment; reader with plain and parallel modes; citations and URLs; apparatus notes | Read any book Greek beside English with synced highlighting |
| 2. Interlinear | Treebank projection; lemma and parse rows; Autenrieth and LSJ linking; hover card and word panel; morph search; visual filters | Over 97% of Murray tokens have a lemma and parse; morph search returns correct results on golden queries |
| 3. Homer layers | Scansion engine; dialect layer; Monro citation index; formula detection; syntax tree view | Scansion over 98% on the golden set; formula list reviewed for *Il.* 1 |
| 4. Reverse interlinear | Word-level Murray alignment for the golden books; reverse mode; filters projected onto English | Golden books fully word-aligned and reviewed |
| 5. Agents and export | MCP tools; passage reports; reader's edition export | An agent answers morph-plus-context questions from the database |

### Risks

| Risk | Effect | Mitigation |
| --- | --- | --- |
| Conversion errors in the Logos Greek are more frequent than Book 1 suggests | Wrong forms, failed projections | Use Perseus Murray as a proofreader for the *Odyssey*; for the *Iliad*, flag forms unknown to every form list |
| Treebank was annotated on the Perseus (Monro-Allen) text | Analyses do not fit Murray's variants | Projection marks variants; re-analyse those tokens |
| Murray English is too free for word alignment | Reverse interlinear coverage stays partial | Keep segment and sentence alignment as the default; word level only where reviewed |
| Scansion edge cases (synizesis, digamma, correption) | Wrong meter rows | Constraint solver with alternatives; review lines with zero or several solutions |
| Licence boundaries | Loeb text leaks into something shared | Loeb-derived data lives only in the local database; publishable layers are Perseus-derived and CC BY-SA |

### Open questions for Johannes

- Should the first target be a desktop app (Tauri) or a local web page served by the Python service?
- Is a word-level reverse interlinear on Murray's English worth the review effort, or is a modern gloss row in Greek order enough?
- Should we also hold Monro-Allen as a full second reading text, or only as an alignment source?
- Is Cunliffe worth acquiring (for example by scanning), given Autenrieth covers the same ground in less depth?

### Sources

Local data was probed directly on 2026-11-27. Web sources consulted for the tool survey (found through search; descriptions of Accordance, BibleHub and Perseus Hopper also draw on prior knowledge):

- [Logos: Reverse Interlinears](https://logos.com/features/reverse-interlinears)
- [Logos support: Deepen your understanding of biblical languages with interlinears](https://support.logos.com/hc/articles/360016304852)
- [Logos: Visual Filters](https://www.logos.com/features/visual-filters)
- [Logos wiki: Reverse-Interlinear/Interlinear Bibles](https://wiki.logos.com/Reverse-Interlinear$2fInterlinear_Bibles)
- [STEP Bible: Frequently Asked Questions](https://stepweb.atlassian.net/wiki/spaces/SUG/pages/8323078/Frequently+Asked+Questions)
- [STEP Bible: Bible Displays](https://stepweb.atlassian.net/wiki/spaces/SUG/pages/9797667)
- [Scaife Viewer: About](https://scaife.perseus.org/about)
- [Scaife Update #2 (Explore Homer, ATLAS)](https://buttondown.com/scaife-viewer/archive/scaife-update-2)
- [James Tauber, Scaife Viewer slides](https://zenodo.org/records/3719091/files/James%20Tauber%20Scaife%20Viewer.pdf)
- [Alpheios tools](https://alpheios.net/pages/tools)
- [Perseus Digital Library](https://www.perseus.tufts.edu/hopper/)
