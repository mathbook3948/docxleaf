# Benchmark results

- Date: 2026-12-08
- CPU: Intel(R) Xeon(R) Processor @ 2.30GHz
- Cores: 4
- OS: Linux 6.18.44-fc-v1362 (x86_64)
- rustc: rustc 1.100.0 (0ef1bc386 2026-11-09)
- node: v22.23.5
- python: 3.13.18
- python packages: installed with the hash-checked pins in `bench/constraints.txt` and `bench/constraints-docling.txt`
- docling models: none. The DOCX backend loads no model, and a conversion with `HF_HUB_OFFLINE=1` and an empty Hugging Face home succeeds without opening a network connection, so there is no model revision to record

The speed and memory tables and the quality matrix below were written by the run before two changes, the single whole process figure for pandoc and the three added features, and the next full run replaces them. The method text and caveats are current.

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
| docxleaf | 0.0.1 | in process | 4.4 | 1.0 x (baseline) | 4.2 | 434 | 6 | 1.0 x (baseline) | 3.7 | 1.4 |
| mammoth.js | 1.13.1 | in process | 33.1 | 7.5 x slower | 30.8 | 35 | 140 | 23.0 x slower | 76.5 | 1.3 |
| markitdown | 0.1.10 | in process | 111.4 | 25.2 x slower | 95.1 | 16 | 432 | 70.9 x slower | 107.7 | 1.4 |
| pandoc | 3.8.2 | whole process | 111.3 | n/a (whole process only) | 92.7 | 21 | 111 | 18.2 x slower | 118.4 | 1.5 |
| python-docx | 1.2.0 | in process | 8.0 | 1.8 x slower | 7.6 | 213 | 108 | 17.8 x slower | 32.2 | 1.3 |
| docx2python | 3.7.2 | in process | 4.4 | 1.0 x faster | 4.0 | 456 | 68 | 11.2 x slower | 24.2 | 1.3 |
| docling | 2.156.0 | in process | 16.9 | 3.8 x slower | 16.2 | 115 | 3568 | 585.7 x slower | 662.9 | 1.5 |

## report.docx (189 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 44.2 | 1.0 x (baseline) | 41.2 | 48 | 48 | 1.0 x (baseline) | 11.5 | 588.8 |
| mammoth.js | 1.13.1 | in process | 449.4 | 10.2 x slower | 441.1 | 5 | 597 | 12.4 x slower | 242.5 | 577.2 |
| markitdown | 0.1.10 | in process | 2868.7 | 64.9 x slower | 2803.3 | 5 | 3361 | 69.8 x slower | 173.0 | 583.4 |
| pandoc | 3.8.2 | whole process | 1662.0 | n/a (whole process only) | 1583.7 | 5 | 1786 | 37.1 x slower | 243.5 | 584.3 |
| python-docx | 1.2.0 | in process | 1304.9 | 29.5 x slower | 1282.8 | 5 | 1458 | 30.3 x slower | 50.7 | 553.3 |
| docx2python | 3.7.2 | in process | 1824.6 | 41.3 x slower | 1788.0 | 5 | 1860 | 38.6 x slower | 77.2 | 559.1 |
| docling | 2.156.0 | in process | 3488.5 | 79.0 x slower | 3271.0 | 5 | 6675 | 138.6 x slower | 724.1 | 654.8 |

## tables.docx (253 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 129.9 | 1.0 x (baseline) | 127.0 | 15 | 149 | 1.0 x (baseline) | 38.5 | 786.2 |
| mammoth.js | 1.13.1 | in process | 1551.6 | 11.9 x slower | 1406.2 | 5 | 1712 | 11.5 x slower | 651.0 | 717.8 |
| markitdown | 0.1.10 | in process | 14150.8 | 108.9 x slower | 13414.2 | 5 | 14978 | 100.7 x slower | 391.5 | 791.3 |
| pandoc | 3.8.2 | whole process | 4970.3 | n/a (whole process only) | 4561.5 | 5 | 4227 | 28.4 x slower | 525.1 | 784.6 |
| python-docx | 1.2.0 | in process | 1775.3 | 13.7 x slower | 1729.5 | 5 | 1952 | 13.1 x slower | 103.1 | 676.6 |
| docx2python | 3.7.2 | in process | 9634.7 | 74.2 x slower | 8969.6 | 5 | 10106 | 67.9 x slower | 245.9 | 717.6 |
| docling | 2.156.0 | in process | 7417.8 | 57.1 x slower | 6919.2 | 5 | 10456 | 70.3 x slower | 796.2 | 1238.1 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits. For pandoc it is `pandoc --version`. A value marked `at most` is at the launcher floor, so the real peak is that or lower.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 |
| mammoth.js | 47.4 |
| markitdown | 91.6 |
| pandoc | at most 12.1 |
| python-docx | 26.3 |
| docx2python | 23.1 |
| docling | 657.2 |

## Pandoc memory method check

Pandoc cannot report its own peak, so its memory comes from a small launcher, `bench/spawn.py`, that starts the process and reads the child's `ru_maxrss` from `wait4`. Every other tool reports its own `VmHWM`. To check the launcher, each tool below is measured both ways on `small.docx`, and the two should agree once the launcher floor is allowed for.

The launcher floor, the peak it reports for `true`, is 12.1 MiB.

Docling differs by about 110 MiB. Its own peak is read just before it exits, and the launcher's value is higher because the process's resident set grows during interpreter shutdown, after the report. Checked on `small.docx`, with the same command each way. A run that ends with `os._exit(0)`, which skips shutdown, reports the same peak through `wait4` as it reports itself, and a normal exit adds about 114 MiB. Docling does start child processes, but they do not explain the gap. `strace -f` shows two, `ldconfig -p` and `uname -p`, both started with `vfork` and `exec` during import, with 3 ms of user CPU between them, and a run that skips shutdown shows them adding nothing. It uses 10 threads at most, which belong to the one process and are already in its own peak. The cause of the growth at shutdown was not investigated. The launcher value includes that growth, and the self-reported one does not.

| Tool | Self-reported MiB | Through the launcher MiB |
| --- | ---: | ---: |
| mammoth.js | 76.8 | 76.2 |
| markitdown | 107.7 | 107.5 |
| docling | 663.0 | 774.4 |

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
| nested table | mammoth.js README, pandoc manual | pass | fail (1/3) | fail (1/3) | pass | fail | fail (1/3) | fail (2/3) |
| embedded image kept | mammoth.js README, pandoc manual | pass | pass | pass | pass | fail | fail (1/2) | pass |
| strikethrough | mammoth.js README | pass | fail (1/2) | pass | pass | fail (1/2) | fail (1/2) | pass |
| underline | mammoth.js README | pass | fail (1/2) | pass | pass | fail (1/2) | fail (1/2) | fail (1/2) |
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
| **Other tools' lists and the specification** | | **12 of 13** | **5 of 13** | **6 of 13** | **12 of 13** | **0 of 13** | **1 of 13** | **5 of 13** |
| **All features** | | **31 of 32** | **17 of 32** | **17 of 32** | **26 of 32** | **2 of 32** | **10 of 32** | **16 of 32** |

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
| nested table | inner table stays a table inside the outer cell | pass | fail | fail | pass | fail | fail | fail |
| nested table | inner text is kept | pass | pass | fail | pass | fail | pass | pass |
| embedded image kept | the picture itself is saved or inlined | pass | pass | pass | pass | fail | pass | pass |
| embedded image kept | the Markdown shows the picture | pass | pass | pass | pass | fail | fail | pass |
| strikethrough | phrase is struck | pass | fail | pass | pass | fail | fail | pass |
| strikethrough | text kept | pass | pass | pass | pass | pass | pass | pass |
| underline | phrase is underlined | pass | fail | pass | pass | fail | fail | fail |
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

- Pandoc has no in-process loop, so its in-process cells are not shown. Its one speed figure is the whole process median of 10 runs after one untimed run. The whole process column runs every tool the same way, one fresh process that reads the file, converts once, and writes the Markdown to a pipe, and it is the like-for-like column.
- Pandoc's peak memory is the `ru_maxrss` that a small launcher reads from `wait4` after starting it, because pandoc cannot report its own. The launcher is a Python process, and its own peak is a floor under every value it reports.
- Docling's launcher peak is about 110 MiB above its own report, because its resident set grows during interpreter shutdown. See the method check above.
- The python-docx row is a plain-text reader written for this benchmark. It is a baseline for the cost of parsing the file, not a converter.
- docx2python is used with its own text output, which is plain text.
- markitdown converts DOCX through mammoth for Python internally.
- mammoth.js marks its Markdown output as deprecated and recommends its HTML output.
- The tools keep different things, so output sizes differ.
- Quality checks parse what each tool writes with default options and accept any valid Markdown or HTML for a feature. The one exception is the embedded image feature, which runs each tool with its own documented way of keeping pictures. Tracked changes are scored as accepted, so inserted text must be present and deleted text absent.

