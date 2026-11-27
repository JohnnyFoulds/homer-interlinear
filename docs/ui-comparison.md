# Spike UI compared with Logos

Nov 27, 2026 · branch `spike/od1`

## How this comparison was made

The spike app's eight views were captured from the running release build: interlinear, hover card, lexicon panel, later lines, reverse mode with Claude links and with the local aligner, the reverse-mode hover, and the 444-line scale test. Logos was captured as it was open on the Mac, showing *Iliad*, Vol. 1: Greek Text.

I could not open Logos's Bible interlinear views myself. The window-access approval timed out each time, and scripted keystrokes to Logos were blocked. The notes on those Logos views therefore come from how Logos documents and presents them (forward interlinear rows, reverse interlinear, the Information panel), not from fresh screenshots. They should be checked against real captures once the views are open.

Screenshots are local only (`build/screens/`) because they show Loeb text.

## What Logos offers for Homer

In Logos, Murray's Greek *Iliad* is plain text with line numbers and footnote markers. There is no interlinear, no morphology, no lexicon lookup, and no link to the English volume. The capture also shows inline marker icons after several elided words, which look like conversion artefacts or note markers in the resource. For Homer, the spike already does far more than Logos. The useful comparison is therefore with Logos's Bible interlinear design, which is the model readers know.

## Side by side

| Area | Logos (Bible interlinear) | Spike | Verdict |
| --- | --- | --- | --- |
| Rows | A row picker turns on surface, lemma, transliteration, morphology, gloss, Strong's or Louw-Nida, and other rows. Row labels sit in a left gutter. | Fixed four rows (six in the scale test), with no labels and no picker. | Logos is better |
| Column width | Columns are sized by the Greek word, and glosses are a word or two. | Each column is as wide as its gloss. Long Autenrieth glosses ("much, many, with numerous applications that call") leave wide gaps and push lines onto two rows. | Logos is much better. This is the biggest visual problem in the spike |
| Reverse interlinear | The English runs normally. The Greek appears once under the phrase it renders, with a word-order number, and Greek left untranslated sits in brackets at its own position. | Greek is repeated under every English word of a multi-word rendering (ὑγρὴν four times in lines 96–112), and untranslated Greek is collected in "not linked" chips at the end of the paragraph. | Logos is much better |
| Word info | The Information panel is docked and follows the cursor. It shows the lemma, the full parse, the lexicon entries, and links to word study and searches. | A floating hover card (lemma, full parse, gloss) plus a click-open panel with the raw LSJ and Autenrieth text. | Mixed. The hover card is quicker; a docked panel is better for study |
| Lexicon text | Formatted entries with senses, citations as links, and Greek in the Greek font. | One unformatted block of entry text. | Logos is better |
| Data trust | No confidence information; links are presented as fact. | Confidence per analysis, the projection path, link-source switching, uncertain links underlined, and unlinked words dimmed. | The spike is better |
| Homer content | No Homer interlinear at all. | Full stack for *Od.* 1.1–100 | The spike is better |
| Speed | Feels fast, not measured. | A passage opens in under 50 ms, the hover card shows on the next frame, scrolling holds 60 fps. | The spike is at least as good |
| Navigation | Reference box, table of contents, linked panes, history. | Three fixed buttons, no way to jump to a line or book. | Logos is better |
| Chrome | A polished toolbar. | A debug footer and a "Run timing test" button are visible. | Spike-only debris |

## Recommended UI changes

These are proposals only and nothing has been implemented. They aim for the best reader, not a copy of Logos.

1. **Rows you choose, with labels.** Add a row picker (form, lemma, parse, gloss, relation, confidence, and later scansion) and a narrow left gutter that names each row. Remember the choice per view.
2. **Glosses sized to the Greek.** Keep glosses to one to three words, cut with an ellipsis at the width of the Greek word, and show the full gloss in the info view. A curated short-gloss list for the most frequent lemmas should come before any layout tweaks. This alone removes most of the gaps in the interlinear.
3. **One verse line, one row.** Size columns by the Greek word so a hexameter usually fits on one row. When a line does wrap, indent the continuation so the line number still marks the start.
4. **Reverse mode rebuilt around spans.** Show each Greek word once, under the full span of the English it renders, with a bracket. Mark Greek word order with small numbers, as Logos does, so Murray's reordering is visible. Put untranslated Greek in ghost chips at its own position, not at the end of the paragraph. Dim English words that have no Greek behind them, as now.
5. **A docked info pane plus a light hover.** Keep a minimal hover card (lemma and short parse) and add a docked pane that follows hover or selection. The pane holds the full parse, a formatted lexicon entry, occurrences in the passage, and the links' confidence and source.
6. **Formatted lexicon entries.** Render the TEI structure: numbered senses, Greek in Gentium, and citations such as *Od.* 1.1 as links that jump the reader.
7. **Same-lemma highlight.** Hovering a word lightly highlights every other occurrence of its lemma on screen. This is cheap with the token graph and useful for Homeric formulae.
8. **Navigation.** Add a book and line box ("Od 1.32"), next and previous paragraph, and a parallel mode with Greek and Murray's English side by side, scroll-synced by segment.
9. **Quiet colour for word class.** Tint the parse row by part of speech, kept subtle and legible in both light and dark themes.
10. **Remove debug chrome.** Hide the timing button and footer behind a developer flag. Fix the reverse view keeping its scroll position when switching views.

## Next step

Capture Logos's forward interlinear, reverse interlinear and Information panel, check the Logos column against them, and then decide which of these changes go into the plan's P2 (reader shell) and P7 (reverse interlinear).
