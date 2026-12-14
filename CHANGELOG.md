# Changelog

All notable changes to `docxleaf` are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). A released section's heading is exactly `## <version>`, such as `## 0.1.0`.

## Unreleased

### Changed

- A list of figures or tables reads as a list of its captions, each linked to its figure, like a table of contents.

## 0.2.3

### Changed

- A table of contents now reads as a nested list of its entries, one level per `TOC 1` to `TOC 9` style, in DOCX, `.doc`, and RTF files, instead of a flat run of paragraphs.
- A table of contents entry no longer keeps its page number, and when only the page number linked to the heading, the entry's title now carries that link.
- An index now reads as a nested list too, with subentries under their main entry, from the `Index 1` to `Index 9` styles in the result of an `INDEX` field.

### Fixed

- A DOCX file with many fields left open no longer takes time that grows with the number of open fields times the paragraphs after them.

## 0.2.2

### Added

- Equations made with the Equation Editor 1.0 that ships with Word 6 and Word 95 read as LaTeX in `.doc` files instead of showing their picture.

### Fixed

- Floating equations and other embedded objects in `.doc` files no longer show an extra copy of their preview picture next to the object itself.
- Text in a DOCX paragraph or character style whose font is Symbol or Wingdings now reads as the characters it shows, as it already did when the run set the font itself.
- Code and quotes in `.doc` files now read as they do in DOCX files: paragraphs in a code style such as `HTML Preformatted` or in a monospace font become code blocks, runs in a code character style or a monospace font become inline code, and paragraphs in a quote style become block quotes. Word 6 and Word 95 files mark code by their fonts too.
- Greek letters and signs typed in the Symbol or Wingdings font in `.doc` files, such as `θ` in a sentence, now show as their characters. They used to show as invisible private use characters, which also left stray `**` around italic ones.
- MathType and Equation Editor equations that broke in KaTeX or MathJax now render: a math sign such as `∫` in a text-style run, two subscripts or superscripts in a row, a prime after a superscript, and contour double and triple integrals and the arc accent, which MathJax did not know.

## 0.2.1

### Fixed

- List labels now use Word's East Asian, Cyrillic, Hebrew, Arabic, Devanagari, Thai, and text number formats, such as `一、`, `六、`, `일.`, `하나.`, `甲.`, `ア.`, `а)`, `א.`, `One.`, and `⑴`, which used to show as `1.`. Legacy `.doc` lists read every number format Word stores, and Word's custom formats read too, such as Greek `α, β, γ`, Turkish and Bulgarian letters, and `001, 002, 003`. Hindi, Thai, and Vietnamese counting, Japanese legal numbers, and Baht and dollar text are spelled out as well, such as `एक`, `หนึ่ง`, `một`, and `壱`.
- A `^` or `~` typed into an equation, such as an equation left in Word's linear format like `\int_0^1 x`, used to break the whole equation in KaTeX and MathJax. It is now written with math-mode commands, and special characters in an equation's plain words and function names are written outside `\text{}`, so every renderer shows them.
- Equations with a floor, ceiling, angle, or double bar delimiter followed by a letter, such as `⌊x⌋`, were written as `\left\lfloorx` and failed to render. Delimiter characters LaTeX cannot stretch, such as a `,` separator, a `]` or a group inside a root's degree, and a degree sign next to a prime, another degree sign, or a superscript no longer break the equation either.
- Bold, italic, and strikethrough that a Markdown reader could not see as emphasis now read as emphasis. Bold punctuation next to a letter, such as a bold `"quoted"` word with text right after it, and runs where bold and bold italic meet, used to leave stray `**` in the text, and now use `<strong>`, `<em>`, and `<del>` where `**`, `*`, and `~~` cannot work. Formatting that continues across runs, such as bold text with a subscript inside, now stays one span instead of closing and reopening at every run.
- A web address in the text, such as `http://example.com/my_file`, now shows on GitHub without a stray backslash. GitHub links such an address by itself and kept the backslash of an escaped `_`, `~`, or `*` inside the link, so an address that needs escaping is now written as a Markdown link.
- A line break right after a web address no longer adds a backslash to the end of the address on GitHub.
- Equations whose row starts with `[`, such as a matrix row or a line of an equation array reading `[a, b]`, lost that row in MathJax or failed in KaTeX, and now render. A script on an invisible character, such as function application, and a prime typed after a space and another prime no longer break the equation either.

## 0.2.0

### Added

- The binary `.doc` files of Word 97 to 2003 now read into Markdown through `to_markdown` and `to_markdown_with`.
  - Text: paragraphs, headings, bulleted and numbered lists with the labels Word shows, and tables with nested tables and merged cells.
  - Formatting: bold, italic, underline, strike, superscript, and caps, also where a fast save stored it on pieces of the text, and symbol characters such as `μ` from the `Symbol` font.
  - Notes and comments: footnotes, endnotes, and comments with their authors.
  - Headers and footers, with live page numbers and their own pictures, text boxes, and WordArt watermarks.
  - Links to web pages and bookmarks, also from fields Word named in another language.
  - Text boxes in the body, and pictures with their alternative text, including those inside shape groups, embedded with `embed_images`.
  - MathType and Equation Editor 3.0 equations as inline LaTeX, and the saved pictures of other embedded objects.
  - Legacy form check boxes and drop-down lists with their state, page and section breaks, line breaks, and field results.
  - Hidden text and tracked deletions are left out.
- Word 6 and Word 95 files read too, with their text in the code page of each font, headings, character formatting, tables, sections, headers and footers, text boxes, metafile pictures, footnotes, links, and bookmarks.
- A `.doc` older than Word 6, a password-protected one, and a damaged one still fail with `ErrorKind::CompoundFile`.

### Fixed

- A list level whose start was overridden and that showed only as the parent in a deeper item's label, such as the `2` in `2.99`, now counts as used, so the next item at that level is `3` instead of `2` again.
- An RTF chunk paragraph in a `heading 7` to `heading 9` style or at outline level 6 to 8 is now a level 6 heading, as in a DOCX file, instead of body text.
- A heading, title, or quote paragraph inside a table cell keeps the bold, italic, underline, highlight, and strike of its paragraph style, since a cell shows it as plain text, in DOCX and `.doc` files alike.

## 0.1.6

### Added

- A picture of an equation, as a document keeps when an equation object was copied as a picture, now reads as that equation's LaTeX when the document also holds the object, instead of the picture.

### Fixed

- Inline equations side by side are now written as `$a$ $b$` instead of `$a$$b$`, which some Markdown readers take for a display equation.
- A paragraph without numbering that is indented to the text of the list item above it now continues that item, indented under it in Markdown, unless the body text before the list was indented as far, as Word shows a note under its bullet. Before, it ended the list and the items after it started a new one.
- Blank paragraphs between items of one list no longer reset how the items nest.
- Items nested under a labelled item, such as `A.` under `I.`, are now indented to the parent's text so Markdown readers nest them, and a nested numbered list that starts above 1 opens after a blank line so it is read as a list.

## 0.1.5

### Added

- Equations embedded as MathType or Equation Editor 3.0 objects now read as inline LaTeX math, such as `$\frac{a}{b}$`, instead of the picture Word saved for them. An object that cannot be read keeps its picture.
- RTF imported with `w:altChunk` now shows in place, with its headings, lists, tables, links, footnotes, text formatting, and text in any single-byte code page. Before, an RTF chunk read as nothing.
- Word 2013 repeating sections bound to custom XML now show one copy of their item for each element in the data, with each copy's bound controls reading that element, as Word does when it opens the file. This covers sections of paragraphs, runs, and table rows, and sections nested in each other. Before, the items saved in the file showed with their saved text.
- Content controls bound to custom XML or document properties now show the bound value, as Word does when it opens the file, instead of the text saved inside the control. This covers plain-text, drop-down, and combo-box controls, with multi-line values and stores that a file names wrongly.
- Bound date, check box, rich-text, and untyped content controls now show their bound value as Word does: a date in the control's date picture, a check box as its checked or unchecked glyph, and rich text as plain text.
- A Word document or Flat OPC package imported with `w:altChunk` now shows in place, with its footnotes and endnotes. Before, it read as nothing.
- Chart axis titles now show. The category axis title heads the label column of the chart table, and value and series axis titles follow the table.
- Content imported with `w:altChunk` now shows in place. HTML, XHTML, MHT, and plain-text chunks read with their headings, lists, tables, links, and emphasis, and content that their CSS hides with `display: none` stays hidden as in Word. Before, the whole chunk read as nothing.

### Fixed

- Text hidden through a character style, a paragraph style, a table style, or `docDefaults` is now left out, as Word hides it. Before, only a `w:vanish` set directly on a run hid it.
- A table style's bold, italic, strike, caps, and hidden settings now take part in the style toggles, so a table style and a paragraph style that both set one cancel out as in Word.
- Double strikethrough set in both a paragraph style and a character style now stays struck, since `w:dstrike` is not a toggle.

## 0.1.4

### Added

- Legacy form check boxes and drop-down lists now show their value. A `FORMCHECKBOX` field reads as `☒` or `☐`, and a `FORMDROPDOWN` field reads as its chosen entry. Before, both read as nothing, since Word saves no result text for them.

### Changed

- XML parts read with about 6 percent fewer instructions on large documents, because the attributes of an element are scanned once instead of twice. Namespace declarations are now looked up only on elements that carry one.
- Paragraphs and table cells are built and rendered with fewer string copies. Run text is copied once instead of twice, a paragraph with no page break keeps its inline list as is, and a cell's text moves into the table instead of being copied. Large table documents run about 2 percent fewer instructions.

### Fixed

- A depth limit raised above 65535 is now honored. Before, a part nested deeper than 65535 elements failed as bad XML whatever `Limits::max_depth` allowed.

## 0.1.3

### Changed

- Large documents convert with 22 to 25 percent fewer instructions than in 0.1.2 (`tables.docx` 1732M to 1303M, `report.docx` 529M to 412M under callgrind), with the same output. Element and attribute names are hashed once with a cheaper seeded hash, namespace prefixes are resolved once per scope, Markdown text is escaped in one pass, and text in a paragraph or cell is no longer copied before rendering.

### Fixed

- Text that starts with a long number followed by many periods no longer takes time that grows with the square of its length when it is escaped.
- An unknown element inside a bidirectional container (`w:dir`, `w:bdo`), a text box, or ruby text now gives way to what it holds, as in a link or a body, instead of hiding its content.

## 0.1.2

### Fixed

- A document whose styles, numbering, settings, notes, comments, headers, footers, or relationships parts are damaged now reads instead of failing as a whole, as Word reads it. A part that cannot be read is treated as absent, the styles and relationships before the damage are kept, and relationships in the wrong namespace are read. Only a damaged main document part is still an error.
- A main document whose root is not a plain `document` with a `body` now reads the content Word keeps. This covers alternate content at the root, an unknown root element holding paragraphs, tables, or controls, a bare `body`, `p`, or control as the root, joined `document` elements, and a `body` nested inside a `body`. Roots Word refuses are still errors.
- Elements that the schema allows once but a file repeats now read as Word reads them. Repeated `sdtContent` in one control read in order, repeated `txbxContent` in a VML text box read last to first, a DrawingML text box keeps its last, and repeated `pPr`, `rPr`, `numPr`, `rFonts`, and the properties inside them apply in order with the last statement of each property standing.
- Unknown elements in the main namespace, such as `w:madeUp`, now read as Word reads them. Inside a paragraph, run, table, link, control, tracked change, header, footer, note, or comment, the element gives way to what it holds, at any depth. A run it holds in paragraph properties leads the paragraph, a paragraph it holds ends the paragraph it stands in, and text directly in it is dropped. A text element reads only its own text and nested text elements, so foreign elements inside it show nothing.
- Run properties now read as Word reads them. An underline, highlight, or vertical alignment with a missing, misspelled, or differently cased value is ignored so the style's value stands, the on/off words as an underline value mean no underline, and a highlight in a character style is not shown.
- A numbered heading now shows its list label before its text, such as `# 2. Scope`, as Word shows it.
- A list label from a very long level text is now cut to 64 characters, so a hostile numbering part can no longer make the output grow with the label length times the number of items.
- A legal-numbering level (`isLgl`) now keeps the leading zero of a `decimalZero` level, so `Section 1.01` no longer reads as `Section 1.1`.
- Paragraphs that refer to a numbering part that is missing or damaged are now numbered with Word's default decimal list, as Word numbers them, instead of losing their labels.
- A package with several main document relationships now reads the last one's part, as Word reads it on a fresh open, instead of the first.
- Alternate content that requires the newer Word namespaces, such as `w16sdtfl` or `w16du`, now takes that choice as Word does instead of an older one.
- A `w:br` inside a `w:t` or an `w:instrText` outside a field now breaks the line at its place, the text around it is kept, and a `w:br` directly in the body breaks at the start of the next paragraph.

## 0.1.1

### Added

- Small caps, from `w:smallCaps`, render as `<span style="font-variant: small-caps">`, and `w:caps` wins over them.

### Fixed

- Run formatting from a paragraph style and from the document defaults now applies to the runs of the paragraph, and a character style toggles bold, italic, strikethrough, caps, and small caps against the paragraph style instead of only adding to it. Headings, titles, quotes, and code lines take no emphasis from their paragraph style.

### Changed

- Each paragraph style is resolved once per document instead of once per paragraph. A document of 80,000 paragraphs whose style is based on 64 others converts in about a third of the time, and documents with shallow styles convert as before.

## 0.1.0

### Added

- Lists in a table cell keep their structure as single-line inline HTML: `<ul>` for bullets, `<ol>` with `start` for numbers, `<li>` nested for deeper levels, and other labels as text, also in nested tables, instead of `- item` text joined with `<br>`.
- Highlighted text, from `w:highlight` in any color but `none`, renders as HTML `<mark>`. Shading is not highlight.
- `Options::embed_images(true)` embeds pictures as data URIs: each picture part of a known type is one `[image-1]: data:...` definition at the end, numbered by first use, and every use is `![alt][image-1]`, also across the repeated pages of a header. The bytes of the pictures count against `Limits`. The default output is unchanged.
- A table nested in a table cell keeps its structure as single-line inline HTML (`<table><tr><td>`), with merges as `colspan` and `rowspan`, instead of lines joined with `/` and `<br>`.
- Underlined text renders as HTML `<u>`, except in hyperlinks, which already show as links.
- Odd-page and even-page section breaks insert the blank page that reaches the right page number, and page numbers show the chapter from `chapStyle` and `chapSep`, as in `2-3`.
- An `upload` example that reads a file within tighter `Limits` and explains each `ErrorKind`.
- Benchmarks of docxleaf, mammoth.js, markitdown, pandoc, docx2python, docling, and a python-docx baseline, covering speed, memory, and a 35-feature output-quality matrix, rerun with `python3 bench/run.py`.
- Ruby text, such as Japanese furigana, keeps its reading guide as HTML `<ruby>`.
- SmartArt text reads as a bulleted list and charts read as their title and a table of series values, after the paragraph that holds them, including in headers, footers, notes, and comments.
- Characters in the `Symbol` font and common glyphs of the `Wingdings` and `Wingdings 2` fonts, such as check boxes, arrows, and bullets, read as their Unicode characters, in `sym` elements and in runs set in those fonts, and private-use characters no longer leak from other fonts.
- Links to bookmarks, such as table of contents entries, land on an `<a id>` anchor where the bookmark starts, and a link to a bookmark that does not exist keeps only its text.
- Equations render as LaTeX math, `$...$` inside text and `$$` blocks for display equations, replacing the plain text of 0.0.1, and a display equation outside any paragraph is no longer dropped.
- Superscript and subscript render as `<sup>` and `<sub>`, all-caps text reads in capitals, quote styles render as block quotes, and code styles render as code spans and fenced code blocks.
- Page numbers follow each section's number format and restarts and a field's own format switch, `SECTIONPAGES` shows the pages of its section, and text watermarks and WordArt show their text.
- A list label in the `numberInDash` format reads `- N -`.
- Headers and footers appear at the top and bottom of every page, chosen per section, first page, and even page as Word chooses them, and `PAGE` and `NUMPAGES` fields show live page numbers.
- Comments appear as `[^cN]` footnotes with their author, replies, and resolved state.
- Pictures, charts, and shapes are read as images with their alternative text and, for a picture, its part name or URL, and render as Markdown images. Every picture in a group is kept, and decorative pictures are left out.

### Changed

- `to_markdown_with` takes `&Options` instead of `&Limits`: pass `&Options::default().limits(limits)`. `Options` is the new public type, `#[non_exhaustive]` with `limits` and `embed_images` builder methods, and the public API is `to_markdown`, `to_markdown_with`, `Options`, `Limits`, `Error`, and `ErrorKind`.
- Alternate content now follows Word: the first choice whose required namespaces are understood is read, else the fallback.
- `Limits` is `#[non_exhaustive]`: start from `Limits::default()` and set fields, so a bound added later is not a breaking change.
- Parsing keeps the XML in one flat tree, so peak memory on large documents drops by about three quarters on a table-heavy file.
- In Markdown a table cell that spans rows repeats a short one-line label in each row it covers, a table keeps only columns where a cell starts, and a body row ends at its last cell.

### Removed

- `read`, `read_with`, and the document model types. The document model is internal.

### Fixed

- A drop cap joins the paragraph it starts instead of standing alone as its first letter.
- List items at different numbering levels nest even when their indentation is the same, as LibreOffice writes them.
- Links in footnotes and endnotes resolve against the relationships of the note part instead of the main document's.
- Two page breaks in a row leave a blank page that counts in page numbers, and a break Word laid out right after a typed one no longer hides it.
- Headers and footers repeat on every page of a short document instead of stopping once they outgrow its body.
- A break or text that a producer placed outside a run is read instead of dropped.

## 0.0.1

### Added

- `read`, `read_with`, and `to_markdown` read a DOCX file into a `Document` and render it as CommonMark with GitHub tables and footnotes.
- Headings come from heading styles and outline levels, a `Title` paragraph becomes the top heading above them, list items carry the number or bullet Word shows, and list nesting follows indentation.
- Tables keep horizontal spans and vertical merges, and a cell keeps its paragraphs and lists.
- Hyperlinks, bookmarks, emphasis, line breaks, tabs, symbols, equations as text, text boxes, content controls, and inserted text are read, and deleted text, hidden text, and field codes are left out.
- Footnotes and endnotes are numbered in the order the body first refers to them.
- A page break, a section that starts a new page, or a page boundary that Word recorded starts a new page, and once a document has a second page each page starts with a page marker.
- `Limits` bounds the ZIP entries, the decompressed bytes per part and in total, the memory the parsed XML holds, and the XML nesting, and a password-protected or legacy `.doc` file fails with `ErrorKind::CompoundFile`.
