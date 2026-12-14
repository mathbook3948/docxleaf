# Reading legacy .doc files

Decides how the binary `.doc` files of Word 97 to 2003 become the same document model as DOCX files.

## Background

Word 97 to 2003 saved documents as an OLE compound file holding a `WordDocument` stream and a table stream, described by the [MS-DOC] specification, and readers still meet such files.

## Decisions

- A file is read as a `.doc` when it is a compound file whose root storage holds a `WordDocument` stream, and every other input goes to the DOCX reader as before.
- Streams are looked up only among the children of the root storage, so the streams of an embedded document in `ObjectPool` are never taken for the main ones.
- A file whose FIB version is below Word 6's fails with `CompoundFile` and says so, and so does a file marked encrypted.
- A Word 6 or Word 95 file, whose FIB version is 101 to 192, is first rewritten into the Word 97 layout and then read by the same reader, so both formats share every later rule.
- The rewrite adds UTF-16 text, a piece table, formatted disk pages, a style sheet, a font table, section properties, and bookmark names in the Word 97 layout, and copies the field, footnote, and bookmark position tables, whose layout is the same in both.
- The rewrite is linear in the stream, since each byte of text becomes one UTF-16 unit and each property group is translated once, and all it adds is charged to `max_total_bytes` with the streams.
- Word 6 text is 8-bit and is read in the code page of its run's font, taken from the run, then its character style, then its paragraph style.
- A font's character set picks the code page, such as Windows-1251 for Cyrillic, and the default set falls back to the document language, or to Mac Roman for a file saved on a Macintosh.
- A Word 6 symbol font's characters go through the same symbol tables as Word 97's symbol characters.
- A Word 6 run's font becomes the ASCII font of the upgraded run, so monospace fonts mark code as in Word 97, and symbol text, already decoded while upgrading, reads the same again: the only ASCII characters a symbol table gives back are those it maps to themselves, and other characters take the ASCII font only when they are private use characters the upgrade could not map.
- Word 6 headers and footers keep only the stories that exist, flagged in each section's properties, so the rewrite spreads them over the six Word 97 slots of each section by those flags, with empty slots for the rest.
- Word 6 text boxes keep their stories but anchor to drawn objects the reader does not parse, so they read after the body as other text boxes without an anchor do.
- A Word 6 file flagged as holding 16-bit text, as East Asian versions saved, keeps its text as UTF-16.
- A Word 6 metafile picture, stored in the `WordDocument` stream at the location its run names, is rewritten into a Word 97 picture in the rebuilt `Data` stream, and each location is copied once, with all copies together bounded by the size of the stream.
- Word 6 property codes are one byte, and the ones the reader uses are translated to their Word 97 codes: style, page break before, indent, table and row marks, the table definition with its merges, character style, bold, italic, strike, caps, small caps, hidden, underline, superscript and subscript, deleted, special and object characters, symbol characters, the font, and section break kind and title page, and the others are dropped.
- A file that cannot be read whole, such as one whose piece table runs outside its streams, fails with `CompoundFile` as damaged rather than showing part of its text.
- Each stream is bounded by `max_part_bytes`, and the streams read together by `max_total_bytes`, failing with `LimitExceeded` past either.
- The main text comes from the piece table, with compressed pieces read in Windows-1252 and the rest in UTF-16 with surrogate pairs joined.
- The main text never holds more characters than the `WordDocument` stream has bytes, so pieces that repeat the same bytes cannot multiply the output.
- A paragraph takes its properties from the paragraph run of the formatted disk pages that covers its paragraph mark, and each page is read once however many entries name it.
- A paragraph is a heading when its own outline level or its style chain says so, by a built-in heading style, a style named `heading N`, or a style's outline level, and levels past 6 read as 6, as in a DOCX file.
- A style chain is followed at most 64 steps, so a chain that loops ends.
- A paragraph with page break before, set on it or on its style chain, starts a page.
- Other fields show only their results, and field instructions and fields without a result are left out, counting open fields so nesting costs nothing per character.
- A field begin or separator mark whose field never ends is ignored, so one stray mark cannot hide the rest of the document.
- A vertical tab is a line break, a non-breaking hyphen is `-`, and other control characters, such as the anchors of pictures and notes, are dropped for now.
- A page break character starts a page and splits its paragraph into two with the same role, and inside a table it is dropped.
- The properties of each section are read once per place in the stream, however many sections share them.
- A page break character at the end of a section ends the paragraph and the section, and the next section's break kind decides whether a page starts and with which parity.
- Table cells and rows follow the cell and row marks and the nesting depth of each paragraph, with a depth deeper than a third of `max_depth` read at that depth.
- A row takes its cell edges and merges from the table definition on its row mark, so merged cells read as they do in a DOCX file.
- The tables of `.doc` files and of RTF are built by one shared table builder, so both read nesting, cell edges, and merges the same way.
- A paragraph is a list item when its own list index or its style chain's names a list instance, with the level from the same place.
- A paragraph whose properties start with `sprmPHugePapx` takes them from the `PrcData` at that offset of the `Data` stream, as Word stores properties too large for a page, such as those of a wide row's end mark.
- Each such offset is read once, and all of them together read no more bytes than the `Data` stream holds, so pointers into overlapping ranges cost no more than the stream.
- A `PrcData` is read only when its signed size is between 0 and 0x3FA2, and only its first step is followed, so a chain through `sprmPTableProps` is not read.
- A `sprmPIstd` inside a paragraph's properties applies its style anew, so it clears the list, level, indent, outline level, and page break set before it, which is how Word records the new state after a tracked paragraph change (`sprmPWall`).
- The outline level a `sprmPIstd` clears comes back from the style itself, which for the built-in heading styles 1 to 9 gives the same level the specification assigns to their style index.
- List instances and their lists become the same numbering model as DOCX numbering, with Word's number formats mapped to their DOCX names, so labels, restarts, and start overrides are computed the same way.
- A negative list index names the same instance as its absolute value, and a level of 12 keeps the paragraph out of its list's numbering.
- A numbered paragraph's indent is its own, then its level's, then its style's, so list nesting follows indentation as it does for DOCX.
- A run takes its character properties from the character run of the formatted disk pages that covers it, over its character style and then its paragraph style.
- A piece of the piece table that names a property group of the `Clx` applies that group over the character and paragraph properties of the text it holds, as fast saves record edits, and a paragraph takes it from the piece of its mark.
- Each property group is reduced once, when the `Clx` is read, to the last of each property the reader uses, so a large group costs its size once however many runs and paragraphs it covers.
- Where the text ranges of pieces overlap, a position takes the group of the latest piece starting at or before it.
- A single-property modifier of a piece applies its one property the same way, with Word 97's index turned into its property code by the table in [MS-DOC], and Word 6's naming the code itself.
- A character toggle that says same as style or opposite of style is taken against the style the run sits on, as Word applies it.
- A character style applies over the paragraph style, so a toggle the character style turns to opposite of style switches off what the paragraph style turned on, as DOCX toggles do between styles.
- The toggles of a style chain compose into one change per style, worked out once, so applying a character style costs the same however long its chain is.
- A symbol character names its font and character code in its run, and reads through the same `Symbol` and `Wingdings` tables as a DOCX `w:sym`, or as the code itself outside the private use area, so the placeholder Word stores in the text never shows.
- A symbol character comes only from a run's own properties, never from a paragraph or character style.
- Text in a run whose font is a symbol font, from the run or its styles, reads through the same tables as DOCX text in that font, and private use characters in any other font are dropped as in DOCX.
- An ASCII character takes the run's ASCII font, and any other character takes its other font, except that a private use character takes the ASCII font when that one is a symbol font, so a run that sets only its other font to `Symbol` over a style's `Times New Roman` still reads its private use characters as symbols.
- Bold, italic, single and double strike, underline, highlight, superscript, subscript, all caps, and small caps map to the same text style as in DOCX, and all caps is shown as upper case.
- Hidden text and text marked deleted by a tracked change are left out, so a document reads with its changes accepted.
- A heading or title drops the bold, italic, strike, underline, and highlight of its paragraph style, as it does in a DOCX file, while character styles and direct formatting still show.
- A heading or title inside a table cell keeps its paragraph style emphasis, as in a DOCX file.
- A paragraph is a code line or a quote, and a run is inline code, by the same style names and monospace fonts as in a DOCX file, reading a style's name along its base styles and its font from its character properties, so a document's look does not depend on whether Word saved it as `.doc` or `.docx`.
- A monospace font is no sign of code when it is the document's base font, which is the `Normal` style's font or else the style sheet's default font.
- A code line drops its paragraph style emphasis even inside a table cell, and a quote drops it outside one, as in a DOCX file.
- A toggle that a character style or direct formatting sets relative to the style, such as Word's `0x81`, is resolved against the paragraph style before that style's emphasis is dropped, so an explicit "not bold" in a bold heading style stays plain.
- The character style of each style is worked out once for the whole sheet, and each run's look is worked out once however many characters it covers.
- The text of every story, from the main text through the header text boxes, is read once from the piece table, and each story is built from its own range of character positions.
- A footnote or endnote reference shows where its reference position falls in the main text, and the note's text is the range of the note story that the note's entry gives.
- Notes are numbered in the order their references show, as in DOCX, and a reference left out with hidden text, a deleted change, or a field instruction leaves its note out too.
- Each note's bounds are cut to its story and never go back, so note ranges cannot overlap or reach into another story, and building every note costs no more than the note story's text.
- A comment shows where its reference position falls in the main text, with the author its entry names from the list of comment authors, as DOCX comments do.
- Comments carry no reply links in Word 97 to 2003 data, so each comment reads as its own thread.
- An author name keeps only document characters, so a control character in a name can never reach the renderer.
- Comment bounds are cut to the comment story and never go back, as note bounds are.
- An author name shared by many comments shows only while the names shown so far fit in the bytes of the table stream, so one long name cannot multiply the output.
- Each section's headers and footers are the header stories at its place in the header story table, after the six note separator stories, in the order even header, odd header, even footer, odd footer, first header, first footer.
- An empty header or footer story takes the one of the section before, as Word shows it, and the first page uses the first-page ones only when the section says it has a title page.
- Even pages use their own headers and footers when the document properties say pages face each other, as DOCX `evenAndOddHeaders` does.
- Header story bounds are cut to the header story and never go back, as note bounds are, so a table whose entries overlap or repeat cannot build the same text twice.
- A `PAGE`, `NUMPAGES`, or `SECTIONPAGES` field reads as a live page field with the same instruction parsing as DOCX, so each page shows its own number instead of the result Word saved.
- A page field whose characters are hidden or deleted shows no number, as its saved result would not show.
- A `HYPERLINK` field, or a `REF`, `PAGEREF`, or `NOTEREF` field with `\h`, becomes a link around its result, with the same instruction parsing as DOCX, so a table of contents entry drops its page number as it does there.
- A link whose result spans a paragraph or page break shows its result as plain text, since a Markdown link cannot hold a break, and a link field inside another link's result shows only its result, since Markdown links cannot nest.
- Field instructions keep only document characters, so a control character in an instruction can never reach a link target.
- A field reads by the field type its story's field table gives, so a field whose name Word wrote in another language, such as `RENVOIPAGE` for `PAGEREF` or `LIEN HYPERTEXTE` for `HYPERLINK`, reads as the field it is, and a field the table does not name reads by its instruction.
- A reference field whose instruction starts with a bookmark name instead of a field name, as Word writes `{ Target \h }`, keeps that bookmark as its target.
- A paragraph in the result of a `TOC` field, field type 13 whatever name the instruction gives, such as `TM` in French, is a table of contents entry when its style is the built-in `toc 1` to `toc 9` or is named so, nested by that level as in a DOCX file.
- An `INDEX` field, field type 8, nests the paragraphs in the built-in `index 1` to `index 9` styles, or styles named so, the same way.
- A `FORMCHECKBOX` or `FORMDROPDOWN` field reads its form data from the `Data` stream at the picture location of the mark in its instruction, and shows the check box state as `☐` or `☒` and a drop-down list as its chosen entry, with an undefined choice taking the field's default, as in DOCX.
- The text of a chosen drop-down entry is charged to the shared show budget, so one long entry named by many fields cannot grow the output past the input.
- Bookmarks become anchors where they start, and the shared anchor pass keeps only those a link points to and unwraps links to bookmarks that do not exist, as for DOCX.
- A text box's text is its range of the text box story, and it shows after the paragraph that holds the anchor of its shape, as DOCX text boxes do.
- A text box whose shape sits inside a group belongs to the group's top shape, found by walking the drawing's shape groups once, since only top shapes have anchors in the text.
- The pictures and WordArt of the shapes inside a group show after the group's own where the group is first anchored, once however many anchors name the group.
- An anchor that names a shape inside a group rather than the group's top shape shows only that shape.
- Every text box of a group shows after the group's anchor, in the order of the text box story.
- A text box whose shape has no anchor still shows, at the end of the document, so its text is never lost, while one whose anchor sits in hidden or deleted text stays hidden with it.
- Each text box is built at most once however many anchors name its shape, in the main text and the headers alike.
- A group that holds several text boxes shows all of them where the group is anchored, in the order of the text box story.
- Header and footer shapes come from their own shape table and text box story, and their anchors count from the start of the header story, so a header shows its pictures, text boxes, and WordArt as the main text does.
- A WordArt shape, such as a watermark, shows its text as a paragraph after the paragraph that holds its anchor, as the DOCX text path of a VML shape does, and that text shares the alternative text budget.
- Text box bounds are cut to their text box story and never go back, as note bounds are, so text boxes cannot share text.
- An inline picture is a picture character whose run points into the `Data` stream, and a floating picture is a shape anchored in the text whose properties name a picture in the drawing's picture store.
- A picture shows as an image with the description its shape gives as alternative text, and with no target unless `embed_images` is on, since a `.doc` file has no part names to point at.
- With `embed_images`, PNG, JPEG, TIFF, and bitmap pictures embed as they are stored, bitmaps with a file header added, and EMF and WMF pictures embed after inflating, each picture once however often it shows.
- Embedded pictures share what is left of `max_total_bytes` after the streams, and a picture that does not fit shows with no target.
- A compressed metafile is charged the size its header claims before it inflates, inflates no further than that, and keeps the charge when inflating fails, so pictures together never inflate more than `max_total_bytes`.
- A picture character whose run names an object storage is an embedded object outside a field, and reads as its equation when it is one, or else as the picture Word saved in the storage's `META` stream, a Windows metafile, embedded with `embed_images` within the same budget.
- Alternative text shows only while the text shown so far fits in the bytes of the table and `Data` streams, so one picture named many times cannot multiply the output.
- An embedded MathType or Equation Editor 3.0 object is found by the object id on the run of its field separator, and reads as inline LaTeX from the object's `Equation Native` stream with the same reader as DOCX, while the picture Word saved for it stays hidden.
- An equation object anchored in hidden text or a tracked deletion stays hidden together with its saved picture, and is not read, so a later shown reference to the same object still shows it.
- An equation object is read at most once, and its stream size is charged to a budget the size of the file, so a document that names many objects cannot read more than the file holds.
- A later reference to an equation object already read shows the same LaTeX, charged to the same budget, so an object never shows as an equation in one place and its picture in another.
- A `META` stream whose data does not start with a Windows metafile header is not embedded, so a damaged stream never goes out labelled as a metafile.
- The compound file's directory is indexed once, so each object storage is found without walking the whole tree again.
- An object that is not an equation, or that cannot be read, keeps the result Word saved for it.
- A floating shape flagged as an OLE object drops its own picture when its text box story shows a picture or an equation, since that is the object itself and the shape's picture is a second copy of its preview, while a story that shows neither keeps the picture so the object still shows once.
- An Equation Editor 1.0 object, an OLE1 package whose `\u0001Ole10FmtProgID` stream names `Equation`, reads from its `\u0001Ole10Native` stream (a 32-bit size, then MTEF version 2) with the same reader.
- MTEF version 2 lays out records like version 3 but stores each character in one byte, read as a Symbol font character in the Greek and symbol faces and otherwise in the Mac Roman or Windows Latin code page that the data's platform byte names.

## Open

- Placing Word 6 and Word 95 text boxes at their drawn object anchors, and Word 6 comments and numbered paragraphs (autonumbered `ANLD` lists).
- Word 6 East Asian double-byte text stored as 8-bit text.
- Word 6 and Word 95 pictures that are not metafiles, such as bitmaps.
- Splitting main and header drawings by the location byte (`dgglbl`) of each drawing rather than by its shape table.

[MS-DOC]: https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-doc/ccd7b486-7881-484c-a137-51170af7cc22
