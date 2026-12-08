# docxleaf

[![CI](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml/badge.svg)](https://github.com/mathbook3948/docxleaf/actions/workflows/check.yml)
[![Crates.io](https://img.shields.io/crates/v/docxleaf.svg)](https://crates.io/crates/docxleaf)
[![Documentation](https://docs.rs/docxleaf/badge.svg)](https://docs.rs/docxleaf)
[![License](https://img.shields.io/crates/l/docxleaf)](#license)

Reads DOCX files into Markdown, in pure Rust.

docxleaf turns a Word document into CommonMark with GitHub tables and footnotes, keeping the structure that a search index or a language model needs: headings, paragraphs, numbered and bulleted lists with the numbers Word shows, tables, links, images by their alternative text, emphasis, footnotes and endnotes, comments, and a marker where the file records a new page with that page's header and footer.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("report.docx")?;
    print!("{}", docxleaf::to_markdown(&bytes)?);
    Ok(())
}
```

`docxleaf::to_markdown_with` takes `Limits` of its own, and a failure is an `Error` whose `ErrorKind` says what went wrong.
To try it on a file, run `cargo run --example to_markdown -- report.docx`.

A DOCX file is untrusted input. Reading one never panics, and `Limits` bounds the bytes it decompresses, the memory its parsed XML holds, and how deep that XML nests.
docxleaf has no unsafe code and depends only on `quick-xml` and `miniz_oxide`.

docxleaf is in early development, and its API may change before 1.0.

## Performance

Converting the same generated files to Markdown on one machine, in one process after a warm-up, with peak memory of a separate process that converts once:

| Input | docxleaf | mammoth.js | markitdown |
| --- | --- | --- | --- |
| One page | 5.6 ms, 6.9 MiB | 6.3 x slower, 77 MiB | 23 x slower, 107 MiB |
| 300-page report | 68 ms, 37 MiB | 9.0 x slower, 242 MiB | 47 x slower, 173 MiB |
| 200 tables | 240 ms, 138 MiB | 9.1 x slower, 738 MiB | 62 x slower, 391 MiB |

The full results, the machine, and the method are in [bench/results.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/results.md) and [bench/README.md](https://github.com/mathbook3948/docxleaf/blob/main/bench/README.md). Rerun them with `python3 bench/run.py`. The tools keep different things, so this compares cost, not output quality.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
