# Product direction

Defines what docxleaf is.

## Background

Programs that read Word documents for their content, such as search indexers and language model tools, want the text with its structure: which lines are headings, which are list items, and how tables are laid out. Existing Rust crates either wrap a large office library or return plain text without that structure.

## Decisions

- docxleaf is a library crate that reads a DOCX file and returns its content as Markdown.
- It also reads the legacy binary `.doc` format of Word 97 and later into the same Markdown, through the same functions, since readers still meet such files and the compound file reader is already there.
- The Markdown keeps the document's headings, paragraphs, lists with their numbering, tables, links, emphasis, and footnotes and endnotes, in reading order.
- Where the file records a page boundary, the Markdown carries a page marker.
- Headers, footers, and comments are shown where Word shows them: headers and footers at the top and bottom of every page, and comments beside the text they belong to.
- The public API holds only what turning a document into Markdown needs: the input bytes, the options with the limits, the Markdown output, and the error with its kind.
- The document model stays internal, and an item becomes public only once a real caller needs it.
- It reads and never writes or edits a DOCX file.
- docxleaf is written from the ECMA-376 specification in pure Rust, with no office library underneath.
- All code is written fresh for docxleaf, and nothing is translated or copied from another implementation, whatever its language or license.
- Other implementations serve only to understand the specification and how real files behave, so the crate stays under MIT OR Apache-2.0.
- No GPL or AGPL code is read at all.
- A damaged or hostile file fails with an error or yields what can be read, and never panics, hangs, or uses memory without bound.
- Rendering, OCR, forms, and editing are out of scope.
- An image is read as its alternative text and path, and embedded as a data URI only when the caller asks.

## Open

None
