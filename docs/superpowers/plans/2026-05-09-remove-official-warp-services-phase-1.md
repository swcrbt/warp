# Remove Official Warp Services Phase 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Establish the macOS personal build service boundary so `warp-oss` no longer initializes Warp/Oz official service roots.

**Architecture:** Convert official service configuration from mandatory fields into optional capability config. Internal channel builds can still provide production/staging config, while the personal `warp-oss` entrypoint uses a local-only config with no Warp server, Firebase, RTC, session sharing, Oz, telemetry, crash reporting, or autoupdate endpoints. Existing service accessors remain as transitional panic-on-use wrappers so later phases can remove call sites incrementally.

**Tech Stack:** Rust workspace, `warp_core::channel`, `app/src/bin/oss.rs`, Cargo nextest/unit tests.

---

## Scope Review

This plan intentionally covers only OpenSpec task group 1, plus the superpowers route requirement. It does not remove login UI, teams, billing, cloud objects, Oz UI, GraphQL usage, or AI cloud code. Those are separate follow-up plans because they span independent subsystems.

## File Structure

- Modify: `crates/warp_core/src/channel/config.rs`
  - Owns channel configuration data structures and constructors.
- Modify: `crates/warp_core/src/channel/state.rs`
  - Owns global channel state accessors and transitional unavailable-service behavior.
- Modify: `crates/warp_core/src/channel/state_tests.rs`
  - Adds focused tests for service-free config and URL derivation behavior.
- Modify: `app/src/bin/oss.rs`
  - Switches the default OSS/personal app entrypoint to the service-free config.
- Test only by command: `cargo test -p warp_core channel::state_tests`
  - Verifies the channel boundary without compiling the full app first.

## Task 1: Add Personal Config Tests

**Files:**
- Modify: `crates/warp_core/src/channel/state_tests.rs`

- [ ] **Step 1: Add failing tests for the desired config contract**

Append these tests to `crates/warp_core/src/channel/state_tests.rs`:

```rust
use crate::{
    channel::{ChannelConfig, OzConfig, WarpServerConfig},
    AppId,
};

#[test]
fn personal_config_has_no_official_service_roots() {
    let config = ChannelConfig::personal(AppId::new("dev", "warp", "WarpOss"));

    assert!(config.server_config.is_none());
    assert!(config.oz_config.is_none());
    assert!(config.telemetry_config.is_none());
    assert!(config.autoupdate_config.is_none());
    assert!(config.crash_reporting_config.is_none());
    assert!(config.mcp_static_config.is_none());
}

#[test]
fn production_configs_still_contain_official_roots() {
    let server_config = WarpServerConfig::production();
    let oz_config = OzConfig::production();

    assert_eq!(server_config.server_root_url, "https://app.warp.dev");
    assert_eq!(server_config.rtc_server_url, "wss://rtc.app.warp.dev/graphql/v2");
    assert_eq!(
        server_config.session_sharing_server_url.as_deref(),
        Some("wss://sessions.app.warp.dev")
    );
    assert_eq!(oz_config.oz_root_url, "https://oz.warp.dev");
}
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test -p warp_core channel::state_tests -- --nocapture
```

Expected: FAIL because `ChannelConfig::personal` does not exist and `server_config` / `oz_config` are not optional.

## Task 2: Make Official Service Config Optional

**Files:**
- Modify: `crates/warp_core/src/channel/config.rs`
- Modify: `crates/warp_core/src/channel/state.rs`

- [ ] **Step 1: Update `ChannelConfig` fields and add a personal constructor**

In `crates/warp_core/src/channel/config.rs`, change the service fields:

```rust
pub struct ChannelConfig {
    pub app_id: AppId,
    pub logfile_name: Cow<'static, str>,
    pub server_config: Option<WarpServerConfig>,
    pub oz_config: Option<OzConfig>,
    pub telemetry_config: Option<TelemetryConfig>,
    pub autoupdate_config: Option<AutoupdateConfig>,
    pub crash_reporting_config: Option<CrashReportingConfig>,
    pub mcp_static_config: Option<McpStaticConfig>,
}
```

Add this constructor below the struct:

```rust
impl ChannelConfig {
    pub fn personal(app_id: AppId) -> Self {
        Self {
            app_id,
            logfile_name: "warp-oss.log".into(),
            server_config: None,
            oz_config: None,
            telemetry_config: None,
            autoupdate_config: None,
            crash_reporting_config: None,
            mcp_static_config: None,
        }
    }
}
```

- [ ] **Step 2: Make `ChannelState::init` service-free**

In `crates/warp_core/src/channel/state.rs`, update the default lazy state construction so it does not transiently initialize official service roots before `warp-oss` calls `ChannelState::set(...)`:

```rust
config: ChannelConfig::personal(app_id),
```

- [ ] **Step 3: Add explicit unavailable helpers in `ChannelState`**

In `crates/warp_core/src/channel/state.rs`, add private helpers inside `impl ChannelState`:

```rust
fn server_config_or_unavailable() -> WarpServerConfig {
    CHANNEL_STATE
        .lock()
        .config
        .server_config
        .clone()
        .expect("Warp official server configuration is unavailable in this build")
}

fn oz_config_or_unavailable() -> OzConfig {
    CHANNEL_STATE
        .lock()
        .config
        .oz_config
        .clone()
        .expect("Oz configuration is unavailable in this build")
}
```

To make this compile, derive `Clone` for `WarpServerConfig` and `OzConfig` in `config.rs`:

```rust
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WarpServerConfig { ... }

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OzConfig { ... }
```

- [ ] **Step 4: Update service accessors to use the unavailable helpers**

In `state.rs`, update service accessors so they no longer unwrap through mandatory fields. Examples:

```rust
pub fn firebase_api_key() -> Cow<'static, str> {
    Self::server_config_or_unavailable().firebase_auth_api_key
}

pub fn ws_server_url() -> Cow<'static, str> {
    Self::server_config_or_unavailable().rtc_server_url
}

pub fn session_sharing_server_url() -> Option<Cow<'static, str>> {
    cfg_if::cfg_if! {
        if #[cfg(feature = "test-util")] {
            Some(Cow::Borrowed("fake_session_sharing_url"))
        } else {
            Self::server_config_or_unavailable().session_sharing_server_url
        }
    }
}

pub fn oz_root_url() -> Cow<'static, str> {
    Self::oz_config_or_unavailable().oz_root_url
}

pub fn server_root_url() -> Cow<'static, str> {
    cfg_if::cfg_if! {
        if #[cfg(feature = "test-util")] {
            Cow::Owned(MOCK_SERVER_URL.clone())
        } else {
            Self::server_config_or_unavailable().server_root_url
        }
    }
}
```

- [ ] **Step 5: Update override methods for optional config**

In `state.rs`, update overrides to fail locally when service config is absent:

```rust
let mut state = CHANNEL_STATE.lock();
let Some(server_config) = state.config.server_config.as_mut() else {
    panic!("Warp official server configuration is unavailable in this build");
};
server_config.server_root_url = url;
```

Use the same pattern for WebSocket and session-sharing overrides.

- [ ] **Step 6: Run the focused tests**

Run:

```bash
cargo test -p warp_core channel::state_tests -- --nocapture
```

Expected: PASS for the new config tests and existing URL derivation tests.

## Task 3: Switch the OSS Entrypoint to Personal Config

**Files:**
- Modify: `app/src/bin/oss.rs`

- [ ] **Step 1: Replace production service config imports**

Change:

```rust
use warp_core::{
    channel::{Channel, ChannelConfig, ChannelState, OzConfig, WarpServerConfig},
    AppId,
};
```

To:

```rust
use warp_core::{
    channel::{Channel, ChannelConfig, ChannelState},
    AppId,
};
```

- [ ] **Step 2: Replace inline production config with `ChannelConfig::personal`**

Change the state construction to:

```rust
let mut state = ChannelState::new(
    Channel::Oss,
    ChannelConfig::personal(AppId::new("dev", "warp", "WarpOss")),
);
```

- [ ] **Step 3: Verify `oss.rs` no longer references production service config**

Run:

```bash
rg -n "WarpServerConfig::production|OzConfig::production|server_config:|oz_config:" app/src/bin/oss.rs
```

Expected: no matches.

## Task 4: Compile the First Boundary

**Files:**
- Modify only if compiler points at the same service-boundary files:
  - `crates/warp_core/src/channel/config.rs`
  - `crates/warp_core/src/channel/state.rs`
  - `app/src/bin/oss.rs`

- [ ] **Step 1: Run a narrow app check**

Run:

```bash
cargo check -p warp --bin warp-oss
```

Expected: either PASS, or compile errors caused by `ChannelConfig` optional field changes.

- [ ] **Step 2: Fix only direct compile errors from optional config shape**

Allowed fixes in this phase:

```rust
server_config: Some(WarpServerConfig::production())
oz_config: Some(OzConfig::production())
```

Use those only in internal channel config construction or tests that intentionally build official-service configs. Do not remove UI, auth, GraphQL, or Oz modules in this phase.

- [ ] **Step 3: Re-run the check**

Run:

```bash
cargo check -p warp --bin warp-oss
```

Expected: PASS, or documented remaining failures that require Phase 2 product-surface removal.

## Task 5: Phase 1 Verification

**Files:**
- Verify: `crates/warp_core/src/channel/config.rs`
- Verify: `crates/warp_core/src/channel/state.rs`
- Verify: `app/src/bin/oss.rs`

- [ ] **Step 1: Format touched Rust files**

Run:

```bash
cargo fmt --package warp_core --package warp
```

Expected: exit 0.

- [ ] **Step 2: Run focused tests**

Run:

```bash
cargo test -p warp_core channel::state_tests -- --nocapture
```

Expected: PASS.

- [ ] **Step 3: Confirm `warp-oss` no longer initializes production Warp/Oz config**

Run:

```bash
rg -n "WarpServerConfig::production|OzConfig::production|https://app\\.warp\\.dev|https://oz\\.warp\\.dev|firebase_auth_api_key" app/src/bin/oss.rs
```

Expected: no matches.

- [ ] **Step 4: Confirm the OpenSpec task group status manually**

Check `openspec/changes/remove-official-warp-services/tasks.md` and only mark task group 1 items complete if the fresh command output above supports it.

## Handoff to Phase 2

Phase 2 starts after this plan either passes `cargo check -p warp --bin warp-oss` or records the exact product-surface compile blockers. The next plan MUST remove or gate login/account/cloud/Oz UI entrypoints rather than expanding the service-boundary changes further.
