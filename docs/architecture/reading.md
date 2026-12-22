# Reading a document

Decides how the parts of a DOCX file become a document model and how the model becomes Markdown.

## Background

WordprocessingML records how a document looks, not what its parts mean, so a reader has to infer headings, lists, and pages from styles, numbering, and layout hints.

## Decisions

- The reader is a pipeline of a ZIP reader, an XML tree with resolved namespaces, a package layer that follows relationships, style and numbering resolvers, a body reader that builds an internal document model, and a Markdown renderer.
- A scanner reads XML that holds only regular markup, and `quick-xml` reads any other part again from the start, so it alone decides what rare or malformed markup means.
- Where ECMA-376 and Word disagree, a file reads as Word shows it, and a rule that departs from the specification rests on a file Word saved or opened.
- The output is CommonMark with GitHub tables and footnotes, and inline HTML carries what Markdown cannot, such as underline, highlight, small caps, raised and lowered text, lists in table cells, and nested tables.
- Emphasis is written as Markdown delimiters only where both CommonMark and GitHub read them as that emphasis, and as HTML tags otherwise.
- Colors, fonts, sizes, and layout are left out, and a font matters only when it marks code or maps a symbol font to Unicode.
- A heading comes from an outline level or a heading style, the `Title` style is the document title, and when a document has a title it is `#` and every heading moves one level down.
- A list label is the one Word computes from the numbering definitions, and list depth follows left indentation, since Word nests its built-in list styles as separate single-level lists.
- Tracked changes read as accepted, hidden text and field instructions are left out, and field results are read, except `PAGE`, `NUMPAGES`, and `SECTIONPAGES`, which are counted on the pages of the Markdown.
- A page marker stands where the file records a page boundary, and headers and footers repeat on every page as Word shows them.
- Comments become footnotes beside the text they mark, and footnotes and endnotes share one numbering.
- Equations, from Office Math and from embedded MathType and Equation Editor objects, become LaTeX that both KaTeX and MathJax accept.
- An image reads as its alternative text and path, and its bytes go into the Markdown only with `embed_images`, once per picture however often it shows.
- Content controls bound to custom XML, repeating sections, and `altChunk` imports show what Word shows after it refreshes them on open.
- A bookmark becomes an anchor only when a link points to it, and a link to a missing anchor keeps only its text, so every internal link lands.
- Of alternate content, the first choice whose namespaces are understood is read, then the fallback.
- An element in the main namespace that no schema defines reads as if its tags were absent, as Word reads it.
- Only damage to the main document part, or to the relationships that lead to it, fails a read, and any other damaged part is read as absent or as the entries before the damage.
- Every part is parsed whole under `Limits`, and whatever can show more than once, such as headers, bound values, equations, and pictures, draws on a budget tied to the input size, so output grows linearly with the file.

## Open

- `custom` number formats outside the [MS-DOCX] lists, which still show Arabic numerals.
- How Word writes `japaneseDigitalTenThousand` from 10,000 on and which signs follow the first three of `hindiConsonants` have no published example.
- Text that a font places in the private-use area on purpose, such as old Hangul in Hanyang PUA fonts, is dropped with the other private-use characters.
