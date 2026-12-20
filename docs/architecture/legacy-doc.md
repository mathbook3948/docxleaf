# Reading legacy .doc files

Decides how the binary `.doc` files of Word 6 to Word 2003 become the same document model as DOCX files.

## Background

Word 6 to 2003 saved documents as an OLE compound file holding a `WordDocument` stream and a table stream, described by the [MS-DOC] specification, and readers still meet such files.

## Decisions

- A file is read as a `.doc` when it is a compound file whose root storage holds a `WordDocument` stream, and every other input goes to the DOCX reader.
- A `.doc` file becomes the same document model as a DOCX file, so every rendering rule is shared and a document reads the same whether Word saved it as `.doc` or `.docx`.
- A Word 6 or Word 95 file is first rewritten into the Word 97 layout and then read by the same reader, so the older formats share every later rule.
- A file older than Word 6, or marked encrypted, fails with `CompoundFile`.
- A file that cannot be read whole, such as one whose piece table runs outside its streams, fails as damaged rather than showing part of its text.
- A field reads by the field type its field table gives, not by the name in its instruction, so a field whose name Word wrote in another language reads as the field it is.
- A picture has no target unless `embed_images` is on, since a `.doc` file has no part names to point at.
- Streams are bounded by `Limits`, and every table that points into the text is cut to its own story, so overlapping or repeated entries cannot build the same text twice and output grows linearly with the file.

## Open

- Placing Word 6 and Word 95 text boxes at their drawn object anchors, and Word 6 comments and numbered paragraphs (autonumbered `ANLD` lists).
- Word 6 East Asian double-byte text stored as 8-bit text.
- Word 6 and Word 95 pictures that are not metafiles, such as bitmaps.
- Splitting main and header drawings by the location byte (`dgglbl`) of each drawing rather than by its shape table.

[MS-DOC]: https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-doc/ccd7b486-7881-484c-a137-51170af7cc22
