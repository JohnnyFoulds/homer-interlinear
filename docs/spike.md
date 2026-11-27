# Homer interlinear: spike plan

Nov 27, 2026

## Summary

Before writing the full requirements, functional and technical spec, we run a time-boxed spike: a throwaway but complete vertical slice that takes **Odyssey 1.1–100** from the raw sources all the way to a running Tauri + Svelte window showing an interlinear and a reverse interlinear. The aim is to prove or kill the plan's riskiest assumptions with real data in about two weeks of effort, and to come out with measured numbers that set the spec's targets.

The slice is deliberately thin. Every stage of the plan's pipeline is touched once, but each is built only as far as the 100 lines need: one book, one passage, no search, no meter, no notes, no packaging. Code quality matters less than learning; whatever survives review is promoted into P0 and P1, the rest is thrown away.

**Why Odyssey 1.1–100.** The Perseus Odyssey is Murray's own text, so edition alignment should be nearly trivial there; that isolates the other risks. The reverse word links, which only cover the Odyssey, can be tested on the same lines. One *Iliad* passage (1.1–60) is added for a single experiment, the Murray-to-Monro-Allen projection, because that risk only exists in the *Iliad*.

**What the spike decides.** At the end we hold a go, adjust or stop for each assumption below, plus measured figures (token coverage, projection accuracy, alignment precision, render times, effort per 100 lines of word linking). The spike uses no paid APIs or services. These replace the guesses in the plan, and the spec is written against them.

This is a plan only. Nothing is built until Johannes asks.

## Assumptions to test

Each assumption gets one experiment, a pass line, a fail line and the plan change a failure would trigger. They are ordered by risk: how likely they are to be wrong times how much of the plan breaks if they are. Numbers marked *proposed* were accepted by Johannes on 2026-11-27 as starting thresholds, to be adjusted after the spike.

| # | Assumption | Risk | Experiment | Pass | Fail → plan change |
| --- | --- | --- | --- | --- | --- |
| A1 | Accurate word-level links between Murray's English and the Greek can be produced with no paid services: by Claude inside Claude Code sessions, cross-checked by a free local aligner | High | Hand-label *Od.* 1.1–30 as gold. In Claude Code sessions, Claude links *Od.* 1.1–100 segment by segment from local files, using lemma and gloss hints, and writes JSON with a confidence per link. Separately, run a free statistical aligner (eflomal or fast_align) trained locally on all *Odyssey* segments, plus gloss matching | Session-produced links: precision ≥90% and recall ≥80% on the gold lines; ≤15% flagged uncertain; session time low enough to cover all 12,107 *Odyssey* lines in a reasonable number of sessions (*proposed*: under 1 hour per 100 lines). Local aligner measured on the same gold lines | Below 80% precision: drop word-level reverse mode from P7, keep sentence-level parallel reading, revisit later. Too slow: use the local aligner for the bulk and session work only for flagged links, or link golden books only |
| A2 | Treebank analyses can be projected onto Murray tokens through the Perseus texts | High for the *Iliad*, low for the *Odyssey* | Two-hop projection (AGDT `grc1` → Perseus `grc2` → Murray) on *Od.* 1.1–100 and *Il.* 1.1–60; hand-check 100 random tokens | *Odyssey* ≥98% of tokens analysed; *Iliad* slice ≥95%; ≥98% of hand-checked parses correct | *Iliad* below 90%: add a second analysis source (Morpheus or a full form index) to P3 and grow its estimate; consider Monro-Allen as the *Iliad* morphology base with Murray shown as a variant layer |
| A3 | Tauri 2 + Svelte 5 in macOS WebKit renders polytonic interlinear stacks well and fast | Medium | Render *Od.* 1.1–100 with four rows; then a synthetic full book (the public Perseus text of *Od.* 1, 444 lines, six rows) to measure scale | Every diacritic correct with the bundled font; stacks wrap cleanly at line ends; book opens in under 100 ms; hover card under 16 ms; smooth scroll | Glyph faults: switch font or force NFC/NFD. Slow: virtualise per line (already planned) or render lines as static HTML from Rust. Unfixable: reconsider the UI stack before P2 |
| A4 | Murray's Loeb Markdown can be parsed reliably into lines and tokens | Medium | Parse *Od.* 1 and *Il.* 1 Greek, the English paragraphs, and footnote markers | Every line number correct; every footnote digit recognised; tokens round-trip to the source exactly | Write a per-book override file for problem spots; if widespread, re-export from Logos via logos-mcp in a cleaner form |
| A5 | Autenrieth and LSJ give a usable gloss and lexicon link for almost every word | Medium | Convert Beta Code keys; link lemmas in the slice; Johannes rates 50 random glosses as helpful or not | LSJ or Autenrieth link on ≥95% of lemmas; Beta Code correct on 200 sampled keys; ≥80% of glosses rated helpful | Low gloss quality: derive short glosses from Murray via the A1 links, or hand-curate the 500 most frequent lemmas |
| A6 | The token-graph SQLite model holds every layer and answers the reader's queries fast | Low | Load all slice layers; time the passage, token and lemma queries | All layers fit the schema with no special cases; passage query under 20 ms | Revise the schema before P0 freezes it |
| A7 | Murray's English paragraphs align to Greek line ranges | Low | Segment alignment for *Od.* 1.1–100 | Every segment boundary matches a Greek line | Fall back to sentence alignment earlier than planned |
| A8 | The toolchain and dev loop are workable | Low | `cargo tauri dev` on the Mac; DTO types generated with ts-rs; one-command rebuild | Edit-to-screen under 10 s; generated types compile | Adjust tooling choices before P0 |
| A9 | Loeb text can be kept out of the public repo without friction | Low | Run the leak check over the spike branch | No Loeb passages in tracked files; check runs in under 5 s | Tighten `.gitignore` and the check before P0 |

## Scope

The spike runs the whole path once: sources → build → database → app, plus a measurement report. It uses the plan's stack (Rust, SQLite, Tauri 2, Svelte 5) so the rendering and toolchain results transfer, but skips the plan's crate structure: one `spike` crate and one small app are enough.

![Spike flow: four sources, four build steps, the app and the report](img/spike-flow.png)

Each build step carries the assumption it tests; the Claude linking step is highlighted because it is the riskiest.

| In | Out |
| --- | --- |
| *Od.* 1.1–100: Murray Greek and English, Perseus text, treebank, lexica | Every other passage of the *Odyssey* (except the 444-line render test, which uses public Perseus text only) |
| *Il.* 1.1–60: Murray and Monro-Allen Greek, treebank, for the projection experiment only | *Iliad* English, *Iliad* display |
| Interlinear mode with rows: surface, lemma, short parse, Autenrieth gloss | Meter, dialect, formulae, Monro links, syntax trees |
| Reverse mode: Murray English with Greek under each linked word | Sentence alignment, alignment review UI |
| Hover card: lemma, expanded parse, gloss, LSJ and Autenrieth entry | Search, visual filters, word study, passage reports |
| Word links made in Claude Code sessions plus a free local aligner, results kept in local `data/` | MCP server, notes, packaging, signing |
| Measurement report and a five-minute demo | Production-quality code, full tests |

**Where it lives.** A branch `spike/od1` in the public repo for code; all Loeb-derived data and word-link results stay in git-ignored `data/` and `build/`. The branch is never merged; useful pieces are rewritten into P0 and P1.

## Work breakdown

Ten tasks, about 9 to 10 working days in total. Each has a time box: when it runs out, the task stops and its result is recorded as it stands, because an over-run is itself a finding about the plan's estimates. The two highest-risk experiments (A1, A2) start early so a bad result has time to change the rest.

| # | Task | Tests | Time box | Output |
| --- | --- | --- | --- | --- |
| T1 | Set up: branch `spike/od1`, Rust + Tauri 2 + Svelte 5 skeleton, ts-rs, leak check, fetch Perseus data | A8, A9 | 0.5 day | App window opens; `data/` populated |
| T2 | Gold labels: hand-label word links for *Od.* 1.1–30 and parses for 100 random tokens across both slices (Johannes and Claude together) | A1, A2 | 1 day | `golden/` files as token-ID pairs |
| T3 | Parse Murray Greek and English for *Od.* 1 and *Il.* 1; tokenise; footnotes; segments | A4, A7 | 1 day | Tokens and segments in SQLite; parse report |
| T4 | Word linking on *Od.* 1.1–100: Claude Code session workflow (input files, JSON schema, instructions), plus a local eflomal or fast_align run; time log | A1 | 1.5 days | Links with confidence; precision, recall, flag rate and effort, for both methods |
| T5 | Perseus TEI and treebank import; two-hop projection onto Murray for both slices | A2 | 1.5 days | Analyses on Murray tokens; coverage and accuracy |
| T6 | LSJ and Autenrieth import, Beta Code conversion, lemma linking, short glosses | A5 | 1 day | Linked lemmas and glosses; gloss ratings |
| T7 | Tauri commands and Svelte views: interlinear rows, hover card, lexicon panel | A3, A6 | 1.5 days | Working interlinear window for *Od.* 1.1–100 |
| T8 | Reverse mode: Murray English with linked Greek under each word, unlinked Greek shown as chips | A1, A3 | 0.5 day | Working reverse window |
| T9 | Scale test: 444-line public Perseus *Od.* 1 with six rows; timings in WebKit | A3, A6 | 0.5 day | Render and query timings |
| T10 | Report and demo: measured results per assumption, go/adjust/stop calls, plan deltas | all | 0.5 day | `docs/spike-report.md`, five-minute demo |

Order: T1 → T2 → T3, then T4 and T5 in parallel with T6, then T7 → T8 → T9 → T10. If time is short, T9 and the *Iliad* half of T5 are the first to be cut; A1 and the *Odyssey* half of A2 are never cut.

## Outputs and feedback into the plan

The spike ends with a review session with Johannes: the demo, then the report, then a decision per assumption.

**Deliverables**

- A running app on the `spike/od1` branch showing *Od.* 1.1–100 in interlinear and reverse modes.
- `docs/spike-report.md` in the repo: for each assumption the measured result, the call (go, adjust or stop), and the evidence. Figures only; no Loeb text.
- A list of concrete plan deltas, each tied to an assumption.
- The gold labels from T2, kept as the first golden data set for P1 and P7.

**Decision rules**

| Outcome | Meaning | What happens to the plan |
| --- | --- | --- |
| Go | Pass line met | Plan section stands; the measured figure replaces the estimate as the spec's target |
| Adjust | Between pass and fail, or passed with a workaround | The fallback named in the assumption table is written into the plan; phase sizes re-estimated from the spike's actual task times |
| Stop | Fail line met with no workable fallback | That feature leaves v1 scope; the plan and the roadmap are redrawn without it before the spec starts |

**How it feeds the next documents**

1. The implementation plan is revised first: phase gates use the measured numbers, sizes use the spike's actual times, and any stopped feature moves to the out-of-scope list.
2. The combined requirements, functional and technical spec is written next, against the revised plan. Its requirements cite the spike evidence; its technical sections reuse the schema, prompts, parsers and rendering approach that survived the spike.
3. Spike code that is worth keeping (for example the Murray parser, Beta Code conversion, the projection code and the Claude prompt) is rewritten cleanly into the P0 and P1 crates; the rest of the branch is archived, not merged.

**Status:** thresholds accepted 2026-11-27; the spike starts only when Johannes asks for it.
