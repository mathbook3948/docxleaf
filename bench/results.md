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

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 4.4 | 1.0 x (baseline) | 4.2 | 408 | 6 | 3.6 | 1.4 |
| mammoth.js | 1.13.1 | in process | 33.7 | 7.6 x slower | 30.6 | 38 | 148 | 76.7 | 1.3 |
| markitdown | 0.1.10 | in process | 113.4 | 25.6 x slower | 91.3 | 16 | 417 | 107.7 | 1.4 |
| pandoc | 3.8.2 | whole process | 88.6 | 20.0 x slower | 68.0 | 25 | 82 | 125.1 | 1.5 |
| python-docx | 1.2.0 | in process | 7.6 | 1.7 x slower | 7.2 | 218 | 100 | 32.4 | 1.3 |
| docx2python | 3.7.2 | in process | 4.5 | 1.0 x slower | 4.1 | 452 | 70 | 24.3 | 1.3 |
| docling | 2.156.0 | in process | 16.8 | 3.8 x slower | 15.1 | 116 | 2794 | 907.8 | 1.5 |

## report.docx (189 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 41.6 | 1.0 x (baseline) | 40.7 | 49 | 46 | 11.5 | 588.8 |
| mammoth.js | 1.13.1 | in process | 353.2 | 8.5 x slower | 314.9 | 6 | 580 | 240.8 | 577.2 |
| markitdown | 0.1.10 | in process | 2786.2 | 66.9 x slower | 2656.1 | 5 | 3174 | 173.0 | 583.4 |
| pandoc | 3.8.2 | whole process | 1812.7 | 43.5 x slower | 1559.3 | 5 | 1539 | 250.1 | 584.3 |
| python-docx | 1.2.0 | in process | 1298.4 | 31.2 x slower | 1290.1 | 5 | 1427 | 50.8 | 553.3 |
| docx2python | 3.7.2 | in process | 1755.7 | 42.2 x slower | 1735.4 | 5 | 1947 | 77.1 | 559.1 |
| docling | 2.156.0 | in process | 3175.0 | 76.2 x slower | 3038.1 | 5 | 6343 | 969.1 | 654.8 |

## tables.docx (253 KiB)

| Tool | Version | Timing | Median ms | Speed vs docxleaf | Min ms | Runs | Whole process ms | Peak RSS MiB | Output KiB |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docxleaf | 0.0.1 | in process | 126.6 | 1.0 x (baseline) | 124.6 | 16 | 145 | 38.5 | 786.2 |
| mammoth.js | 1.13.1 | in process | 1421.8 | 11.2 x slower | 1305.9 | 5 | 1851 | 648.5 | 717.8 |
| markitdown | 0.1.10 | in process | 12577.4 | 99.3 x slower | 11829.9 | 5 | 13576 | 391.5 | 791.3 |
| pandoc | 3.8.2 | whole process | 4698.1 | 37.1 x slower | 4091.2 | 5 | 4315 | 531.7 | 784.6 |
| python-docx | 1.2.0 | in process | 1734.7 | 13.7 x slower | 1702.2 | 5 | 1878 | 103.0 | 676.6 |
| docx2python | 3.7.2 | in process | 8378.9 | 66.2 x slower | 8287.5 | 5 | 8683 | 246.0 | 717.6 |
| docling | 2.156.0 | in process | 6793.5 | 53.7 x slower | 6467.8 | 5 | 9794 | 1041.1 | 1238.1 |

## Runtime start without converting

Peak RSS of a process that starts the runtime and loads the library, then exits. For pandoc it is `pandoc --version`.

| Tool | Peak RSS MiB |
| --- | ---: |
| docxleaf | 2.2 |
| mammoth.js | 47.4 |
| markitdown | 91.5 |
| pandoc | 10.1 |
| python-docx | 26.5 |
| docx2python | 23.1 |
| docling | 902.1 |

## Output quality

Pass means every check for the feature passed on that tool's Markdown. A fail with a count shows how many of the feature's checks passed.

| Feature | docxleaf | mammoth.js | markitdown | pandoc | python-docx | docx2python | docling |
| --- | --- | --- | --- | --- | --- | --- | --- |
| headings 1 to 6 | pass | pass | pass | pass | pass | fail | fail (1/6) |
| bold | pass | pass | pass | pass | fail (1/2) | fail (1/2) | pass |
| italic | pass | pass | pass | pass | fail (1/2) | fail (1/2) | pass |
| nested bullets | pass | pass | pass | pass | fail | fail | pass |
| nested numbers | pass | pass | pass | pass | fail | pass | fail (1/3) |
| numbered list start | pass | fail | fail | pass | fail | pass | pass |
| simple table | pass | fail | fail | pass | fail | fail | pass |
| merged cells | pass | fail (1/2) | fail (1/2) | pass | fail (1/2) | fail (1/2) | pass |
| hyperlinks | pass | pass | pass | pass | fail | pass | pass |
| footnotes | pass | pass | pass | pass | fail (1/2) | pass | fail (1/2) |
| endnotes | pass | pass | pass | pass | fail (1/2) | pass | fail (1/2) |
| header | pass | fail | fail | fail | fail | pass | fail |
| footer | pass | fail | fail | fail | fail | pass | fail |
| comments | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) |
| image alt text | pass | pass | pass | pass | fail | fail | fail |
| text boxes | pass | pass | pass | fail (1/2) | fail (1/2) | pass | pass |
| tracked insertions | pass | pass | pass | pass | fail (1/2) | pass | pass |
| tracked deletions | pass | pass | pass | pass | pass | pass | pass |
| fields | pass | fail (1/2) | fail (1/2) | fail (1/2) | fail (1/2) | pass | pass |
| **Features passed** | **19 of 19** | **12 of 19** | **12 of 19** | **14 of 19** | **2 of 19** | **11 of 19** | **11 of 19** |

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
| simple table | cells sit in their rows and columns | pass | fail | fail | pass | fail | fail | pass |
| merged cells | other cells keep their grid columns | pass | fail | fail | pass | fail | fail | pass |
| merged cells | merged text is kept | pass | pass | pass | pass | pass | pass | pass |
| hyperlinks | Gecko handbook links to its URL | pass | pass | pass | pass | fail | pass | pass |
| hyperlinks | Heron index links to its URL | pass | pass | pass | pass | fail | pass | pass |
| footnotes | footnote text is present | pass | pass | pass | pass | fail | pass | fail |
| footnotes | body text is present | pass | pass | pass | pass | pass | pass | pass |
| endnotes | endnote text is present | pass | pass | pass | pass | fail | pass | fail |
| endnotes | body text is present | pass | pass | pass | pass | pass | pass | pass |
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

## Caveats

- Pandoc has no in-process loop, so its speed is whole-process wall time of `pandoc -f docx -t gfm`, with process start, file read, and output write included. Every table also lists whole-process time for the other tools, one conversion per fresh process.
- Pandoc's peak memory is the largest `VmHWM` read from `/proc` while the process runs, sampled as fast as possible, because it cannot report its own.
- The python-docx row is a plain-text reader written for this benchmark. It is a baseline for the cost of parsing the file, not a converter.
- docx2python is used with its own text output, which is plain text.
- markitdown converts DOCX through mammoth for Python internally.
- mammoth.js marks its Markdown output as deprecated and recommends its HTML output.
- The tools keep different things, so output sizes differ.
- Quality checks score what each tool writes by default and accept any valid Markdown for a feature. Tracked changes are scored as accepted, so inserted text must be present and deleted text absent.
