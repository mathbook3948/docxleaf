# Benchmarks

Decides how docxleaf is compared with other DOCX to Markdown tools on speed, memory, and output quality.

## Background

Readers ask how docxleaf compares with the tools they already use, and a number or a verdict is only fair when anyone can rerun it and see what was scored.

## Decisions

- Benchmarks compare docxleaf with mammoth.js, markitdown, pandoc, docx2python, and docling, plus a python-docx plain-text reader that is labelled a baseline and not a converter.
- Every tool is pinned, and one command builds, runs, and prints everything.
- Python packages are installed from pins that carry file hashes and cover every dependency.
- Docling downloads no model for DOCX, and no model revision is pinned.
- Inputs for speed and memory are generated from a fixed seed.
- Speed is the in-process median of repeated conversions after a warm-up, and process start is left out.
- Pandoc has no in-process loop, and its in-process speed cells read n/a with no ratio.
- Pandoc has one speed figure, its whole-process median, and that same value is reported everywhere.
- Whole-process time runs every tool the same way, and it is the only speed column that compares pandoc with the others.
- Memory is the peak resident set size of a separate process that converts the file once, next to the peak of a process that only starts the runtime.
- A tool reports its own peak memory, and pandoc's peak is read by a small launcher from the exit status of its child process.
- A launcher floor and a method check against self-reported peaks are published beside the pandoc numbers.
- A difference between a self-reported peak and a launcher peak is published with the cause that was verified.
- Quality is scored on a generated set of small files, one per feature, each with known ground truth.
- Every tool's output is parsed with markdown-it-py before any check runs, and the checks read the parsed tree and not the text.
- Plain-text tools are parsed the same way and score what the parse shows.
- A check accepts every valid Markdown or HTML form of a feature, and it rejects what a parser reads differently.
- The checks pass a self-test of valid and invalid renderings before any tool is scored, and the invalid ones include the cases a pattern match gets wrong.
- Cells that hold paragraphs and lists, highlighted text, and equations are scored as features.
- The feature set draws on docxleaf's own list, the mammoth.js README feature list, the pandoc manual, and ECMA-376.
- Each feature records the list it came from, and the results split their totals by origin.
- A feature that docxleaf leaves out on purpose stays in the set and is reported as a failure.
- The embedded image feature runs each tool with its own documented way of keeping pictures, docxleaf included with `Options::embed_images(true)`, and every other feature uses default options.
- Tracked changes count as accepted.
- A feature passes only when all its checks pass, and the full check list is published beside the matrix.
- A tool that fails a check is reported as failing, including docxleaf.
- The README presents the quality matrix as a map and not a ranking.
- A tool that cannot be installed or run is skipped, and the reason is recorded in the results.
- A quality-only run is available and writes outside the results file.
- Results live in `bench/results.md` and the README, and a person regenerates them by hand.

## Open

None
