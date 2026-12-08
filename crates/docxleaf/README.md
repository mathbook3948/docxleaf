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

Converting the same generated files to Markdown on one machine, in one process after a warm-up, with peak memory of a separate process that converts once:

| Input | docxleaf | mammoth.js | markitdown |
| --- | --- | --- | --- |
| One page | 4.0 ms, 3.6 MiB | 8.2 x slower, 77 MiB | 25 x slower, 107 MiB |
| 300-page report | 38 ms, 11 MiB | 12 x slower, 243 MiB | 79 x slower, 173 MiB |
| 200 tables | 121 ms, 39 MiB | 13 x slower, 735 MiB | 112 x slower, 391 MiB |

The full results, the machine, and the method are in [bench/results.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/results.md) and [bench/README.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/README.md). Rerun them with `python3 bench/run.py`. The tools keep different things, so this compares cost, not output quality.

## Contributing

Bug reports with a DOCX file that reads wrong are the most useful help. See [CONTRIBUTING.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/CONTRIBUTING.md) for how to build and test, and report a file that crashes, hangs, or exhausts memory privately as [SECURITY.md](https://github.com/mathbook3948/docxleaf/blob/main/.github/SECURITY.md) explains. Changes are listed in [CHANGELOG.md](https://github.com/mathbook3948/docxleaf/blob/main/CHANGELOG.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
