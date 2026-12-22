# Check tiers

Decides which checks run on a commit, a push, and a pull request.

## Background

Every change is reviewed against the same rules, so the rules live in tools that run the same way on a laptop and in CI.

## Decisions

- `mise run check` is the one gate, run by the `pre-push` hook and by every pull request, and a pull request merges only when it passes.
- A pull request runs on macOS and Windows only when a file it changes can behave differently there, since those runners are scarce, and every push to `main` runs all three systems and keeps an issue open while one fails.
- A run that GitHub cancelled for want of a free runner alone is started again, up to six attempts.
- A rule that can be checked is a guard in `guards/` or an `xtask` check, not a line in a document.
- Code has no comments, and doc comments document only public API contracts.
- Unit tests live in a sibling `<name>.test.rs` file.
- Output tests compare the whole Markdown of a real file with a checked-in expected file, reviewed by hand when it changes.
- The test files of other DOCX libraries are copied unchanged with their licenses and source commits, and every file those libraries hold is read for panics and timeouts on every change to the reader and once a week.

## Open

None
