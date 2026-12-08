# Benchmarks

Decides how docxleaf is compared with other DOCX to Markdown tools on speed and memory.

## Background

Readers ask how docxleaf compares with the tools they already use, and a number is only fair when anyone can rerun it.

## Decisions

- Benchmarks compare docxleaf with mammoth.js and markitdown on inputs generated from a fixed seed.
- Speed is the in-process median of repeated conversions after a warm-up, and process start is left out.
- Memory is the peak resident set size of a separate process that converts the file once, next to the peak of a process that only starts the runtime.
- Tool versions are pinned in the `bench` folder, and one command builds, runs, and prints everything.
- Results live in `bench/results.md` and the README, and a person regenerates them by hand, since timings depend on the machine.
- The benchmarks compare cost, not output quality.

## Open

None
