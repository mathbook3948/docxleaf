# Releases

Decides how a version of `docxleaf` is cut and published.

## Background

The crate is developed and released from its own repository, and users depend on it through crates.io. A release must be the exact code that passed every check, so publishing is automated from a tag.

## Decisions

- Versions follow Semantic Versioning, and they stay below 1.0 until the public API is declared stable.
- Below 1.0, a breaking change to the public API raises the minor version.
- A release is a tag `v<version>` on `main` whose version equals the crate version in `Cargo.toml`, and only the release workflow publishes it, never a person by hand.
- A maintainer or an agent that cannot push tags runs the `tag` workflow on `main` and then the release workflow on that tag, since a tag the workflow token creates starts no workflow by itself.
- The crates.io token lives in a `release` environment that needs a reviewer's approval, and no dependency's build script runs on the runner that holds it.
- `CHANGELOG.md` keeps an `Unreleased` section, each user-visible change adds a line to it in the same pull request, and cutting a release renames it to the new version, which becomes the GitHub release notes.
- The minimum supported Rust version is the toolchain that `mise.toml` pins.

## Open

None
