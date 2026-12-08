# Benchmarks

Compares docxleaf with [mammoth.js](https://github.com/mwilliamson/mammoth.js) and [markitdown](https://github.com/microsoft/markitdown) on speed and peak memory, converting DOCX to Markdown.

Run it with one command from the repository root.

```sh
python3 bench/run.py
```

It needs Python 3, Node.js with npm, and a Rust toolchain. It creates `bench/.venv`, runs `npm ci`, builds `docxleaf-bench` in release mode, generates the inputs, runs every tool, prints Markdown tables, and writes them to `bench/results.md`.

## What is measured

- **Speed.** Each tool reads the file once, then converts it many times inside one process. The table shows the median and the minimum of those runs. One untimed run of the whole process warms the file cache first, and a probe run sets the run count so the loop takes about 2 seconds, with at least 5 runs. Inside each process one untimed conversion runs before the loop, so loading code and warming a JIT are not timed.
- **Peak memory.** Each tool converts the file once in a separate process. The process reports its own peak resident set size, and the table shows the median of 3 processes. The same table lists the peak of a process that only starts the runtime and loads the library.
- **Output size.** The Markdown the tool wrote, in KiB.

## Inputs

`bench/generate.py` writes three files into `bench/inputs/` with python-docx, from a fixed seed and fixed timestamps, so the same versions on the same platform produce the same bytes.

- `report.docx` has 300 pages of headings at three levels, paragraphs with bold and italic runs, bulleted and numbered lists, and a 5 x 20 table every fourth page.
- `tables.docx` has 200 tables of 8 x 30 cells.
- `small.docx` has one page with a heading, three paragraphs, a short list, and a small table.

## Pinned versions

- mammoth.js 1.13.1, in `package.json` and `package-lock.json`.
- markitdown 0.1.10 with the `docx` extra, and python-docx 1.2.0, in `requirements.txt`.
- docxleaf at the checked-out commit, and the Rust toolchain pinned by `mise.toml`.

## Caveats

- Process start is not in the speed column. Node and Python pay for loading their libraries once per process, and the Rust binary pays almost nothing. The baseline table shows the cost in memory only.
- markitdown converts DOCX through mammoth for Python internally, so its numbers include its own layer on top of that.
- mammoth.js marks its Markdown output as deprecated and recommends its HTML output. The benchmark uses Markdown because that is what the other tools produce.
- The tools keep different things. Tables, lists, headings, and emphasis come out differently, so the output sizes differ. This compares cost, not quality.
- On Linux each process reports its own peak from `VmHWM` in `/proc/self/status`. Elsewhere the script falls back to `ru_maxrss` from `os.wait4`, which also counts memory the child held from the script before it started the tool.
- Results depend on the machine and are not comparable across machines. `bench/results.md` records the machine, the date, and the tool versions of the run that wrote it.
