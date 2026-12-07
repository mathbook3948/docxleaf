# Releases

Decides how a version of `docxleaf` is cut and published.

## Background

The crate is developed in its own repository, and users depend on it through crates.io.

## Decisions

- Versions follow Semantic Versioning, and they stay below 1.0 until the public API is declared stable.
- Below 1.0, a breaking change to the public API raises the minor version.
- A maintainer publishes a release with `cargo publish` from `main` and tags it `v<version>`.
- `CHANGELOG.md` keeps an `Unreleased` section, and each user-visible change adds a line to it in the same pull request.
- A `feat` or breaking commit adds that line in the same commit, unless it changes only the xtask crate, the docs, the guards, the skills, the CI workflows, or `mise.toml`.
- Cutting a release renames `Unreleased` to the new version and opens a new empty `Unreleased` above it.
- The minimum supported Rust version is the toolchain that `mise.toml` pins, declared as `rust-version`.
- The published crate carries both license texts.
- The crate keeps a byte-identical copy of the workspace README, not a symlink, and a check fails when the copy differs.
- Every public item has documentation, which a lint enforces.

## Open

- Whether a tag pushed to `main` publishes the crate from CI.
