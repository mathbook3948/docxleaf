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

Tool versions:

- docxleaf 0.0.1, and for the quality tables the commit that adds small caps, scored with `--quality-only` after the full run. Only docxleaf's small caps result changed.
- mammoth.js 1.13.1
- markitdown 0.1.10
- pandoc 3.8.2
- python-docx 1.2.0 (plain-text baseline written for this benchmark, not a converter)
- docx2python 3.7.2
- docling 2.156.0

## small.docx (36 KiB)

| Tool | Version | In-process median ms | Speed vs docxleaf | Min ms | Runs | Whole process median ms (10 runs) | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 4.4 | 1.0 x (baseline) | 4.2 | 419 | 6 | 1.0 x (baseline) | 3.5 (3.4 to 3.6) | 1.4 |
| mammoth.js | 1.13.1 | 36.5 | 8.3 x slower | 33.0 | 35 | 157 | 24.4 x slower | 75.6 (74.9 to 76.1) | 1.3 |
| markitdown | 0.1.10 | 121.0 | 27.5 x slower | 98.1 | 16 | 421 | 65.5 x slower | 106.8 (106.7 to 106.8) | 1.4 |
| pandoc | 3.8.2 | n/a (whole process only) | n/a (whole process only) | n/a | n/a | 93 | 14.5 x slower | 119.9 (115.8 to 120.0) | 1.5 |
| python-docx | 1.2.0 | 7.5 | 1.7 x slower | 7.1 | 216 | 90 | 14.0 x slower | 31.8 (31.7 to 31.9) | 1.3 |
| docx2python | 3.7.2 | 4.4 | 1.0 x slower | 4.1 | 456 | 63 | 9.9 x slower | 23.7 (23.6 to 23.8) | 1.3 |
| docling | 2.156.0 | 17.7 | 4.0 x slower | 16.5 | 114 | 3443 | 535.5 x slower | 652.9 (652.8 to 653.0) | 1.5 |

## report.docx (189 KiB)

| Tool | Version | In-process median ms | Speed vs docxleaf | Min ms | Runs | Whole process median ms (10 runs) | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 42.5 | 1.0 x (baseline) | 40.7 | 48 | 50 | 1.0 x (baseline) | 11.5 (11.4 to 11.5) | 588.8 |
| mammoth.js | 1.13.1 | 504.6 | 11.9 x slower | 466.9 | 5 | 664 | 13.3 x slower | 241.6 (221.6 to 286.1) | 577.2 |
| markitdown | 0.1.10 | 2934.6 | 69.0 x slower | 2857.5 | 5 | 3614 | 72.3 x slower | 172.0 (171.8 to 172.1) | 583.4 |
| pandoc | 3.8.2 | n/a (whole process only) | n/a (whole process only) | n/a | n/a | 1816 | 36.3 x slower | 240.9 (240.0 to 241.1) | 584.3 |
| python-docx | 1.2.0 | 1335.7 | 31.4 x slower | 1301.3 | 5 | 1437 | 28.7 x slower | 50.2 (50.1 to 50.3) | 553.3 |
| docx2python | 3.7.2 | 1928.9 | 45.4 x slower | 1831.2 | 5 | 1975 | 39.5 x slower | 76.6 (76.6 to 76.7) | 559.1 |
| docling | 2.156.0 | 3530.7 | 83.0 x slower | 3108.7 | 5 | 6783 | 135.6 x slower | 714.5 (714.1 to 714.6) | 654.8 |

## tables.docx (253 KiB)

| Tool | Version | In-process median ms | Speed vs docxleaf | Min ms | Runs | Whole process median ms (10 runs) | Whole process vs docxleaf | Peak RSS MiB | Output KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | 132.2 | 1.0 x (baseline) | 130.2 | 15 | 152 | 1.0 x (baseline) | 38.4 (38.4 to 38.5) | 786.2 |
| mammoth.js | 1.13.1 | 2161.2 | 16.3 x slower | 1958.0 | 5 | 2067 | 13.6 x slower | 652.6 (500.7 to 916.3) | 717.8 |
| markitdown | 0.1.10 | 13889.8 | 105.0 x slower | 13329.0 | 5 | 14970 | 98.6 x slower | 390.5 (390.3 to 390.6) | 791.3 |
| pandoc | 3.8.2 | n/a (whole process only) | n/a (whole process only) | n/a | n/a | 4807 | 31.7 x slower | 522.8 (522.7 to 522.8) | 784.6 |
| python-docx | 1.2.0 | 1741.4 | 13.2 x slower | 1725.3 | 5 | 1882 | 12.4 x slower | 102.6 (102.5 to 102.7) | 676.6 |
| docx2python | 3.7.2 | 9914.6 | 75.0 x slower | 9325.6 | 5 | 9792 | 64.5 x slower | 245.5 (245.4 to 245.6) | 717.6 |
| docling | 2.156.0 | 6941.7 | 52.5 x slower | 6766.9 | 5 | 10298 | 67.9 x slower | 786.3 (786.2 to 786.3) | 1238.1 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits. For pandoc it is `pandoc --version`. A value marked `at most` is at the launcher floor, so the real peak is that or lower.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 (2.1 to 2.2) |
| mammoth.js | 46.1 (46.1 to 46.6) |
| markitdown | 90.3 (90.2 to 90.5) |
| pandoc | at most 12.1 |
| python-docx | 25.8 (25.8 to 25.9) |
| docx2python | 22.5 (22.5 to 22.6) |
| docling | 647.0 (646.9 to 647.1) |

## Pandoc memory method check

Pandoc cannot report its own peak, so its memory comes from a small launcher, `bench/spawn.py`, that starts the process and reads the child's `ru_maxrss` from `wait4`. Every other tool reports its own `VmHWM`. To check the launcher, each tool below is measured both ways on `small.docx`, and the two should agree once the launcher floor is allowed for.

The launcher floor, the peak it reports for `true`, is 12.1 MiB.

Docling differs by about 80 MiB. Its own peak is read just before it exits, and the launcher's value is higher because the process's resident set grows during interpreter shutdown, after the report. Checked on `small.docx`, with the same command each way. A run that ends with `os._exit(0)`, which skips shutdown, reports the same peak through `wait4` as it reports itself, and a normal exit adds the gap. Docling does start child processes, but they do not explain the gap. `strace -f` shows two, `ldconfig -p` and `uname -p`, both started with `vfork` and `exec` during import, with 3 ms of user CPU between them, and a run that skips shutdown shows them adding nothing. It uses 10 threads at most, which belong to the one process and are already in its own peak. The cause of the growth at shutdown was not investigated. The launcher value includes that growth, and the self-reported one does not.

| Tool | Self-reported MiB | Through the launcher MiB |
| --- | ---: | ---: |
| mammoth.js | 75.6 (75.0 to 76.2) | 75.9 (75.3 to 76.5) |
| markitdown | 106.7 (106.7 to 106.8) | 106.3 (106.2 to 106.4) |
| docling | 652.9 (652.8 to 653.0) | 732.2 (732.2 to 732.5) |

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
| small caps | pandoc manual | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | fail (1/2) |
| line breaks | mammoth.js README | pass | pass | fail (1/2) | pass | fail (1/2) | fail (1/2) | pass |
| heading from outline level | ECMA-376 | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) |
| symbol characters | ECMA-376 | pass | pass | pass | pass | fail | fail | fail (1/2) |
| table header row | ECMA-376 | pass | fail | pass | pass | fail | fail | pass |
| list numbering restart | mammoth.js README, pandoc manual | pass | pass | pass | pass | fail | pass | pass |
| bookmark link | mammoth.js README, pandoc manual | pass | pass | fail (1/2) | pass | fail | fail | fail |
| cell lists and paragraphs | mammoth.js README, pandoc manual | pass | fail | fail (2/3) | pass | fail | fail | fail (2/3) |
| highlight | mammoth.js README, pandoc manual | pass | fail | fail | pass | fail | fail | fail |
| equations | pandoc manual, ECMA-376 | pass | fail | fail | pass | fail | fail | pass |
| **Docxleaf's own list** | | **19 of 19** | **12 of 19** | **11 of 19** | **14 of 19** | **2 of 19** | **9 of 19** | **11 of 19** |
| **Other tools' lists and the specification** | | **16 of 16** | **5 of 16** | **6 of 16** | **15 of 16** | **0 of 16** | **1 of 16** | **6 of 16** |
| **All features** | | **35 of 35** | **17 of 35** | **17 of 35** | **29 of 35** | **2 of 35** | **10 of 35** | **17 of 35** |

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
| small caps | phrase is in small caps | pass | fail | fail | pass | fail | fail | fail |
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
| cell lists and paragraphs | table cells stay in place | pass | fail | pass | pass | fail | fail | pass |
| cell lists and paragraphs | the cell keeps both paragraphs | pass | fail | pass | pass | fail | fail | pass |
| cell lists and paragraphs | the cell holds a real list of both items | pass | fail | fail | pass | fail | fail | fail |
| highlight | phrase is marked as highlighted | pass | fail | fail | pass | fail | fail | fail |
| equations | the equation is written as math | pass | fail | fail | pass | fail | fail | pass |
| equations | the fraction has p over q | pass | fail | fail | pass | fail | fail | pass |
| equations | the power is x to the 2 | pass | fail | fail | pass | fail | fail | pass |

## Caveats

- Pandoc has no in-process loop, so its in-process cells are not shown. Its one speed figure is the whole process median of 10 runs after one untimed run. The whole process column runs every tool the same way, one fresh process that reads the file, converts once, and writes the Markdown to a pipe, and it is the like-for-like column.
- Pandoc's peak memory is the `ru_maxrss` that a small launcher reads from `wait4` after starting it, because pandoc cannot report its own. The launcher is a Python process, and its own peak is a floor under every value it reports.
- A process's peak counts the mapped pages of its executable and libraries, and how many are mapped depends on how those files sit in the page cache: right after a long sequential read, pandoc's 160 MiB binary reads about 50 MiB higher on every input. Every tool therefore starts from the same page-cache state. Before every memory sample the files the tool maps are dropped from the page cache: its executable and interpreter, its shared libraries, and the extension modules in its site-packages or node_modules. The set comes from reading `/proc/<pid>/maps` while the tool runs a probe conversion.
- Memory is the median of 7 processes, and the range beside it is the minimum and maximum of those processes.
- Docling's launcher peak is about 80 MiB above its own report, because its resident set grows during interpreter shutdown. See the method check above.
- The python-docx row is a plain-text reader written for this benchmark. It is a baseline for the cost of parsing the file, not a converter.
- docx2python is used with its own text output, which is plain text.
- markitdown converts DOCX through mammoth for Python internally.
- mammoth.js marks its Markdown output as deprecated and recommends its HTML output.
- The tools keep different things, so output sizes differ.
- Quality checks parse what each tool writes with default options and accept any valid Markdown or HTML for a feature. The one exception is the embedded image feature, which runs each tool with its own documented way of keeping pictures. Tracked changes are scored as accepted, so inserted text must be present and deleted text absent.

