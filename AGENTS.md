# Repository Guidelines

## Project Structure & Module Organization

Warp is a Rust workspace. The desktop app lives in `app/`, shared libraries live in `crates/`, and integration tests live in `crates/integration/`. Common assets and generated or bundled resources are under `assets/`, `images/`, and `resources/`. Contribution specs for larger features are stored in `specs/GH<issue-number>/` as `product.md` and `tech.md`. Root configuration includes `Cargo.toml`, `rust-toolchain.toml`, `.rustfmt.toml`, `deny.toml`, and CI workflows in `.github/`.

## Build, Test, and Development Commands

- `./script/bootstrap` - install platform-specific prerequisites.
- `cargo run` - build and run Warp locally.
- `cargo run --features with_local_server` - run with local-server support.
- `cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2` - run workspace tests with nextest.
- `cargo test --doc` - run Rust doc tests.
- `cargo fmt` - format Rust code using the pinned toolchain.
- `cargo clippy --workspace --all-targets --all-features --tests -- -D warnings` - run lint checks as errors.
- `./script/presubmit` - run the expected pre-PR checks.

## Coding Style & Naming Conventions

Use the Rust toolchain pinned in `rust-toolchain.toml` and keep formatting delegated to `cargo fmt`; this repository currently uses Rust edition 2018 formatting. Keep changes surgical and match nearby style. Prefer clear imports over long path qualifiers, inline format arguments such as `format!("{name}")`, and explicit `match` arms over broad `_` wildcards when handling meaningful states. Add workspace dependencies in the root `Cargo.toml` when they are shared by multiple crates.

## Testing Guidelines

Add tests for behavior changes. Bug fixes should include a regression test; non-trivial logic should have unit coverage near the code it exercises. User-facing workflows should use integration coverage in `crates/integration/` when practical. Run the narrowest relevant package test first, then a broader `cargo nextest run` or `./script/presubmit` before opening a PR.

## Commit & Pull Request Guidelines

Branch from `master`; contributor branches should be prefixed with a handle, for example `alice/fix-parser`. Commit messages should explain what changed and why. Pull requests should link a ready issue, use `.github/pull_request_template.md`, include screenshots or video for UI changes, describe testing, and add an appropriate changelog entry such as `CHANGELOG-BUG-FIX` unless the change is docs-only or refactoring-only. Feature work generally requires approved specs under `specs/` before implementation.

## Agent-Specific Instructions

State assumptions before coding, choose the simplest implementation that satisfies the request, and touch only files required for the task. Do not refactor adjacent code opportunistically. Verify with formatting, linting, and focused tests before reporting completion.
