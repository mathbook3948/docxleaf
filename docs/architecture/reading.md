# Reading a document

Decides how the parts of a DOCX file become a document model and how the model becomes Markdown.

## Background

WordprocessingML records how a document looks, not what its parts mean, so a reader has to infer headings, lists, and pages from styles, numbering, and layout hints.

## Decisions

- The reader is a pipeline of a ZIP reader, an XML reader that builds a small tree with resolved namespaces, a package reader that follows relationships, style and numbering resolvers, a body reader that builds an internal document model, and a Markdown renderer.
- The strict and transitional namespaces of ECMA-376 read the same.
- Of alternate content, the first choice whose required namespaces are all understood is read.
- A namespace prefix in a choice's requirements is looked up where the choice is declared.
- A prefix with no declaration there is not understood.
- When no choice is understood, the fallback is read.
- When there is no fallback either, the alternate content is dropped.
- Run content that a producer placed directly in a paragraph, hyperlink, or other inline container, such as a break or text, is read as if it were in a run with no properties.
- A paragraph is a heading when its own outline level, its style's name `heading N`, or the outline level of its style chain says so, and levels past six become six.
- A paragraph in the `Title` style is the document title, kept apart from headings in the model.
- In Markdown the title is `#`, and when a document has a title every heading moves one level down, so one document has one heading hierarchy.
- A heading that is also numbered stays a heading.
- A numbered paragraph is a list item whose marker is the label Word computes from the numbering definitions, counted per abstract numbering definition.
- A decimal label of the form `N.` becomes a Markdown ordered item, a bullet becomes `-`, and any other label is written as text after `-`.
- A list item's depth follows its left indentation relative to the list items before it, since Word nests lists with separate single-level definitions as often as with levels, and its numbering level when the indentation is the same within the same list definition, as other writers leave it.
- Ruby text, such as furigana, renders as HTML `<ruby>` with its reading in `<rt>`, and ruby without a reading is its base text.
- The base and reading of ruby take the text, tabs, hyphens, and symbols of their runs, read as in any run.
- A run raised or lowered with `vertAlign` renders inside `<sup>` or `<sub>`, innermost of its emphasis.
- A run underlined with `u` in any style but `none` renders inside `<u>`, outside any `<sup>` or `<sub>` and inside bold, italic, and strikethrough.
- A run in a hyperlink, a link field, or the `Hyperlink` character style gets no `<u>`, since the link already shows.
- A run with `highlight` in any color but `none` renders inside `<mark>`, inside `<u>` and outside any `<sup>` or `<sub>`.
- Only `highlight` marks text.
- Shading with `shd` stays unmarked.
- Text in `caps` is read in capital letters.
- A run with `smallCaps` renders inside `<span style="font-variant: small-caps">`, inside `<mark>` and outside any `<sup>` or `<sub>`, and `caps` wins over it, so capitalized text carries no span.
- A paragraph whose style chain has a quote style name, `Quote`, `Intense Quote`, Word's `Block Text`, or LibreOffice's `Block Quotation` or `Quotations`, is a block quote, and consecutive quote paragraphs form one quote.
- A paragraph is a line of code when its style chain has a known code style name, such as `HTML Preformatted` or `Source Code`, or a monospace font, and consecutive code lines form one fenced code block.
- A run is an inline code span when its character style chain has a known code style name, such as `HTML Code` or `Verbatim Char`, or a monospace font, and a font the run sets itself decides instead.
- A font slot that names a theme font is read as no font, since the theme decides it.
- A monospace font that is the document's base font, from the default paragraph style or the document defaults, never marks code.
- A `sym` in the `Symbol`, `Wingdings`, or `Wingdings 2` font, and the text of a run whose own font is one of them, is mapped to the Unicode character its glyph shows, and a glyph with no certain equivalent is dropped.
- A Wingdings check box, check mark, or bullet maps to the Basic Multilingual Plane character of the same meaning rather than the pictograph Unicode assigns it.
- Whitespace in a symbol font run stays as it is.
- Private-use characters in the text of a run in any other font are dropped.
- An equation is read from its Office Math structure into LaTeX, with fractions, scripts, radicals, n-ary operators, delimiters, matrices, equation arrays, functions, accents, bars, limits, and group characters.
- An equation inside a paragraph is inline math `$...$`, and a display equation, alone or inside a paragraph, is a block `$$` of its own that splits the paragraph around it.
- A display equation in a list item stays in the item, so the `$$` block and the text after it are indented as the item's continuation.
- In an equation array only an `&` at the row's own level aligns the row, and an `&` inside a nested construct is a literal `\&`.
- In a table cell a display equation is inline math, and in a code line an equation is its LaTeX.
- In Markdown `$` is escaped, so text with dollar signs never reads as math.
- Deleted text, text hidden with `vanish`, and field instructions are left out, and inserted text and field results are read.
- A `PAGE`, `NUMPAGES`, or `SECTIONPAGES` field shows its page's number, the page count of the Markdown, or the page count of its section instead of the result Word saved.
- A page number restarts where a section sets a start and otherwise follows the page before, and `PAGE` uses its section's number format unless its own `\*` format switch names another.
- A VML shape with a text path, such as a text watermark or WordArt, shows its text as a paragraph after the paragraph that anchors it.
- A field whose instruction is `HYPERLINK` becomes a link.
- A bookmark that some link in the document points to becomes an HTML anchor `<a id="name"></a>` where it starts, and a bookmark no link points to leaves nothing.
- A bookmark name is linkable only when it is letters, digits, `_`, and `-` in any script, as Word writes them, and only its first start in the body, notes, or comments counts.
- A bookmark that starts outside any paragraph, such as one around a table, gives its anchor on a line of its own before the table or where it starts.
- A bookmark inside a code line gives its anchor on a line before the code block, since code shows no HTML.
- A `REF`, `PAGEREF`, or `NOTEREF` field with the `\h` switch links its result to its bookmark.
- A link to a bookmark that ends in a tab and a page number, as a table of contents entry does, leaves out the tab and the number.
- Bookmarks in headers and footers give no anchor, since a header can show on many pages.
- A link to a bookmark that gives no anchor keeps only its text, so every internal link in the Markdown lands somewhere.
- Text boxes are read as blocks after the paragraph that anchors them.
- A drop cap paragraph, framed with `dropCap` set to `drop` or `margin`, gives its text to the start of the next paragraph that has text, keeps its own page breaks and section end, and stands alone only when no such paragraph follows it in its container before a table.
- A relationship id is resolved against the relationships of the part whose XML holds it, so a link or image in a footnote or endnote uses that note part's own relationships.
- A drawing or VML picture becomes an image inline in the run's place that carries its alternative text, falling back to its title, and the part name or URL of its picture when it has one.
- A drawing or picture with no alternative text and no picture is dropped, and in Markdown an image is `![alt](target)` and inside a link it sits in the link text.
- A drawing or group member marked decorative by the 2017 `decorative` extension with value 1 or true gives no image, while its text boxes are still read.
- Every picture in a drawing or VML group becomes its own image in document order, where a lone picture takes the drawing's alternative text before its own and a picture among several takes the nearest alternative text from itself up through its groups to the drawing.
- By default an image is not embedded, and only the `embed_images` option writes the picture itself into the Markdown.
- An embedded picture is a reference-style image `![alt][image-N]` at each use and one `[image-N]: data:<type>;base64,<data>` definition after the notes and comments, numbered in the order of first use in the Markdown.
- A picture part is embedded only when it is in the package and its type is known, from its declared content type or else its extension, as png, jpeg, gif, bmp, tiff, webp, svg+xml, emf, or wmf, and any other image keeps its path.
- An external picture keeps its URL, and a picture part that is missing keeps its path.
- A picture part is read and encoded once however many times it is used, and a header or footer that shows on every page repeats only the reference.
- The bytes of an embedded picture count against the decompressed bytes of `Limits` like those of any other part, and a picture that nothing in the Markdown uses is not read.
- Footnotes and endnotes share one numbering in the order of their first reference.
- A page marker is an HTML comment `<!-- page N -->` that counts only pages holding content, and once a document has a second page every page, the first included, starts with one.
- A page break the author typed always starts a page, so two in a row leave a blank page.
- A page break before a paragraph, a section that starts a new page, and Word's last rendered page break start a page only when the page before them has content, and the paragraph that ends a section counts as content even when it is empty.
- Blank pages count in page numbers and the page count but are not rendered, and page markers appear when more than one page has content.
- A section's break type says how that section starts, so the break between two sections follows the type of the section after it.
- An odd-page or even-page section break inserts one blank page when the page that would start the section shows a number of the other parity, and that blank page counts in numbering and the page count but is not rendered.
- Parity follows the displayed page number, so the page numbering restart of the section that starts decides it.
- The blank page belongs to the previous section, continuing its numbering and counting in its section page count, and a restart applies only to the first real page of the new section.
- A section that sets `chapStyle` to a heading level from one to six shows its `PAGE` fields as the chapter, the separator, and the page number, where `chapSep` picks a hyphen, period, colon, em dash, or en dash and anything else is a hyphen.
- The chapter of a page is the list label of the first numbered heading of that level on the page, or of the latest one before the page, and a page with none shows only its number.
- A chapter label drops its trailing periods and is cut to 64 characters, so page numbers stay bounded.
- Only `PAGE` fields show the chapter, and a heading past level six counts as level six.
- A table's first row is the Markdown header row.
- The model keeps a table as a grid of cells with spans, like HTML `rowspan` and `colspan`, and a cell that continues a vertical merge is not a cell of its row.
- Markdown shows a cell once in its first column, leaves the other columns it spans empty, and repeats it in the first column of each further row it spans only when it is a label of one line, at most 64 characters, and no nested table.
- In a table cell a list stays on the cell's single line as inline HTML, `<ul>` for bullets and labels and `<ol>` for plain decimal numbers, each item an `<li>`.
- A list in a cell nests a `<ul>` or `<ol>` inside the open `<li>` for each deeper level, and a jump of several levels opens only the level it needs.
- An `<ol>` in a cell has `start` when its first number is not the default start, and a number that does not follow the one before starts a new `<ol>`.
- A cell list item whose label is not a plain decimal or bullet is an `<li>` that begins with the label as text, as a list item outside a cell begins after `-`.
- A cell joins paragraphs with `<br>` and puts no `<br>` next to a list.
- A cell that holds a list item is not a label and is never repeated in the rows it spans.
- A table inside a table cell is single-line inline HTML in the outer cell, `<table><tr><td>` with `<th>` for its first row, as the first row of a Markdown table is its header.
- A nested cell keeps its merges as `colspan` and `rowspan`, joins its paragraphs with `<br>` and shows its lists as in any cell, and escapes its text and pipes as the outer cell does.
- A table nested deeper renders the same way inside its cell, each cell once, within the nesting depth that `Limits` allows.
- A nested table with no text renders nothing, and a top-level table is always a Markdown table.
- Markdown keeps only grid columns where some cell starts, folds cells past 64 columns into the last column, and ends each body row at its last cell, so every byte of a table's output traces back to a cell in its XML.
- Headers and footers appear on every page the way Word shows them, the header between `<!-- header -->` and `<!-- /header -->` after the page marker and the footer between `<!-- footer -->` and `<!-- /footer -->` at the end of the page.
- A page uses the headers and footers of the section its first block is in, where a section without a header or footer of a kind inherits it from the section before.
- The first page of a section with a title page uses its first-page header and footer, a page whose number is even uses the even ones when the settings ask for them, and every other page uses the default ones.
- Each header and footer part is read and rendered once, and its first showing is free while later showings appear only while all repeated showings together stay within the body rendered so far plus a fixed allowance, so repetition at most doubles the output beyond that allowance.
- A comment is a footnote definition labelled `[^cN]` after the notes, numbered in the order of its first reference, that starts with its author in bold.
- A reply, found through the comments extension part, appears inside the thread it answers in comment order, and a resolved thread marks its author with `(resolved)`.
- A comment that nothing in the shown text refers to is left out.
- Every part is fully decompressed and parsed into a tree before it is read, and `Limits` bounds the decompressed bytes and the memory of all the trees together, counted per element, attribute, and text node.
- The diagram data and chart parts that the main document, headers, footers, footnotes, endnotes, and comments relate to are loaded through the package before the body is read, once per part name, and a part that is missing or not well-formed XML is skipped.
- A diagram or chart renders after the paragraph that holds its drawing, and the drawing's image is still produced.
- A diagram or chart part renders at the first drawing that uses it, and later drawings of the same part add only their image.
- A diagram's content points are all points except the `doc` point and points of type `pres`, `parTrans`, or `sibTrans`, ordered as a tree from the `doc` point through `parOf` connections by `srcOrd` then document order, each visited once.
- A diagram point is a bullet list item at its depth below the `doc` point minus one, capped at the deepest list level, and a point without text is skipped while its children keep their depth.
- A content point that the `doc` point does not reach follows the tree at depth 0 in document order.
- A diagram or chart text joins the text of its paragraphs with a space and collapses whitespace.
- A chart renders its title in bold and a table with one column per series, named by its cached name or `Series N`, and one row per category index in ascending order.
- A multi-level category labels each leaf with its own text, prefixed by the outer group labels whose `idx` points at that leaf, outermost first and joined with ` / `, so each group label appears once.
- Chart points are matched by `idx`, a point that is missing leaves its cell empty, and a point whose `idx` is not a number is ignored.
- A chart table holds a bounded number of cells and drops the rows past it.
- A chart without series renders only its title.

## Open

- Number formats beyond those list labels use.
- Text that a font places in the private-use area on purpose, such as old Hangul in Hanyang PUA fonts, is dropped with the other private-use characters.
