# References

Decides which sources docxleaf consults to understand DOCX and how each is used.

## Background

DOCX is defined by ECMA-376, but real files depend on how Word reads them, which other readers have worked out over years. Those readers are consulted for behavior only, as the product direction requires.

## Decisions

- ECMA-376 Part 1 (WordprocessingML) and Part 2 (Open Packaging Conventions) are the primary source for every element docxleaf reads.
- The element names that docxleaf treats as known WordprocessingML come from the `wml.xsd` schema of ECMA-376 Part 1, transitional, plus the few names that Word's saves of docx4j's unknown-elements probes (CR-076) show Word also accepts.
- The PKWARE ZIP application note is the source for the archive reader, including ZIP64.
- The MS-CFB specification is the source for reading streams out of embedded OLE objects, and the published MTEF format description from the makers of MathType is the source for the equations stored in them.
- mammoth (BSD-2-Clause, JavaScript and Python) is consulted for how styles map to headings and lists, how alternate content and text boxes are chosen, and which run content is skipped.
- Open XML PowerTools (MIT, C#) is consulted for how list numbers are counted and their labels formatted.
- python-docx (MIT, Python) is consulted for how style inheritance and the package's relationships resolve.
- docx4j and Apache POI XWPF (Apache-2.0, Java) are consulted for how malformed and unusual files from other producers behave.
- docx2python (MIT, Python) is consulted for how footnotes, endnotes, and list positions read in plain text.
- markitdown (MIT, Python) is consulted for what Markdown a reader for language models expects.
- The Unicode CLDR spellout rules (Unicode License) are the source for number formats Word spells as words outside English and Korean.
- Pandoc and other GPL or AGPL readers are not consulted.
- LibreOffice, under MPL-2.0, is not consulted.

## Open

None
