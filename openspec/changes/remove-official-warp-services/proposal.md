## Why

The repository should support a personal macOS build that is useful without any dependency on Warp-operated services. This lets an individual run Warp locally with terminal and local CLI-agent workflows while avoiding login, cloud sync, Oz, telemetry, and official backend dependencies.

## What Changes

- **BREAKING**: The personal macOS build will not connect to Warp official REST, GraphQL, RTC, session-sharing, Firebase, Oz, telemetry, crash-reporting, or autoupdate services.
- **BREAKING**: Remove or disable account, team, billing, quota, referral, cloud sync, cloud sharing, cloud environment, cloud agent, ambient agent, and Oz product surfaces.
- Preserve local terminal workflows, panes, tabs, settings, themes, ordinary SSH sessions, and local file operations.
- Preserve local AI/Agent workflows that launch user-installed CLI agents such as Codex, Claude Code, Gemini, or other local command harnesses.
- Preserve local MCP configured through local files and stdio transports; remove official/static OAuth provider dependencies.
- Allow third-party CLI agents to perform their own network access. The Warp app itself must not initiate connections to Warp official services in the personal build.
- Treat non-macOS platforms as out of scope for this change.

## Capabilities

### New Capabilities

- `personal-local-build`: Defines the behavior of a macOS personal build that removes Warp official service dependencies while retaining local terminal and local CLI-agent functionality.

### Modified Capabilities

- None.

## Impact

- Affected application areas include channel configuration, app startup, auth, server API clients, GraphQL clients, cloud objects, settings sync, Warp Drive cloud behavior, Oz/cloud/ambient agents, telemetry, crash reporting, autoupdate, billing, teams, referrals, cloud environment management, MCP OAuth, and service-linked UI.
- The implementation will likely remove or gate substantial modules under `app/src/server`, `app/src/auth`, cloud portions of `app/src/ai`, cloud object/update managers, and generated GraphQL usage.
- The retained path should focus on macOS compilation and local runtime behavior.
