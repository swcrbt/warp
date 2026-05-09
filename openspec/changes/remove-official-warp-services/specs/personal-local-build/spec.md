## ADDED Requirements

### Requirement: Personal build has no Warp official service configuration
The personal macOS build SHALL start without configured Warp official REST, GraphQL, RTC, session-sharing, Firebase, Oz, telemetry, crash-reporting, or autoupdate endpoints.

#### Scenario: App starts without official service roots
- **WHEN** the personal macOS app starts
- **THEN** it MUST NOT initialize production Warp server, Firebase, RTC, session-sharing, Oz, telemetry, crash-reporting, or autoupdate configuration

#### Scenario: Official service URL is unavailable
- **WHEN** code attempts to access a removed Warp official service endpoint in the personal build
- **THEN** the app MUST fail locally through an unavailable capability path rather than constructing a `warp.dev` or Oz URL

### Requirement: Personal build removes account and cloud product surfaces
The personal macOS build SHALL remove user-facing entrypoints that require Warp accounts, teams, cloud storage, billing, official OAuth, or Oz/cloud agents.

#### Scenario: Account features are absent
- **WHEN** a user opens settings, menus, onboarding, or command actions in the personal build
- **THEN** login, logout, account, team, referral, billing, usage, cloud sync, cloud sharing, cloud environment, cloud run, and Oz actions MUST NOT be offered

#### Scenario: Official OAuth features are absent
- **WHEN** a user configures MCP or provider integrations in the personal build
- **THEN** official Warp-managed OAuth provider setup MUST NOT be offered

### Requirement: Local terminal workflows remain available
The personal macOS build SHALL preserve local terminal workflows, including panes, tabs, workspaces, local settings, themes, local file operations, and ordinary SSH terminal sessions.

#### Scenario: User opens a local terminal
- **WHEN** the user launches the personal build
- **THEN** the user MUST be able to create and use a local terminal session without authenticating or contacting Warp official services

#### Scenario: User saves local settings
- **WHEN** the user changes a supported local setting
- **THEN** the setting MUST persist locally and MUST NOT attempt cloud synchronization

### Requirement: Local CLI-agent workflows remain available
The personal macOS build SHALL preserve AI/Agent workflows that run user-installed local CLI agents through local command harnesses.

#### Scenario: User starts a local CLI agent
- **WHEN** the user starts a configured local CLI agent such as Codex, Claude Code, Gemini, or another local command harness
- **THEN** the app MUST launch the local command without requiring Warp login, Oz, Warp cloud tasks, workload tokens, or Warp official backend APIs

#### Scenario: Third-party agent performs its own network access
- **WHEN** a user-installed local CLI agent contacts its own third-party provider
- **THEN** the personal build MAY allow that process-owned network access while the Warp app itself MUST NOT contact Warp official services

### Requirement: Local MCP remains available without official OAuth
The personal macOS build SHALL preserve locally configured MCP servers that use local files and stdio transports.

#### Scenario: User runs a local MCP server
- **WHEN** the user configures an MCP server through local configuration with a stdio command
- **THEN** the personal build MUST be able to start and communicate with that server without Warp official OAuth credentials

### Requirement: Cloud-backed data semantics are removed
The personal macOS build SHALL remove cloud-backed sharing, permissions, subscriptions, and synchronization semantics from retained local objects.

#### Scenario: User uses retained local notebook or workflow data
- **WHEN** a retained notebook, workflow, or drive-like object is opened in the personal build
- **THEN** it MUST use local persistence only and MUST NOT expose cloud sharing, team ownership, guest access, or live cloud update behavior
