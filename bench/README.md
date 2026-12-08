# Benchmarks

Compares docxleaf with other DOCX to Markdown tools on speed, peak memory, and output quality.

Run it with one command from the repository root.

```sh
python3 bench/run.py
```

It needs Python 3, Node.js with npm, a Rust toolchain, and network access for the first run. It creates `bench/.venv` and `bench/.venv-docling`, installs the Python packages with the hash-checked pins in `bench/constraints.txt` and `bench/constraints-docling.txt`, runs `npm ci`, downloads the pinned pandoc release into `bench/tools`, builds `docxleaf-bench` in release mode, generates the inputs, runs every tool, and writes the tables to `bench/results.md`. The first run installs docling, which pulls several GiB of Python packages, so it takes a few minutes. A full run takes about 40 minutes. `python3 bench/run.py --quality-only` skips speed and memory, runs only the output quality part for every tool, and writes the tables to `bench/work/quality-only.md` and leaves `bench/results.md` alone. `python3 bench/run.py --memory-only` re-measures only the memory cells, the runtime-start table, and the launcher check, and rewrites those and the caveats in `bench/results.md` while keeping the rest.

## Tools

| Tool | What it is | How it runs |
| --- | --- | --- |
| docxleaf | Rust library, built from the checked-out commit | in process |
| mammoth.js | JavaScript library, `convertToMarkdown` | in process |
| markitdown | Python library, DOCX through mammoth for Python | in process |
| pandoc | Haskell binary, `pandoc -f docx -t gfm` | whole process, no loop is possible, and memory through a launcher |
| docx2python | Python library, its own text output | in process |
| docling | Python library, DOCX backend, `export_to_markdown` | in process |
| python-docx | a plain-text reader written for this benchmark | in process |

The python-docx row is not a converter. It walks paragraphs and tables in body order and writes plain text, with `#` headings from Heading styles and tab-separated table rows. It shows what a bare parser costs and what a reader gets before anyone writes conversion code.

## What is measured

- **Speed in process.** Each in-process tool reads the file once, then converts it many times inside one process. The table shows the median and the minimum of those runs. A probe run sets the run count so the loop takes about 2 seconds, with at least 5 runs. Inside each process one untimed conversion runs before the loop, so loading code and warming a JIT are not timed. Pandoc cannot loop inside a process, so its in-process cells read "n/a (whole process only)" and it has no ratio there.
- **Whole process time.** Every tool is run as a fresh process that reads the file, converts it once, and writes the Markdown to a pipe. One untimed run comes first to warm the file cache, then the table shows the median of 10 timed runs. This includes runtime start, library load, reading the file, and one conversion with no warm-up. It is the only speed figure for pandoc, it is measured once and shown everywhere as that single value, and it is the column where every tool is measured the same way, so it carries a ratio against docxleaf for every tool.
- **Peak memory.** Each tool converts the file once in a separate process, and the table shows the median of 7 processes. `bench/results.md` also gives the minimum and maximum, as in "651 (640 to 920)". An in-process tool reports its own peak resident set size. Pandoc cannot, so `bench/spawn.py` starts it as a child and reads the child's `ru_maxrss` from `wait4` once it exits. The launcher is a Python process started with `-S -E`, and its own peak, about 12 MiB, is a floor under every value it reports, because a child that is executed keeps the larger of its own peak and the peak of the process it replaced. A value at the floor is shown as "at most". A process's peak counts the mapped file pages of its executable and libraries, and how many get mapped depends on how those files sit in the page cache: right after a long sequential read of the pandoc binary, the same conversions read 168, 293 and 573 MiB instead of 120, 241 and 523 MiB. So every tool starts every sample from the same page-cache state. Before each sample, self-reported or launched, the files the tool maps are dropped from the page cache with `posix_fadvise` and `DONTNEED`. The set comes from running the tool's command three times on `small.docx` while `/proc/<pid>/maps` is read in a loop, and it holds every file-backed mapping seen, which covers the executable, the interpreter, and the shared libraries such as libpython. The real path of the executable, every `*.so` under the site-packages of the tool's virtual environment, and every `*.node` under `node_modules` are added, because a short probe can miss a module mapped late. The launcher's own interpreter files are dropped too. The set is found once per tool and is the same for every sample. The results include a method check that measures three tools both ways. Two of them agree within 1 MiB and docling differs by about 80 MiB, which is explained below, and pandoc is not among the three because it cannot report its own peak. The same table lists the peak of a process that only starts the runtime and loads the library, and for pandoc that is `pandoc --version`.
- **Output size.** The Markdown the tool wrote, in KiB.

### The docling memory gap

Docling's own peak and the launcher's differ by about 80 MiB on `small.docx`, and this is what was checked, with the same command measured each way.

- The gap is not child processes. `strace -f` on a conversion shows two, `ldconfig -p` and `uname -p`, each started with `vfork` and `exec` during import. `RUSAGE_CHILDREN` in the docling process shows them with 3 ms of user CPU and a peak of 595 MiB, below the process's own 663 MiB. A run that skips interpreter shutdown with `os._exit(0)` reports the same peak through `wait4` as it reports itself, so the children add nothing.
- The gap comes after docling's own report. A normal exit adds about 114 MiB to what `wait4` reads, and the process's resident set grows during interpreter shutdown, after the report is printed. Markitdown does not do this. The cause of the growth was not investigated.
- Threads are not the reason. Docling uses 10 threads at most, and they belong to one process, so they are already in its own peak.
- The launcher value is the peak of the whole process including its shutdown, and the self-reported one stops before it. Both are published.

## Inputs

`bench/generate.py` writes three files into `bench/inputs/` with python-docx, from a fixed seed and fixed timestamps, so the same versions on the same platform produce the same bytes.

- `report.docx` has 300 pages of headings at three levels, paragraphs with bold and italic runs, bulleted and numbered lists, and a 5 x 20 table every fourth page.
- `tables.docx` has 200 tables of 8 x 30 cells.
- `small.docx` has one page with a heading, three paragraphs, a short list, and a small table.

## Output quality

`bench/quality.py` writes one small file per feature into `bench/inputs/quality/`, from a fixed seed and fixed timestamps. python-docx builds what it can, and the footnote, endnote, hyperlink, numbering, text box, tracked change, field, bookmark, symbol, and outline parts are written as XML.

Each tool's output is parsed before it is scored. The parser is markdown-it-py in its CommonMark preset, with tables, strikethrough, footnotes through mdit-py-plugins, and raw HTML on. The checks read the parsed result, the rendered HTML as a tree, and not the text of the output. The tree shows what a Markdown reader shows. A list item indented one space under a bullet is a sibling and not a child, `4.` repeated reads as 4, 5, 6, a heading inside a code fence is code, and `**` with a space inside is not bold. Plain-text tools get the same parse. The python-docx baseline and docx2python write no emphasis, tables, or list syntax, so the parse shows them as paragraphs, and they score what the parse shows.

A feature passes only when every check passes. The matrix shows pass, or fail with the count of checks that passed, and `bench/results.md` lists every check.

- Text checks look for the words in the text of the parsed tree, so Markdown escapes, entities, and emphasis marks do not matter.
- A heading is an `h1` to `h6` element of the right level, from an ATX heading, a setext heading, or an HTML heading, and not inside a code block.
- Bold, italic, strikethrough, underline, superscript, subscript, and small caps are elements or spans whose text is the phrase. Emphasis that does not parse as emphasis, such as `** x **`, does not count.
- A list item is read from the list tree. Its depth comes from real nesting, and its number is the list start plus its place in the list, which is how a reader numbers it, whatever digits the Markdown wrote.
- A table is a table element, from a pipe table or HTML. Cells are read into a grid with spans expanded, and every cell with text must sit in its row and column. A leading row of empty cells, which a pipe table needs when the source table has no header, is skipped. A merged cell may repeat its text, stay blank, or span, and a tool that drops a cell and shifts the rest fails. A nested table must be a table element inside the right outer cell. The header row check needs the first row cells to be header cells.
- A link is an `a` element with the right text and URL. A footnote or endnote needs a link in the body to an element that holds the note text, and a bookmark link needs an in-document target that holds the target text.
- An image is an `img` element with the alt text.
- Line breaks pass when the two lines end up on separate lines, from a hard break or from separate paragraphs. A soft break is one line to a reader and fails.
- Tracked changes are scored as accepted, so inserted text must be present and deleted text absent.
- A field keeps the result Word saved, here page 1 of 1, and does not print its instruction.
- Comments, headers, footers, and text boxes pass when their text is present, because a tool that drops them loses content.
- A cell with blocks passes when one table cell holds the text of both paragraphs and a `ul` or `ol` whose `li` items are the two bullet texts, so a list written after the table, in another cell, or as `-` or bullet characters in the text fails.
- Highlight passes when the phrase is the text of a `mark` element, or of a span whose class is `mark` or contains `highlight`, or whose style names `highlight` or `background`. The `==phrase==` form is not CommonMark and reads as plain text, so it fails.
- An equation passes when TeX math, between `$` or `$$`, in the GitHub forms `` $`...`$ `` and a `math` code fence, in a `math`-class span, or in a `math` element, holds the symbols of the equation, a fraction of `p` over `q`, and `x` to the power `2`. The fraction may be `\frac`, `\dfrac`, `\tfrac`, `\cfrac`, or `{p \over q}`, with braces optional around a single symbol, and the power may use braces or not. A MathML `mfrac` with `p` and `q` and an `msup` with `x` and `2` also pass. Math in a code span or a code block does not count, and neither does a slash fraction, a subscript, or a swapped fraction.
- The symbol check expects the Unicode character for a Symbol font alpha and for a Wingdings check mark.

`python3 bench/quality.py selftest` feeds the checks valid and invalid renderings in several syntaxes, and `run.py` runs it before scoring. Among the invalid ones are the cases a pattern match gets wrong, such as a one-space nested bullet, a heading, list, table, link, or image inside a code fence, an HTML comment, an escaped marker, a link reference with no definition, a note with no link, and a picture that does not decode to the right pixels.

Each tool runs with its default options, with one exception described below, and docxleaf's opt-in picture embedding is that exception. The Markdown each tool wrote for each feature is kept in `bench/work/quality/`.

### Where the features come from

The first 19 features are the ones docxleaf was built for. The rest were added after a review that pointed out the set favored docxleaf, and they come from what other tools advertise. The results table has an origin column, and its totals are split into the first 19 and the added ones. A second review added cell lists and paragraphs, highlight, and equations.

- From the mammoth.js README list of supported features: tables, which led to the nested table; images; bold, italics, underlines, strikethrough, superscript and subscript; links, which led to the bookmark link; lists, which led to numbering restart; and line breaks.
- From the pandoc manual: `--extract-media` for the embedded image, the `--track-changes` option, which the tracked changes and comments features already cover, and the small caps construct. The manual describes the Markdown, HTML, and list and table constructs that the docx reader produces, which is where the nested table, numbering restart, and bookmark link checks come from.
- From the mammoth.js README style map section and the pandoc manual, both of which name highlighting, the highlight feature. The mammoth.js README matches highlighted runs in a style map, and the pandoc manual describes the `mark` extension and the `mark` class.
- From the pandoc manual and the mammoth.js README on tables, the cell lists and paragraphs feature. The pandoc manual says the cells of grid tables may hold arbitrary block elements and the cells of pipe tables cannot, and the mammoth.js README lists tables and lists without saying how they combine.
- From the pandoc manual and ECMA-376, the equations feature. The pandoc manual describes the TeX math forms, such as `tex_math_dollars`, that the output is checked for, and ECMA-376 defines Office Math, `m:oMath` with `m:f` and `m:sSup`. The mammoth.js README lists no equation support.
- From ECMA-376 and Word's behavior, because neither tool names them: a heading set only by an outline level, `w:sym` characters, and a table header row.
- Added features that docxleaf leaves out on purpose are kept and shown. It writes small caps as plain text, because Markdown has no syntax for them, so that feature fails. Underline as `<u>`, a nested table as inline HTML, and an embedded picture with `Options::embed_images(true)` pass.
- The set is still a map and not a ranking. Other tools advertise more than is here, such as style maps in mammoth.js and citations in pandoc, and a feature that cannot be checked objectively from output alone was left out.

### The embedded image invocation

Keeping a picture needs an option in most tools, so the embedded image feature runs each tool in the way its own documentation keeps the picture. Every other feature, and every speed and memory number, uses default options.

| Tool | Invocation for the embedded image feature | What a pass needs |
| --- | --- | --- |
| docxleaf | `Options::default().embed_images(true)`, which the bench binary runs as `convert --embed-images` | the picture decodes to the same pixels |
| mammoth.js | default, which inlines a data URI | the picture decodes to the same pixels |
| markitdown | `keep_data_uris=True` | the same |
| pandoc | `--extract-media=<directory>` | the extracted file has the same pixels, and the Markdown points at it |
| docx2python | `image_folder=<directory>` | the file has the same pixels, but its text has no image syntax |
| docling | `export_to_markdown(image_mode=EMBEDDED)` | the picture decodes to the same pixels |
| python-docx | default, which has no option | |

The picture is a PNG that python-docx embeds unchanged. A tool may re-encode it, so the check compares decoded pixels and not bytes. The feature has two checks. The first needs the picture itself, in a data URI or a file the tool wrote. The second needs the Markdown to show it, with an `img` whose source is a data URI or a file that exists relative to where the tool ran.

## Pinned versions

- mammoth.js in `package.json` and `package-lock.json`.
- markitdown with the `docx` extra, python-docx, docx2python, markdown-it-py, and mdit-py-plugins in `requirements.txt`.
- docling in `requirements-docling.txt`, installed into its own virtual environment.
- Every installed Python package, dependencies included, at an exact version with SHA-256 hashes of its files in `bench/constraints.txt` and `bench/constraints-docling.txt`, which pip enforces when `run.py` installs. They were written from `pip freeze` in each environment and hashed with `uv pip compile --generate-hashes --no-deps` for Linux x86_64 and Python 3.13, and the hashes cover every wheel of each version, torch included. On another platform or Python version `run.py` installs from the requirements files alone and the results say the packages were not hash-checked.
- pandoc as a release binary, downloaded and checked against a SHA-256 in `run.py`. On a platform without that binary the script uses the pandoc on the path and records its version.
- docxleaf at the checked-out commit, and the Rust toolchain pinned by `mise.toml`.

`bench/results.md` records the version of every tool in the run that wrote it.

## Caveats

- Process start is not in the in-process speed column. Node and Python pay for loading their libraries once per process, and the Rust binary pays almost nothing. The whole process column and the baseline table show that cost.
- Pandoc is timed per process, so its speed cannot be compared with the in-process medians of the others, and the tables say so instead of showing a ratio. It has one speed figure, the whole process median of 10 runs, and the whole process column is where every tool runs the same way.
- Pandoc's peak memory comes from a Python launcher, and the launcher's own peak is a floor under every value it reports.
- Docling's launcher peak is about 80 MiB above its own report, because its resident set grows during interpreter shutdown. See the section on the docling memory gap.
- markitdown converts DOCX through mammoth for Python internally, so its numbers include its own layer on top of that.
- mammoth.js marks its Markdown output as deprecated and recommends its HTML output. The benchmark uses Markdown because that is what the other tools produce, and several mammoth.js features, such as strikethrough, are only in its HTML output.
- docling is built for PDFs and images, and its DOCX backend does not use the layout models, so it downloads none. This was checked by running a conversion with `HF_HUB_OFFLINE=1` and an empty Hugging Face home, which succeeds without opening any network connection, so there is no model revision to pin. It still imports a large machine learning stack, which shows in its memory.
- docling writes heading level n as level n + 1, because a single `#` is kept for the document title, so its heading checks fail on level alone.
- docx2python has no Markdown output by default, so it is scored on its text, which has no heading, table, or emphasis syntax. It has an HTML option that this benchmark does not use.
- The tools keep different things, so output sizes differ, and the quality matrix is the place to compare what each keeps.
- The parse is the rule. A tool that writes something a person would read correctly but that CommonMark does not parse that way fails the check, such as a one-space nested bullet or a soft line break.
- The quality set was started by the docxleaf authors, who also wrote the reader, and it is small and made for this benchmark. The added features reduce that tilt and do not remove it, and the set shows which features a tool handles, not how it does on any other collection of files.
- On Linux each in-process tool reports its own peak from `VmHWM` in `/proc/self/status`. Elsewhere the script falls back to `ru_maxrss` from `os.wait4`, which also counts memory the child held from the script before it started the tool.
- Results depend on the machine and are not comparable across machines. `bench/results.md` records the machine, the date, and the tool versions of the run that wrote it.
