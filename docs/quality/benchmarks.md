# Benchmarks

Decides how docxleaf is compared with other DOCX to Markdown tools on speed, memory, and output quality.

## Background

Readers ask how docxleaf compares with the tools they already use, and a number or a verdict is only fair when anyone can rerun it and see what was scored.

## Decisions

- Benchmarks compare docxleaf with mammoth.js, markitdown, pandoc, docx2python, and docling, plus a python-docx plain-text reader that is labelled a baseline and not a converter.
- Every tool is pinned, and one command builds, runs, and prints everything.
- Inputs for speed and memory are generated from a fixed seed.
- Speed is the in-process median of repeated conversions after a warm-up, and process start is left out.
- Pandoc is timed per process, and every table also lists whole-process time for the other tools.
- Memory is the peak resident set size of a separate process that converts the file once, next to the peak of a process that only starts the runtime.
- A tool reports its own peak memory, and pandoc's peak is sampled from the process table.
- Quality is scored on a generated set of small files, one per feature, each with known ground truth.
- A check accepts every valid Markdown form of a feature, so no tool is held to the exact format of another.
- The checks pass a self-test that feeds them valid and invalid renderings before any tool is scored.
- Each tool is scored on what it writes with default options, and tracked changes count as accepted.
- A feature passes only when all its checks pass, and the full check list is published beside the matrix.
- A tool that fails a check is reported as failing, including docxleaf.
- A tool that cannot be installed or run is skipped, and the reason is recorded in the results.
- Results live in `bench/results.md` and the README, and a person regenerates them by hand.

## Open

None
