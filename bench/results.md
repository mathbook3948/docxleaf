# Benchmark results

- Date: 2026-12-08
- CPU: Intel(R) Xeon(R) Processor @ 2.30GHz
- Cores: 4
- OS: Linux 6.18.44-fc-v1362 (x86_64)
- rustc: rustc 1.100.0 (0ef1bc386 2026-11-09)
- node: v22.23.5
- python: 3.13.18

Tool versions:

- docxleaf 0.0.1
- mammoth.js 1.13.1
- markitdown 0.1.10
- pandoc 3.8.2
- python-docx 1.2.0 (plain-text baseline written for this benchmark, not a converter)
- docx2python 3.7.2
- docling 2.156.0

## small.docx (36 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 4.4 | 1.0 x (baseline) | 4.3 | 427 | 6 | 1.0 x (baseline) | 3.6 | 1.4 |
| mammoth.js | 1.13.1 | in process | 31.4 | 7.1 x slower | 29.2 | 34 | 147 | 23.6 x slower | 76.5 | 1.3 |
| markitdown | 0.1.10 | in process | 119.9 | 27.2 x slower | 94.3 | 16 | 414 | 66.1 x slower | 107.7 | 1.4 |
| pandoc | 3.8.2 | whole process | 82.3 | n/a (whole process only) | 69.1 | 30 | 98 | 15.7 x slower | 118.6 | 1.5 |
| python-docx | 1.2.0 | in process | 7.7 | 1.7 x slower | 7.3 | 214 | 104 | 16.6 x slower | 32.4 | 1.3 |
| docx2python | 3.7.2 | in process | 4.5 | 1.0 x slower | 4.2 | 446 | 61 | 9.7 x slower | 24.2 | 1.3 |
| docling | 2.156.0 | in process | 15.3 | 3.5 x slower | 14.9 | 125 | 2655 | 424.3 x slower | 663.3 | 1.5 |

## report.docx (189 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 40.1 | 1.0 x (baseline) | 39.0 | 49 | 46 | 1.0 x (baseline) | 11.6 | 588.8 |
| mammoth.js | 1.13.1 | in process | 356.0 | 8.9 x slower | 319.4 | 6 | 545 | 11.8 x slower | 242.0 | 577.2 |
| markitdown | 0.1.10 | in process | 2882.3 | 71.9 x slower | 2837.5 | 5 | 2957 | 63.8 x slower | 173.1 | 583.4 |
| pandoc | 3.8.2 | whole process | 1610.6 | n/a (whole process only) | 1520.0 | 5 | 1834 | 39.6 x slower | 243.7 | 584.3 |
| python-docx | 1.2.0 | in process | 1332.5 | 33.2 x slower | 1279.4 | 5 | 1403 | 30.3 x slower | 50.7 | 553.3 |
| docx2python | 3.7.2 | in process | 1829.9 | 45.6 x slower | 1800.2 | 5 | 1896 | 40.9 x slower | 77.1 | 559.1 |
| docling | 2.156.0 | in process | 3164.6 | 78.9 x slower | 2938.6 | 5 | 5883 | 127.0 x slower | 724.7 | 654.8 |

## tables.docx (253 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 121.5 | 1.0 x (baseline) | 119.3 | 17 | 145 | 1.0 x (baseline) | 38.5 | 786.2 |
| mammoth.js | 1.13.1 | in process | 1357.7 | 11.2 x slower | 1322.8 | 5 | 1639 | 11.3 x slower | 735.3 | 717.8 |
| markitdown | 0.1.10 | in process | 12577.3 | 103.5 x slower | 11945.0 | 5 | 13227 | 91.4 x slower | 391.6 | 791.3 |
| pandoc | 3.8.2 | whole process | 4742.7 | n/a (whole process only) | 4689.5 | 5 | 4710 | 32.6 x slower | 525.4 | 784.6 |
| python-docx | 1.2.0 | in process | 1732.2 | 14.3 x slower | 1703.3 | 5 | 1869 | 12.9 x slower | 103.0 | 676.6 |
| docx2python | 3.7.2 | in process | 8870.5 | 73.0 x slower | 8369.0 | 5 | 9909 | 68.5 x slower | 246.0 | 717.6 |
| docling | 2.156.0 | in process | 6831.6 | 56.2 x slower | 6732.2 | 5 | 9796 | 67.7 x slower | 796.6 | 1238.1 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits. For pandoc it is `pandoc --version`. A value marked `at most` is at the launcher floor, so the real peak is that or lower.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 |
| mammoth.js | 47.4 |
| markitdown | 91.5 |
| pandoc | at most 12.1 |
| python-docx | 26.3 |
| docx2python | 23.1 |
| docling | 657.5 |

## Pandoc memory method check

Pandoc cannot report its own peak, so its memory comes from a small launcher, `bench/spawn.py`, that starts the process and reads the child's `ru_maxrss` from `wait4`. Every other tool reports its own `VmHWM`. To check the launcher, each tool below is measured both ways on `small.docx`, and the two should agree once the launcher floor is allowed for.

The launcher floor, the peak it reports for `true`, is 12.1 MiB.

| Tool | Self-reported MiB | Through the launcher MiB |
| --- | ---: | ---: |
| mammoth.js | 76.4 | 76.2 |
| markitdown | 107.7 | 107.4 |
| docling | 663.3 | 774.9 |

## Output quality

Each tool's Markdown is parsed with markdown-it-py (CommonMark with tables, strikethrough, footnotes, and HTML on), and the checks read the parsed tree. Pass means every check for the feature passed. A fail with a count shows how many of the feature's checks passed. The origin column names the list a feature came from.

| Feature | Origin | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| headings 1 to 6 | docxleaf | pass | pass | pass | pass | pass | fail | fail (1/6) |
| bold | docxleaf | pass | pass | pass | pass | fail (1/2) | fail (1/2) | pass |
| italic | docxleaf | pass | pass | pass | pass | fail (1/2) | fail (1/2) | pass |
| nested bullets | docxleaf | pass | pass | pass | pass | fail | fail | pass |
| nested numbers | docxleaf | pass | pass | pass | pass | fail | pass | fail (1/3) |
| numbered list start | docxleaf | pass | fail | fail | pass | fail | pass | pass |
| simple table | docxleaf | pass | fail | pass | pass | fail | fail | pass |
| merged cells | docxleaf | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | pass |
| hyperlinks | docxleaf | pass | pass | pass | pass | fail | pass | pass |
| footnotes | docxleaf | pass | pass | fail (2/3) | pass | fail (1/3) | fail (2/3) | fail (1/3) |
| endnotes | docxleaf | pass | pass | fail (2/3) | pass | fail (1/3) | fail (2/3) | fail (1/3) |
| header | docxleaf | pass | fail | fail | fail | fail | pass | fail |
| footer | docxleaf | pass | fail | fail | fail | fail | pass | fail |
| comments | docxleaf | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) |
| image alt text | docxleaf | pass | pass | pass | pass | fail | fail | fail |
| text boxes | docxleaf | pass | pass | pass | fail (1/2) | fail (1/2) | pass | pass |
| tracked insertions | docxleaf | pass | pass | pass | pass | fail (1/2) | pass | pass |
| tracked deletions | docxleaf | pass | pass | pass | pass | pass | pass | pass |
| fields | docxleaf | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | pass | pass |
| nested table | mammoth.js README, pandoc manual | fail (2/3) | fail (1/3) | fail (1/3) | pass | fail | fail (1/3) | fail (2/3) |
| embedded image kept | mammoth.js README, pandoc manual | fail | pass | pass | pass | fail | fail (1/2) | pass |
| strikethrough | mammoth.js README | pass | fail (1/2) | pass | pass | fail (1/2) | fail (1/2) | pass |
| underline | mammoth.js README | fail (1/2) | fail (1/2) | pass | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| superscript | mammoth.js README | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| subscript | mammoth.js README | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| small caps | pandoc manual | fail (1/2) | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| line breaks | mammoth.js README | pass | pass | fail (1/2) | pass | fail (1/2) | fail (1/2) | pass |
| heading from outline level | ECMA-376 | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) |
| symbol characters | ECMA-376 | pass | pass | pass | pass | fail | fail | fail (1/2) |
| table header row | ECMA-376 | pass | fail | pass | pass | fail | fail | pass |
| list numbering restart | mammoth.js README, pandoc manual | pass | pass | pass | pass | fail | pass | pass |
| bookmark link | mammoth.js README, pandoc manual | pass | pass | fail (1/2) | pass | fail | fail | fail |
| **Docxleaf's own list** | | **19 of 19** | **12 of 19** | **11 of 19** | **14 of 19** | **2 of 19** | **9 of 19** | **11 of 19** |
| **Other tools' lists and the specification** | | **9 of 13** | **5 of 13** | **6 of 13** | **12 of 13** | **0 of 13** | **1 of 13** | **5 of 13** |
| **All features** | | **28 of 32** | **17 of 32** | **17 of 32** | **26 of 32** | **2 of 32** | **10 of 32** | **16 of 32** |

### Every check

| Feature | Check | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| headings 1 to 6 | level 1 is a heading | pass | pass | pass | pass | pass | fail | fail |
| headings 1 to 6 | level 2 is a heading | pass | pass | pass | pass | pass | fail | fail |
| headings 1 to 6 | level 3 is a heading | pass | pass | pass | pass | pass | fail | fail |
| headings 1 to 6 | level 4 is a heading | pass | pass | pass | pass | pass | fail | fail |
| headings 1 to 6 | level 5 is a heading | pass | pass | pass | pass | pass | fail | fail |
| headings 1 to 6 | level 6 is a heading | pass | pass | pass | pass | pass | fail | pass |
| bold | phrase is bold | pass | pass | pass | pass | fail | fail | pass |
| bold | text kept | pass | pass | pass | pass | pass | pass | pass |
| italic | phrase is italic | pass | pass | pass | pass | fail | fail | pass |
| italic | text kept | pass | pass | pass | pass | pass | pass | pass |
| nested bullets | child is nested under parent | pass | pass | pass | pass | fail | fail | pass |
| nested bullets | sibling returns to the top level | pass | pass | pass | pass | fail | fail | pass |
| nested numbers | top level counts 1, 2, 3 | pass | pass | pass | pass | fail | pass | pass |
| nested numbers | nested level restarts at 1 | pass | pass | pass | pass | fail | pass | fail |
| nested numbers | nested level counts 2 | pass | pass | pass | pass | fail | pass | fail |
| numbered list start | first number is 4 | pass | fail | fail | pass | fail | pass | pass |
| numbered list start | then 5 | pass | fail | fail | pass | fail | pass | pass |
| numbered list start | then 6 | pass | fail | fail | pass | fail | pass | pass |
| simple table | cells sit in their rows and columns | pass | fail | pass | pass | fail | fail | pass |
| merged cells | other cells keep their grid columns | pass | fail | fail | pass | fail | fail | pass |
| merged cells | merged text is kept | pass | pass | pass | pass | pass | pass | pass |
| hyperlinks | Gecko handbook links to its URL | pass | pass | pass | pass | fail | pass | pass |
| hyperlinks | Heron index links to its URL | pass | pass | pass | pass | fail | pass | pass |
| footnotes | footnote text is present | pass | pass | pass | pass | fail | pass | fail |
| footnotes | body text is present | pass | pass | pass | pass | pass | pass | pass |
| footnotes | body links to the note definition | pass | pass | fail | pass | fail | fail | fail |
| endnotes | endnote text is present | pass | pass | pass | pass | fail | pass | fail |
| endnotes | body text is present | pass | pass | pass | pass | pass | pass | pass |
| endnotes | body links to the note definition | pass | pass | fail | pass | fail | fail | fail |
| header | header text is present | pass | fail | fail | fail | fail | pass | fail |
| footer | footer text is present | pass | fail | fail | fail | fail | pass | fail |
| comments | comment text is present | pass | fail | fail | fail | fail | fail | fail |
| comments | commented text is present | pass | pass | pass | pass | pass | pass | pass |
| image alt text | image carries its alt text | pass | pass | pass | pass | fail | fail | fail |
| text boxes | text box words are present | pass | pass | pass | pass | fail | pass | pass |
| text boxes | surrounding text is present | pass | pass | pass | fail | pass | pass | pass |
| tracked insertions | inserted text is present | pass | pass | pass | pass | fail | pass | pass |
| tracked insertions | unchanged text is present | pass | pass | pass | pass | pass | pass | pass |
| tracked deletions | deleted text is absent | pass | pass | pass | pass | pass | pass | pass |
| fields | field results are kept | pass | fail | fail | fail | fail | pass | pass |
| fields | field instructions do not leak | pass | pass | pass | pass | pass | pass | pass |
| nested table | outer cells keep their place | pass | fail | pass | pass | fail | fail | pass |
| nested table | inner table stays a table inside the outer cell | fail | fail | fail | pass | fail | fail | fail |
| nested table | inner text is kept | pass | pass | fail | pass | fail | pass | pass |
| embedded image kept | the picture itself is saved or inlined | fail | pass | pass | pass | fail | pass | pass |
| embedded image kept | the Markdown shows the picture | fail | pass | pass | pass | fail | fail | pass |
| strikethrough | phrase is struck | pass | fail | pass | pass | fail | fail | pass |
| strikethrough | text kept | pass | pass | pass | pass | pass | pass | pass |
| underline | phrase is underlined | fail | fail | pass | pass | fail | fail | fail |
| underline | text kept | pass | pass | pass | pass | pass | pass | pass |
| superscript | phrase is superscript | pass | fail | fail | pass | fail | fail | fail |
| superscript | text kept | pass | pass | pass | pass | pass | pass | pass |
| subscript | phrase is subscript | pass | fail | fail | pass | fail | fail | fail |
| subscript | text kept | pass | pass | pass | pass | pass | pass | pass |
| small caps | phrase is in small caps | fail | fail | fail | pass | fail | fail | fail |
| small caps | text kept | pass | pass | pass | pass | pass | pass | pass |
| line breaks | both lines are kept | pass | pass | pass | pass | pass | pass | pass |
| line breaks | the lines are separate | pass | pass | fail | pass | fail | fail | pass |
| heading from outline level | outline level 2 is a level 2 heading | pass | fail | fail | fail | fail | fail | fail |
| heading from outline level | body paragraph is not a heading | pass | pass | pass | pass | pass | pass | pass |
| symbol characters | Symbol font alpha is kept | pass | pass | pass | pass | fail | fail | pass |
| symbol characters | Wingdings check mark is kept | pass | pass | pass | pass | fail | fail | fail |
| table header row | first row cells are header cells | pass | fail | pass | pass | fail | fail | pass |
| table header row | body cells sit in their rows | pass | fail | pass | pass | fail | fail | pass |
| list numbering restart | first list counts 1, 2 | pass | pass | pass | pass | fail | pass | pass |
| list numbering restart | second list restarts at 1 | pass | pass | pass | pass | fail | pass | pass |
| list numbering restart | second list counts 2 | pass | pass | pass | pass | fail | pass | pass |
| bookmark link | link points inside the document | pass | pass | pass | pass | fail | fail | fail |
| bookmark link | the target is in the document | pass | pass | fail | pass | fail | fail | fail |

## Caveats

- Pandoc has no in-process loop, so its in-process speed ratio is not shown. Its median is the wall time of whole `pandoc -f docx -t gfm` processes. The whole process column runs every tool the same way, one fresh process that reads the file, converts once, and writes the Markdown to a pipe, and it is the like-for-like column.
- Pandoc's peak memory is the `ru_maxrss` that a small launcher reads from `wait4` after starting it, because pandoc cannot report its own. The launcher is a Python process, and its own peak is a floor under every value it reports.
- The python-docx row is a plain-text reader written for this benchmark. It is a baseline for the cost of parsing the file, not a converter.
- docx2python is used with its own text output, which is plain text.
- markitdown converts DOCX through mammoth for Python internally.
- mammoth.js marks its Markdown output as deprecated and recommends its HTML output.
- The tools keep different things, so output sizes differ.
- Quality checks parse what each tool writes with default options and accept any valid Markdown or HTML for a feature. The one exception is the embedded image feature, which runs each tool with its own documented way of keeping pictures. Tracked changes are scored as accepted, so inserted text must be present and deleted text absent.
