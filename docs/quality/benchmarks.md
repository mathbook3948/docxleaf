# Benchmarks

Decides how docxleaf is compared with other DOCX to Markdown tools on speed, memory, and output quality.

## Background

Readers ask how docxleaf compares with the tools they already use, and a number or a verdict is only fair when anyone can rerun it and see what was scored.

## Decisions

- Every tool is pinned, and one command builds, runs, and prints everything, as `bench/README.md` describes.
- Speed and memory run on inputs generated from a fixed seed, and a tool that cannot be measured the same way as the others is shown as such rather than given a ratio.
- Quality is scored on small files, one per feature, each with a known right answer, and the checks read a parsed Markdown tree, not the text.
- The feature set draws on docxleaf's own list, the mammoth.js README, the pandoc manual, and ECMA-376, and the totals are split by where each feature came from.
- A feature that docxleaf leaves out on purpose stays in the set, and docxleaf is reported as failing it like any other tool.
- The README presents the quality matrix as a map of what each tool handles, not a ranking.
- Results live in `bench/results.md` and the README, and a person regenerates them by hand.

## Open

None
