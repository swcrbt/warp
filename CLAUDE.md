# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Development Commands

```bash
# Setup
./script/bootstrap                 # Platform-specific prerequisites

# Build and run
cargo run                          # Build and run Warp locally
cargo run --features with_local_server  # Run with local warp-server
cargo bundle --bin warp            # Bundle the main app

# Testing
cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2  # Run all tests
cargo nextest run -p <package>      # Run tests for specific package
cargo nextest run -E 'test(<substring>)'  # Filter tests by name
cargo test --doc                   # Run doc tests

# Linting and formatting
./script/presubmit                 # Run all presubmit checks (fmt, clippy, tests)
cargo fmt                          # Format Rust code
cargo clippy --workspace --exclude warp_completer --all-targets --tests -- -D warnings
cargo clippy -p warp_completer --all-targets --tests -- -D warnings
```

## Architecture Overview

This is the Warp terminal, a Rust workspace with 60+ crates. The desktop app lives in `app/`, shared libraries in `crates/`, integration tests in `crates/integration/`, and feature specs in `specs/GH<issue-number>/`.

### Key Crates

| Crate | Purpose |
|-------|---------|
| `app/` | Main desktop app (terminal emulation, AI integration, settings) |
| `warpui` / `warpui_core` | Custom UI framework (Entity-Component-Handle pattern) |
| `warp_core` | Core utilities, platform abstractions, feature flags |
| `warp_terminal` | Terminal emulation logic |
| `warp_completer` | Shell completion engine |
| `editor` | Text editing functionality |
| `ai` | AI integration and Agent Mode |
| `graphql` | GraphQL client for Warp server |
| `persistence` | Local storage (Diesel ORM + SQLite) |
| `integration` | Integration test framework |

### WarpUI Framework

Custom UI framework inspired by Flutter:
- Global `App` object owns all views/models (entities)
- Views hold `ViewHandle<T>` references to other views
- `AppContext` provides temporary access during render/events
- Actions system for event handling
- **Critical**: `MouseStateHandle` must be created once during construction, then referenced/cloned. Inline `MouseStateHandle::default()` during render causes no mouse interactions to work.

### Platform Support

Conditionally compiled with `#[cfg(target_os = "macos/windows/linux")]` and `#[cfg(target_family = "wasm")]`. WASM target for web-compiled terminal.

## Coding Guidelines

### Style Preferences

- Avoid unnecessary type annotations in closure params
- Prefer imports over long path qualifiers
- Context parameter named `ctx` and goes last (unless closure is last)
- Remove unused parameters completely (no `_` prefix)
- Use inline format arguments: `format!("{name}")` not `format!("{}", name)`
- Prefer exhaustive `match` over `_` wildcard

### Terminal Model Locking

**Critical**: Be extremely careful with `model.lock()` on `TerminalModel`. Acquiring multiple locks from different call sites causes deadlocks and UI freezes.

- Before adding `model.lock()`, verify no caller in the call stack already holds the lock
- Prefer passing already-locked model references down the call stack
- Keep lock scope as short as possible

### Testing Conventions

- Use `cargo nextest` for parallel execution
- Test files: `${filename}_tests.rs` or `mod_test.rs`
- Include at end of module:
  ```rust
  #[cfg(test)]
  #[path = "filename_tests.rs"]
  mod tests;
  ```
- Many crates have `test-util` feature flag for test helpers
- Feature flags can be overridden in tests: `FeatureFlag::YourFlag.override_enabled(true/false)`

## Feature Flags

Defined in `crates/warp_features/src/lib.rs` as the `FeatureFlag` enum.

Categories:
- `DEBUG_FLAGS` - Debug-only
- `DOGFOOD_FLAGS` - WarpDev builds
- `PREVIEW_FLAGS` - Preview builds
- `RELEASE_FLAGS` - Stable builds
- `RUNTIME_FEATURE_FLAGS` - Toggleable at runtime

Best practices:
- Prefer `FeatureFlag::YourFlag.is_enabled()` over `#[cfg(...)]` compile-time directives
- Keep flags high-level and product-focused
- Remove flag and dead branches after launch stabilizes

## Pull Request Workflow

1. Branch from `master` (prefix with handle: `alice/fix-parser`)
2. Run `./script/presubmit` before pushing - fmt and clippy must pass
3. Use `.github/pull_request_template.md`
4. Add changelog entry: `CHANGELOG-NEW-FEATURE`, `CHANGELOG-IMPROVEMENT`, or `CHANGELOG-BUG-FIX`

## Clippy Restrictions

The `.clippy.toml` disallows certain items:
- `std::dbg!` - only for local testing
- `std::time::Instant` - use `instant::Instant` for WASM compatibility
- `std::process::Command` - use `command::blocking::Command` on Windows

## Database

- Diesel ORM with SQLite backend
- Migrations in `crates/persistence/migrations/`
- Schema in `crates/persistence/src/schema.rs`
