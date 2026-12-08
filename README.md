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

- **Text and structure:** headings and the document title, paragraphs, bold, italic, strikethrough, superscript and subscript, block quotes, and code blocks and inline code by style or monospace font.
- **Lists:** bulleted and numbered lists with the labels Word computes, such as `iii)` or `2.1`, nested by level and indentation.
- **Tables:** GitHub tables, with a merged cell shown once (a short row label repeats in each row it spans), and a nested table written as lines inside its cell.
- **Links and notes:** hyperlinks, links to bookmarks with `<a id>` anchors (so a table of contents still works), footnotes, endnotes, and comments as footnotes beside the text they mark.
- **Pages:** a marker where the file records a new page, with that page's header and footer and live `PAGE` and `NUMPAGES` numbers.
- **Everything else in the text:** equations as LaTeX, text boxes, SmartArt as a list, charts as a table of their data, images by their alternative text, ruby (furigana), and characters in the `Symbol` and `Wingdings` fonts as Unicode.
- **Tracked changes** read as if accepted, and hidden text is left out.

Colors, fonts, sizes and layout are left out on purpose, and so are the image files themselves. Every decision about what is read and how is written down in [docs/architecture/reading.md](https://github.com/mathbook3948/docxleaf/blob/main/docs/architecture/reading.md).

## Untrusted files

A DOCX file is untrusted input. Reading one never panics, and the time and output it takes grow linearly with the file, also for files built to blow up. `Limits` bounds the bytes it decompresses, the memory its parsed XML holds, and how deep that XML nests. `to_markdown_with` takes your own limits, and a failure is an `Error` whose `ErrorKind` says what went wrong, such as a password-protected file or a legacy `.doc`. The `upload` example shows both:

```sh
cargo run --example upload -- report.docx
```

Every change is checked against test files of mammoth.js, python-docx, docx2python, Apache POI, docx4j and markitdown with their expected Markdown, and CI reads all 1675 DOCX files in those projects for panics and timeouts on every change to the reader and once a week. See [tests/corpus](https://github.com/mathbook3948/docxleaf/tree/main/crates/docxleaf/tests/corpus).

docxleaf is in early development, and its API may change before 1.0.

## Performance

Converting the same generated files to Markdown on one machine. Speed is the median after a warm-up, in one process, and memory is the peak of a separate process that converts once. Each other tool shows how many times slower it is than docxleaf, and its peak memory.

| Input | docxleaf | mammoth.js | markitdown | pandoc | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- |
| One page | 4.4 ms, 3.6 MiB | 7.6 x slower, 77 MiB | 26 x slower, 108 MiB | 20 x slower, 125 MiB | 1.0 x slower, 24 MiB | 3.8 x slower, 908 MiB |
| 300-page report | 42 ms, 11.5 MiB | 8.5 x slower, 241 MiB | 67 x slower, 173 MiB | 44 x slower, 250 MiB | 42 x slower, 77 MiB | 76 x slower, 969 MiB |
| 200 tables | 127 ms, 38.5 MiB | 11 x slower, 649 MiB | 99 x slower, 392 MiB | 37 x slower, 532 MiB | 66 x slower, 246 MiB | 54 x slower, 1041 MiB |
| One page, a fresh process | 6 ms | 148 ms | 417 ms | 82 ms | 70 ms | 2794 ms |

Pandoc cannot run in a loop inside one process, so its speed rows time whole processes, and the last row is the fair place to compare it. The results also list a python-docx plain-text reader as a baseline for the cost of parsing alone.

Speed and memory say nothing about whether the Markdown is right, so the same run converts a set of small files, one per feature, each with a known right answer, and checks each tool's output. A check accepts any valid Markdown for the feature, and a feature passes only when all its checks do.

| Feature | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| headings 1 to 6 | pass | pass | pass | pass | pass | fail | fail |
| bold | pass | pass | pass | pass | fail | fail | pass |
| italic | pass | pass | pass | pass | fail | fail | pass |
| nested bullets | pass | pass | pass | pass | fail | fail | pass |
| nested numbers | pass | pass | pass | pass | fail | pass | fail |
| numbered list start | pass | fail | fail | pass | fail | pass | pass |
| simple table | pass | fail | fail | pass | fail | fail | pass |
| merged cells | pass | fail | fail | pass | fail | fail | pass |
| hyperlinks | pass | pass | pass | pass | fail | pass | pass |
| footnotes | pass | pass | pass | pass | fail | pass | fail |
| endnotes | pass | pass | pass | pass | fail | pass | fail |
| header | pass | fail | fail | fail | fail | pass | fail |
| footer | pass | fail | fail | fail | fail | pass | fail |
| comments | pass | fail | fail | fail | fail | fail | fail |
| image alt text | pass | pass | pass | pass | fail | fail | fail |
| text boxes | pass | pass | pass | fail | fail | pass | pass |
| tracked insertions | pass | pass | pass | pass | fail | pass | pass |
| tracked deletions | pass | pass | pass | pass | pass | pass | pass |
| fields | pass | fail | fail | fail | fail | pass | pass |
| **Features passed** | **19 of 19** | **12 of 19** | **12 of 19** | **14 of 19** | **2 of 19** | **11 of 19** | **11 of 19** |

The python-docx column is a plain-text reader written for the benchmark, not a converter. docling writes heading level n as level n + 1, so its heading row fails on level alone. The set was written by the docxleaf authors, so read it as a map of which features each tool handles, not as a ranking. Every check and the Markdown each tool wrote are in the results.

The full results, the machine, the tool versions, and the method are in [bench/results.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/results.md) and [bench/README.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/README.md). Rerun them with `python3 bench/run.py`.

## Contributing

Bug reports with a DOCX file that reads wrong are the most useful help. See [CONTRIBUTING.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/CONTRIBUTING.md) for how to build and test, and report a file that crashes, hangs, or exhausts memory privately as [SECURITY.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/SECURITY.md) explains. Changes are listed in [CHANGELOG.md](https://github.com/mathbook3948/docxleaf/blob/main/CHANGELOG.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
