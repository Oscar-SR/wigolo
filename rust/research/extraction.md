# Extraction feasibility

Status: extraction is a routed pipeline with site-specific behavior, not a
single HTML-to-Markdown call. No Rust candidate has been shown equivalent.

## Current contract

`src/extraction/v1/routed.ts` first chooses the first matching registered site
extractor (GitHub, Stack Overflow, MDN, generic docs, Reddit, YouTube, Amazon).
Otherwise it classifies recipe/product/news/code/docs/generic content, narrows
app-shell and grid regions, and runs category extractors. Fallback order is
Defuddle, Readability, then custom Turndown conversion.

The provider post-processes all results by resolving relative URLs, stripping
boilerplate, filtering decorative images, sanitizing Markdown, optionally
selecting a section, extracting links/images, merging metadata and finally
truncating to `maxChars`. It also preserves site-specific structured data and
blocked-site outcomes. See `src/extraction/v1/routed.ts:19-31, 37-77, 134-157`,
`src/extraction/v1/site-extractors.ts:1-48`, and
`src/extraction/pipeline.ts:63-96`.

The HTML-to-Markdown converter uses Turndown with custom table and fenced-code
rules. Section parsing uses line/character offsets, while JavaScript string
length and slicing use UTF-16 code units. A Rust implementation must characterize
Unicode truncation and offsets rather than substitute byte indexing. See
`src/extraction/markdown.ts:20-80, 95-115, 132-172` and
`src/extraction/pipeline.ts:89-91`.

PDF input is handled separately by `pdf-parse` 2.x through its `PDFParse` class
and `.getText({})`; parse failures are logged and currently yield empty text.
See `src/extraction/v1/extract-provider.ts:34-74`.

## Rust candidates and unknowns

The plan's candidate crates ([`dom_smoothie`](https://github.com/niklak/dom_smoothie) /
[`scraper`](https://github.com/causal-agent/scraper), [`htmd`](https://github.com/letmutex/htmd),
[`pdf-extract`](https://github.com/jrmuizel/pdf-extract) or
[`pdfium-render`](https://github.com/ajrcarey/pdfium-render)) may cover parts of
parsing, conversion or PDF text, but are not evidence of Defuddle ensemble
behavior or the registered site-specific extractors. No candidate reproduces
the complete routing, metadata precedence, anti-bot signals, sanitation,
custom Markdown rules and UTF-16 slicing without application logic.

Any PDF backend also adds binary-distribution and platform questions; a library
that calls a system PDFium library is not a self-contained Rust-only binary.
Do not silently remove PDF, site extractors or structured data.

## Required characterization

Build a synthetic corpus for each route and fallback, including malformed HTML,
tables, nested and empty headings, code fences containing backticks, relative
URLs, metadata precedence, structured site output, blocked pages, error and
empty-PDF behavior, and Unicode around `maxChars` and section boundaries. Replay
the original twice, retain raw outputs, then compare Rust over every target.
The full TypeScript unit baseline passed, but that is not a Rust parity test.

No extraction spike or implementation has been run. Keep extraction and PDF
units blocked until output-level evidence exists.
