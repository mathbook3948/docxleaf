# docxleaf

[![CI](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml/badge.svg)](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml)
[![Crates.io](https://img.shields.io/crates/v/docxleaf.svg)](https://crates.io/crates/docxleaf)
[![Documentation](https://docs.rs/docxleaf/badge.svg)](https://docs.rs/docxleaf)
[![License](https://img.shields.io/crates/l/docxleaf)](#license)

Reads DOCX files into Markdown, in pure Rust.

docxleaf is a light parser for programs that need what a Word document says and how it is organized, such as a search index or a language model tool. It turns a `.docx` into CommonMark with GitHub tables and footnotes, keeps the structure Word shows, and does nothing else: no rendering, no editing, no office library underneath. It is one function call, two small dependencies (`quick-xml` and `miniz_oxide`), and no unsafe code.

```sh
cargo add docxleaf
```

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("report.docx")?;
    print!("{}", docxleaf::to_markdown(&bytes)?);
    Ok(())
}
```

To try it on a file from a clone of this repository, run `cargo run --example to_markdown -- report.docx`. docxleaf needs Rust 1.100 or newer.

## What it reads

A short review draft with a header, a comment, a quote, a nested numbered list, a merged table cell and two pages reads as:

```markdown
<!-- page 1 -->

<!-- header -->

Draft for review

<!-- /header -->

# Design review

The cache **must**[^c1] be cleared before each run.

> Keep it simple.

Superscript x<sup>2</sup> and caps NOTE

1. Open question
2. Second question
   1. A detail

| Wide |  |
| --- | --- |
| left | right |

<!-- page 2 -->

<!-- header -->

Appendix

<!-- /header -->

# Appendix

End.

[^c1]: **Mina**: Is this still true?
```

- **Text and structure:** headings and the document title, paragraphs, bold, italic, strikethrough, underline as `<u>`, highlight as `<mark>`, superscript and subscript, block quotes, and code blocks and inline code by style or monospace font.
- **Lists:** bulleted and numbered lists with the labels Word computes, such as `iii)` or `2.1`, nested by level and indentation.
- **Tables:** GitHub tables, with a merged cell shown once (a short row label repeats in each row it spans), lists inside a cell kept as inline `<ul>` and `<ol>`, and a nested table kept as inline HTML inside its cell, with its merges as `colspan` and `rowspan`.
- **Links and notes:** hyperlinks, links to bookmarks with `<a id>` anchors (so a table of contents still works), footnotes, endnotes, and comments as footnotes beside the text they mark.
- **Pages:** a marker where the file records a new page, with that page's header and footer and live `PAGE` and `NUMPAGES` numbers.
- **Everything else in the text:** equations as LaTeX, text boxes, SmartArt as a list, charts as a table of their data, images by their alternative text and path, or as data URIs when you ask for them, ruby (furigana), and characters in the `Symbol` and `Wingdings` fonts as Unicode.
- **Tracked changes** read as if accepted, and hidden text is left out.

Colors, fonts, sizes and layout are left out on purpose, and so are the image files themselves unless you ask: `Options::embed_images(true)` writes each picture once at the end as a `data:` definition that every use of it refers to, as `![alt][image-1]`. Data URIs are meant for language models and your own renderer, and GitHub's Markdown preview does not show them. Every decision about what is read and how is written down in [docs/architecture/reading.md](https://github.com/mathbook3948/docxleaf/blob/main/docs/architecture/reading.md).

## Untrusted files

A DOCX file is untrusted input. Reading one never panics, and the time and output it takes grow linearly with the file, also for files built to blow up. `Limits` bounds the bytes it decompresses, the memory its parsed XML holds, and how deep that XML nests. `to_markdown_with` takes `Options` with your own limits, and a failure is an `Error` whose `ErrorKind` says what went wrong, such as a password-protected file or a legacy `.doc`. The `upload` example shows both, and its `--embed-images` flag turns on `Options::embed_images`:

```sh
cargo run --example upload -- report.docx
```

Every change is checked against test files of mammoth.js, python-docx, docx2python, Apache POI, docx4j and markitdown with their expected Markdown, and CI reads all 1675 DOCX files in those projects for panics and timeouts on every change to the reader and once a week. See [tests/corpus](https://github.com/mathbook3948/docxleaf/tree/main/crates/docxleaf/tests/corpus).

docxleaf is in early development, and its API may change before 1.0.

## Performance

Converting the same generated files to Markdown on one machine. The first three rows are the median of repeated conversions after a warm-up, in one process, with the peak memory of a separate process that converts once. Each other tool shows how many times slower it is than docxleaf, and its peak memory. Pandoc cannot run in a loop inside one process, so its cell in those rows reads n/a and shows only its memory.

The last three rows are the like-for-like comparison. Every tool runs as a fresh process that reads the file, converts it once, and writes the Markdown to a pipe, so the time includes runtime start. The time is the median of 10 runs after one untimed run, and each tool shows it and how many times slower it is than docxleaf. Pandoc has this one figure and no other speed number.

| Input | docxleaf | mammoth.js | markitdown | pandoc | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- |
| One page | 4.4 ms, 3.5 MiB | 8.3 x slower, 76 MiB | 28 x slower, 107 MiB | n/a (whole process only), 120 MiB | 1.0 x slower, 24 MiB | 4.0 x slower, 653 MiB |
| 300-page report | 42.5 ms, 11.5 MiB | 12 x slower, 242 MiB | 69 x slower, 172 MiB | n/a (whole process only), 241 MiB | 45 x slower, 77 MiB | 83 x slower, 715 MiB |
| 200 tables | 132.2 ms, 38.4 MiB | 16 x slower, 653 MiB | 105 x slower, 391 MiB | n/a (whole process only), 523 MiB | 75 x slower, 246 MiB | 53 x slower, 786 MiB |
| One page, a fresh process | 6 ms | 157 ms, 24 x slower | 421 ms, 66 x slower | 93 ms, 15 x slower | 63 ms, 9.9 x slower | 3443 ms, 536 x slower |
| 300-page report, a fresh process | 50 ms | 664 ms, 13 x slower | 3614 ms, 72 x slower | 1816 ms, 36 x slower | 1975 ms, 40 x slower | 6783 ms, 136 x slower |
| 200 tables, a fresh process | 152 ms | 2067 ms, 14 x slower | 14970 ms, 99 x slower | 4807 ms, 32 x slower | 9792 ms, 65 x slower | 10298 ms, 68 x slower |

Each memory figure is the median of 7 processes, and `bench/results.md` has the range of each. Pandoc's memory comes from a small launcher that starts it and reads the child's peak from `wait4`, because pandoc cannot report its own. The launcher itself peaks near 12 MiB, which is a floor under every value, and every tool starts each memory sample from the same page-cache state, because the files it maps are dropped from the cache first, and a check on three other tools shows the launcher agreeing with their own reports for two of them. Docling differs by about 80 MiB, because its resident set grows during interpreter shutdown, after it reports its own peak. The results also list a python-docx plain-text reader as a baseline for the cost of parsing alone.

Speed and memory say nothing about whether the Markdown is right, so the same run converts a set of small files, one per feature, each with a known right answer, and checks each tool's output. Each output is parsed with markdown-it-py as CommonMark with tables, strikethrough, footnotes, and HTML, and the checks read the parsed result, so a bullet indented one space under another counts as a sibling, a heading inside a code fence is code, and `4.` repeated reads as 4, 5, 6, as it does in any Markdown reader. A check accepts any valid Markdown or HTML for the feature, and a feature passes only when all its checks do.

The first 19 features are the ones docxleaf was built for. The other 16 come from what other tools advertise, mainly the feature list in the mammoth.js README and the pandoc manual, plus three Word behaviors from the ECMA-376 specification, and equations, which the pandoc manual and ECMA-376 both describe. The embedded image row runs each tool with its own documented way of keeping a picture, such as pandoc's `--extract-media`, and docxleaf with `Options::embed_images(true)`.

| Feature | Listed by | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| headings 1 to 6 | docxleaf | pass | pass | pass | pass | pass | fail | fail (1/6) |
| bold | docxleaf | pass | pass | pass | pass | fail (1/2) | fail (1/2) | pass |
| italic | docxleaf | pass | pass | pass | pass | fail (1/2) | fail (1/2) | pass |
| nested bullets | docxleaf | pass | pass | pass | pass | fail | fail | pass |
| nested numbers | docxleaf | pass | pass | pass | pass | fail | pass | fail (1/3) |
| numbered list start | docxleaf | pass | fail | fail | pass | fail | pass | pass |
| simple table | docxleaf | pass | fail | pass | pass | fail | fail | pass |
| merged cells | docxleaf | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | pass |
| hyperlinks | docxleaf | pass | pass | pass | pass | fail | pass | pass |
| footnotes | docxleaf | pass | pass | fail (2/3) | pass | fail (1/3) | fail (2/3) | fail (1/3) |
| endnotes | docxleaf | pass | pass | fail (2/3) | pass | fail (1/3) | fail (2/3) | fail (1/3) |
| header | docxleaf | pass | fail | fail | fail | fail | pass | fail |
| footer | docxleaf | pass | fail | fail | fail | fail | pass | fail |
| comments | docxleaf | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) |
| image alt text | docxleaf | pass | pass | pass | pass | fail | fail | fail |
| text boxes | docxleaf | pass | pass | pass | fail (1/2) | fail (1/2) | pass | pass |
| tracked insertions | docxleaf | pass | pass | pass | pass | fail (1/2) | pass | pass |
| tracked deletions | docxleaf | pass | pass | pass | pass | pass | pass | pass |
| fields | docxleaf | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | pass | pass |
| nested table | both | pass | fail (1/3) | fail (1/3) | pass | fail | fail (1/3) | fail (2/3) |
| embedded image kept | both | pass | pass | pass | pass | fail | fail (1/2) | pass |
| strikethrough | mammoth.js | pass | fail (1/2) | pass | pass | fail (1/2) | fail (1/2) | pass |
| underline | mammoth.js | pass | fail (1/2) | pass | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| superscript | mammoth.js | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| subscript | mammoth.js | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| small caps | pandoc | fail (1/2) | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| line breaks | mammoth.js | pass | pass | fail (1/2) | pass | fail (1/2) | fail (1/2) | pass |
| heading from outline level | ECMA-376 | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) |
| symbol characters | ECMA-376 | pass | pass | pass | pass | fail | fail | fail (1/2) |
| table header row | ECMA-376 | pass | fail | pass | pass | fail | fail | pass |
| list numbering restart | both | pass | pass | pass | pass | fail | pass | pass |
| bookmark link | both | pass | pass | fail (1/2) | pass | fail | fail | fail |
| cell lists and paragraphs | both | pass | fail | fail (2/3) | pass | fail | fail | fail (2/3) |
| highlight | both | pass | fail | fail | pass | fail | fail | fail |
| equations | pandoc, ECMA-376 | pass | fail | fail | pass | fail | fail | pass |
| **First 19, docxleaf's own list** |  | **19 of 19** | **12 of 19** | **11 of 19** | **14 of 19** | **2 of 19** | **9 of 19** | **11 of 19** |
| **Added 16, from other tools' lists and the specification** |  | **15 of 16** | **5 of 16** | **6 of 16** | **15 of 16** | **0 of 16** | **1 of 16** | **6 of 16** |
| **All features** |  | **34 of 35** | **17 of 35** | **17 of 35** | **29 of 35** | **2 of 35** | **10 of 35** | **17 of 35** |

Docxleaf fails one feature, small caps, which it writes as plain text because Markdown has no syntax for them. Underline, a nested table and the embedded image pass, the last with `Options::embed_images(true)` and not by default. Of the added features pandoc fails only the heading set by an outline level, and mammoth.js Markdown fails eleven, several of which its HTML output keeps.

The python-docx column is a plain-text reader written for the benchmark, not a converter. docling writes heading level n as level n + 1, so its heading row fails on level alone. The set was started by the docxleaf authors, so read it as a map of which features each tool handles, not as a ranking. Every check and the Markdown each tool wrote are in the results.

The full results, the machine, the tool versions, and the method are in [bench/results.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/results.md) and [bench/README.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/README.md). Rerun them with `python3 bench/run.py`. The Python packages are installed from hash-checked pins.

## Contributing

Bug reports with a DOCX file that reads wrong are the most useful help. See [CONTRIBUTING.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/CONTRIBUTING.md) for how to build and test, and report a file that crashes, hangs, or exhausts memory privately as [SECURITY.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/SECURITY.md) explains. Changes are listed in [CHANGELOG.md](https://github.com/mathbook3948/docxleaf/blob/main/CHANGELOG.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
